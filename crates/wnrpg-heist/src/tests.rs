//! Whole games, and the promises the rules make to the player.

use std::collections::BTreeMap;

use crate::act::{self, Act, Demand, Job, Mark, Mend, Outcome, Plan};
use crate::bot;
use crate::deck::{COMMAND, COMMS, ENGINE_LOW, ROOMS, bottom, can_stop, top};
use crate::game::{End, Game, Hatch, Health, Lamp, MACHINES, Machine, PEOPLE, ROLES, Side, Wear};
use crate::odds::{self, Why};
use crate::opening::{OPENINGS, Opening};
use crate::round::{Choice, Kind, Moment, Roll, Round, Trouble};
use crate::stakes::{Luck, Size, luck, stakes};
use crate::tide;
use crate::words;

const BREAKER: usize = 0;
const SPLICER: usize = 1;
const MEDIC: usize = 2;
const CAPTAIN: usize = 3;
const SIGNALS: usize = 4;
const ENGINEER: usize = 5;

fn game(seed: u64) -> Round {
    let mut g = Game::new(seed);
    loop {
        let r = bot::play(&g);
        if r.game.end.is_some() || r.game.round > 60 {
            return r;
        }
        g = r.game;
    }
}

/// One person's plan, and nobody else doing anything.
fn only(g: &Game, id: usize, acts: &[Act]) -> Round {
    let mut plans = vec![Plan::default(); PEOPLE];
    for (slot, a) in plans[id].acts.iter_mut().zip(acts) {
        *slot = Some(act::plan(g, id, *a));
    }
    let mut r = Round::new(g.clone(), plans);
    r.run();
    r
}

#[test]
fn the_bot_finishes_games_both_ways() {
    let ends: Vec<Option<End>> = (0..14).map(|s| game(s).game.end).collect();
    assert!(ends.iter().all(Option::is_some), "a game never ended");
    assert!(ends.contains(&Some(End::Arrived)), "nobody ever won");
    assert!(
        ends.iter().any(|e| *e != Some(End::Arrived)),
        "nobody ever lost"
    );
}

#[test]
fn the_same_round_planned_the_same_way_goes_the_same_way() {
    let g = Game::new(11);
    let (a, b) = (bot::play(&g), bot::play(&g));
    assert_eq!(a.moments, b.moments);
}

#[test]
fn everybody_is_always_somewhere_of_their_own() {
    for seed in 0..6 {
        let mut g = Game::new(seed);
        while g.end.is_none() && g.round < 20 {
            let r = bot::play(&g);
            for m in &r.moments {
                let mut seen = BTreeMap::new();
                for (i, p) in m.after.people.iter().enumerate().filter(|p| !p.1.dead) {
                    assert!(crate::deck::walkable(p.at), "{i} is in a wall: {:?}", p.at);
                    let other = seen.insert(p.at, i);
                    assert_eq!(other, None, "{i} is standing on somebody: {:?}", m.kind);
                }
            }
            g = r.game;
        }
    }
}

#[test]
fn no_roll_ends_in_nothing_happening() {
    for seed in 0..8 {
        let mut g = Game::new(seed);
        while g.end.is_none() && g.round < 20 {
            let r = bot::play(&g);
            for m in r.moments.iter().filter(|m| m.roll.is_some()) {
                // The one that gets away: they still have hold of you.
                let held = matches!(
                    m.kind,
                    Kind::Chose {
                        choice: Choice::BreakFree,
                        won: false,
                        ..
                    }
                );
                // What somebody does when told to is a panel of their own.
                let obeyed = matches!(
                    m.kind,
                    Kind::Did {
                        outcome: Outcome::Obeyed(_),
                        ..
                    }
                );
                assert!(held || obeyed || m.before != m.after, "{:?}", m.kind);
            }
            g = r.game;
        }
    }
}

#[test]
fn what_you_were_shown_is_what_was_rolled() {
    for seed in 0..8 {
        let mut g = Game::new(seed);
        while g.end.is_none() && g.round < 20 {
            let plans = bot::plan(&g);
            let r = bot::play(&g);
            let mut asked = Vec::new();
            for m in &r.moments {
                let Some(who) = m.who else { continue };
                if matches!(m.kind, Kind::Interrupted { .. }) {
                    asked.push((who, m.beat));
                }
                let (Kind::Did { act, .. }, Some(roll)) = (&m.kind, &m.roll) else {
                    continue;
                };
                if asked.contains(&(who, m.beat)) {
                    continue;
                }
                if let Some((_, p)) = plans.iter().find(|p| p.0 == who) {
                    let planned = p.acts[m.beat].as_ref().expect("it was planned");
                    assert_eq!(planned.act, *act);
                    assert_eq!(planned.odds.as_ref(), Some(&roll.odds));
                }
            }
            g = r.game;
        }
    }
}

