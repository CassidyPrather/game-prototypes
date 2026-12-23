//! The ship's own turn: water, then whatever is outside, then what is left
//! of everybody.

use crate::act::hole;
use crate::deck::{self, COMMAND, DOORS, ROOMS, RoomId, WEAPONS};
use crate::game::{COURSE, End, FULL, Game, Hatch, Health, Id, Lamp, Machine, ROLES, Side, Wear};
use crate::round::Kind;

/// The round the thing outside first takes an interest, unless the
/// voyage's opening says otherwise: its shadow is over a room while this
/// round is planned, and it strikes as the round ends.
pub const WAKES: u32 = 4;

/// Something that happened to the ship, with the ship on either side of it.
pub type Event = (Kind, RoomId, Option<Id>, Game, Game);

/// The ship takes its turn, and the round is over.
#[must_use]
pub fn turn(g: &mut Game) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::new();
    let before = g.clone();
    water(g);
    for r in 0..ROOMS.len() {
        let (was, now) = (before.places[r].water / 2, g.places[r].water / 2);
        if now > was {
            let kind = Kind::Flooded {
                room: r,
                level: now,
            };
            out.push((kind, r, None, before.clone(), g.clone()));
        }
    }
    drown(g, &mut out);
    if g.course >= COURSE {
        finish(g, End::Arrived, &mut out);
        return out;
    }
    outside(g, &mut out);
    if g.places[COMMAND].water >= FULL {
        finish(g, End::Sunk, &mut out);
        return out;
    }
    if g.standing(Side::Hijackers).next().is_none() {
        finish(g, End::Overrun, &mut out);
        return out;
    }
    grieve(g, &mut out);
    if g.standing(Side::Hijackers).next().is_none() {
        finish(g, End::Overrun, &mut out);
        return out;
    }
    for p in &mut g.people {
        p.held = None;
        p.braced = false;
        p.guards = None;
    }
    for p in &mut g.places {
        p.slowed = false;
    }
    g.steered = false;
    g.called = false;
    g.round += 1;
    g.look_around();
    out
}

fn finish(g: &mut Game, end: End, out: &mut Vec<Event>) {
    let before = g.clone();
    g.end = Some(end);
    out.push((Kind::Ended(end), COMMAND, None, before, g.clone()));
}

/// Water comes in, finds its level, falls through floors, and is pumped out.
pub fn water(g: &mut Game) {
    for p in &mut g.places {
        // A patch that did not take still holds half of it back.
        let flow = if p.slowed { p.breach / 2 } else { p.breach };
        p.water = (p.water + flow).min(FULL);
    }
    // Through open hatches, from the same picture for every one of them, so
    // that the order hatches are listed in makes no difference.
    let seen: Vec<i8> = g.places.iter().map(|p| p.water as i8).collect();
    let mut change = [0i8; ROOMS.len()];
    for (d, door) in DOORS.iter().enumerate() {
        let (a, b) = door.joins;
        if g.hatches[d] == Hatch::Open && seen[a].abs_diff(seen[b]) >= 2 {
            let way = (seen[b] - seen[a]).signum();
            change[a] += way;
            change[b] -= way;
        }
    }
    for (p, c) in g.places.iter_mut().zip(change) {
        p.water = (p.water as i8 + c).clamp(0, FULL as i8) as u8;
    }
    // Down the ladders and the stairs.
    for high in 0..ROOMS.len() {
        if let Some(low) = deck::below(high) {
            let falls = g.places[high].water.min(2).min(FULL - g.places[low].water);
            g.places[high].water -= falls;
            g.places[low].water += falls;
        }
    }
    if let Some((r, rate)) = g.pump {
        let rate = rate.min(crate::act::pumps(g));
        g.places[r].water = g.places[r].water.saturating_sub(rate);
        if g.places[r].water == 0 && g.places[r].breach == 0 {
            g.pump = None;
        }
    }
}

