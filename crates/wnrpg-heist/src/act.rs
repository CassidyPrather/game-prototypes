//! What anybody can do, whether they can do it now, and what it does.

use crate::deck::{self, DOORS, DoorId, Ground, ROOMS, RoomId, Tile};
use crate::game::{
    BEACON, COURSE, Game, Hatch, Health, Id, Lamp, MACHINES, Machine, Side, Wear, room_near,
};
use crate::odds::{self, Odds};

/// Something to aim at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Person(Id),
    /// Whoever is on this tile when it happens.
    Tile(Tile),
    Lamp(RoomId),
    Machine(Machine),
}

impl Mark {
    /// Where that is now: the tile, and the room.
    #[must_use]
    pub fn place(self, g: &Game) -> (Tile, RoomId) {
        match self {
            Self::Person(p) => (g.people[p].at, g.room_of(p)),
            Self::Tile(t) => (t, room_near(t)),
            Self::Lamp(r) => (lamp_tile(r), r),
            Self::Machine(m) => (m.tiles()[0], m.room()),
        }
    }
}

/// The tile under a room's lamp.
#[must_use]
pub const fn lamp_tile(room: RoomId) -> Tile {
    ROOMS[room].middle()
}

/// How many rounds the lure keeps it busy, lit well and lit badly.
pub const FEAST: u8 = 4;
pub const SNACK: u8 = 2;

/// Work for a computer or a machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// A step towards where the hijackers are going.
    Course,
    /// A step back from it.
    Undo,
    /// A step towards somebody hearing.
    Beacon,
    /// A step back from that.
    Jam,
    /// Set the pumps on a room.
    Pump(RoomId),
    /// A room's lamp, on or off.
    Lamp(RoomId),
    /// Light the lure.
    Lure,
}

impl Job {
    /// The machine this person would do it at.
    #[must_use]
    pub fn machine(self, g: &Game, id: Id) -> Option<Machine> {
        let at = g.people[id].at;
        MACHINES.into_iter().find(|&m| {
            let fits = match self {
                Self::Beacon | Self::Jam => m == Machine::Radio,
                // Any screen will lay a course in. Taking one back means
                // having the helm, or the engine.
                Self::Undo => matches!(m, Machine::Helm | Machine::Engine),
                Self::Lure => m == Machine::Lure,
                Self::Pump(r) => {
                    let own = matches!(m, Machine::PortPump | Machine::StarPump);
                    m.is_computer() || (own && r == m.room())
                }
                _ => m.is_computer(),
            };
            fits && m.in_reach(at) && g.runs(m)
        })
    }
}

/// Something to put right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mend {
    Leak(RoomId),
    Machine(Machine),
    Person(Id),
}

impl Mend {
    #[must_use]
    pub fn room(self, g: &Game) -> RoomId {
        match self {
            Self::Leak(r) => r,
            Self::Machine(m) => m.room(),
            Self::Person(p) => g.room_of(p),
        }
    }
}

/// What a cornered crew member can be told to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demand {
    StepAway,
    Open(DoorId),
    Lock(DoorId),
    GoTo(RoomId),
    Help(Mend),
    StopBeacon,
    SetCourse,
}

/// One action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Walk(Tile),
    /// Get to somebody, or somewhere, before anyone else moves.
    Engage(Mark),
    Shoot(Mark),
    /// Force a hatch, locked or sealed.
    Breach(DoorId),
    Use(Job),
    Mend(Mend),
    Order(Id, Demand),
    Focus,
    /// The first half of something that takes both actions.
    Busy,
}

/// An action somebody has settled on, with the odds they settled for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    pub act: Act,
    pub odds: Option<Odds>,
}

/// A hatch turned for nothing, along the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn {
    pub door: DoorId,
    /// 0 or 1: which action it goes with.
    pub beat: usize,
}

/// Somebody's round.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub acts: [Option<Planned>; 2],
    /// Hijackers turn them before anybody acts; crew shut them behind
    /// themselves.
    pub turns: Vec<Turn>,
}