#[test]
fn every_number_is_a_step_of_five_and_comes_with_its_reasons() {
    for seed in 0..6 {
        let mut g = Game::new(seed);
        while g.end.is_none() && g.round < 20 {
            for id in g.standing(Side::Hijackers) {
                for a in act::offers(&g, id) {
                    let Some(o) = odds::odds(&g, id, &a) else {
                        assert_eq!(a, Act::Focus);
                        continue;
                    };
                    assert!((5..=95).contains(&o.total()) && o.total() % 5 == 0);
                    let (win, lose) = words::ends(&g, id, &a);
                    assert!(!win.is_empty() && !lose.is_empty(), "{a:?} says nothing");
                    for (_, why) in o.why {
                        assert_ne!(words::reason(id, &a, why), "");
                    }
                }
            }
            g = bot::play(&g).game;
        }
    }
}

#[test]
fn the_mockups_order_comes_to_the_mockups_number() {
    // Signals alone at the comms desk, harpoon on her, hatch blocked.
    let mut g = Game::new(1);
    g.people[CAPTAIN].at = bottom(8, 2);
    g.people[SIGNALS].at = top(14, 7);
    g.people[BREAKER].at = top(12, 7);
    g.people[MEDIC].at = bottom(9, 6);
    g.people[SPLICER].at = top(9, 1);
    g.hatches.fill(Hatch::Sealed);
    let total = |d| odds::odds(&g, BREAKER, &Act::Order(SIGNALS, d)).map(|o| o.total());
    assert!(odds::cornered(&g, SIGNALS));
    assert_eq!(total(Demand::StepAway), Some(60));
    assert_eq!(total(Demand::Open(0)), Some(70));
    assert_eq!(total(Demand::StopBeacon), Some(35));
}

#[test]
fn the_mockups_shot_comes_to_the_mockups_number() {
    let mut g = Game::new(1);
    let door = crate::deck::doors_of(COMMS)
        .next()
        .expect("comms has a door");
    g.people[BREAKER].at = crate::deck::DOORS[door].at;
    let o = odds::odds(&g, BREAKER, &Act::Shoot(Mark::Lamp(COMMS))).expect("it is a roll");
    assert_eq!(o.total(), 75);
}

#[test]
fn nobody_is_ordered_about_until_they_are_cornered() {
    let g = Game::new(2);
    for c in [CAPTAIN, SIGNALS, ENGINEER] {
        if !odds::cornered(&g, c) {
            for h in [BREAKER, SPLICER, MEDIC] {
                assert!(!act::valid(&g, h, &Act::Order(c, Demand::StepAway)));
            }
        }
    }
}

#[test]
fn only_one_of_them_is_armed() {
    let armed = (0..PEOPLE).filter(|&p| ROLES[p].armed).count();
    assert_eq!(armed, 1);
}

#[test]
fn focus_is_spent_on_the_next_roll() {
    let mut g = Game::new(5);
    g.people[SPLICER].at = top(9, 1);
    g.people[CAPTAIN].at = bottom(8, 2);
    let r = only(&g, SPLICER, &[Act::Focus, Act::Use(Job::Course)]);
    assert!(r.moments.iter().any(|m| matches!(
        m.kind,
        Kind::Did {
            act: Act::Use(_),
            ..
        }
    )));
    assert_eq!(r.game.people[SPLICER].focus, 0);
    let after = act::foresee(
        &g,
        &[(
            SPLICER,
            &Plan {
                acts: [Some(act::plan(&g, SPLICER, Act::Focus)), None],
                turns: Vec::new(),
            },
        )],
        1,
    );
    let o = odds::odds(&after, SPLICER, &Act::Use(Job::Course)).expect("it is a roll");
    assert!(o.why.contains(&(20, Why::Focused)));
}

#[test]
fn a_breach_floods_its_room_and_a_shut_hatch_holds_it_there() {
    let mut g = Game::new(1);
    g.hatches.fill(Hatch::Locked);
    act::hole(&mut g, COMMAND, 2);
    for _ in 0..3 {
        crate::tide::water(&mut g);
    }
    assert_eq!(g.places[COMMAND].water, 6, "a level a round");
    let wet = g.places.iter().filter(|p| p.water > 0).count();
    assert_eq!(wet, 1, "it got through a shut hatch");
    let _ = crate::tide::turn(&mut g);
    assert_eq!(g.end, Some(End::Sunk));
}

