//! How much a moment matters.
//!
//! A page that gives a fumbled light switch as much room as the last step of
//! the course says neither matters. This weighs what each moment changed,
//! what it nearly changed, and how unlikely it was, so that whatever draws
//! or scores a round can spend its noise where the round was decided.

use crate::act::{Act, Demand, Job, Outcome};
use crate::deck::{COMMAND, RoomId};
use crate::game::{BEACON, COURSE, Game, Hatch, Health, Id, Side};
use crate::round::{Choice, Kind, Moment, Roll, Stop};

/// How much room something deserves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Size {
    /// It happened, and that is all.
    Aside,
    Plain,
    Big,
    /// What the round will be remembered for.
    Splash,
}

/// A roll that is a story by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Luck {
    /// Hardly ever works, and worked.
    LongShot,
    /// Hardly ever fails, and failed.
    Fluke,
    /// Won with nothing to spare.
    Hair,
    /// Lost by as little.
    SoClose,
}

/// What a moment is worth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stakes {
    /// 0 for nothing at all, and up. For choosing between two of a size.
    pub score: i32,
    pub size: Size,
    pub luck: Option<Luck>,
    /// Whether the hijackers would have wanted it.
    pub good: bool,
}

/// A chance no better than this is a long shot.
const LONG: i32 = 35;
/// A chance at least this good ought to have worked.
const SAFE: i32 = 80;
/// Closer than this to the line is close.
const NEAR: i32 = 5;

/// What there is to say about a roll besides whether it won.
#[must_use]
pub fn luck(roll: &Roll) -> Option<Luck> {
    let total = roll.odds.total();
    let spare = total - roll.rolled;
    if roll.won && total <= LONG {
        Some(Luck::LongShot)
    } else if !roll.won && total >= SAFE {
        Some(Luck::Fluke)
    } else if roll.won && spare < NEAR {
        Some(Luck::Hair)
    } else if !roll.won && -spare <= NEAR {
        Some(Luck::SoClose)
    } else {
        None
    }
}

#[must_use]
pub fn stakes(m: &Moment) -> Stakes {
    let base = gravity(m);
    let luck = m.roll.as_ref().and_then(luck);
    let mut score = base;
    // Luck makes something of what was already something.
    if base >= 2 {
        score += match luck {
            Some(Luck::LongShot | Luck::Fluke) => 2,
            Some(Luck::Hair | Luck::SoClose) => 1,
            // As good as certain, and it worked.
            None => -i32::from(
                m.roll
                    .as_ref()
                    .is_some_and(|r| r.won && r.odds.total() >= SAFE),
            ),
        };
        // Nobody else is left to do it.
        let alone = m.who.is_some_and(|w| {
            m.before.people[w].side == Side::Hijackers
                && m.before.standing(Side::Hijackers).count() == 1
        });
        score += i32::from(alone && m.roll.is_some());
    }
    let size = match score {
        ..=1 => Size::Aside,
        2..=4 => Size::Plain,
        5..=7 => Size::Big,
        _ => Size::Splash,
    };
    Stakes {
        score,
        size,
        luck,
        good: good(m),
    }
}

/// What it changed.
fn gravity(m: &Moment) -> i32 {
    let ours = |w: Id| m.before.people[w].side == Side::Hijackers;
    match &m.kind {
        Kind::Walked { path, stopped, .. } => match stopped {
            Some(Stop::Ambushed(_)) => 5,
            _ if path.is_empty() => 0,
            _ => i32::from(m.who.is_some_and(ours)),
        },
        Kind::Did { act, outcome } => did(m, act, *outcome),
        Kind::Interrupted { .. } => 5,
        Kind::Staggered(_) => {
            if m.who.is_some_and(ours) {
                3
            } else {
                1
            }
        }
        Kind::Chose { choice, .. } => match choice {
            Choice::BreakFree | Choice::CallFriend(_) => 4,
            Choice::PushThrough => 3,
            Choice::Listen(_) | Choice::Drop => 2,
            _ => 1,
        },
        Kind::Turned { .. } | Kind::Ended(_) => 0,
        Kind::Flooded { room, level } => [0, 1, 3, 5][usize::from(*level).min(3)] + vital(*room),
        // The first time there is anything out there at all.
        Kind::Loomed(_) if m.before.strikes == 0 => 9,
        Kind::Loomed(_) => 4,
        Kind::Struck { room, .. } => 6 + vital(*room),
        // Nobody will see that twice.
        Kind::Bitten => 9,
        Kind::Swept(_) => 5,
        Kind::BeaconSent => 7,
        Kind::Died(_) | Kind::Mourned(_) => 11,
        Kind::Defected(_) => 12,
    }
}