/// What an action did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Got hold of them.
    Pinned(Id),
    /// Got hold of somebody who was held already, and hurt them.
    Beaten(Id),
    /// They got hold first.
    Caught(Id),
    /// They slipped it, and whoever tried is left off balance.
    Slipped(Id),
    /// Nobody there: lying in wait.
    Waiting(Tile),
    Hit(Id),
    Killed(Id),
    Dark(RoomId),
    Wrecked(Machine),
    /// Missed, and went through the hull.
    Holed(RoomId),
    /// Missed, and hit this person instead.
    Stray(Id),
    StrayKilled(Id),
    /// Missed, and hit this machine instead.
    StrayWreck(Machine),
    Opened(DoorId),
    OpenedLoud(DoorId),
    OpenedLeaking(DoorId),
    /// A step of a job.
    Done(Job),
    /// Half a step, and everybody noticed.
    Half(Job),
    Patched(RoomId),
    Slowed(RoomId),
    Fixed(Machine),
    /// Running again, badly.
    Nursed(Machine),
    Treated(Id),
    Bandaged(Id),
    Obeyed(Id),
    Refused(Id),
    Focused,
    Busy,
}

/// What a shot hits if it misses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stray {
    Person(Id),
    Machine(Machine),
    Hull(RoomId),
}

/// How many actions this takes: forcing a hatch takes both, for anybody
/// who is not an engineer.
#[must_use]
pub fn cost(g: &Game, id: Id, act: &Act) -> usize {
    match act {
        Act::Breach(_) if !g.role(id).engineer => 2,
        _ => 1,
    }
}

/// Settle on an action, at the odds it has now.
#[must_use]
pub fn plan(g: &Game, id: Id, act: Act) -> Planned {
    Planned {
        act,
        odds: odds::odds(g, id, &act),
    }
}

/// Whether somebody could do this now.
#[must_use]
pub fn valid(g: &Game, id: Id, act: &Act) -> bool {
    if !g.up(id) {
        return false;
    }
    let me = &g.people[id];
    match *act {
        Act::Focus | Act::Busy => true,
        Act::Walk(t) => me.held.is_none() && g.walks(id).iter().any(|w| w.0 == t),
        Act::Engage(Mark::Person(t)) => {
            t != id
                && g.up(t)
                && g.people[t].side != me.side
                // Not somebody they already have.
                && g.people[t].held != Some(id)
                && beside(g, id, g.people[t].at).is_some()
        }
        Act::Engage(Mark::Tile(t)) => deck::can_stop(t) && t != me.at && beside(g, id, t).is_some(),
        Act::Engage(_) => false,
        Act::Shoot(mark) => g.role(id).armed && can_hit(g, id, mark),
        Act::Breach(d) => g.hatches[d] != Hatch::Open && me.at.beside().contains(&DOORS[d].at),
        Act::Use(job) => job.machine(g, id).is_some() && job_open(g, job),
        Act::Mend(Mend::Leak(r)) => {
            g.places[r].breach > 0 && me.at.touches(ROOMS[r].leak) && g.room_of(id) == r
        }
        // There is nothing to be done for the lure once it has been bitten.
        Act::Mend(Mend::Machine(m)) => {
            m != Machine::Lure && g.machines[m.index()] != Wear::Working && m.in_reach(me.at)
        }
        Act::Mend(Mend::Person(t)) => {
            let p = &g.people[t];
            !p.dead
                && p.health < Health::Fine
                && me.at.touches(p.at)
                && (t != id || g.role(id).heals)
                // Nobody bandages the person they are fighting, until that
                // person has stopped fighting.
                && (p.side == me.side || p.health == Health::Down)
        }
        Act::Order(t, demand) => {
            me.side == Side::Hijackers
                && odds::cornered(g, t)
                && g.people[t].at.deck == me.at.deck
                && (g.room_of(t) == g.room_of(id) || g.sees(me.at, g.people[t].at))
                && demands(g, t).contains(&demand)
        }
    }
}