/// Whoever is under water.
fn drown(g: &mut Game, out: &mut Vec<Event>) {
    for id in 0..g.people.len() {
        if g.people[id].dead {
            continue;
        }
        let water = g.places[g.room_of(id)].water;
        let down = g.people[id].health == Health::Down;
        let under = if down {
            water >= 4 && !g.people[id].stable
        } else {
            water >= FULL
        };
        if !under {
            continue;
        }
        let before = g.clone();
        let room = g.room_of(id);
        let died = g.hurt(id, None);
        if died {
            g.let_go(id);
            mourn(g, id);
        }
        let kind = if died {
            Kind::Died(id)
        } else {
            Kind::Swept(id)
        };
        out.push((kind, room, Some(id), before, g.clone()));
    }
}

/// Something very large, taking an interest.
fn outside(g: &mut Game, out: &mut Vec<Event>) {
    if g.round >= g.wakes && g.lured() {
        // It goes for the light, takes the whole thing, and is busy with it.
        let before = g.clone();
        g.omen = None;
        g.fed = g.lure + 1;
        g.lure = 0;
        g.machines[Machine::Lure.index()] = Wear::Broken;
        out.push((Kind::Bitten, WEAPONS, None, before, g.clone()));
    } else if let Some(r) = g.omen.take() {
        let before = g.clone();
        g.strikes += 1;
        // It leans harder as it goes on, so that nobody can hold out for
        // ever.
        hole(g, r, 2 + (g.strikes / 4).min(2) as u8);
        let lamp = g.strikes % 2 == 0 && g.places[r].lamp != Lamp::Broken;
        if lamp {
            g.places[r].lamp = Lamp::Broken;
        }
        out.push((Kind::Struck { room: r, lamp }, r, None, before, g.clone()));
    }
    let before = g.clone();
    g.fed = g.fed.saturating_sub(1);
    if g.stirs() && g.fed == 0 && !g.lured() {
        let mut dice = g.dice(900);
        // It comes to the light, and to whoever is moving about in it. A
        // room goes in once, and again for each reason it has to look.
        let draw: Vec<RoomId> = (0..ROOMS.len())
            .filter(|&r| g.places[r].breach == 0)
            .flat_map(|r| {
                let people = (0..g.people.len())
                    .filter(|&p| g.up(p) && g.room_of(p) == r)
                    .count();
                let lit = !g.dark(r);
                std::iter::repeat_n(r, 1 + usize::from(lit) * (1 + 3 * people))
            })
            .collect();
        g.omen = dice.pick(&draw).copied();
        if let Some(r) = g.omen {
            out.push((Kind::Loomed(r), r, None, before, g.clone()));
        }
    }
}

/// A death among the crew. One hijacker is not going to be able to live
/// with it: whoever was nearest and did not cause it, or failing that
/// whoever heals people.
///
/// The player is told none of this until it has happened.
pub fn mourn(g: &mut Game, dead: Id) {
    if ROLES[dead].side != Side::Crew || g.grief > 0 {
        return;
    }
    let at = g.people[dead].at;
    let cause = g.people[dead].hurt_by;
    let near = |h: Id| {
        let p = g.people[h].at;
        u32::from(p.x.abs_diff(at.x))
            + u32::from(p.y.abs_diff(at.y))
            + u32::from(p.deck != at.deck) * 8
    };
    let who = g
        .standing(Side::Hijackers)
        .filter(|&h| Some(h) != cause)
        .min_by_key(|&h| (near(h), h))
        .or_else(|| g.standing(Side::Hijackers).find(|&h| g.role(h).heals))
        .or_else(|| g.standing(Side::Hijackers).next());
    if who.is_some() {
        g.grieving = who;
        g.grief = 1;
    }
}

/// First they lose a whole round to it. Then they change sides.
fn grieve(g: &mut Game, out: &mut Vec<Event>) {
    let Some(h) = g.grieving else { return };
    let before = g.clone();
    let room = g.room_of(h);
    if g.grief == 1 {
        g.grief = 2;
        g.people[h].dazed = 2;
        out.push((Kind::Mourned(h), room, Some(h), before, g.clone()));
    } else {
        g.grieving = None;
        g.people[h].side = Side::Crew;
        g.people[h].dazed = 0;
        g.known[h] = None;
        out.push((Kind::Defected(h), room, Some(h), before, g.clone()));
    }
}