#[test]
fn water_falls_through_the_floor() {
    let mut g = Game::new(1);
    let high = (0..ROOMS.len())
        .find(|&r| crate::deck::below(r).is_some())
        .expect("there are ladders");
    let low = crate::deck::below(high).expect("it has one");
    g.hatches.fill(Hatch::Locked);
    act::hole(&mut g, high, 2);
    crate::tide::water(&mut g);
    assert_eq!((g.places[high].water, g.places[low].water), (0, 2));
}

#[test]
fn a_flooded_engine_goes_nowhere() {
    let mut g = Game::new(1);
    g.people[SPLICER].at = top(9, 1);
    assert!(act::valid(&g, SPLICER, &Act::Use(Job::Course)));
    g.places[ENGINE_LOW].water = 4;
    assert!(!act::valid(&g, SPLICER, &Act::Use(Job::Course)));
}

#[test]
fn it_goes_for_the_light() {
    let mut hits = 0;
    for seed in 0..60 {
        let mut g = Game::new(seed);
        for (r, p) in g.places.iter_mut().enumerate() {
            p.lamp = if r == COMMS { Lamp::On } else { Lamp::Off };
        }
        g.round = 5;
        let _ = crate::tide::turn(&mut g);
        hits += u32::from(g.omen == Some(COMMS));
    }
    assert!(hits > 12, "one lit room in twelve drew it {hits} in 60");
}

#[test]
fn a_hijacker_who_is_grabbed_gets_to_choose() {
    let mut g = Game::new(1);
    g.people[SPLICER].at = top(9, 1);
    g.people[CAPTAIN].at = top(8, 1);
    g.people[SPLICER].held = Some(CAPTAIN);
    let r = only(&g, SPLICER, &[Act::Use(Job::Course)]);
    let ask = r.ask().expect("it should stop");
    assert_eq!(ask.trouble, Trouble::Grabbed(CAPTAIN));
    assert!((2..=3).contains(&ask.ways.len()));
    for w in &ask.ways {
        let (name, gain, cost) = words::way(&r.game, ask, w.choice);
        assert!(!name.is_empty() && !gain.is_empty() && !cost.is_empty());
    }
}

#[test]
fn a_patched_leak_stops_and_stays_wet() {
    let mut g = Game::new(1);
    act::hole(&mut g, COMMAND, 2);
    g.places[COMMAND].water = 2;
    g.people[SPLICER].at = ROOMS[COMMAND].leak;
    let out = act::perform(&mut g, SPLICER, &Act::Mend(Mend::Leak(COMMAND)), true);
    assert_eq!(out, Outcome::Patched(COMMAND));
    assert_eq!((g.places[COMMAND].breach, g.places[COMMAND].water), (0, 2));
}

#[test]
fn a_broken_machine_takes_two_tries_at_worst() {
    let mut g = Game::new(1);
    for m in MACHINES {
        g.machines[m.index()] = Wear::Broken;
        act::perform(&mut g, ENGINEER, &Act::Mend(Mend::Machine(m)), false);
        assert_eq!(g.machines[m.index()], Wear::Damaged);
        act::perform(&mut g, ENGINEER, &Act::Mend(Mend::Machine(m)), false);
        assert_eq!(g.machines[m.index()], Wear::Working);
    }
}

#[test]
fn a_death_costs_a_round_and_then_a_friend() {
    let mut g = Game::new(1);
    g.people[SIGNALS].health = Health::Down;
    g.people[SIGNALS].at = top(13, 6);
    g.people[SPLICER].at = top(12, 6);
    g.people[BREAKER].at = top(13, 7);
    assert!(g.hurt(SIGNALS, Some(BREAKER)));
    crate::tide::mourn(&mut g, SIGNALS);
    // Whoever was closest and did not do it.
    assert_eq!(g.grieving, Some(SPLICER));
    let first = crate::tide::turn(&mut g);
    assert!(first.iter().any(|e| e.0 == Kind::Mourned(SPLICER)));
    let stunned = only(&g, SPLICER, &[Act::Focus, Act::Focus]);
    let lost = stunned
        .moments
        .iter()
        .filter(|m| m.who == Some(SPLICER) && matches!(m.kind, Kind::Staggered(_)))
        .count();
    assert_eq!(lost, 2, "a whole round");
    assert_eq!(stunned.game.people[SPLICER].side, Side::Crew);
}

