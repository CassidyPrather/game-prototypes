//! What a roll needs, and why.
//!
//! Every roll starts from a base and adds reasons, all of them steps of
//! five. The player sees the total and every reason before committing, and
//! the number they saw is the number that is rolled: if something has
//! changed by the time the panel is drawn, that is an interruption, with
//! odds of its own.

use crate::act::{Act, Demand, Job, Mark, Mend};
use crate::deck::{self, DOORS, Ground, ROOMS, RoomId, Tile};
use crate::game::{Game, Hatch, Health, Id, Side, Wear};

/// A reason a number is what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// Engaging resolves before anything else.
    First,
    /// They are busy with a screen, or with somebody nearer.
    Distracted,
    Hurt,
    Bigger,
    Braced,
    NotAFighter,
    ClearShot,
    /// Steadied against the frame of a hatch.
    InTheHatch,
    Small,
    Cover,
    Dark,
    Engineer,
    Water,
    Computers,
    Damaged,
    Grabbed,
    Help,
    Waist,
    Healer,
    Bandaged,
    Focused,
    Weapon,
    NoWayOut,
    Alone,
    Beside,
    Rising,
    Scared,
    Leader,
    Danger,
    Doom,
    Bluffed,
    TooLate,
    OnlyAHatch,
    WouldAnyway,
    WantsItMost,
    FearsItMost,
    /// Swapped to somebody else at the last moment.
    Rushed,
}

/// A percentage, and the reasons for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Odds {
    pub base: i32,
    pub why: Vec<(i32, Why)>,
}

impl Odds {
    #[must_use]
    pub const fn new(base: i32) -> Self {
        Self {
            base,
            why: Vec::new(),
        }
    }

    /// Add a reason, if it is true.
    #[must_use]
    pub fn and(mut self, so: bool, points: i32, why: Why) -> Self {
        if so && points != 0 {
            self.why.push((points, why));
        }
        self
    }

    /// The chance in a hundred: 5 to 95.
    #[must_use]
    pub fn total(&self) -> i32 {
        let sum: i32 = self.base + self.why.iter().map(|w| w.0).sum::<i32>();
        sum.clamp(5, 95)
    }
}

/// What is against somebody who might be made to do something.
#[must_use]
pub fn corners(g: &Game, who: Id) -> Vec<Why> {
    let at = g.people[who].at;
    let room = g.room_of(who);
    let mut out = Vec::new();
    if g.standing(Side::Hijackers)
        .any(|h| g.role(h).armed && g.sees(g.people[h].at, at))
    {
        out.push(Why::Weapon);
    }
    if g.standing(Side::Hijackers)
        .any(|h| g.people[h].at.touches(at))
    {
        out.push(Why::Beside);
    }
    if no_way_out(g, who) {
        out.push(Why::NoWayOut);
    }
    if g.people[who].health == Health::Hurt {
        out.push(Why::Hurt);
    }
    if !g
        .standing(Side::Crew)
        .any(|c| c != who && g.room_of(c) == room)
    {
        out.push(Why::Alone);
    }
    if g.places[room].water >= 4 {
        out.push(Why::Rising);
    }
    out
}

/// Cornered: at least two things against them.
#[must_use]
pub fn cornered(g: &Game, who: Id) -> bool {
    g.up(who) && g.people[who].side == Side::Crew && corners(g, who).len() >= 2
}

/// Whether every way out of their room is sealed or has a hijacker in it.
#[must_use]
pub fn no_way_out(g: &Game, who: Id) -> bool {
    let room = g.room_of(who);
    let barred = |t: Tile| {
        g.standing(Side::Hijackers).any(|h| {
            let a = g.people[h].at;
            a == t || (a.apart(t) == 1 && g.room_of(h) == room)
        })
    };
    let doors = deck::doors_of(room).all(|d| g.hatches[d] == Hatch::Sealed || barred(DOORS[d].at));
    let climbs = deck::CLIMBS
        .iter()
        .flat_map(|&ends| <[Tile; 2]>::from(ends))
        .filter(|t| deck::room_at(*t) == Some(room))
        .all(barred);
    doors && climbs
}