/// Whether there is any point in a job.
fn job_open(g: &Game, job: Job) -> bool {
    match job {
        Job::Course => !g.steered && g.course < COURSE && g.runs(Machine::Engine),
        Job::Undo => g.course > 0 && g.course < COURSE,
        Job::Beacon => !g.called && !g.sent(),
        Job::Jam => g.beacon > 0 && !g.sent(),
        Job::Pump(r) => g.places[r].water > 0 && g.pump != Some((r, 2)) && pumps(g) > 0,
        Job::Lamp(r) => g.places[r].lamp != Lamp::Broken,
        Job::Lure => g.lure == 0 && g.machines[Machine::Lure.index()] != Wear::Broken,
    }
}

/// How many pumps still turn.
#[must_use]
pub fn pumps(g: &Game) -> u8 {
    [Machine::PortPump, Machine::StarPump]
        .into_iter()
        .map(|m| u8::from(g.runs(m)))
        .sum()
}

/// Whether a shot from here could hit this.
fn can_hit(g: &Game, id: Id, mark: Mark) -> bool {
    let from = g.people[id].at;
    match mark {
        Mark::Person(t) => {
            t != id
                && g.up(t)
                && g.people[t].side != g.people[id].side
                && g.sees(from, g.people[t].at)
        }
        Mark::Tile(t) => t != from && deck::walkable(t) && g.sees(from, t),
        Mark::Lamp(r) => {
            g.places[r].lamp == Lamp::On
                && from.deck == ROOMS[r].deck
                && (room_near(from) == r || g.sees(from, lamp_tile(r)))
        }
        Mark::Machine(m) => {
            let sight = |t: &Tile| {
                // A machine is itself tall, so look at the floor beside it.
                t.beside()
                    .into_iter()
                    .any(|n| deck::walkable(n) && g.sees(from, n))
            };
            g.machines[m.index()] != Wear::Broken
                && m.in_room(room_near(from))
                && m.tiles().iter().any(sight)
        }
    }
}

/// The nearest free tile beside another, if a walk gets there. Standing
/// beside it already counts.
#[must_use]
pub fn beside(g: &Game, id: Id, at: Tile) -> Option<Tile> {
    let me = &g.people[id];
    if me.at.beside().contains(&at) {
        return Some(me.at);
    }
    if me.held.is_some() {
        return None;
    }
    g.walks(id)
        .into_iter()
        .map(|w| w.0)
        .find(|t| t.beside().contains(&at) && *t != at)
}

/// What a missed shot hits instead: whoever is further along the line, or a
/// machine near it, or the hull.
#[must_use]
pub fn stray(g: &Game, id: Id, mark: Mark) -> Stray {
    let from = g.people[id].at;
    let (at, room) = mark.place(g);
    let run = |d: i8, along: i8| {
        let slope = f32::from(d) / f32::from(along.max(1));
        (slope * 8.0).round() as i8
    };
    let (dx, dy) = (at.x - from.x, at.y - from.y);
    let long = dx.abs().max(dy.abs());
    let far = Tile {
        deck: at.deck,
        x: at.x + run(dx, long),
        y: at.y + run(dy, long),
    };
    let mut past = Vec::new();
    for t in deck::line(at, far) {
        if deck::ground(t) == Ground::Wall {
            break;
        }
        past.push(t);
        if deck::ground(t) == Ground::Tall {
            break;
        }
    }
    let target = match mark {
        Mark::Person(p) => Some(p),
        _ => None,
    };
    let hit = deck::line(from, at)
        .into_iter()
        .chain([at])
        .chain(past.iter().copied())
        .filter_map(|t| g.on(t))
        .find(|&p| p != id && Some(p) != target);
    if let Some(p) = hit {
        return Stray::Person(p);
    }
    let near = |m: &Machine| {
        g.machines[m.index()] != Wear::Broken
            && mark != Mark::Machine(*m)
            && m.tiles()
                .iter()
                .any(|t| past.iter().chain([&at]).any(|p| p.apart(*t) <= 1))
    };
    MACHINES
        .into_iter()
        .find(near)
        .map_or(Stray::Hull(room), Stray::Machine)
}

