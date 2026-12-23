//! What a night asks the player to realise, measured, and a generator that
//! keeps only the nights that ask for it.
//!
//! ```text
//! small_hours_forge ways [nights.txt]     # each night's winning ways, and what they share
//! small_hours_forge hunt <idea> <seconds> <seed> [key=value ...]
//! ```
//!
//! A way of keeping a night is one list of steps per keeper. This counts them
//! all, by dynamic programming, then asks which ways are left when an idea is
//! forbidden. A night *needs* an idea when none are.

use fastrand::Rng;
use small_hours::ideas::{
    Board, Count, GONE, IDEAS, Idea, MAXK, MAXS, Seen, State, beside, best, open, possible,
};
use small_hours::night::{Level, Step};
use small_hours::nights::NIGHTS;

fn letters(tapes: &[Vec<usize>]) -> String {
    let tapes: Vec<String> = tapes
        .iter()
        .map(|tape| tape.iter().map(|&s| Step::ALL[s].letter()).collect())
        .collect();
    tapes.join("/")
}

/// What one way of keeping a night has in it.
#[derive(Default, Debug)]
struct Traits {
    whole: bool,
    turns_back: usize,
    handovers: usize,
    /// Keepers whose lantern went out in the telling they were played in.
    lost_alone: usize,
    /// Shades that never moved, and those that were stuck at dusk but moved.
    slept: usize,
    woken: usize,
    /// Hours in which a shade could not step because another was in the way.
    jams: usize,
    waits: usize,
    /// The most shades any one keeper had after it at once.
    crowd: usize,
}

fn traits(board: &Board, tapes: &[Vec<usize>]) -> Traits {
    let n = tapes.len();
    let mut t = Traits::default();
    for tape in tapes {
        t.waits += tape.iter().filter(|&&s| s == 0).count();
        t.turns_back += tape
            .windows(2)
            .filter(|w| w[0] != 0 && w[1] == [0, 3, 4, 1, 2][w[0]])
            .count();
    }
    for told in 1..n {
        let mut s = board.dusk(told);
        for hour in 0..board.hours as usize {
            let steps: Vec<usize> = tapes[..told].iter().map(|t| t[hour]).collect();
            s = board.advance(&s, &steps).0;
        }
        t.lost_alone += usize::from(s.lit >> (told - 1) & 1 == 0);
    }
    let mut s = board.dusk(n);
    let asleep: Vec<bool> = (0..board.shades.len())
        .map(|i| board.stuck(&s, i, n))
        .collect();
    let mut moved = [false; MAXS];
    let mut last = [0; MAXS];
    for hour in 0..board.hours as usize {
        let steps: Vec<usize> = tapes.iter().map(|t| t[hour]).collect();
        let (next, after) = board.advance(&s, &steps);
        for i in 0..board.shades.len() {
            if next.shades[i] == s.shades[i] && s.shades[i] != GONE {
                let mut clear = s;
                clear.keepers = next.keepers;
                clear.lit = next.lit;
                clear.shades = [GONE; MAXS];
                clear.shades[i] = s.shades[i];
                t.jams += usize::from(!board.stuck(&clear, i, n));
            } else {
                moved[i] = true;
            }
            if after[i] != 255 && after[i] != 0 {
                t.handovers += usize::from(last[i] != 0 && last[i] != after[i]);
                last[i] = after[i];
            }
        }
        for k in 1..=n {
            t.crowd = t
                .crowd
                .max(after.iter().filter(|&&a| usize::from(a) == k).count());
        }
        s = next;
    }
    t.whole = s.lit == (1 << n) - 1;
    t.slept = (0..board.shades.len()).filter(|&i| !moved[i]).count();
    t.woken = (0..board.shades.len())
        .filter(|&i| moved[i] && asleep[i])
        .count();
    t
}

