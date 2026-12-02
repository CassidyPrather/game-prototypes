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
