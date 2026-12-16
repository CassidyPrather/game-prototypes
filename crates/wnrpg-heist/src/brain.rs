//! What the crew want, and what they do about it.
//!
//! In order: to live, to send the beacon, to take back the course. Each of
//! them thinks one action at a time: everything worth doing gets a score
//! from those three wants and how far away it is, a little noise is added
//! from the seeded stream, and the best one wins. The second action is
//! chosen the same way, from the ship as the first should leave it.

use crate::act::{self, Act, Demand, Job, Mark, Mend, Plan, Planned, Turn};
use crate::deck::{self, DOORS, ROOMS, RoomId, Tile};
use crate::game::{FULL, Game, Hatch, Health, Id, Machine, Side, Wear};

/// Roughly what somebody is up to, which the player is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Beacon,
    /// Taking back the course.
    Course,
    Leak(RoomId),
    Repair(Machine),
    Hunt(Id),
    Help(Id),
    Flee,
    Hide,
    Pump,
    Wait,
}

/// One thing worth doing.
#[derive(Clone, Copy, Debug)]
pub struct Idea {
    pub score: i32,
    pub intent: Intent,
    pub act: Act,
}

/// The best tile one walk gets to, on the way to the nearest place that
/// will do. `None` if they are there already or there is no way.
#[must_use]
pub fn toward(g: &Game, id: Id, goal: impl Fn(Tile) -> bool) -> Option<Tile> {
    way(g, id, goal).and_then(|w| w.0)
}

/// [`toward`], and what the whole journey costs.
#[must_use]
pub fn way(g: &Game, id: Id, goal: impl Fn(Tile) -> bool) -> Option<(Option<Tile>, u16)> {
    let here = g.people[id].at;
    if goal(here) {
        return Some((None, 0));
    }
    let reach = g.reach(id);
    let (end, cost) = reach
        .all()
        .into_iter()
        .find(|&(t, _)| goal(t) && deck::can_stop(t) && g.on(t).is_none())?;
    let now = g.walks(id);
    let stop = reach
        .path(end)
        .into_iter()
        .rev()
        .find(|t| now.iter().any(|w| w.0 == *t))?;
    Some((Some(stop), cost))
}

/// The tile one walk gets to that is nearest somewhere out of reach.
#[must_use]
pub fn nearest(g: &Game, id: Id, to: Tile) -> Option<Tile> {
    let far = |t: Tile| (u32::from(t.deck != to.deck) * 20) + t.apart(to).min(30);
    g.walks(id)
        .into_iter()
        .map(|w| w.0)
        .min_by_key(|&t| (far(t), t))
        .filter(|&t| far(t) < far(g.people[id].at))
}

/// Do something now if it can be done now, or set off towards where it can.
#[must_use]
pub fn go_and(g: &Game, id: Id, act: Act, goal: impl Fn(Tile) -> bool) -> Option<(Act, u16)> {
    if act::valid(g, id, &act) {
        return Some((act, 0));
    }
    if g.people[id].held.is_some() {
        return None;
    }
    let (step, cost) = way(g, id, goal)?;
    step.map(|t| (Act::Walk(t), cost))
}

/// Everybody on the crew's side makes up their mind. They plan as a crew:
/// whoever wants something most says so first, and the rest work round them.
#[must_use]
pub fn plan(g: &Game) -> Vec<(Id, Plan, Intent)> {
    let mut out: Vec<(Id, Plan, Intent)> = Vec::new();
    let mut left: Vec<Id> = g.standing(Side::Crew).collect();
    while !left.is_empty() {
        let keen = left
            .iter()
            .enumerate()
            .max_by_key(|&(_, &id)| (best(g, id, 0, &out).score, id));
        let Some((n, _)) = keen else { break };
        let id = left.remove(n);
        let mut plan = Plan::default();
        let mut mind = Intent::Wait;
        for beat in 0..2 {
            let settled: Vec<(Id, &Plan)> = out
                .iter()
                .map(|(i, p, _)| (*i, p))
                .chain([(id, &plan)])
                .collect();
            let then = act::foresee(g, &settled, beat);
            let idea = best(&then, id, beat, &out);
            if beat == 0 || mind == Intent::Wait {
                mind = idea.intent;
            }
            let turn = shut_behind(&then, id, &idea);
            plan.acts[beat] = Some(act::plan(&then, id, idea.act));
            plan.turns.extend(turn.map(|door| Turn { door, beat }));
        }
        out.push((id, plan, mind));
    }
    out.sort_by_key(|o| o.0);
    out
}

/// The best idea somebody has.
fn best(g: &Game, id: Id, beat: usize, others: &[(Id, Plan, Intent)]) -> Idea {
    let mut dice = g.dice(400 + (id * 2 + beat) as u64);
    let mut all = if g.desperate() {
        survive(g, id, others)
    } else {
        resist(g, id, others)
    };
    for i in &mut all {
        i.score += dice.below(11) as i32;
    }
    all.into_iter().max_by_key(|i| i.score).unwrap_or(Idea {
        score: 0,
        intent: Intent::Wait,
        act: Act::Focus,
    })
}