fn describe(level: &Level, rng: &mut Rng) {
    let board = Board::of(level);
    for row in level.rows {
        println!("  {row}");
    }
    println!(
        "  {} hours, {} embers, {} cells",
        level.hours, level.embers, board.cells
    );
    for n in 1..=3 {
        let mut count = Count::new(&board, n, Idea::Free);
        let total = count.total();
        if count.gave_up {
            println!("  {n}: too many moments");
            break;
        }
        println!("  {n}: {total:.0} ways ({} moments)", count.seen.len());
        if total == 0.0 {
            continue;
        }
        for idea in IDEAS {
            if n < 2 && !matches!(idea, Idea::Free | Idea::Gently | Idea::NoDance) {
                continue;
            }
            let mut count = Count::new(&board, n, idea);
            let ways = count.total();
            if count.gave_up {
                println!("     {idea:?}: too many moments");
            } else {
                println!("     {idea:?}: {ways:.0}");
            }
        }
        let drawn: Vec<_> = (0..300).map(|_| count.draw(rng)).collect();
        let all: Vec<Traits> = drawn.iter().map(|w| traits(&board, w)).collect();
        let share =
            |f: &dyn Fn(&Traits) -> bool| 100 * all.iter().filter(|t| f(t)).count() / all.len();
        println!(
            "     tries {}, shortsighted {}%, first telling leaves a way {}%",
            tinker(&board, n, 101).0,
            shortsighted(&board, n, 100, rng),
            if n == 2 { open(&board, 2000, rng) } else { 0 }
        );
        println!(
            "     of 300 drawn: whole {}%, turns back {}%, hands over {}%, lost alone {}%, slept {}%, woken {}%, jams {}%, crowd of 3 {}%",
            share(&|t| t.whole),
            share(&|t| t.turns_back > 0),
            share(&|t| t.handovers > 0),
            share(&|t| t.lost_alone > 0),
            share(&|t| t.slept > 0),
            share(&|t| t.woken > 0),
            share(&|t| t.jams > 0),
            share(&|t| t.crowd >= 3),
        );
        for way in &drawn[..3] {
            println!("     e.g. {}", letters(way));
        }
        let mut gentle = Count::new(&board, n, Idea::Gently);
        if std::env::var_os("FILM").is_some() && gentle.total() > 0.0 {
            for _ in 0..2 {
                let way = gentle.draw(rng);
                // Each telling in turn, as the player lives it.
                for told in 1..=n {
                    println!("     telling {told}: {}", letters(&way[..told]));
                    film(&board, &way[..told]);
                }
            }
        }
        break;
    }
    println!();
}

/// The night hour by hour, side by side: digits are keepers, `x` one whose
/// lantern is out, `f` a hearth that is.
fn film(board: &Board, tapes: &[Vec<usize>]) {
    let mut s = board.dusk(tapes.len());
    let mut lines = vec![String::new(); board.cells / board.width];
    for hour in 0..=board.hours as usize {
        for (y, line) in lines.iter_mut().enumerate() {
            for x in 0..board.width {
                let at = (y * board.width + x) as u8;
                let keeper = (0..tapes.len()).rev().find(|&k| s.keepers[k] == at);
                line.push(match keeper {
                    _ if s.shades.contains(&at) => 's',
                    _ if at == board.hearth => {
                        if s.embers > 0 {
                            'F'
                        } else {
                            'f'
                        }
                    }
                    Some(k) if s.lit >> k & 1 == 1 => char::from(b'1' + k as u8),
                    Some(_) => 'x',
                    None if board.tree >> at & 1 == 1 => '#',
                    None => '.',
                });
            }
            line.push_str("  ");
        }
        if hour < board.hours as usize {
            let steps: Vec<usize> = tapes.iter().map(|t| t[hour]).collect();
            s = board.advance(&s, &steps).0;
        }
    }
    for line in lines {
        println!("       {line}");
    }
}

/// Play whole tapes, stopping when the hearth goes out.
fn play(board: &Board, tapes: &[Vec<usize>]) -> State {
    let mut s = board.dusk(tapes.len());
    let mut steps = [0; MAXK];
    while s.hour < board.hours && s.embers > 0 {
        for (step, tape) in steps.iter_mut().zip(tapes) {
            *step = tape[s.hour as usize];
        }
        s = board.advance(&s, &steps[..tapes.len()]).0;
    }
    s
}