#[test]
fn nothing_gives_the_death_away() {
    // Everything that can be read before it has happened.
    let banned = [
        "die", "dead", "death", "kill", "grie", "mourn", "guilt", "side",
    ];
    for seed in 0..6 {
        let mut g = Game::new(seed);
        while g.end.is_none() && g.round < 20 {
            for id in g.standing(Side::Hijackers) {
                for a in act::offers(&g, id) {
                    let (win, lose) = words::ends(&g, id, &a);
                    let all = [words::caption(&g, id, &a), win, lose].join(" ");
                    for word in banned {
                        let machine = all.contains(&format!("is {word}"));
                        assert!(
                            machine || !all.to_lowercase().contains(word),
                            "{all:?} hints at it"
                        );
                    }
                }
            }
            let round = bot::play(&g);
            for m in &round.moments {
                let said = words::quote(m).map(|q| q.means).unwrap_or_default();
                let all = format!("{} {said}", words::callout(m).unwrap_or_default());
                let silent = matches!(m.kind, Kind::Died(_) | Kind::Mourned(_) | Kind::Defected(_));
                assert!(!silent || all.trim().is_empty(), "{all:?} is out loud");
                for word in banned {
                    assert!(!all.to_lowercase().contains(word), "{all:?} hints at it");
                }
            }
            g = round.game;
        }
    }
}

/// How games go, for tuning. `cargo test --release -p wnrpg-heist survey --
/// --ignored --nocapture`.
#[test]
#[ignore = "a survey, for reading"]
fn survey() {
    for how in OPENINGS {
        println!("{how:?}");
        look_at(how);
    }
}

fn look_at(how: Opening) {
    #[derive(Default)]
    struct Count {
        ends: BTreeMap<String, u32>,
        rounds: Vec<u32>,
        lit: u32,
        bitten: u32,
        struck: u32,
        stood: [u32; ROOMS.len()],
    }
    let play = |seed: u64, n: &mut Count| {
        let mut g = Game::open(seed, how);
        while g.end.is_none() && g.round < 60 {
            let r = bot::play(&g);
            for m in &r.moments {
                match m.kind {
                    Kind::Did {
                        outcome: Outcome::Done(Job::Lure) | Outcome::Half(Job::Lure),
                        ..
                    } => n.lit += 1,
                    Kind::Bitten => n.bitten += 1,
                    Kind::Struck { .. } => n.struck += 1,
                    _ => {}
                }
            }
            g = r.game;
            for h in g.standing(Side::Hijackers) {
                n.stood[g.room_of(h)] += 1;
            }
        }
        *n.ends.entry(format!("{:?}", g.end)).or_insert(0) += 1;
        n.rounds.push(g.round);
    };
    let mut all = Count::default();
    let parts: Vec<Count> = std::thread::scope(|s| {
        #[allow(clippy::needless_collect)] // All four at once.
        let work: Vec<_> = (0..4)
            .map(|core| {
                s.spawn(move || {
                    let mut n = Count::default();
                    (0..300)
                        .filter(|seed| seed % 4 == core)
                        .for_each(|seed| play(seed, &mut n));
                    n
                })
            })
            .collect();
        work.into_iter()
            .map(|w| w.join().expect("it plays"))
            .collect()
    });
    for n in parts {
        for (end, k) in n.ends {
            *all.ends.entry(end).or_insert(0) += k;
        }
        all.rounds.extend(n.rounds);
        all.lit += n.lit;
        all.bitten += n.bitten;
        all.struck += n.struck;
        for (a, b) in all.stood.iter_mut().zip(n.stood) {
            *a += b;
        }
    }
    all.rounds.sort_unstable();
    println!(
        "{:?}, rounds at 10/50/90%: {} {} {}",
        all.ends, all.rounds[30], all.rounds[150], all.rounds[270]
    );
    println!(
        "lure lit {}, bitten {}, rooms struck {}",
        all.lit, all.bitten, all.struck
    );
    for (r, n) in ROOMS.iter().zip(all.stood) {
        println!("{:14} {n}", r.name);
    }
}

#[test]
fn every_opening_has_room_for_them() {
    for how in OPENINGS {
        let g = Game::open(1, how);
        for (i, p) in g.people.iter().enumerate() {
            assert!(can_stop(p.at), "{how:?} {i}");
            assert!(
                g.people.iter().skip(i + 1).all(|o| o.at != p.at),
                "{how:?} {i}"
            );
        }
        // Nobody starts where somebody could stop them before they move.
        for h in g.standing(Side::Hijackers) {
            assert!(
                g.standing(Side::Crew)
                    .all(|c| !g.people[c].at.touches(g.people[h].at)),
                "{how:?} {h}"
            );
        }
    }
}