/// Losing command to the water loses everything.
const fn vital(room: RoomId) -> i32 {
    if room == COMMAND { 3 } else { 0 }
}

/// How much worse it is for being somebody's last chance to stay up.
fn harm(after: &Game, who: Id) -> i32 {
    let down = after.people[who].health == Health::Down;
    let side = after.people[who].side;
    let left = after.standing(side).count();
    i32::from(down)
        * if side == Side::Hijackers && left <= 1 {
            4
        } else {
            2
        }
}

fn did(m: &Moment, act: &Act, outcome: Outcome) -> i32 {
    let (g, after) = (&m.before, &m.after);
    let last = |now: u8, all: u8| i32::from(now + 2 >= all);
    match outcome {
        Outcome::Focused | Outcome::Busy | Outcome::Waiting(_) => 0,
        Outcome::Pinned(p) => {
            3 + i32::from(g.people[p].side == Side::Hijackers || g.at_computer(p).is_some())
        }
        Outcome::Caught(_) => 5,
        Outcome::Slipped(_) => 2,
        Outcome::Beaten(p) | Outcome::Hit(p) => 5 + harm(after, p),
        Outcome::Stray(p) => 6 + harm(after, p),
        Outcome::Killed(_) | Outcome::StrayKilled(_) => 7,
        Outcome::Dark(_) => 3,
        Outcome::Wrecked(_) => 5,
        Outcome::StrayWreck(_) => 6,
        Outcome::Holed(r) => 4 + vital(r),
        Outcome::Opened(d) => 2 + i32::from(g.hatches[d] == Hatch::Sealed),
        Outcome::OpenedLoud(_) => 3,
        Outcome::OpenedLeaking(_) => 5,
        Outcome::Done(job) => match job {
            Job::Course if after.course >= COURSE => 10,
            Job::Course => 3 + 2 * last(after.course, COURSE),
            // The beacon going out has a panel of its own.
            Job::Beacon => 3 + last(after.beacon, BEACON) * i32::from(!after.sent()),
            Job::Undo => 4 + last(g.course, COURSE),
            Job::Jam => 3 + 2 * last(g.beacon, BEACON),
            Job::Pump(_) | Job::Lamp(_) => 1,
            Job::Lure => 5,
        },
        Outcome::Half(job) => match job {
            Job::Course if after.course >= COURSE => 10,
            Job::Course | Job::Jam | Job::Beacon | Job::Undo | Job::Lure => 2,
            Job::Pump(_) | Job::Lamp(_) => 1,
        },
        Outcome::Patched(r) | Outcome::Slowed(r) => {
            2 + i32::from(g.places[r].water >= 4) + vital(r)
        }
        Outcome::Fixed(_) | Outcome::Nursed(_) => 2,
        Outcome::Treated(p) if g.people[p].health == Health::Down => 5,
        Outcome::Bandaged(p) if g.people[p].health == Health::Down => 3,
        Outcome::Treated(_) | Outcome::Bandaged(_) => 1,
        Outcome::Obeyed(_) => match act {
            Act::Order(_, Demand::StopBeacon | Demand::SetCourse) => 5,
            _ => 3,
        },
        Outcome::Refused(_) => 3,
    }
}

/// Whether the hijackers would have wanted it.
fn good(m: &Moment) -> bool {
    let ours = m
        .who
        .is_some_and(|w| m.before.people[w].side == Side::Hijackers);
    match &m.kind {
        Kind::Did { outcome, .. } => match outcome {
            Outcome::Caught(_)
            | Outcome::Slipped(_)
            | Outcome::Refused(_)
            | Outcome::Holed(_)
            | Outcome::Stray(_)
            | Outcome::StrayKilled(_)
            | Outcome::StrayWreck(_)
            | Outcome::OpenedLoud(_)
            | Outcome::OpenedLeaking(_)
            | Outcome::Slowed(_)
            | Outcome::Bandaged(_)
            | Outcome::Nursed(_)
            | Outcome::Half(_) => !ours,
            // Everybody is better off without a hole in the ship.
            Outcome::Patched(_) => true,
            Outcome::Killed(_) => false,
            _ => ours,
        },
        Kind::Walked { stopped, .. } => {
            let caught = matches!(stopped, Some(Stop::Ambushed(_)));
            caught != ours
        }
        Kind::Chose { won, .. } => *won == ours,
        Kind::Staggered(_) | Kind::Swept(_) => !ours,
        Kind::Turned { .. } => ours,
        Kind::Bitten => true,
        _ => false,
    }
}
