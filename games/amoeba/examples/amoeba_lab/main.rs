//! Amoeba's balance bench: eight bots, many seeds, and what became of them.
//!
//! ```text
//! cargo run --release -p amoeba --example amoeba_lab -- --seeds 0..40
//! cargo run --release -p amoeba --example amoeba_lab -- --diff normal --bots roam,camp
//! cargo run --release -p amoeba --example amoeba_lab -- --watch 7 normal rush
//! ```
//!
//! `--tsv FILE` also writes one line per run. `--watch SEED DIFF BOT` plays
//! one run and prints it. See [`bot`] for who the bots are.
//!
//! What it can say: which plans win, how long they take, whether attention
//! pays, and whether hiding does. What it cannot say is whether any of that
//! is fun.

// A bench, not the game: map coordinates are small and non-negative, and the
// scoring reads better as arithmetic than as calls to `mul_add`.
#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::match_same_arms,
    clippy::similar_names,
    clippy::suboptimal_flops,
    clippy::too_many_lines
)]

mod bot;

use std::collections::BTreeMap;
use std::io::Write;
use std::ops::Range;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use amoeba::sim::effect::EffectKind;
use amoeba::sim::{Command, Difficulty, Phase, Sim, UiMode};

use bot::{Bot, STYLES, Style, body, humans, threat};

/// Turns a run gets before it is called off.
const TURN_LIMIT: u32 = 1500;
/// Turns per bucket of the over-time tables.
const BUCKET: u32 = 50;
/// Buckets kept.
const BUCKETS: usize = 20;
/// How near a human has to be to count as pressing on the mass.
const PRESSING: i32 = 6;

/// One bucket of one run.
#[derive(Clone, Copy, Default)]
struct Slice {
    turns: u32,
    mass: f64,
    price: f64,
    pressure: f64,
    lost: u32,
}

/// Everything measured about one run.
#[derive(Clone)]
struct Run {
    seed: u64,
    diff: Difficulty,
    style: Style,
    won: bool,
    timed_out: bool,
    turns: u32,
    gates: usize,
    peak: usize,
    lost: u32,
    /// First turn a human was in sight, a choice was worth an organelle, and
    /// a gate came down.
    first_human: Option<u32>,
    first_stakes: Option<u32>,
    first_gate: Option<u32>,
    /// Turns on which the choice of move was worth an organelle or more.
    staked: u32,
    /// Turns with nobody in sight.
    alone: u32,
    /// Turns with under half, and over twice, the mass of the next gate.
    under: u32,
    over: u32,
    left_camp: Option<u32>,
    slices: Vec<Slice>,
    /// Presses, for replaying a run in the real thing.
    pressed: Vec<Command>,
}

fn play(seed: u64, diff: Difficulty, style: Style, limit: u32, loud: bool) -> (Run, Sim) {
    let mut sim = Sim::new(seed, diff);
    sim.advance(Some(Command::Start(diff)));
    let mut bot = Bot::new(style, seed);
    let mut run = Run {
        seed,
        diff,
        style,
        won: false,
        timed_out: false,
        turns: 0,
        gates: 0,
        peak: 0,
        lost: 0,
        first_human: None,
        first_stakes: None,
        first_gate: None,
        staked: 0,
        alone: 0,
        under: 0,
        over: 0,
        left_camp: None,
        slices: vec![Slice::default(); BUCKETS],
        pressed: Vec::new(),
    };
    while run.turns < limit && sim.phase() == Phase::Playing {
        debug_assert_eq!(sim.mode(), UiMode::Messages);
        let price = sim.city_armor();
        let mass = sim.mass();
        let seen = humans(&sim).any(|h| sim.grid().in_fov(h.pos));
        let pressure: i32 = humans(&sim)
            .filter(|h| body(&sim).any(|b| b.pos.taxi(h.pos) <= PRESSING))
            .map(|h| threat(h.kind))
            .sum();
        run.turns += 1;
        run.peak = run.peak.max(mass);
        run.under += u32::from(mass as i32 * 2 < price);
        run.over += u32::from(mass as i32 > price * 2);
        run.alone += u32::from(!seen);
        if seen {
            run.first_human.get_or_insert(run.turns);
        }
        let before = sim.schedule().time();
        let commands = bot.play(&sim);
        if bot.stakes >= 1.0 {
            run.staked += 1;
            run.first_stakes.get_or_insert(run.turns);
        }
        let mut lost = 0;
        for command in commands {
            sim.advance(Some(command));
            run.pressed.push(command);
            lost += losses(&sim);
        }
        // A refused move costs nothing, so a bot leaning on a wall has to be
        // made to spend its turn.
        if sim.schedule().time() == before && sim.phase() == Phase::Playing {
            sim.advance(Some(Command::Wait));
            run.pressed.push(Command::Wait);
            lost += losses(&sim);
        }
        run.lost += lost;
        if sim.cities_destroyed() as usize > run.gates {
            run.gates = sim.cities_destroyed() as usize;
            run.first_gate.get_or_insert(run.turns);
            if loud {
                println!("turn {:4}: gate {} down", run.turns, run.gates);
            }
        }
        let slice = ((run.turns - 1) / BUCKET) as usize;
        if let Some(s) = run.slices.get_mut(slice) {
            s.turns += 1;
            s.mass += mass as f64;
            s.price += f64::from(price);
            s.pressure += f64::from(pressure);
            s.lost += lost;
        }
        if loud && run.turns % 10 == 0 {
            println!(
                "turn {:4}: mass {:3} price {:3} pressure {:2} lost {:3}  {}",
                run.turns,
                mass,
                price,
                pressure,
                run.lost,
                bot.mind(&sim)
            );
        }
    }
    run.won = sim.phase() == (Phase::GameOver { won: true });
    run.timed_out = sim.phase() == Phase::Playing;
    run.left_camp = bot.left_camp;
    (run, sim)
}

