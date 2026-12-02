//! Whole-night tests: the first lesson works, nights are replayable,
//! and a thousand careless orders break nothing.

use std::collections::{BTreeMap, BTreeSet};

use wnrpg_core::host::{Authority, FromHost, Host, Link, LocalLink, ToHost};
use wnrpg_core::plan::{Plan, Step};
use wnrpg_core::rng::Rng;
use wnrpg_core::{Dir, Hex};

use crate::action::{Action, offered};
use crate::event::Beat;
use crate::map::Feature;
use crate::run::{Orders, PLAYER, ROUNDS, Run, Settings, View};
use crate::token::Kind;

fn orders(plans: Vec<(u32, Plan<Action>)>) -> BTreeMap<u8, Orders> {
    BTreeMap::from([(PLAYER, Orders { plans })])
}

#[test]
fn the_first_lantern_can_be_lit_on_the_first_turn() {
    let mut run = Run::new(Settings::default());
    let lamp = run
        .tokens
        .iter()
        .find(|t| t.kind == Kind::Lamplighter)
        .unwrap()
        .id;
    let view = run.view(PLAYER);
    let me = view.token(lamp).unwrap();
    // One step east and the lantern is to the north-east.
    let mut probe = me.clone();
    probe.at = me.at.step(Dir::E);
    assert!(
        offered(&view.board, &view.tokens, &probe, probe.at, view.context())
            .contains(&Action::Light(Dir::NE))
    );
    run.play(&orders(vec![(
        lamp,
        Plan {
            steps: vec![Step::Move(Dir::E), Step::Act(Action::Light(Dir::NE))],
        },
    )]));
    assert!(
        run.events
            .iter()
            .any(|e| matches!(e.beat, Beat::Lit { .. }))
    );
    assert_eq!(run.lit(), 1);
    assert_eq!(run.round, 2);
}

#[test]
fn the_hauler_can_be_woken_on_the_first_turn() {
    let mut run = Run::new(Settings::default());
    let lamp = run
        .tokens
        .iter()
        .find(|t| t.kind == Kind::Lamplighter)
        .unwrap();
    let hauler = run.tokens.iter().find(|t| t.kind == Kind::Hauler).unwrap();
    assert!(lamp.at.distance(hauler.at) <= 3);
    // North-west twice puts her beside him.
    let at = lamp.at.step(Dir::NW).step(Dir::NW);
    let d = Dir::between(at, hauler.at).expect("adjacent");
    let (lamp, hauler) = (lamp.id, hauler.id);
    run.play(&orders(vec![(
        lamp,
        Plan {
            steps: vec![
                Step::Move(Dir::NW),
                Step::Move(Dir::NW),
                Step::Act(Action::Rally(d)),
            ],
        },
    )]));
    assert!(!run.token(hauler).unwrap().asleep, "{:?}", run.events);
}

/// A careless player: random steps, and any action on offer at the end.
fn careless(view: &View, rng: &mut Rng) -> Orders {
    let mut plans = Vec::new();
    for t in view.crew().filter(|t| t.active()) {
        let mut steps = Vec::new();
        let mut at = t.at;
        for _ in 0..rng.below(u32::from(t.moves()) + 1) {
            let options: Vec<Dir> = Dir::ALL
                .into_iter()
                .filter(|d| view.board.can_step(at, at.step(*d)))
                .collect();
            if let Some(&d) = rng.pick(&options) {
                steps.push(Step::Move(d));
                at = at.step(d);
            }
        }
        let mut probe = t.clone();
        probe.at = at;
        let acts = offered(&view.board, &view.tokens, &probe, at, view.context());
        if let Some(&a) = rng.pick(&acts) {
            if steps.len() < 4 {
                let tick = rng.below(4 - steps.len() as u32 + 1) as usize;
                steps.insert(tick.min(steps.len()), Step::Act(a));
            }
        }
        steps.truncate(4);
        plans.push((t.id, Plan { steps }));
    }
    Orders { plans }
}

