//! Everything drawn over the world rather than in it: plans, intentions,
//! forecasts, hazards, the actions on offer, and passing effects.
//!
//! The visual grammar, kept consistent so it can be learned once:
//!
//! - **Your plans** are dotted lines in a crew member's colour, with a
//!   numbered pip for the tick each step lands on.
//! - **Intentions** (moths, scrappers) are dashed arrows in their colour,
//!   numbered the same way: one round out, and only when telegraphs say so.
//! - **Forecasts** (tram, briar, fire) are drawn *on the ground*, as the
//!   physics they are: the stretch of rail the tram will cover, buds, flame
//!   outlines. Solid for this round, hollow or faint for the next.
//! - **Where you can walk** is a wash of the walker's colour with a line
//!   round it.
//! - **Hazards** are a red diamond with a bang, pulsing. A step into the
//!   dark is a yellow one with a question mark: not danger, but a guess. So
//!   is an action whose target will have gone by then.
//! - **Who will be where**: a solid figure is where someone stands, or will
//!   once they have done as planned; a faint one is somewhere they are only
//!   leaving, or have yet to reach. An icon with a number on it waits for
//!   that tick.

use std::collections::BTreeSet;

use macroquad::color::Color;
use macroquad::math::{Vec2, vec2};
use macroquad::shapes::draw_circle_lines;
use wnrpg_core::Hex;
use wnrpg_core::plan::{Plan, Step};
use wnrpg_lantern::action::Action;
use wnrpg_lantern::brain::TramStep;
use wnrpg_lantern::map::Board;
use wnrpg_lantern::token::Mood;

use super::art::{self, icon, ink};
use super::choices::Choice;
use super::stage::{Fx, FxKind};
use crate::kit::chrome::{hex_pip, sparkle};
use crate::kit::iso::IsoCamera;
use crate::kit::palette::{
    BANANA, DANGER, FIRE, ICE, INK, LAMPLIGHT, LEAF, MAGENTA, NIGHT, TRAM, alpha, mix,
};
use crate::kit::pixel::{Sprites, dotted, fill, line, outline};
use crate::kit::text::{Align, Text};

fn ground(cam: &IsoCamera, board: &Board, h: Hex) -> Vec2 {
    cam.cell(h, f32::from(board.at(h).height))
}

/// The icon for an action.
#[must_use]
pub const fn action_icon(a: Action) -> crate::kit::pixel::Rows {
    match a {
        Action::Shove(_) => icon::SHOVE,
        Action::Watch => icon::WATCH,
        Action::Heave(_) => icon::HEAVE,
        Action::Light(_) => icon::LIGHT,
        Action::Burn(_) => icon::BURN,
        Action::Clear(_) | Action::Cut(_) => icon::CLEAR,
        Action::Lift(_) | Action::Grab(_) => icon::LIFT,
        Action::Drop(_) | Action::Stash(_) => icon::DROP,
        Action::Give(_) => icon::GIVE,
        Action::Rally(_) => icon::RALLY,
        Action::Throw | Action::Signal(_) => icon::SWITCH,
        Action::Whistle => icon::WHISTLE,
        Action::Load(_) => icon::LOAD,
        Action::Ring(_) => icon::BELL,
        Action::Look => icon::EYE,
        Action::Nibble(_) => icon::BITE,
    }
}

/// An icon's colour.
#[must_use]
pub const fn action_colour(a: Action) -> Color {
    match a {
        Action::Light(_) | Action::Burn(_) => crate::kit::palette::ORANGE,
        Action::Load(_) | Action::Ring(_) => BANANA,
        Action::Clear(_) | Action::Cut(_) => LEAF,
        Action::Give(_) | Action::Rally(_) => crate::kit::palette::CYAN,
        Action::Nibble(_) => crate::kit::palette::PINK,
        Action::Shove(_) | Action::Heave(_) | Action::Grab(_) => MAGENTA,
        _ => ICE,
    }
}

/// The icon and colour for a choice on a menu or over a cell.
#[must_use]
pub const fn choice_icon(c: Choice) -> (crate::kit::pixel::Rows, Color) {
    match c {
        Choice::Act(a) | Choice::Later(a, _) | Choice::Spent(a) => {
            (action_icon(a), action_colour(a))
        }
        Choice::Select(_, kind) => (icon::STAR, art::crew_colour(super::world::crew_index(kind))),
        Choice::SetDown => (icon::DROP, BANANA),
        Choice::Walk => (icon::STEP, ICE),
        Choice::Wait => (icon::WAIT, ICE),
    }
}