/// Organelles that went this advance.
fn losses(sim: &Sim) -> u32 {
    sim.effects()
        .iter()
        .filter(|e| matches!(e.kind, EffectKind::Destroyed | EffectKind::NucleusLost))
        .count() as u32
}

fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
    let (mut sum, mut n) = (0.0, 0_u32);
    for v in values {
        sum += v;
        n += 1;
    }
    (n > 0).then(|| sum / f64::from(n))
}

fn median(mut values: Vec<u32>) -> Option<u32> {
    values.sort_unstable();
    values.get(values.len() / 2).copied()
}

fn show(value: Option<u32>) -> String {
    value.map_or_else(|| "-".into(), |v| v.to_string())
}

fn report(runs: &[Run]) {
    let mut groups: BTreeMap<(String, usize), Vec<&Run>> = BTreeMap::new();
    for run in runs {
        let at = STYLES.iter().position(|s| *s == run.style).unwrap_or(0);
        groups
            .entry((run.diff.name().to_owned(), at))
            .or_default()
            .push(run);
    }
    println!(
        "{:<7}{:<15}{:>4} {:>5} {:>5} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6} {:>6}",
        "diff",
        "bot",
        "n",
        "win%",
        "time%",
        "t.win",
        "t.lose",
        "gates",
        "peak",
        "human",
        "stake",
        "gate1",
        "stk%",
        "alone%",
        "under%",
        "over%",
        "lost/c"
    );
    for ((diff, at), runs) in &groups {
        let share = |f: &dyn Fn(&Run) -> u32| {
            let total: u32 = runs.iter().map(|r| r.turns).sum();
            100.0 * f64::from(runs.iter().map(|r| f(r)).sum::<u32>()) / f64::from(total.max(1))
        };
        let pct = |f: &dyn Fn(&Run) -> bool| {
            100.0 * runs.iter().filter(|r| f(r)).count() as f64 / runs.len() as f64
        };
        println!(
            "{:<7}{:<15}{:>4} {:>5.0} {:>5.0} {:>6} {:>6} {:>6.1} {:>6.0} {:>6} {:>6} {:>6} {:>6.0} {:>6.0} {:>6.0} {:>6.0} {:>6.1}",
            diff,
            STYLES[*at].name,
            runs.len(),
            pct(&|r| r.won),
            pct(&|r| r.timed_out),
            show(median(
                runs.iter().filter(|r| r.won).map(|r| r.turns).collect()
            )),
            show(median(
                runs.iter()
                    .filter(|r| !r.won && !r.timed_out)
                    .map(|r| r.turns)
                    .collect()
            )),
            mean(runs.iter().map(|r| r.gates as f64)).unwrap_or(0.0),
            mean(runs.iter().map(|r| r.peak as f64)).unwrap_or(0.0),
            show(median(runs.iter().filter_map(|r| r.first_human).collect())),
            show(median(runs.iter().filter_map(|r| r.first_stakes).collect())),
            show(median(runs.iter().filter_map(|r| r.first_gate).collect())),
            share(&|r| r.staked),
            share(&|r| r.alone),
            share(&|r| r.under),
            share(&|r| r.over),
            share(&|r| r.lost),
        );
    }
    println!("\nover time: mass / cheapest gate / pressure / organelles lost, per {BUCKET} turns");
    for ((diff, at), runs) in &groups {
        println!("{diff} {}", STYLES[*at].name);
        for (i, start) in (0..BUCKETS).zip((0_u32..).step_by(BUCKET as usize)) {
            let here: Vec<Slice> = runs
                .iter()
                .map(|r| r.slices[i])
                .filter(|s| s.turns > 0)
                .collect();
            if here.is_empty() {
                break;
            }
            let per_turn = |f: &dyn Fn(&Slice) -> f64| {
                mean(here.iter().map(|s| f(s) / f64::from(s.turns))).unwrap_or(0.0)
            };
            println!(
                "  {:>4}  n={:<3} {:>5.0} {:>5.0} {:>5.1} {:>5.1}",
                start,
                here.len(),
                per_turn(&|s| s.mass),
                per_turn(&|s| s.price),
                per_turn(&|s| s.pressure),
                mean(here.iter().map(|s| f64::from(s.lost))).unwrap_or(0.0),
            );
        }
    }
}

