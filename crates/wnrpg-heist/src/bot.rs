//! Somebody to play the hijackers when nobody is.
//!
//! It is the balance check, and it is what plays when the game is left to
//! play itself. It scores ideas the way [`crate::brain`] does, from the same
//! numbers a player is shown, and it makes the same sort of plan a person
//! would: one at the helm, the others keeping everybody off them.

use crate::act::{self, Act, Demand, Job, Mark, Mend, Plan};
use crate::brain::{Idea, Intent, go_and, way};
use crate::deck::{self, COMMAND, DOORS, ENGINE_LOW, ROOMS, Tile};
use crate::game::{COURSE, Game, Hatch, Health, Id, Machine, Side, Wear, room_near};
use crate::round::{Ask, Choice, Round};

/// How much lighting the lure is worth, before how far it is.
const LURE: i32 = 75;

/// Plan a round for every hijacker still at it.
#[must_use]
pub fn plan(g: &Game) -> Vec<(Id, Plan)> {
    let ids: Vec<Id> = g.standing(Side::Hijackers).collect();
    let mut plans: Vec<(Id, Plan)> = ids.iter().map(|&i| (i, Plan::default())).collect();
    // A beat at a time, so that everybody's second action knows about
    // everybody's first.
    for beat in 0..2 {
        for n in 0..plans.len() {
            let id = plans[n].0;
            if usize::from(g.people[id].dazed) > beat {
                continue;
            }
            if plans[n].1.acts[beat].is_some() {
                continue;
            }
            let all: Vec<(Id, &Plan)> = plans.iter().map(|(i, p)| (*i, p)).collect();
            let then = act::foresee(g, &all, beat);
            let idea = best(&then, id, beat, &plans);
            if beat == 0 && act::cost(&then, id, &idea.act) == 2 {
                plans[n].1.acts[0] = Some(act::plan(&then, id, Act::Busy));
                plans[n].1.acts[1] = Some(act::plan(&then, id, idea.act));
            } else if act::cost(&then, id, &idea.act) == 2 {
                plans[n].1.acts[beat] = Some(act::plan(&then, id, Act::Focus));
            } else {
                plans[n].1.acts[beat] = Some(act::plan(&then, id, idea.act));
            }
        }
    }
    plans
}

fn best(g: &Game, id: Id, beat: usize, plans: &[(Id, Plan)]) -> Idea {
    let mut dice = g.dice(700 + (id * 2 + beat) as u64);
    let mut all = ideas(g, id, plans);
    for i in &mut all {
        i.score += dice.below(13) as i32;
    }
    all.into_iter().max_by_key(|i| i.score).unwrap_or(Idea {
        score: 0,
        intent: Intent::Wait,
        act: Act::Focus,
    })
}