/// The odds of doing this now, or `None` if it needs no roll.
#[must_use]
pub fn odds(g: &Game, id: Id, act: &Act) -> Option<Odds> {
    let me = &g.people[id];
    let role = g.role(id);
    let odds = match *act {
        Act::Walk(_) | Act::Focus | Act::Busy => return None,
        Act::Engage(mark) => {
            let odds = Odds::new(50).and(me.side == Side::Hijackers, 20, Why::First);
            let odds = match mark {
                Mark::Person(t) => {
                    let p = &g.people[t];
                    odds.and(distracted(g, id, t), 10, Why::Distracted)
                        .and(p.health < Health::Fine, 15, Why::Hurt)
                        .and(g.role(t).big && !role.big, -10, Why::Bigger)
                        .and(p.braced, -20, Why::Braced)
                }
                _ => odds,
            };
            odds.and(!role.fights, -15, Why::NotAFighter)
        }
        Act::Shoot(mark) => {
            let (at, room) = mark.place(g);
            let lamp = matches!(mark, Mark::Lamp(_));
            let covered = !lamp && g.covered(me.at, at);
            let braced = matches!(mark, Mark::Person(t) if g.people[t].braced);
            Odds::new(50)
                .and(!covered, 25, Why::ClearShot)
                .and(deck::ground(me.at) == Ground::Door, 10, Why::InTheHatch)
                .and(lamp, -10, Why::Small)
                .and(covered, -20, Why::Cover)
                .and(g.dark(room), -25, Why::Dark)
                .and(braced, -20, Why::Braced)
        }
        Act::Breach(d) => {
            let (a, b) = DOORS[d].joins;
            let against = g.places[a].water.abs_diff(g.places[b].water) >= 2;
            let base = if g.hatches[d] == Hatch::Sealed {
                50
            } else {
                60
            };
            Odds::new(base)
                .and(role.engineer, 25, Why::Engineer)
                .and(against, -15, Why::Water)
        }
        Act::Use(Job::Lure) => Odds::new(50).and(role.engineer, 20, Why::Engineer).and(
            me.held.is_some(),
            -30,
            Why::Grabbed,
        ),
        Act::Use(job) => {
            let worn = job
                .machine(g, id)
                .is_some_and(|m| g.machines[m.index()] == Wear::Damaged);
            Odds::new(45)
                .and(role.computers, 35, Why::Computers)
                .and(worn, -20, Why::Damaged)
                .and(me.held.is_some(), -30, Why::Grabbed)
        }
        Act::Mend(Mend::Person(t)) => {
            let room = g.room_of(t);
            Odds::new(60)
                .and(role.heals, 25, Why::Healer)
                .and(g.people[t].stable, 20, Why::Bandaged)
                .and(g.dark(room), -15, Why::Dark)
                .and(g.places[room].water >= 2, -15, Why::Water)
        }
        Act::Mend(mend) => {
            let room = mend.room(g);
            let helped = matches!(mend, Mend::Leak(_))
                && (0..g.people.len())
                    .any(|o| o != id && g.up(o) && g.people[o].at.touches(ROOMS[room].leak));
            Odds::new(50)
                .and(role.engineer, 20, Why::Engineer)
                .and(helped, 15, Why::Help)
                .and(g.places[room].water >= 4, -20, Why::Waist)
        }
        Act::Order(who, demand) => order(g, who, demand),
    };
    Some(odds.and(true, me.focus, Why::Focused))
}

/// Whether they have something else on their mind: a screen, or somebody
/// nearer.
fn distracted(g: &Game, id: Id, target: Id) -> bool {
    let at = g.people[target].at;
    let mine = g.people[id].at.apart(at);
    g.at_computer(target).is_some()
        || g.standing(g.people[id].side)
            .any(|o| o != id && g.people[o].at.apart(at) < mine && g.sees(g.people[o].at, at))
}

/// What it takes to make somebody do something.
fn order(g: &Game, who: Id, demand: Demand) -> Odds {
    let against = corners(g, who);
    let has = |w: Why| against.contains(&w);
    let room = g.room_of(who);
    let bluffs = g.people[who].bluffs;
    let led = g
        .standing(Side::Crew)
        .any(|c| c != who && g.role(c).leads && g.room_of(c) == room);
    let hatch = matches!(demand, Demand::Open(_) | Demand::Lock(_));
    let helps = matches!(demand, Demand::Help(_));
    Odds::new(20)
        .and(hatch, 10, Why::OnlyAHatch)
        .and(helps, 15, Why::WouldAnyway)
        .and(demand == Demand::StopBeacon, -25, Why::WantsItMost)
        .and(demand == Demand::SetCourse, -25, Why::FearsItMost)
        .and(has(Why::Weapon), 25, Why::Weapon)
        .and(has(Why::NoWayOut), 15, Why::NoWayOut)
        .and(has(Why::Alone), 10, Why::Alone)
        .and(has(Why::Hurt), 15, Why::Hurt)
        .and(has(Why::Beside), 10, Why::Beside)
        .and(has(Why::Rising) && leaves(g, who, demand), 20, Why::Rising)
        .and(g.dark(room), 10, Why::Scared)
        .and(led, -20, Why::Leader)
        .and(dangerous(g, demand), -30, Why::Danger)
        .and(!g.trusted, -10, Why::Doom)
        .and(bluffs > 0, -10 * bluffs, Why::Bluffed)
        .and(g.sent(), -10, Why::TooLate)
}

/// Whether doing as they are told gets them out of the water.
fn leaves(g: &Game, who: Id, demand: Demand) -> bool {
    let room = g.room_of(who);
    match demand {
        Demand::GoTo(r) => r != room && g.places[r].water < g.places[room].water,
        Demand::Open(_) => true,
        _ => false,
    }
}

/// Whether doing as they are told means wading in.
fn dangerous(g: &Game, demand: Demand) -> bool {
    let deep = |r: RoomId| g.places[r].water >= 4;
    match demand {
        Demand::GoTo(r) => deep(r),
        Demand::Help(m) => deep(m.room(g)),
        Demand::Open(d) => deep(DOORS[d].joins.0) != deep(DOORS[d].joins.1),
        _ => false,
    }
}