/// A crate where one is about to be set down.
pub fn crate_ghost(sprites: &Sprites, foot: Vec2) {
    sprites.draw(
        art::CRATE,
        1,
        |c| ink(c, ICE),
        foot + vec2(0.0, 2.0),
        Color::new(1.0, 1.0, 1.0, 0.75),
        false,
    );
}

/// Draw a small icon centred on a point, on a dark backing.
pub fn badge(
    sprites: &Sprites,
    rows: crate::kit::pixel::Rows,
    at: Vec2,
    colour: Color,
    backing: bool,
) {
    if backing {
        let pts: Vec<Vec2> = (0..6)
            .map(|i| {
                let a = std::f32::consts::FRAC_PI_3 * i as f32;
                at + vec2(a.cos() * 6.5, a.sin() * 6.5)
            })
            .collect();
        fill(&pts, alpha(INK, 0.9));
        outline(&pts, alpha(colour, 0.9));
    }
    let id = 2000
        + (colour.r * 255.0) as u64 * 65536
        + (colour.g * 255.0) as u64 * 256
        + (colour.b * 255.0) as u64;
    sprites.draw(
        rows,
        id,
        |c| ink(c, colour),
        at + vec2(0.0, 4.0),
        crate::kit::pixel::PLAIN,
        false,
    );
}

/// An icon at a whole multiple of its size, centred on a point.
pub fn badge_scaled(
    sprites: &Sprites,
    rows: crate::kit::pixel::Rows,
    at: Vec2,
    colour: Color,
    scale: u8,
) {
    let id = 2000
        + (colour.r * 255.0) as u64 * 65536
        + (colour.g * 255.0) as u64 * 256
        + (colour.b * 255.0) as u64;
    let k = f32::from(scale.max(1));
    sprites.draw_scaled(
        rows,
        id,
        |c| ink(c, colour),
        at + vec2(0.0, (3.5 * k).ceil()),
        crate::kit::pixel::PLAIN,
        false,
        scale,
    );
}

/// Corner brackets around a cell: the cursor.
pub fn cursor(cam: &IsoCamera, board: &Board, h: Hex, colour: Color, clock: f32) {
    let c = cam.corners(
        h,
        f32::from(board.at(h).height),
        -0.05 - 0.05 * (clock * 5.0).sin().abs(),
    );
    for i in 0..6 {
        let (a, b) = (c[i], c[(i + 1) % 6]);
        line(a, a.lerp(b, 0.3), colour);
        line(b, b.lerp(a, 0.3), colour);
    }
}

/// The line round the cells that can be walked to. The wash inside it is
/// the ground's: see [`super::world::Scene::wash`].
pub fn reachable(cam: &IsoCamera, board: &Board, cells: &BTreeSet<Hex>, colour: Color) {
    for &h in cells {
        let top = cam.corners(h, f32::from(board.at(h).height), 0.0);
        for i in 0..6 {
            if !cells.contains(&h.step(super::world::edge_dir(i))) {
                line(top[i], top[(i + 1) % 6], alpha(colour, 0.85));
            }
        }
    }
}

/// The line a switch is set to send the tram down, lit along its rails to
/// the end.
pub fn spur(cam: &IsoCamera, board: &Board, from: Hex, cells: &[Hex], clock: f32) {
    let mut prev = ground(cam, board, from);
    for h in cells {
        let p = ground(cam, board, *h);
        for off in [0.0, 1.0] {
            let o = vec2(0.0, off);
            dotted(
                prev + o,
                p + o,
                4.0,
                3.0,
                -clock * 14.0,
                crate::kit::palette::CYAN,
            );
        }
        prev = p;
    }
}

/// A hand pointing at `tip`, tapping.
pub fn hand(sprites: &Sprites, tip: Vec2, clock: f32) {
    let tap = (clock * 4.0).sin().abs() * 4.0;
    sprites.draw(
        art::HAND,
        4,
        |c| ink(c, ICE),
        tip + vec2(5.0 + tap * 0.6, 12.0 + tap),
        crate::kit::pixel::PLAIN,
        false,
    );
}

/// A cell lit up and beaten out from, so that it is the one thing on the
/// map to look at.
pub fn spotlight(cam: &IsoCamera, board: &Board, h: Hex, colour: Color, clock: f32) {
    let height = f32::from(board.at(h).height);
    fill(&cam.corners(h, height, 0.0), alpha(colour, 0.3));
    outline(&cam.corners(h, height, 0.0), colour);
    let k = (clock * 1.1).fract();
    outline(
        &cam.corners(h, height, -0.1 - k * 0.8),
        alpha(colour, colour.a * (1.0 - k)),
    );
}