/// Everything a crew member could be told to do, most pointed first.
#[must_use]
pub fn demands(g: &Game, who: Id) -> Vec<Demand> {
    let room = g.room_of(who);
    let mut out = vec![Demand::StepAway];
    let computer = g.at_computer(who);
    if computer == Some(Machine::Radio) && job_open(g, Job::Jam) {
        out.push(Demand::StopBeacon);
    }
    if computer.is_some() && job_open(g, Job::Course) {
        out.push(Demand::SetCourse);
    }
    let wet = g
        .leaks()
        .filter(|&r| ROOMS[r].deck == ROOMS[room].deck)
        .min_by_key(|&r| (r != room, r));
    if let Some(r) = wet {
        out.push(Demand::Help(Mend::Leak(r)));
    }
    let fallen = (0..g.people.len()).find(|&p| {
        p != who && !g.people[p].dead && g.people[p].health == Health::Down && g.room_of(p) == room
    });
    if let Some(p) = fallen {
        out.push(Demand::Help(Mend::Person(p)));
    }
    for d in deck::doors_of(room).filter(|&d| g.on(DOORS[d].at).is_none()) {
        match g.hatches[d] {
            Hatch::Locked => out.push(Demand::Open(d)),
            Hatch::Open => out.push(Demand::Lock(d)),
            Hatch::Sealed => {}
        }
    }
    let next = deck::doors_of(room)
        .filter(|&d| g.hatches[d] != Hatch::Sealed)
        .map(|d| DOORS[d].beyond(room))
        .chain(deck::below(room))
        .max_by_key(|&r| (g.places[room].water > g.places[r].water, r));
    if let Some(r) = next {
        out.push(Demand::GoTo(r));
    }
    out
}

/// Everything somebody could do now, walking and waiting on a tile aside.
#[must_use]
pub fn offers(g: &Game, id: Id) -> Vec<Act> {
    let mut all: Vec<Act> = Vec::new();
    for p in 0..g.people.len() {
        all.push(Act::Engage(Mark::Person(p)));
        all.push(Act::Shoot(Mark::Person(p)));
        all.push(Act::Mend(Mend::Person(p)));
        if odds::cornered(g, p) {
            all.extend(demands(g, p).into_iter().map(|d| Act::Order(p, d)));
        }
    }
    for r in 0..ROOMS.len() {
        all.push(Act::Shoot(Mark::Lamp(r)));
        all.push(Act::Mend(Mend::Leak(r)));
        all.push(Act::Use(Job::Pump(r)));
        all.push(Act::Use(Job::Lamp(r)));
    }
    for m in MACHINES {
        all.push(Act::Shoot(Mark::Machine(m)));
        all.push(Act::Mend(Mend::Machine(m)));
    }
    all.extend((0..DOORS.len()).map(Act::Breach));
    let jobs: &[Job] = match g.people[id].side {
        Side::Hijackers => &[Job::Course, Job::Jam, Job::Lure],
        Side::Crew => &[Job::Beacon, Job::Undo],
    };
    all.extend(jobs.iter().map(|&j| Act::Use(j)));
    all.push(Act::Focus);
    all.retain(|a| valid(g, id, a));
    all
}