fn crates_accounted(run: &Run) -> u16 {
    let on_board = run
        .board
        .iter()
        .filter(|(_, c)| {
            matches!(
                c.feature,
                Feature::Crate | Feature::Briar { crate_inside: true }
            )
        })
        .count() as u16;
    let carried = run.tokens.iter().filter(|t| t.carrying && !t.gone).count() as u16;
    on_board
        + carried
        + run.ledger.progress[crate::story::Line::Hauler.index()]
        + run.tally.stashed
        + run.tally.crates_burnt
        + run.tally.crates_lost
}

fn play_night(seed: u64, telegraphs: bool) -> Run {
    let mut run = Run::new(Settings { telegraphs, seed });
    let start = crates_accounted(&run);
    let mut rng = Rng::new(seed ^ 0xABCD);
    while !run.finished {
        let view = run.view(PLAYER);
        // Fog: nothing but the crew is shown where the crew cannot see.
        for t in &view.tokens {
            assert!(
                t.owner == Some(PLAYER) || view.sees(t.at),
                "{t:?} shown in the dark"
            );
        }
        let o = careless(&view, &mut rng);
        run.check(PLAYER, &o)
            .expect("careless orders are still legal");
        run.play(&BTreeMap::from([(PLAYER, o)]));
        let cells: Vec<Hex> = run
            .tokens
            .iter()
            .filter(|t| !t.gone)
            .map(|t| t.at)
            .collect();
        let unique: BTreeSet<Hex> = cells.iter().copied().collect();
        assert_eq!(
            cells.len(),
            unique.len(),
            "two tokens share a cell in round {}: {:?}",
            run.round,
            run.events
        );
        for t in run.tokens.iter().filter(|t| !t.gone) {
            assert!(t.hp <= t.kind.max_hp());
            let c = run.board.at(t.at);
            match t.kind {
                Kind::Tram => assert!(c.rail),
                Kind::Moth => assert!(c.flyable(), "{t:?} on {c:?}"),
                _ => assert!(c.walkable(), "{t:?} on {c:?} in round {}", run.round),
            }
        }
        assert_eq!(
            crates_accounted(&run),
            start,
            "a crate vanished in round {}",
            run.round
        );
        assert!(run.round <= ROUNDS + 1);
    }
    run
}

#[test]
fn careless_nights_break_nothing() {
    for seed in 0..60 {
        play_night(seed, seed % 2 == 0);
    }
}

#[test]
fn the_same_seed_and_orders_make_the_same_night() {
    let a = play_night(7, true);
    let b = play_night(7, true);
    assert_eq!(a, b);
    let c = play_night(7, false);
    assert_ne!(a.events, c.events);
}

#[test]
fn the_neighbours_arrive_and_the_night_ends() {
    let run = play_night(3, true);
    assert!(run.finished);
    let kinds: BTreeSet<Kind> = run.tokens.iter().map(|t| t.kind).collect();
    assert!(kinds.contains(&Kind::Scrapper) || run.round < 3);
}

#[test]
fn a_local_host_plays_a_night_through_the_seam() {
    let mut link = LocalLink::new(Host::new(Run::new(Settings::default())), PLAYER);
    link.send(ToHost::Look);
    let Some(FromHost::View(mut view)) = link.poll() else {
        panic!("no view")
    };
    let mut rng = Rng::new(1);
    let mut rounds = 0;
    loop {
        link.send(ToHost::Submit(careless(&view, &mut rng)));
        match link.poll() {
            Some(FromHost::Resolved { view: v, .. }) => {
                view = v;
                rounds += 1;
            }
            other => panic!("{other:?}"),
        }
        if matches!(link.poll(), Some(FromHost::Finished)) {
            break;
        }
    }
    assert!(rounds >= 1 && rounds <= usize::from(ROUNDS));
}

#[test]
fn the_tram_knocks_people_off_the_rails() {
    let mut run = Run::new(Settings::default());
    run.round = 2;
    let lamp = run
        .tokens
        .iter()
        .find(|t| t.kind == Kind::Lamplighter)
        .unwrap()
        .id;
    // Stand her on the rails just ahead of the tram.
    run.token_mut(lamp).unwrap().at = Hex::new(-4, 2);
    run.play(&orders(vec![]));
    let t = run.token(lamp).unwrap();
    assert!(
        run.events
            .iter()
            .any(|e| matches!(e.beat, Beat::Rammed { .. })),
        "{:?}",
        run.events
    );
    assert_ne!(t.at, Hex::new(-4, 2));
    assert_eq!(t.hp, 2);
}

