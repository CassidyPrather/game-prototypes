//! The rules' picture of the ship, as something the printer can draw.

use macroquad::color::Color;
use macroquad::math::{Vec3, vec3};
use wnrpg_heist::deck::{COMMAND, COMMS, ENGINE_LOW, ENGINE_TOP, ROOMS, WEAPONS};
use wnrpg_heist::game::{Lamp, ROLES, Wear};
use wnrpg_heist::{Game, Hatch, Health, Id, Machine, Side};

use super::camera::ground;
use super::cast::{Clip, Drawings, Look};
use super::palette::Palette;
use super::printer::{Figure, Leaf, PLACES, Scene, Sight};

/// How high a level of water stands, in metres: ankles, waist, over the head.
const DEPTHS: [f32; 7] = [0.0, 0.1, 0.22, 0.55, 0.95, 1.5, 2.1];

/// How deep some halves of a level are.
#[must_use]
pub fn depth(halves: u8) -> f32 {
    DEPTHS[usize::from(halves).min(DEPTHS.len() - 1)]
}

/// Somebody, posed.
#[derive(Clone, Debug)]
pub struct Pose {
    pub who: Id,
    pub at: Vec3,
    pub face: f32,
    pub clip: Clip,
    pub frame: usize,
    pub ghost: bool,
    /// How many times life size, on a cover.
    pub grow: f32,
}

/// The ship as the rules have it. `dread` is how far the thing outside has
/// got its shadow over the room it is going for, 0 to 1.
#[must_use]
pub fn scene(g: &Game, dread: f32) -> Scene {
    let mut s = Scene {
        hatches: g.hatches.map(|h| match h {
            Hatch::Open => Leaf::Open,
            Hatch::Locked => Leaf::Locked,
            Hatch::Sealed => Leaf::Sealed,
        }),
        lamps: [0.0; PLACES],
        lantern: g.machines[Machine::Lure.index()] != Wear::Broken,
        glow: [false; PLACES],
        water: [0.0; PLACES],
        spots: [(Vec3::ZERO, 0.0); 4],
        flat: false,
    };
    for r in 0..ROOMS.len() {
        let place = &g.places[r];
        let shadow = if g.omen == Some(r) && !g.lured() {
            0.75 * dread
        } else {
            0.0
        };
        s.lamps[r + 1] = match place.lamp {
            Lamp::On => 1.0 - shadow,
            Lamp::Off | Lamp::Broken => 0.0,
        };
        s.glow[r + 1] = true;
        s.water[r + 1] = depth(place.water);
    }
    // Two rooms share the engine's lamp, so either being dark is a half.
    let engine = f32::midpoint(s.lamps[ENGINE_TOP + 1], s.lamps[ENGINE_LOW + 1]);
    s.lamps[ENGINE_TOP + 1] = engine;
    s.lamps[ENGINE_LOW + 1] = engine;
    let alive = |m: Machine| g.machines[m.index()] != Wear::Broken && g.places[m.room()].water < 4;
    s.lamps[0] = if g.lured() { 1.0 } else { 0.0 };
    s.glow[WEAPONS + 1] = g.lured();
    s.glow[COMMAND + 1] = alive(Machine::Helm);
    s.glow[COMMS + 1] = alive(Machine::Radio);
    let light = |on: bool, at: Vec3, k: f32| (at, if on { k } else { 0.0 });
    s.spots = [
        light(s.glow[COMMAND + 1], vec3(9.5, 8.0, 4.5), 0.55),
        light(s.glow[COMMS + 1], vec3(15.1, 1.5, 4.5), 0.6),
        light(true, vec3(14.2, 2.2, 1.6), 0.35),
        (Vec3::ZERO, 0.0),
    ];
    s
}

/// What everybody is doing when nothing is happening to them.
#[must_use]
pub fn resting(g: &Game) -> Vec<Pose> {
    (0..g.people.len())
        .filter(|&p| !g.people[p].dead)
        .map(|who| {
            let p = &g.people[who];
            let (clip, face) = if p.health == Health::Down {
                (Clip::Down, -60.0)
            } else if p.held.is_some() {
                (Clip::Stagger, toward(g, who, p.held))
            } else if let Some(m) = g.at_computer(who) {
                let t = ground(m.tiles()[0]) - ground(p.at);
                (Clip::Use, t.y.atan2(t.x).to_degrees())
            } else if p.braced {
                (Clip::Brace, toward(g, who, nearest(g, who)))
            } else {
                (Clip::Idle, toward(g, who, nearest(g, who)))
            };
            Pose {
                who,
                at: ground(p.at),
                face,
                clip,
                frame: 0,
                ghost: false,
                grow: 1.0,
            }
        })
        .collect()
}

/// The face somebody has on, from how things are going for them.
#[must_use]
pub fn look(g: &Game, who: Id) -> Look {
    let p = &g.people[who];
    if p.dead {
        Look::Shut
    } else if p.health == Health::Down {
        Look::Hurt
    } else if p.held.is_some() {
        Look::Wide
    } else if p.braced {
        Look::Grit
    } else {
        Look::Calm
    }
}

/// Whoever somebody would be watching: the nearest person on the other side
/// who they can see.
fn nearest(g: &Game, who: Id) -> Option<Id> {
    let at = g.people[who].at;
    let side = g.people[who].side;
    (0..g.people.len())
        .filter(|&o| g.up(o) && g.people[o].side != side && g.sees(at, g.people[o].at))
        .min_by_key(|&o| (g.people[o].at.apart(at), o))
}

fn toward(g: &Game, who: Id, other: Option<Id>) -> f32 {
    other.map_or_else(
        // Nobody in particular: into the middle of the room.
        || {
            let room = g.room_of(who);
            let d = ground(ROOMS[room].middle()) - ground(g.people[who].at);
            if d.length() < 1.0 {
                -60.0
            } else {
                d.y.atan2(d.x).to_degrees()
            }
        },
        |o| facing(ground(g.people[who].at), ground(g.people[o].at)),
    )
}

/// The way from one place to another, in degrees.
#[must_use]
pub fn facing(from: Vec3, to: Vec3) -> f32 {
    (to.y - from.y).atan2(to.x - from.x).to_degrees()
}

/// The colour of somebody's side.
#[must_use]
pub const fn side_of(p: &Palette, side: Side) -> Color {
    match side {
        Side::Hijackers => p.hijackers,
        Side::Crew => p.crew,
    }
}

/// Poses, as drawings off the sheets seen from `eye`.
#[must_use]
pub fn figures(
    g: &Game,
    poses: &[Pose],
    drawings: &[Drawings],
    palette: &Palette,
    eye: Vec3,
) -> Vec<Figure> {
    poses
        .iter()
        .filter_map(|p| {
            // Faces come after everybody, and covers after faces.
            let sheet = match p.clip {
                Clip::Bust(_) => p.who + ROLES.len(),
                Clip::Cover => p.who + ROLES.len() * 2,
                _ => p.who,
            };
            let d = drawings.get(sheet)?;
            let (cell, mirrored) = d.cell(p.clip, p.frame, p.face, p.at, eye);
            debug_assert!(p.who < ROLES.len());
            Some(Figure {
                sheet,
                at: p.at,
                cell,
                mirrored,
                side: side_of(palette, g.people[p.who].side),
                sight: if p.ghost {
                    Sight::Ghost
                } else {
                    Sight::Through
                },
                shade: if g.dark(g.room_of(p.who)) { 0.22 } else { 0.0 },
                grow: p.grow,
            })
        })
        .collect()
}