fn parse_diff(name: &str) -> Difficulty {
    match name.to_lowercase().as_str() {
        "easy" => Difficulty::Easy,
        "gj" => Difficulty::Gj,
        "normal" => Difficulty::Normal,
        other => panic!("no difficulty called {other}"),
    }
}

fn parse_style(name: &str) -> Style {
    STYLES
        .into_iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no bot called {name}"))
}

/// A press as the browser would hear it, for driving the real frontend.
const fn key(command: Command) -> &'static str {
    use amoeba::sim::grid::Dir;
    match command {
        Command::Move(Dir::Left) => "ArrowLeft",
        Command::Move(Dir::Right) => "ArrowRight",
        Command::Move(Dir::Up) => "ArrowUp",
        Command::Move(Dir::Down) => "ArrowDown",
        Command::CycleNucleus { forward: true } => "d",
        Command::CycleNucleus { forward: false } => "a",
        _ => "Space",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |flag: &str| {
        args.iter().position(|a| a == flag).map(|i| {
            args[i + 1..]
                .iter()
                .take_while(|a| !a.starts_with("--"))
                .collect::<Vec<_>>()
        })
    };
    let limit = after("--turns").map_or(TURN_LIMIT, |v| v[0].parse().expect("a turn count"));
    if let Some(one) = after("--watch") {
        let seed = one[0].parse().expect("a seed");
        let quiet = after("--keys").is_some();
        let (run, sim) = play(seed, parse_diff(one[1]), parse_style(one[2]), limit, !quiet);
        if quiet {
            let keys: Vec<&str> = run.pressed.iter().map(|c| key(*c)).collect();
            println!("{}", keys.join(","));
            return;
        }
        for line in sim.messages().tail(6) {
            println!("  {line}");
        }
        report(&[run]);
        return;
    }
    let seeds: Range<u64> = after("--seeds").map_or(0..20, |v| {
        let (a, b) = v[0].split_once("..").expect("--seeds 0..40");
        a.parse().expect("a seed")..b.parse().expect("a seed")
    });
    let diffs: Vec<Difficulty> = after("--diff").map_or_else(
        || vec![Difficulty::Easy, Difficulty::Normal, Difficulty::Gj],
        |v| v[0].split(',').map(parse_diff).collect(),
    );
    let styles: Vec<Style> = after("--bots").map_or_else(
        || STYLES.to_vec(),
        |v| v[0].split(',').map(parse_style).collect(),
    );
    let jobs: usize = after("--jobs").map_or(1, |v| v[0].parse().expect("a thread count"));
    let work: Vec<(u64, Difficulty, Style)> = diffs
        .iter()
        .flat_map(|d| styles.iter().map(move |s| (*d, *s)))
        .flat_map(|(d, s)| seeds.clone().map(move |seed| (seed, d, s)))
        .collect();
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Run>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                while let Some((seed, diff, style)) = work.get(next.fetch_add(1, Ordering::Relaxed))
                {
                    let (run, _) = play(*seed, *diff, *style, limit, false);
                    done.lock().expect("no bot panicked").push(run);
                }
            });
        }
    });
    let mut runs = done.into_inner().expect("no bot panicked");
    runs.sort_by_key(|r| (r.diff.name(), r.style.name, r.seed));
    if let Some(path) = after("--tsv") {
        let mut out = std::fs::File::create(path[0]).expect("a writable file");
        writeln!(out, "seed\tdiff\tbot\toutcome\tturns\tgates\tpeak\tlost\tfirst_human\tfirst_stakes\tfirst_gate\tstaked\talone\tunder\tover\tleft_camp").expect("written");
        for r in &runs {
            let outcome = if r.won {
                "win"
            } else if r.timed_out {
                "time"
            } else {
                "lose"
            };
            writeln!(
                out,
                "{}\t{}\t{}\t{outcome}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.seed,
                r.diff.name(),
                r.style.name,
                r.turns,
                r.gates,
                r.peak,
                r.lost,
                show(r.first_human),
                show(r.first_stakes),
                show(r.first_gate),
                r.staked,
                r.alone,
                r.under,
                r.over,
                show(r.left_camp)
            )
            .expect("written");
        }
    }
    report(&runs);
}