#[test]
fn hitting_first_cancels_a_later_action() {
    let mut run = Run::new(Settings::default());
    let lamp = run
        .tokens
        .iter()
        .find(|t| t.kind == Kind::Lamplighter)
        .unwrap()
        .id;
    let hauler = run
        .tokens
        .iter()
        .find(|t| t.kind == Kind::Hauler)
        .unwrap()
        .id;
    run.token_mut(hauler).unwrap().asleep = false;
    // Put them side by side: she lights at tick 1, he shoves her at tick 0.
    run.token_mut(lamp).unwrap().at = Hex::new(-3, 6);
    run.token_mut(hauler).unwrap().at = Hex::new(-4, 6);
    run.play(&orders(vec![
        (
            lamp,
            Plan {
                steps: vec![Step::Wait, Step::Act(Action::Light(Dir::NE))],
            },
        ),
        (
            hauler,
            Plan {
                steps: vec![Step::Act(Action::Heave(Dir::E))],
            },
        ),
    ]));
    assert_eq!(run.lit(), 0, "{:?}", run.events);
    assert!(
        run.events
            .iter()
            .any(|e| matches!(e.beat, Beat::Staggered { id, .. } if id == lamp))
    );
}

/// `cargo test -p wnrpg-lantern trace_nights -- --ignored --nocapture`:
/// what careless nights get up to, beat by beat, for tuning.
#[test]
#[ignore = "a report, not a check"]
fn trace_nights() {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut rounds = 0;
    let mut marks = 0;
    for seed in 0..40 {
        let mut run = Run::new(Settings {
            telegraphs: seed % 2 == 0,
            seed,
        });
        let mut rng = Rng::new(seed);
        while !run.finished {
            let o = careless(&run.view(PLAYER), &mut rng);
            run.play(&BTreeMap::from([(PLAYER, o)]));
            for e in &run.events {
                let name = format!("{:?}", e.beat);
                let name = name.split([' ', '(', '{']).next().unwrap_or("").to_string();
                *counts.entry(name).or_default() += 1;
            }
        }
        rounds += usize::from(run.round - 1);
        marks += run.ledger.marks.len();
    }
    println!("40 nights, {rounds} rounds, {marks} marks");
    for (k, v) in counts {
        println!("{k:>12} {v}");
    }
}