/// Do it. `won` is how the roll came out; things without a roll are always
/// won. Walking and being ordered about are [`crate::round`]'s, since they
/// take more than one person.
pub fn perform(g: &mut Game, id: Id, act: &Act, won: bool) -> Outcome {
    let crew = g.people[id].side == Side::Crew;
    if !matches!(act, Act::Focus | Act::Busy | Act::Walk(_)) {
        g.people[id].focus = 0;
    }
    match *act {
        Act::Focus => {
            g.people[id].focus = 20;
            g.people[id].braced = true;
            Outcome::Focused
        }
        Act::Busy | Act::Walk(_) => Outcome::Busy,
        Act::Order(who, _) => {
            if won {
                Outcome::Obeyed(who)
            } else {
                g.people[who].bluffs += 1;
                Outcome::Refused(who)
            }
        }
        Act::Engage(mark) => {
            let (at, _) = mark.place(g);
            let side = g.people[id].side;
            let target = match mark {
                Mark::Person(p) => Some(p),
                _ => g.on(at).filter(|&p| g.people[p].side != side && g.up(p)),
            };
            if let Some(spot) = beside(g, id, at) {
                g.people[id].at = spot;
            }
            match target {
                None => {
                    g.people[id].guards = Some(at);
                    Outcome::Waiting(at)
                }
                Some(t) if won => {
                    if g.people[id].held == Some(t) {
                        g.people[id].held = None;
                    }
                    // Somebody already held has nowhere to go but down.
                    let beaten = g.people[t].held.is_some_and(|h| h != id);
                    g.people[t].held = Some(id);
                    if beaten {
                        g.hurt(t, Some(id));
                        return Outcome::Beaten(t);
                    }
                    Outcome::Pinned(t)
                }
                Some(t) if crew => {
                    g.people[id].dazed = 1;
                    Outcome::Slipped(t)
                }
                Some(t) => {
                    g.people[id].held = Some(t);
                    Outcome::Caught(t)
                }
            }
        }
        Act::Shoot(mark) => {
            g.heard(id);
            shoot(g, id, mark, won)
        }
        Act::Breach(d) => {
            let sealed = g.hatches[d] == Hatch::Sealed;
            g.hatches[d] = Hatch::Open;
            if won {
                return Outcome::Opened(d);
            }
            g.heard(id);
            if sealed {
                let room = g.room_of(id);
                hole(g, room, 1);
                Outcome::OpenedLeaking(d)
            } else {
                Outcome::OpenedLoud(d)
            }
        }
        Act::Use(job) => {
            work(g, job, won);
            if won {
                Outcome::Done(job)
            } else {
                g.heard(id);
                Outcome::Half(job)
            }
        }
        Act::Mend(mend) => put_right(g, id, mend, won),
    }
}

/// Let water in.
pub fn hole(g: &mut Game, room: RoomId, halves: u8) {
    let p = &mut g.places[room];
    p.breach = (p.breach + halves).min(4);
}

fn shoot(g: &mut Game, id: Id, mark: Mark, won: bool) -> Outcome {
    let wreck = |g: &mut Game, m: Machine| {
        g.machines[m.index()] = Wear::Broken;
        if m == Machine::Lure {
            g.lure = 0;
        }
    };
    if won {
        let person = match mark {
            Mark::Person(p) => Some(p),
            Mark::Tile(t) => g.on(t),
            _ => None,
        };
        match (mark, person) {
            (_, Some(p)) => {
                return if g.hurt(p, Some(id)) {
                    Outcome::Killed(p)
                } else {
                    Outcome::Hit(p)
                };
            }
            (Mark::Lamp(r), _) => {
                g.places[r].lamp = Lamp::Broken;
                return Outcome::Dark(r);
            }
            (Mark::Machine(m), _) => {
                wreck(g, m);
                return Outcome::Wrecked(m);
            }
            // Nobody on that tile after all: it has to hit something.
            _ => {}
        }
    }
    match stray(g, id, mark) {
        Stray::Person(p) => {
            if g.hurt(p, Some(id)) {
                Outcome::StrayKilled(p)
            } else {
                Outcome::Stray(p)
            }
        }
        Stray::Machine(m) => {
            wreck(g, m);
            Outcome::StrayWreck(m)
        }
        Stray::Hull(r) => {
            hole(g, r, 1);
            Outcome::Holed(r)
        }
    }
}