/// The same player as `crates/bots`: the median tries of one who changes one
/// step at random and keeps it if the night went no worse, and the percent
/// who never get there.
fn tinker(board: &Board, n: usize, players: u64) -> (u32, usize) {
    const CAP: u32 = 5000;
    let judge = |tapes: &[Vec<usize>]| {
        let s = play(board, tapes);
        (s.embers > 0, u32::from(s.hour) * 10 + u32::from(s.embers))
    };
    let mut all: Vec<u32> = (0..players)
        .map(|seed| {
            let mut rng = Rng::with_seed(seed);
            let mut plan = vec![vec![0; board.hours as usize]; n];
            let mut best = judge(&plan);
            let mut tries = 0;
            while !best.0 && tries < CAP {
                tries += 1;
                let (k, h) = (rng.usize(..n), rng.usize(..board.hours as usize));
                let was = std::mem::replace(&mut plan[k][h], rng.usize(..5));
                let judged = judge(&plan);
                if judged.0 || judged.1 >= best.1 {
                    best = judged;
                } else {
                    plan[k][h] = was;
                }
            }
            tries
        })
        .collect();
    all.sort_unstable();
    let never = all.iter().filter(|&&t| t >= CAP).count();
    (all[all.len() / 2], never * 100 / all.len())
}

/// A player who does as well as can be done in each telling and gives no
/// thought to the next: the hearth lasts as long as it can, and then the
/// newest lantern does. How often, in percent, that is enough with `n`
/// keepers. High means the night asks for nothing but care.
fn shortsighted(board: &Board, n: usize, plays: u32, rng: &mut Rng) -> u32 {
    let mut kept = 0;
    let mut firsts = Seen::default();
    for _ in 0..plays {
        let mut past: Vec<Vec<usize>> = Vec::new();
        while past.len() < n {
            let mut fresh = Seen::default();
            let seen = if past.is_empty() {
                &mut firsts
            } else {
                &mut fresh
            };
            let mut s = board.dusk(past.len() + 1);
            let mut tape = Vec::new();
            while s.hour < board.hours && s.embers > 0 {
                let (value, ways) = best(board, &s, &past, seen);
                let mut left = rng.f64() * ways;
                let mut chosen = None;
                for step in 0..5 {
                    let Some(next) = beside(board, &s, &past, step) else {
                        continue;
                    };
                    let (v, w) = best(board, &next, &past, seen);
                    if v == value {
                        chosen = Some((step, next));
                        left -= w;
                        if left <= 0.0 {
                            break;
                        }
                    }
                }
                let (step, next) = chosen.expect("a step");
                tape.push(step);
                s = next;
            }
            // With the fire out there is nothing left to do well.
            tape.resize(board.hours as usize, 0);
            past.push(tape);
        }
        kept += u32::from(play(board, &past).embers > 0);
    }
    kept * 100 / plays
}

/// What to look for.
struct Hunt {
    size: (usize, usize),
    shades: (usize, usize),
    trees: (usize, usize),
    hours: (u8, u8),
    /// How the shades and trees repeat: 1 left to right, 2 half-turned.
    mirror: usize,
    /// A shade must be asleep at dusk, and its tree must be what makes the
    /// night possible. Stepping at random must wake it at least this often,
    /// in percent: nobody learns to leave asleep what never wakes.
    asleep: u32,
    /// The fewest ways there may be with every lantern lit.
    gentle: f64,
    keepers: usize,
    /// No way may be left with any of these.
    needs: Vec<Idea>,
    tries: (u32, u32),
    shortsighted: (u32, u32),
}

// A map's width and height, and places on it.
#[allow(clippy::many_single_char_names)]
fn roll(hunt: &Hunt, rng: &mut Rng) -> (Vec<String>, u8) {
    let (w, h) = hunt.size;
    let mut map = vec![vec!['.'; w]; h];
    let mut hearth = (
        w / 2 + rng.usize(..3) - 1,
        (h / 2 + rng.usize(..3) - 1).clamp(1, h - 2),
    );
    if hunt.mirror > 0 {
        hearth.0 = w / 2;
    }
    if hunt.mirror > 1 {
        hearth.1 = h / 2;
    }
    map[hearth.1][hearth.0] = 'F';
    // The bedrolls go round the fire, in any order.
    let mut round = [(1, 0), (0, 1), (2, 1), (1, 2)];
    if hunt.mirror == 0 {
        rng.shuffle(&mut round);
    } else {
        round = [(0, 1), (2, 1), (1, 0), (1, 2)];
    }
    for (i, (dx, dy)) in round.into_iter().enumerate() {
        map[hearth.1 + dy - 1][hearth.0 + dx - 1] = char::from(b'1' + i as u8);
    }
    let mut put = |what, count, near| {
        let mut left = count;
        let mut patience = 200;
        while left > 0 && patience > 0 {
            patience -= 1;
            let (x, y) = (rng.usize(..w), rng.usize(..h));
            if map[y][x] == '.' && x.abs_diff(hearth.0) + y.abs_diff(hearth.1) >= near {
                map[y][x] = what;
                left -= 1;
                let (u, v) = match hunt.mirror {
                    0 => continue,
                    1 => (w - 1 - x, y),
                    _ => (w - 1 - x, h - 1 - y),
                };
                if left > 0 && map[v][u] == '.' {
                    map[v][u] = what;
                    left -= 1;
                }
            }
        }
    };
    let shades = fastrand::usize(hunt.shades.0..=hunt.shades.1);
    let trees = fastrand::usize(hunt.trees.0..=hunt.trees.1);
    put('s', shades, 3);
    put('#', trees, 2);
    let hours = fastrand::u8(hunt.hours.0..=hunt.hours.1);
    (map.into_iter().map(String::from_iter).collect(), hours)
}