/// A plan as a trail: dotted (yours) or dashed (theirs), tick pips, and
/// the action's icon where it lands.
#[allow(clippy::too_many_arguments)]
pub fn trail(
    cam: &IsoCamera,
    board: &Board,
    sprites: &Sprites,
    text: &Text,
    start: Hex,
    plan: &Plan<Action>,
    colour: Color,
    theirs: bool,
    from_tick: u8,
    clock: f32,
) {
    let mut at = start;
    let mut prev = ground(cam, board, start);
    for (i, step) in plan.steps.iter().enumerate() {
        let tick = i as u8;
        match step {
            Step::Move(d) => {
                let next = at.step(*d);
                let p = ground(cam, board, next);
                if tick >= from_tick {
                    if theirs {
                        dotted(prev, p, 3.0, 2.0, clock * 6.0, alpha(colour, 0.85));
                        let dir = (p - prev).normalize_or_zero();
                        let side = vec2(-dir.y, dir.x);
                        let tip = p - dir * 3.0;
                        line(tip, tip - dir * 3.0 + side * 2.0, colour);
                        line(tip, tip - dir * 3.0 - side * 2.0, colour);
                    } else {
                        dotted(prev, p, 1.0, 1.0, clock * 4.0, alpha(colour, 0.95));
                        dotted(
                            prev + vec2(0.0, 1.0),
                            p + vec2(0.0, 1.0),
                            1.0,
                            1.0,
                            clock * 4.0,
                            alpha(INK, 0.6),
                        );
                    }
                    // A figure is drawn where our walks end, and may be
                    // anywhere along theirs: the number stands at its feet
                    // there, not over it.
                    let walks_on = plan.steps[i + 1..]
                        .iter()
                        .any(|s| matches!(s, Step::Move(_)));
                    let foot = if walks_on && !theirs { 0.0 } else { 9.0 };
                    pip(text, p + vec2(0.0, foot), tick, colour, theirs);
                }
                prev = p;
                at = next;
            }
            Step::Act(a) => {
                if tick >= from_tick {
                    let target = a.target(at);
                    let p = ground(cam, board, target) + vec2(0.0, -9.0);
                    let bob = (clock * 3.0).sin() * 1.0;
                    badge(
                        sprites,
                        action_icon(*a),
                        p + vec2(0.0, bob),
                        if theirs { colour } else { action_colour(*a) },
                        true,
                    );
                    text.put(
                        &format!("{}", tick + 1),
                        p + vec2(7.0, 1.0 + bob),
                        1,
                        colour,
                        Align::Left,
                    );
                }
            }
            Step::Wait => {
                if tick >= from_tick && !theirs {
                    let p = prev + vec2(5.0, -4.0);
                    badge(sprites, icon::WAIT, p, alpha(colour, 0.8), false);
                }
            }
        }
    }
}

fn pip(text: &Text, p: Vec2, tick: u8, colour: Color, theirs: bool) {
    hex_pip(p, 6.5, true, alpha(if theirs { NIGHT } else { INK }, 0.95));
    hex_pip(p, 6.5, false, colour);
    text.put(
        &format!("{}", tick + 1),
        p + vec2(1.0, 4.0),
        1,
        if theirs { colour } else { ICE },
        Align::Centre,
    );
}

/// The tram's way ahead, from `front` (where it stands, if seen).
///
/// This round's stretch of rail is lit, with arrowheads running
/// along it the way the tram will go, and a flag over each cell it stops
/// on says on which tick. The round after is only outlined.
pub fn tram_forecast(
    cam: &IsoCamera,
    board: &Board,
    text: &Text,
    front: Option<Hex>,
    steps: &[TramStep],
    clock: f32,
) {
    let c = mix(TRAM, ICE, 0.35);
    let mut from = front;
    for s in steps {
        let p = ground(cam, board, s.at);
        let height = f32::from(board.at(s.at).height);
        if s.halt {
            hazard(p + vec2(0.0, -4.0), clock);
            continue;
        }
        // A step that is the cell next along: arrowheads run down it. One
        // that is not is a tram changing ends.
        let before = from.filter(|f| f.distance(s.at) == 1);
        from = Some(s.at);
        if s.round > 0 {
            outline(&cam.corners(s.at, height, 0.25), alpha(TRAM, 0.5));
            continue;
        }
        outline(&cam.corners(s.at, height, 0.0), alpha(c, 0.9));
        if let Some(b) = before {
            let a = ground(cam, board, b);
            let dir = (p - a).normalize_or_zero();
            let side = vec2(-dir.y, dir.x);
            for k in 0..2 {
                // From the edge of the cell, clear of the tram itself.
                let t = (clock * 0.9 + k as f32 / 2.0).fract();
                let tip = a.lerp(p, 0.55 + 0.45 * t);
                for back in [0.0, 1.0] {
                    let tip = tip - dir * back;
                    line(tip, tip - dir * 4.0 + side * 3.5, c);
                    line(tip, tip - dir * 4.0 - side * 3.5, c);
                }
            }
        }
    }
    // The flags last, over everything.
    for s in steps.iter().filter(|s| s.round == 0 && !s.halt) {
        let p = ground(cam, board, s.at);
        crate::kit::pixel::rect(p.x, p.y - 17.0, 1.0, 17.0, ICE);
        crate::kit::pixel::rect(p.x - 5.0, p.y - 27.0, 11.0, 12.0, c);
        crate::kit::pixel::rect(p.x - 4.0, p.y - 26.0, 9.0, 10.0, INK);
        text.put(
            &format!("{}", s.tick + 1),
            p + vec2(1.0, -18.0),
            1,
            ICE,
            Align::Centre,
        );
    }
}