fn ideas(g: &Game, id: Id, plans: &[(Id, Plan)]) -> Vec<Idea> {
    let role = g.role(id);
    let mut out = Vec::new();
    let mut add = |score: i32, act: Act| {
        out.push(Idea {
            score,
            intent: Intent::Wait,
            act,
        });
    };
    add(8, Act::Focus);
    let odds = |act: &Act| crate::odds::odds(g, id, act).map_or(0, |o| (o.total() - 50) / 4);
    let dist = |far: u16| 2 * i32::from(far.min(30));
    let helm = |t: Tile| Machine::Helm.in_reach(t);
    let others = |want: &dyn Fn(&Act) -> bool| {
        plans
            .iter()
            .any(|(i, p)| *i != id && p.acts.iter().flatten().any(|a| want(&a.act)))
    };
    // The course is the job.
    let steering = others(&|a| *a == Act::Use(Job::Course));
    if g.machines[Machine::Helm.index()] == Wear::Broken {
        let act = Act::Mend(Mend::Machine(Machine::Helm));
        if let Some((act, far)) = go_and(g, id, act, helm) {
            add(80 - dist(far), act);
        }
    } else if !g.steered && !steering {
        let base = if role.computers { 100 } else { 48 };
        if let Some((act, far)) = go_and(g, id, Act::Use(Job::Course), helm) {
            add(base - dist(far), act);
        } else if !helm(g.people[id].at) {
            add(0, Act::Focus);
        }
    } else if role.computers && !helm(g.people[id].at) && g.people[id].held.is_none() {
        if let Some((Some(t), far)) = way(g, id, helm) {
            add(50 - dist(far), Act::Walk(t));
        }
    }
    // Everything else that can be done from here.
    for act in act::offers(g, id) {
        let base = match act {
            Act::Engage(Mark::Person(p)) => {
                let held = i32::from(g.people[p].held.is_some()) * 60;
                let trouble = i32::from(g.room_of(p) == COMMAND) * 15
                    + i32::from(g.at_computer(p).is_some()) * 12
                    + i32::from(g.role(p).fights) * 8;
                let fighter = if role.fights { 45 } else { 10 };
                fighter + trouble - held - i32::from(g.desperate()) * 35
            }
            Act::Shoot(Mark::Person(p)) => {
                let hurt = i32::from(g.people[p].health == Health::Hurt) * 20;
                30 + i32::from(g.role(p).fights) * 12 - hurt - i32::from(g.desperate()) * 60
            }
            Act::Shoot(Mark::Machine(Machine::Radio)) => {
                if g.sent() {
                    0
                } else {
                    36 + i32::from(g.beacon) * 5
                }
            }
            Act::Mend(Mend::Leak(r)) => {
                70 + i32::from(g.places[r].water) * 4 + i32::from(r == COMMAND) * 25
            }
            Act::Mend(Mend::Person(p)) if g.people[p].side == Side::Hijackers => {
                if g.people[p].health == Health::Down {
                    110
                } else {
                    50
                }
            }
            Act::Mend(Mend::Person(_)) => 45,
            Act::Order(_, d) => match d {
                Demand::StopBeacon => 45 + i32::from(g.beacon) * 5,
                Demand::SetCourse => 60,
                Demand::Help(_) => 62,
                Demand::Open(_) => 20,
                Demand::StepAway => 30 + i32::from(g.beacon) * 3,
                _ => 0,
            },
            Act::Use(Job::Jam) => 30 + i32::from(g.beacon) * 9,
            Act::Use(Job::Pump(r)) => {
                18 + i32::from(g.places[r].water) * 7 + i32::from(r == ENGINE_LOW) * 20
            }
            _ => continue,
        };
        add(base + odds(&act), act);
    }
    // Leaks worth walking to.
    for r in g.leaks() {
        if others(&|a| *a == Act::Mend(Mend::Leak(r))) {
            continue;
        }
        let goal = |t: Tile| t.touches(ROOMS[r].leak) && deck::room_at(t) == Some(r);
        if let Some((act @ Act::Walk(_), far)) = go_and(g, id, Act::Mend(Mend::Leak(r)), goal) {
            let base = 55
                + i32::from(g.places[r].water) * 5
                + i32::from(matches!(r, COMMAND | ENGINE_LOW)) * 25
                + i32::from(role.engineer) * 12
                - i32::from(role.computers) * 45;
            add(base - dist(far), act);
        }
    }
    // Something else for it to bite, for whoever has nothing better to do.
    let lure = Act::Use(Job::Lure);
    let ready = g.lure == 0 && g.runs(Machine::Lure) && g.stirs();
    if !role.computers && ready && !others(&|a| *a == lure) {
        let base = LURE + i32::from(g.omen == Some(COMMAND)) * 20;
        if let Some((act, far)) = go_and(g, id, lure, |t| Machine::Lure.in_reach(t)) {
            add(base + odds(&act) - dist(far), act);
        }
    }
    // Friends on the floor.
    for p in g.side(Side::Hijackers).filter(|&p| p != id && !g.up(p)) {
        let at = g.people[p].at;
        if let Some((act @ Act::Walk(_), far)) = go_and(g, id, Act::Mend(Mend::Person(p)), |t| {
            t.touches(at) && t != at
        }) {
            add(85 + i32::from(role.heals) * 15 - dist(far), act);
        }
    }
    // Out of deep water.
    let room = g.room_of(id);
    if g.places[room].water >= 4 && g.people[id].held.is_none() {
        let drier = |t: Tile| g.places[room_near(t)].water < 2;
        if let Some((Some(t), far)) = way(g, id, drier) {
            add(105 - dist(far), Act::Walk(t));
        }
    }
    // Muscle goes where the trouble is: whoever is nearest the helm.
    if role.fights && g.people[id].held.is_none() {
        for c in g.standing(Side::Crew) {
            let at = g.people[c].at;
            if let Some((Some(t), far)) = way(g, id, |t| t.apart(at) == 1) {
                let near = i32::from(g.room_of(c) == COMMAND) * 16;
                let calls = i32::from(g.role(c).computers && !g.sent()) * 14;
                add(34 + near + calls - dist(far), Act::Walk(t));
            }
        }
    }
    // A shut hatch is in somebody's way.
    for (d, door) in DOORS.iter().enumerate() {
        if g.hatches[d] == Hatch::Open || !role.engineer {
            continue;
        }
        let act = Act::Breach(d);
        let beside = |t: Tile| t.beside().contains(&door.at);
        if let Some((act, far)) = go_and(g, id, act, beside) {
            let sealed = i32::from(g.hatches[d] == Hatch::Sealed) * 25;
            add(38 - sealed - dist(far), act);
        }
    }
    out
}

/// Pick the likeliest way out of trouble.
#[must_use]
pub fn answer(round: &Round, ask: &Ask) -> usize {
    let g = &round.game;
    let worth = |c: &Choice| match c {
        Choice::KeepGoing => {
            let close = g.course + 2 >= COURSE && ask.act == Act::Use(Job::Course);
            if close { 45 } else { 10 }
        }
        Choice::CallFriend(f) => 40 - i32::from(g.role(*f).computers) * 40,
        Choice::Follow(_) | Choice::GoRound(_) => -25,
        Choice::Hold => -40,
        Choice::Drop => -50,
        Choice::PushThrough => -20,
        Choice::BackOut | Choice::Listen(_) => -45,
        _ => 0,
    };
    (0..ask.ways.len())
        .max_by_key(|&i| {
            let w = &ask.ways[i];
            w.odds.as_ref().map_or(70, crate::odds::Odds::total) + worth(&w.choice)
        })
        .unwrap_or(0)
}

/// Everybody's plans for a round, by [`Id`]: these hijackers' and the
/// crew's.
#[must_use]
pub fn everybody(g: &Game, hijackers: Vec<(Id, Plan)>) -> Vec<Plan> {
    let mut all = vec![Plan::default(); g.people.len()];
    for (id, plan) in hijackers {
        all[id] = plan;
    }
    for (id, plan, _) in crate::brain::plan(g) {
        all[id] = plan;
    }
    all
}

/// Play a round with nobody watching.
#[must_use]
pub fn play(g: &Game) -> Round {
    let plans = everybody(g, plan(g));
    let mut round = Round::new(g.clone(), plans);
    round.run();
    while let Some(ask) = round.ask().cloned() {
        let way = answer(&round, &ask);
        round.choose(way);
        round.run();
    }
    round
}