#[test]
fn a_light_switch_is_not_the_last_step_home() {
    let moment = |g: &Game, who: usize, job: Job| -> Moment {
        let mut after = g.clone();
        let act = Act::Use(job);
        let outcome = act::perform(&mut after, who, &act, true);
        let odds = act::plan(g, who, act).odds.expect("it is a roll");
        Moment {
            beat: 0,
            who: Some(who),
            room: COMMAND,
            kind: Kind::Did { act, outcome },
            roll: Some(Roll {
                rolled: 30,
                won: true,
                odds,
            }),
            before: g.clone(),
            after,
        }
    };
    let mut g = Game::new(3);
    let lamp = stakes(&moment(&g, SPLICER, Job::Lamp(COMMAND)));
    let first = stakes(&moment(&g, SPLICER, Job::Course));
    g.course = 6;
    let last = stakes(&moment(&g, SPLICER, Job::Course));
    assert_eq!(lamp.size, Size::Aside);
    assert_eq!(first.size, Size::Plain);
    assert_eq!(last.size, Size::Splash);
    assert!(last.good);
}

#[test]
fn luck_is_only_called_luck_when_it_is() {
    let roll = |total: i32, rolled: i32| {
        luck(&Roll {
            odds: odds::Odds::new(total),
            rolled,
            won: rolled <= total,
        })
    };
    assert_eq!(roll(25, 10), Some(Luck::LongShot));
    assert_eq!(roll(90, 95), Some(Luck::Fluke));
    assert_eq!(roll(60, 58), Some(Luck::Hair));
    assert_eq!(roll(60, 63), Some(Luck::SoClose));
    assert_eq!(roll(60, 20), None);
    assert_eq!(roll(60, 99), None);
}

/// What gets how much room, for tuning. Run it like [`survey`].
#[test]
#[ignore = "a survey, for reading"]
fn weigh() {
    let mut sizes = BTreeMap::new();
    let mut kinds: BTreeMap<String, [u32; 4]> = BTreeMap::new();
    let mut rounds = 0;
    for seed in 0..60 {
        let mut g = Game::new(seed);
        while g.end.is_none() && g.round < 60 {
            let r = bot::play(&g);
            rounds += 1;
            for m in &r.moments {
                let size = stakes(m).size;
                let loud = words::callout(m).filter(|_| size > Size::Plain);
                if let Some(text) = loud.filter(|_| seed < 12) {
                    println!("{seed}:{} {size:?} {text}", g.round);
                }
                *sizes.entry(size).or_insert(0) += 1;
                let name = match &m.kind {
                    Kind::Did { outcome, .. } => format!("{outcome:?}"),
                    k => format!("{k:?}"),
                };
                let name = name.split([' ', '(']).next().unwrap_or("").to_owned();
                kinds.entry(name).or_default()[size as usize] += 1;
            }
            g = r.game;
        }
    }
    println!("{rounds} rounds, {sizes:?}");
    for (k, n) in kinds {
        println!("{k:14} {n:?}");
    }
}

/// How long it leaves them alone is on the card, so it had better be right.
#[test]
fn it_is_gone_as_long_as_the_card_says() {
    for (won, quiet) in [(true, act::FEAST), (false, act::SNACK)] {
        let mut g = Game::new(3);
        g.round = g.wakes;
        g.omen = Some(COMMAND);
        g.people[BREAKER].at = top(19, 2);
        act::perform(&mut g, BREAKER, &Act::Use(Job::Lure), won);
        assert!(g.lured());
        let water = g.places[COMMAND].breach;
        let events = tide::turn(&mut g);
        assert!(events.iter().any(|e| e.0 == Kind::Bitten), "it took it");
        assert_eq!(g.places[COMMAND].breach, water, "and not the room");
        let mut rounds = 0;
        loop {
            g.round += 1;
            let events = tide::turn(&mut g);
            if events.iter().any(|e| matches!(e.0, Kind::Struck { .. })) {
                break;
            }
            rounds += 1;
            assert!(rounds < 20, "it does come back");
        }
        assert_eq!(rounds, u32::from(quiet));
    }
}

/// There was one lantern.
#[test]
fn the_lure_goes_once() {
    let mut g = Game::new(3);
    g.round = g.wakes;
    g.people[BREAKER].at = top(19, 2);
    assert!(act::valid(&g, BREAKER, &Act::Use(Job::Lure)));
    act::perform(&mut g, BREAKER, &Act::Use(Job::Lure), true);
    assert!(!act::valid(&g, BREAKER, &Act::Use(Job::Lure)), "lit");
    let _ = tide::turn(&mut g);
    assert!(!act::valid(&g, BREAKER, &Act::Use(Job::Lure)), "gone");
    let mend = Act::Mend(Mend::Machine(Machine::Lure));
    assert!(!act::valid(&g, BREAKER, &mend), "nothing to mend");
}