/// Buds where briar will grow: bright for this round, faint for the next.
pub fn briar_forecast(
    cam: &IsoCamera,
    board: &Board,
    sprites: &Sprites,
    buds: &[(Hex, u8)],
    clock: f32,
) {
    for (h, round) in buds {
        let p = ground(cam, board, *h);
        if *round == 0 {
            let a = 0.7 + 0.3 * (clock * 2.0 + h.q as f32).sin();
            sprites.draw(
                art::BUD,
                1,
                |c| ink(c, LEAF),
                p + vec2(0.0, 1.0),
                Color::new(1.0, 1.0, 1.0, a),
                false,
            );
        } else {
            crate::kit::pixel::dot(p, alpha(LEAF, 0.6));
        }
    }
}

/// Flame outlines where fire will spread.
pub fn fire_forecast(cam: &IsoCamera, board: &Board, cells: &[Hex], clock: f32) {
    for h in cells {
        let p = ground(cam, board, *h) + vec2(0.0, -2.0);
        let a = 0.5 + 0.4 * (clock * 6.0).sin();
        line(p + vec2(-3.0, 2.0), p + vec2(0.0, -4.0), alpha(FIRE, a));
        line(p + vec2(0.0, -4.0), p + vec2(3.0, 2.0), alpha(FIRE, a));
        line(p + vec2(-3.0, 2.0), p + vec2(3.0, 2.0), alpha(FIRE, a));
    }
}

fn diamond(p: Vec2, r: f32, colour: Color) {
    let pts = [
        p + vec2(0.0, -r),
        p + vec2(r, 0.0),
        p + vec2(0.0, r),
        p + vec2(-r, 0.0),
    ];
    fill(&pts, alpha(INK, 0.9));
    outline(&pts, colour);
}

/// The tick something waits for, tagged onto its icon.
pub fn tick_tag(text: &Text, p: Vec2, tick: u8, colour: Color) {
    crate::kit::pixel::rect(p.x - 4.0, p.y - 5.0, 9.0, 11.0, colour);
    crate::kit::pixel::rect(p.x - 3.0, p.y - 4.0, 7.0, 9.0, INK);
    let digit = format!("{}", tick + 1);
    text.put(&digit, p + vec2(1.0, 4.0), 1, ICE, Align::Centre);
}

/// A yellow diamond with a question mark: a step into the dark, which may
/// come to nothing.
pub fn guess(text: &Text, p: Vec2) {
    diamond(p, 7.0, BANANA);
    text.put("?", p + vec2(1.0, 4.0), 1, BANANA, Align::Centre);
}

/// A red diamond with a bang in it.
pub fn hazard(p: Vec2, clock: f32) {
    let r = 4.5 + (clock * 6.0).sin().abs();
    diamond(p, r, DANGER);
    crate::kit::pixel::rect(p.x, p.y - 2.0, 1.0, 3.0, DANGER);
    crate::kit::pixel::rect(p.x, p.y + 2.0, 1.0, 1.0, DANGER);
}