fn work(g: &mut Game, job: Job, won: bool) {
    let step = if won { 2 } else { 1 };
    match job {
        Job::Course => {
            g.course = (g.course + step).min(COURSE);
            g.steered = true;
        }
        Job::Undo => g.course = g.course.saturating_sub(step),
        Job::Beacon => {
            g.beacon = (g.beacon + step).min(BEACON);
            g.called = true;
        }
        Job::Jam => g.beacon = g.beacon.saturating_sub(step),
        // Half and half again is the whole of it.
        Job::Pump(r) => {
            let running = g.pump == Some((r, 1));
            g.pump = Some((r, if running { 2 } else { step }));
        }
        // A lamp has no half way. Fumbling it only tells everybody.
        Job::Lamp(r) => {
            g.places[r].lamp = if g.places[r].lamp == Lamp::On {
                Lamp::Off
            } else {
                Lamp::On
            };
        }
        // It lights whatever happens. Fumbled, there is less of it to eat.
        Job::Lure => g.lure = if won { FEAST } else { SNACK },
    }
}

fn put_right(g: &mut Game, id: Id, mend: Mend, won: bool) -> Outcome {
    let hijacker = g.people[id].side == Side::Hijackers;
    match mend {
        Mend::Leak(r) => {
            // Half and half again is the whole of it.
            if won || g.places[r].slowed {
                g.places[r].breach = 0;
                g.places[r].slowed = false;
                let watched = g.standing(Side::Crew).any(|c| g.room_of(c) == r);
                g.trusted |= hijacker && watched;
                Outcome::Patched(r)
            } else {
                g.places[r].slowed = true;
                Outcome::Slowed(r)
            }
        }
        Mend::Machine(m) => {
            let wear = &mut g.machines[m.index()];
            // Damaged is the worst a second try can find it, so the second
            // try always finishes the job.
            if won || *wear == Wear::Damaged {
                *wear = Wear::Working;
                Outcome::Fixed(m)
            } else {
                *wear = Wear::Damaged;
                Outcome::Nursed(m)
            }
        }
        Mend::Person(t) => {
            g.trusted |= hijacker && g.people[t].side == Side::Crew;
            let p = &mut g.people[t];
            p.stable = true;
            if won {
                p.health = if p.health == Health::Down {
                    Health::Hurt
                } else {
                    Health::Fine
                };
                Outcome::Treated(t)
            } else {
                Outcome::Bandaged(t)
            }
        }
    }
}

/// The ship as it would be if these plans went the way everybody hopes,
/// after `beats` of their two actions. It is what a second action is
/// planned against, and what the hologram shows.
#[must_use]
pub fn foresee(g: &Game, plans: &[(Id, &Plan)], beats: usize) -> Game {
    let mut g = g.clone();
    for beat in 0..beats {
        for &(id, plan) in plans {
            for turn in plan.turns.iter().filter(|t| t.beat == beat) {
                if g.can_turn(id, turn.door) {
                    flip(&mut g, turn.door);
                }
            }
        }
        let mut now: Vec<(Id, Act)> = plans
            .iter()
            .filter_map(|&(id, p)| p.acts[beat].as_ref().map(|a| (id, a.act)))
            .collect();
        now.sort_by_key(|(id, a)| (step_of(a), *id));
        for (id, act) in now {
            match act {
                Act::Walk(t) => {
                    if g.on(t).is_none() {
                        g.people[id].at = t;
                    }
                }
                Act::Order(_, Demand::Open(d)) => g.hatches[d] = Hatch::Open,
                Act::Order(_, Demand::Lock(d)) => g.hatches[d] = Hatch::Locked,
                _ if valid(&g, id, &act) => {
                    perform(&mut g, id, &act, true);
                }
                _ => {}
            }
        }
    }
    g
}

/// Which step of a beat an action belongs to.
#[must_use]
pub const fn step_of(act: &Act) -> u8 {
    match act {
        Act::Engage(_) => 0,
        Act::Order(..) => 1,
        Act::Walk(_) => 3,
        _ => 2,
    }
}

/// Lock an open hatch, or unlock a locked one.
pub fn flip(g: &mut Game, door: DoorId) {
    g.hatches[door] = match g.hatches[door] {
        Hatch::Open => Hatch::Locked,
        Hatch::Locked => Hatch::Open,
        Hatch::Sealed => Hatch::Sealed,
    };
}