/// Whether somebody else has already said they would.
fn taken(others: &[(Id, Plan, Intent)], what: Intent) -> bool {
    others.iter().any(|o| o.2 == what)
}

fn score(base: i32, far: u16) -> i32 {
    base - 2 * i32::from(far.min(40))
}

/// With the ship going down, leaks and each other are all that matters,
/// even beside a hijacker.
fn survive(g: &Game, id: Id, others: &[(Id, Plan, Intent)]) -> Vec<Idea> {
    let mut out = leaks(g, id, others, 100);
    out.extend(fallen(g, id, others, 110));
    out.extend(leave(g, id));
    out.extend(pump(g, id, 70));
    out
}

/// What they do while the ship still floats.
fn resist(g: &Game, id: Id, others: &[(Id, Plan, Intent)]) -> Vec<Idea> {
    let role = g.role(id);
    let mut out = leaks(g, id, others, if role.engineer { 85 } else { 30 });
    out.extend(fallen(g, id, others, 60));
    out.extend(leave(g, id));
    out.extend(pump(g, id, 40));
    let radio = |t: Tile| Machine::Radio.in_reach(t);
    let mut add = |score, intent, act| out.push(Idea { score, intent, act });
    if !g.sent() {
        if g.machines[Machine::Radio.index()] == Wear::Broken {
            let base = if role.engineer { 75 } else { 45 };
            if !taken(others, Intent::Repair(Machine::Radio))
                && let Some((act, far)) =
                    go_and(g, id, Act::Mend(Mend::Machine(Machine::Radio)), radio)
            {
                add(score(base, far), Intent::Repair(Machine::Radio), act);
            }
        } else if !g.called && !taken(others, Intent::Beacon) {
            let base = if role.computers { 80 } else { 30 };
            if let Some((act, far)) = go_and(g, id, Act::Use(Job::Beacon), radio) {
                add(score(base, far), Intent::Beacon, act);
            }
        }
    }
    if g.course > 0 && !taken(others, Intent::Course) {
        let base = 40
            + i32::from(g.course) * 4
            + i32::from(role.computers || role.engineer) * 8
            + i32::from(g.sent()) * 15;
        let helm = |t: Tile| Machine::Helm.in_reach(t) || Machine::Engine.in_reach(t);
        if let Some((act, far)) = go_and(g, id, Act::Use(Job::Undo), helm) {
            add(score(base, far), Intent::Course, act);
        }
    }
    let mut near = false;
    for h in g.standing(Side::Hijackers) {
        let Some(seen) = g.known[h] else { continue };
        near |= g.people[h].at.touches(g.people[id].at);
        let busy = i32::from(g.at_computer(h).is_some()) * 20;
        let hurt = i32::from(g.people[h].health == Health::Hurt) * 10;
        // Two of them on one hijacker is how they win a fight.
        let held = i32::from(g.people[h].held.is_some()) * 15;
        let base = if role.fights { 58 } else { 14 } + busy + hurt + held;
        if let Some((act, far)) =
            go_and(g, id, Act::Engage(Mark::Person(h)), |t| t.apart(seen) == 1)
        {
            add(score(base, far), Intent::Hunt(h), act);
        }
    }
    let losing = near && (!role.fights || g.people[id].health == Health::Hurt);
    if losing || g.sent() {
        let (base, intent) = if losing {
            (72, Intent::Flee)
        } else {
            (38, Intent::Hide)
        };
        let quiet = |t: Tile| {
            let room = crate::game::room_near(t);
            g.places[room].water < 2
                && deck::room_at(t).is_some()
                && !g.standing(Side::Hijackers).any(|h| g.room_of(h) == room)
        };
        if g.people[id].held.is_none()
            && let Some((Some(t), far)) = way(g, id, quiet)
        {
            add(score(base, far), intent, Act::Walk(t));
        }
    }
    out
}

/// The leaks worth going to.
fn leaks(g: &Game, id: Id, others: &[(Id, Plan, Intent)], base: i32) -> Vec<Idea> {
    g.leaks()
        .filter_map(|r| {
            let (act, far) = go_and(g, id, Act::Mend(Mend::Leak(r)), |t| {
                t.touches(ROOMS[r].leak) && deck::room_at(t) == Some(r)
            })?;
            let here = i32::from(g.room_of(id) == r) * 15;
            let worse = i32::from(g.places[r].water) * 3 + i32::from(g.places[r].breach) * 3;
            let covered = i32::from(taken(others, Intent::Leak(r))) * 25;
            Some(Idea {
                score: score(base + here + worse - covered, far),
                intent: Intent::Leak(r),
                act,
            })
        })
        .collect()
}