/// Passing effects.
pub fn effects(cam: &IsoCamera, sprites: &Sprites, text: &Text, fx: &[Fx], ledger_at: Vec2) {
    for f in fx {
        if f.age < 0.0 {
            continue;
        }
        let k = (f.age / f.life).clamp(0.0, 1.0);
        let p = cam.project(f.at.0, f.at.1, f.height);
        match &f.kind {
            FxKind::Impact { big } => {
                let r = if *big { 9.0 } else { 6.0 } * (0.4 + k);
                let c = alpha(mix(BANANA, ICE, k), 1.0 - k);
                for i in 0..8 {
                    let a = std::f32::consts::FRAC_PI_4 * i as f32 + 0.3;
                    let dir = vec2(a.cos(), a.sin() * 0.7);
                    line(
                        p + dir * r * 0.4 + vec2(0.0, -5.0),
                        p + dir * r + vec2(0.0, -5.0),
                        c,
                    );
                }
                sparkle(
                    p + vec2(0.0, -5.0),
                    3.0 * (1.0 - k) + 1.0,
                    alpha(ICE, 1.0 - k),
                );
            }
            FxKind::Damage => {
                let q = p + vec2(4.0, -16.0 - k * 10.0);
                text.put("-1", q, 1, alpha(DANGER, 1.0 - k * k), Align::Centre);
            }
            FxKind::Act(a, ok) => {
                let q = p + vec2(0.0, -24.0 - k * 4.0);
                let c = if *ok {
                    action_colour(*a)
                } else {
                    alpha(ICE, 0.5)
                };
                if k < 0.85 {
                    badge(sprites, action_icon(*a), q, alpha(c, 1.0 - k * 0.5), true);
                }
                if !ok {
                    line(q + vec2(-5.0, -5.0), q + vec2(5.0, 5.0), DANGER);
                }
            }
            FxKind::Puff => {
                for i in 0..5 {
                    let a = i as f32 * 1.3;
                    let q = p + vec2(a.cos() * k * 8.0, -16.0 - k * 6.0 + a.sin() * k * 3.0);
                    crate::kit::pixel::rect(q.x, q.y, 2.0, 2.0, alpha(ICE, 0.6 * (1.0 - k)));
                }
            }
            FxKind::Rings(c, question) => {
                for i in 0..3 {
                    let kk = (k * 1.5 - i as f32 * 0.25).clamp(0.0, 1.0);
                    if kk > 0.0 && kk < 1.0 {
                        draw_circle_lines(
                            p.x,
                            p.y - 4.0,
                            3.0 + kk * 18.0,
                            1.0,
                            alpha(*c, 1.0 - kk),
                        );
                    }
                }
                if *question {
                    badge(
                        sprites,
                        icon::HEAR,
                        p + vec2(0.0, -14.0),
                        alpha(*c, 1.0 - k),
                        false,
                    );
                }
            }
            FxKind::Shatter(c) => {
                for i in 0..10u32 {
                    let a = i as f32 * 2.4;
                    let q = p + vec2(a.cos() * (2.0 + k * 6.0), a.sin() * 2.0 + k * k * 14.0);
                    crate::kit::pixel::rect(q.x, q.y, 1.0, 1.0, alpha(*c, 1.0 - k));
                }
            }
            FxKind::Emote(m) => {
                let (rows, c) = match m {
                    Mood::Friendly => (icon::HEART, crate::kit::palette::CYAN),
                    Mood::Hostile => (icon::SPIKE, MAGENTA),
                    Mood::Wary => (icon::HEAR, crate::kit::palette::LAVENDER),
                };
                badge(
                    sprites,
                    rows,
                    p + vec2(0.0, -26.0 - k * 4.0),
                    alpha(c, 1.0 - k * k),
                    true,
                );
            }
            FxKind::Burst(c) => {
                for i in 0..12 {
                    let a = std::f32::consts::TAU * i as f32 / 12.0;
                    let q = p + vec2(a.cos() * k * 12.0, -6.0 + a.sin() * k * 7.0);
                    crate::kit::pixel::dot(q, alpha(*c, 1.0 - k));
                }
                sparkle(
                    p + vec2(0.0, -6.0),
                    4.0 * (1.0 - k),
                    alpha(LAMPLIGHT, 1.0 - k),
                );
            }
            FxKind::Leaves => {
                for i in 0..6 {
                    let a = i as f32 * 1.7;
                    let q = p + vec2(
                        a.cos() * k * 10.0,
                        -4.0 - k * 6.0 + (a * 3.0 + k * 9.0).sin() * 2.0,
                    );
                    crate::kit::pixel::rect(q.x, q.y, 2.0, 1.0, alpha(LEAF, 1.0 - k));
                }
            }
            FxKind::Star => {
                let q = p.lerp(ledger_at, k * k);
                sparkle(q, 3.0 + 2.0 * (1.0 - k), alpha(BANANA, 1.0 - k * 0.3));
            }
        }
    }
}