/// How often, in percent, keepers stepping at random wake a shade that was
/// stuck at dusk.
fn woken(board: &Board, n: usize, plays: u32, rng: &mut Rng) -> u32 {
    let asleep = Count::new(board, n, Idea::Wake).asleep;
    let woke = (0..plays)
        .filter(|_| {
            let tapes: Vec<Vec<usize>> = (0..n)
                .map(|_| (0..board.hours).map(|_| rng.usize(..5)).collect())
                .collect();
            let end = play(board, &tapes);
            asleep.iter().any(|&i| end.shades[i] != board.shades[i])
        })
        .count();
    woke as u32 * 100 / plays
}

/// Every reason to turn a night down, cheapest first.
fn passes(board: &Board, hunt: &Hunt, rng: &mut Rng) -> Option<(u32, u32)> {
    let n = hunt.keepers;
    let idle = |k: usize| play(board, &vec![vec![0; board.hours as usize]; k]).embers > 0;
    if (1..=MAXK).any(idle) || possible(board, n - 1, Idea::Free) {
        return None;
    }
    if !possible(board, n, Idea::Gently) || possible(board, n, Idea::FirstIdle) {
        return None;
    }
    if hunt.needs.iter().any(|&idea| possible(board, n, idea)) {
        return None;
    }
    if hunt.asleep > 0 {
        let slept = |k| {
            let dusk = board.dusk(k);
            (0..board.shades.len()).any(|i| board.stuck(&dusk, i, k))
        };
        let mut bare = board.clone();
        bare.tree = 0;
        // A cell a tree stood on is still closed to keepers, near enough.
        if !(1..=n).all(slept) || possible(&bare, n, Idea::Free) {
            return None;
        }
        if woken(board, n, 200, rng) < hunt.asleep {
            return None;
        }
    }
    if hunt.gentle > 1.0 && Count::new(board, n, Idea::Gently).total() < hunt.gentle {
        return None;
    }
    let short = shortsighted(board, n, 40, rng);
    if short < hunt.shortsighted.0 || short > hunt.shortsighted.1 {
        return None;
    }
    let tries = tinker(board, n, 21).0;
    (hunt.tries.0..=hunt.tries.1)
        .contains(&tries)
        .then_some((tries, short))
}