/// Somebody on the floor. Their own first.
fn fallen(g: &Game, id: Id, others: &[(Id, Plan, Intent)], base: i32) -> Vec<Idea> {
    (0..g.people.len())
        .filter(|&p| p != id && !g.people[p].dead && g.people[p].health == Health::Down)
        .filter(|&p| !taken(others, Intent::Help(p)))
        .filter_map(|p| {
            let at = g.people[p].at;
            let ours = g.people[p].side == Side::Crew;
            let (act, far) = go_and(g, id, Act::Mend(Mend::Person(p)), |t| {
                t.touches(at) && t != at
            })?;
            Some(Idea {
                score: score(if ours { base } else { 15 }, far),
                intent: Intent::Help(p),
                act,
            })
        })
        .collect()
}

/// Get out of a room that is filling up.
fn leave(g: &Game, id: Id) -> Option<Idea> {
    let room = g.room_of(id);
    let water = g.places[room].water;
    if water < 3 || g.people[id].held.is_some() {
        return None;
    }
    let drier = |t: Tile| g.places[crate::game::room_near(t)].water + 2 <= water;
    let (step, far) = way(g, id, drier)?;
    let base = if water == FULL { 150 } else { 70 };
    step.map(|t| Idea {
        score: score(base, far),
        intent: Intent::Flee,
        act: Act::Walk(t),
    })
}

/// Set the pumps on the worst room, if they are beside a computer anyway.
fn pump(g: &Game, id: Id, base: i32) -> Option<Idea> {
    let worst = (0..ROOMS.len()).max_by_key(|&r| (g.places[r].water, r))?;
    let act = Act::Use(Job::Pump(worst));
    (g.places[worst].water >= 2 && act::valid(g, id, &act)).then_some(Idea {
        score: base,
        intent: Intent::Pump,
        act,
    })
}

/// A hatch worth shutting once they have done this: one with a hijacker
/// behind it when they are running, or with water behind it.
fn shut_behind(g: &Game, id: Id, idea: &Idea) -> Option<usize> {
    let at = match idea.act {
        Act::Walk(t) => t,
        _ => g.people[id].at,
    };
    let room = deck::room_at(at)?;
    let running = matches!(idea.intent, Intent::Flee | Intent::Hide) || g.sent();
    deck::doors_of(room).find(|&d| {
        let beyond = DOORS[d].beyond(room);
        let mate = g
            .standing(Side::Crew)
            .any(|c| c != id && g.room_of(c) == beyond);
        let foe = g
            .standing(Side::Hijackers)
            .any(|h| g.room_of(h) == beyond && g.known[h].is_some());
        let here = g.standing(Side::Hijackers).any(|h| g.room_of(h) == room);
        let wet = g.places[beyond].water >= 2
            && g.places[beyond].water > g.places[room].water
            && idea.intent != Intent::Leak(beyond);
        g.hatches[d] == Hatch::Open && !mate && ((running && foe && !here) || wet)
    })
}

/// What somebody does when they do as they are told.
#[must_use]
pub fn obeying(g: &Game, who: Id, demand: Demand, acts: usize) -> Vec<Planned> {
    let mut g = g.clone();
    let mut out = Vec::new();
    for _ in 0..acts {
        let next = match demand {
            Demand::StepAway => {
                if out.is_empty() {
                    aside(&g, who).map(Act::Walk)
                } else {
                    None
                }
            }
            Demand::Open(_) | Demand::Lock(_) => None,
            Demand::GoTo(r) => toward(&g, who, |t| deck::room_at(t) == Some(r)).map(Act::Walk),
            Demand::Help(m) => {
                let goal = |t: Tile| match m {
                    Mend::Leak(r) => t.touches(ROOMS[r].leak) && deck::room_at(t) == Some(r),
                    Mend::Person(p) => t.touches(g.people[p].at) && t != g.people[p].at,
                    Mend::Machine(m) => m.in_reach(t),
                };
                go_and(&g, who, Act::Mend(m), goal).map(|a| a.0)
            }
            Demand::StopBeacon => out.is_empty().then_some(Act::Use(Job::Jam)),
            Demand::SetCourse => out.is_empty().then_some(Act::Use(Job::Course)),
        };
        let Some(next) = next else { break };
        let planned = act::plan(&g, who, next);
        let plan = Plan {
            acts: [Some(planned.clone()), None],
            turns: Vec::new(),
        };
        g = act::foresee(&g, &[(who, &plan)], 1);
        out.push(planned);
    }
    out
}

/// Somewhere in the room out of everybody's way, and away from the screens.
fn aside(g: &Game, who: Id) -> Option<Tile> {
    let room = g.room_of(who);
    let clear = |t: Tile| {
        let people = g
            .standing(Side::Hijackers)
            .map(|h| g.people[h].at.apart(t))
            .min()
            .unwrap_or(9);
        let screens = [Machine::Helm, Machine::Radio]
            .into_iter()
            .map(|m| m.tiles()[0].apart(t))
            .min()
            .unwrap_or(9);
        screens.min(5) * 3 + people.min(4)
    };
    g.walks(who)
        .into_iter()
        .map(|w| w.0)
        .filter(|&t| deck::room_at(t) == Some(room))
        .max_by_key(|&t| (clear(t), t))
}