/// A purposeful crew: wake whoever sleeps, light the nearest dark
/// lantern, haul the nearest crate home, and keep off the tram's path.
/// Not clever; just someone who means it.
fn purposeful(view: &View) -> Orders {
    use std::collections::VecDeque;
    let mut plans = Vec::new();
    let tram: BTreeSet<(Hex, u8)> = view
        .forecast
        .tram
        .iter()
        .filter(|s| s.round == 0)
        .map(|s| (s.at, s.tick))
        .collect();
    let blocked: BTreeSet<Hex> = view
        .tokens
        .iter()
        .filter(|t| t.owner.is_none() && !t.gone)
        .map(|t| t.at)
        .collect();
    let mut claimed: BTreeSet<Hex> = BTreeSet::new();
    for t in view.crew().filter(|t| t.active()) {
        let budget = usize::from(t.moves());
        // Breadth-first over cells, remembering the path.
        let mut prev: BTreeMap<Hex, (Hex, Dir)> = BTreeMap::new();
        let mut dist: BTreeMap<Hex, usize> = BTreeMap::from([(t.at, 0)]);
        let mut queue = VecDeque::from([t.at]);
        while let Some(at) = queue.pop_front() {
            let n = dist[&at];
            if n >= budget {
                continue;
            }
            for d in Dir::ALL {
                let next = at.step(d);
                if dist.contains_key(&next)
                    || blocked.contains(&next)
                    || !view.knows(next)
                    || !view.board.can_step(at, next)
                    || tram
                        .iter()
                        .any(|(h, tick)| *h == next && usize::from(*tick) >= n)
                {
                    continue;
                }
                dist.insert(next, n + 1);
                prev.insert(next, (at, d));
                queue.push_back(next);
            }
        }
        let path_to = |goal: Hex| {
            let mut path = Vec::new();
            let mut cur = goal;
            while cur != t.at {
                let (p, d) = prev[&cur];
                path.push(d);
                cur = p;
            }
            path.reverse();
            path
        };
        // Score every reachable standing place by the best thing to do there.
        let mut best: Option<(i32, Hex, Option<Action>)> = None;
        for (&stand, &n) in &dist {
            let mut probe = t.clone();
            probe.at = stand;
            for a in offered(&view.board, &view.tokens, &probe, stand, view.context()) {
                let target = a.target(stand);
                if claimed.contains(&target) {
                    continue;
                }
                let score = match a {
                    Action::Rally(_) => 50,
                    Action::Light(_) if view.board.at(target).light() == 0 => 40,
                    Action::Drop(_) if matches!(view.board.at(target).feature, Feature::Depot) => {
                        45
                    }
                    Action::Lift(_) => 25,
                    Action::Burn(_) | Action::Clear(_) => 12,
                    Action::Whistle => 15,
                    _ => 0,
                };
                if score > 0 {
                    let s = score - i32::try_from(n).unwrap_or(0);
                    if best.as_ref().is_none_or(|b| s > b.0) {
                        best = Some((s, stand, Some(a)));
                    }
                }
            }
        }
        // Nothing in reach: head for the nearest dark lantern or crate, or home.
        if best.is_none() {
            let goals: Vec<Hex> = view
                .board
                .iter()
                .filter(|(h, c)| {
                    view.knows(*h)
                        && match c.feature {
                            Feature::Lantern { fuel: 0 } => t.kind == Kind::Lamplighter,
                            Feature::Crate => !t.carrying,
                            Feature::Depot => t.carrying,
                            _ => false,
                        }
                })
                .map(|(h, _)| h)
                .chain(view.crew().filter(|c| c.asleep || c.down).map(|c| c.at))
                .collect();
            let near = dist
                .keys()
                .copied()
                .min_by_key(|h| goals.iter().map(|g| g.distance(*h)).min().unwrap_or(99));
            best = near.map(|h| (0, h, None));
        }
        let Some((_, stand, act)) = best else {
            continue;
        };
        let mut steps: Vec<Step<Action>> = path_to(stand).into_iter().map(Step::Move).collect();
        if let Some(a) = act {
            claimed.insert(a.target(stand));
            steps.push(Step::Act(a));
        }
        steps.truncate(4);
        plans.push((t.id, Plan { steps }));
    }
    Orders { plans }
}

#[test]
fn a_purposeful_crew_earns_marks_and_mostly_survives() {
    let mut marks = 0;
    let mut nights = 0;
    let mut dawns = 0;
    for seed in 0..12 {
        let mut run = Run::new(Settings {
            telegraphs: true,
            seed,
        });
        while !run.finished {
            let o = purposeful(&run.view(PLAYER));
            run.play(&BTreeMap::from([(PLAYER, o)]));
        }
        nights += 1;
        marks += run.ledger.marks.len();
        if run.round > ROUNDS {
            dawns += 1;
        }
        if std::env::var("BOT_TRACE").is_ok() {
            println!(
                "seed {seed}: round {} marks {:?} lit {} hauled {} given {} briar {} tally {:?}",
                run.round,
                run.ledger
                    .marks
                    .iter()
                    .map(|m| (m.line, m.tier))
                    .collect::<Vec<_>>(),
                run.lit(),
                run.ledger.progress[1],
                run.ledger.progress[2],
                run.ledger.progress[3],
                run.tally
            );
        }
    }
    let per_night = marks as f32 / nights as f32;
    println!("{nights} nights, {dawns} reach dawn, {per_night:.1} marks a night");
    assert!(per_night >= 2.0, "too stingy: {per_night:.1} marks a night");
    assert!(
        dawns * 2 >= nights,
        "too deadly: only {dawns} of {nights} reach dawn"
    );
}