fn hunt(args: &[String]) {
    let pair = |text: &str| -> (u32, u32) {
        let (a, b) = text.split_once('-').unwrap_or((text, text));
        (a.parse().expect("a number"), b.parse().expect("a number"))
    };
    let mut want = Hunt {
        size: (7, 7),
        shades: (3, 4),
        trees: (0, 0),
        hours: (6, 8),
        mirror: 0,
        asleep: 0,
        gentle: 1.0,
        keepers: 2,
        needs: Vec::new(),
        tries: (0, 5000),
        shortsighted: (0, 100),
    };
    let secs: u64 = args[0].parse().expect("seconds");
    let seed: u64 = args[1].parse().expect("a seed");
    for arg in &args[2..] {
        let (key, value) = arg.split_once('=').expect("key=value");
        if key == "needs" {
            want.needs = value
                .split(',')
                .map(|name| {
                    *IDEAS
                        .iter()
                        .find(|i| format!("{i:?}") == name)
                        .expect("an idea")
                })
                .collect();
            continue;
        }
        let (a, b) = pair(value);
        match key {
            "size" => want.size = (a as usize, b as usize),
            "shades" => want.shades = (a as usize, b as usize),
            "trees" => want.trees = (a as usize, b as usize),
            "hours" => want.hours = (a as u8, b as u8),
            "mirror" => want.mirror = a as usize,
            "asleep" => want.asleep = a,
            "gentle" => want.gentle = f64::from(a),
            "keepers" => want.keepers = a as usize,
            "tries" => want.tries = (a, b),
            "short" => want.shortsighted = (a, b),
            _ => panic!("what is {key}?"),
        }
    }
    let mut rng = Rng::with_seed(seed);
    fastrand::seed(seed);
    let started = std::time::Instant::now();
    let (mut rolled, mut found) = (0, 0);
    while started.elapsed().as_secs() < secs {
        rolled += 1;
        let (rows, hours) = roll(&want, &mut rng);
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let board = Board::new(&rows, hours, 1);
        let Some((tries, short)) = passes(&board, &want, &mut rng) else {
            continue;
        };
        found += 1;
        // Anything on the board that could go without the night changing is
        // clutter; say how many such things there are.
        let mut clutter = 0;
        for y in 0..rows.len() {
            for x in 0..rows[y].len() {
                if matches!(rows[y].as_bytes()[x], b's' | b'#') {
                    let mut fewer: Vec<String> = rows.iter().map(ToString::to_string).collect();
                    fewer[y].replace_range(x..=x, ".");
                    let fewer: Vec<&str> = fewer.iter().map(String::as_str).collect();
                    let board = Board::new(&fewer, hours, 1);
                    clutter += u32::from(passes(&board, &want, &mut rng).is_some());
                }
            }
        }
        let open = if want.keepers == 2 {
            open(&board, 1000, &mut rng)
        } else {
            0
        };
        let gentle = Count::new(&board, want.keepers, Idea::Gently).total();
        println!(
            "{hours} 1  tries={tries} short={short} open={open} clutter={clutter} gentle={gentle:.0}"
        );
        for row in rows {
            println!("{row}");
        }
        println!();
    }
    eprintln!("{found} of {rolled}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut rng = Rng::with_seed(7);
    match args.first().map(String::as_str) {
        Some("ways") => {
            let levels = args
                .get(1)
                .map_or_else(|| NIGHTS.to_vec(), |path| read(path));
            for (i, level) in levels.iter().enumerate() {
                println!("night {}", i + 1);
                describe(level, &mut rng);
            }
        }
        Some("hunt") => hunt(&args[1..]),
        Some("rank") => {
            for level in read(&args[1]) {
                let board = Board::of(&level);
                let n = (1..=3)
                    .find(|&n| possible(&board, n, Idea::Free))
                    .unwrap_or(4);
                let count = |idea| Count::new(&board, n, idea).total();
                println!(
                    "{} {}  tries={} never={} short={} open={} ways={:.0} gentle={:.0} own={:.0} clutter=0",
                    level.hours,
                    level.embers,
                    tinker(&board, n, 100).0,
                    tinker(&board, n, 100).1,
                    shortsighted(&board, n, 200, &mut rng),
                    if n == 2 {
                        open(&board, 3000, &mut rng)
                    } else {
                        0
                    },
                    count(Idea::Free),
                    count(Idea::Gently),
                    count(Idea::NoHandover),
                );
                println!("{}\n", level.rows.join("\n"));
            }
        }
        _ => {
            println!("ways [nights.txt] | rank nights.txt | hunt <seconds> <seed> [key=value ...]");
        }
    }
}

/// Nights in a file: blocks of a line that starts `hours embers`, then a map.
fn read(path: &str) -> Vec<Level> {
    let text = std::fs::read_to_string(path).expect("a readable file");
    text.split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            let mut lines = block.lines().filter(|l| !l.trim().is_empty());
            let mut head = lines.next().expect("a header").split_whitespace();
            let mut number = || head.next().expect("a number").parse().expect("a number");
            let (hours, embers) = (number(), number());
            let rows: Vec<&'static str> = lines.map(|l| &*l.trim().to_owned().leak()).collect();
            Level {
                rows: rows.leak(),
                hours,
                embers,
                par: 0,
            }
        })
        .collect()
}
