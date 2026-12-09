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
//!   physics they are: rail pips, buds, flame outlines. Solid for this
//!   round, hollow or faint for the next.
//! - **Hazards** are a red diamond with a bang, pulsing.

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
        Action::Nibble(_) => icon::BITE,
    }
}

/// An icon's colour.
#[must_use]
pub const fn action_colour(a: Action) -> Color {
    match a {
        Action::Light(_) | Action::Burn(_) => crate::kit::palette::ORANGE,
        Action::Clear(_) | Action::Cut(_) => LEAF,
        Action::Give(_) | Action::Rally(_) => crate::kit::palette::CYAN,
        Action::Nibble(_) => crate::kit::palette::PINK,
        Action::Shove(_) | Action::Heave(_) | Action::Grab(_) => MAGENTA,
        _ => ICE,
    }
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

/// A faint fill on cells that can be walked to.
pub fn reachable(cam: &IsoCamera, board: &Board, cells: impl Iterator<Item = Hex>, colour: Color) {
    for h in cells {
        let c = ground(cam, board, h);
        crate::kit::pixel::rect(c.x, c.y, 1.0, 1.0, alpha(colour, 0.9));
        crate::kit::pixel::rect(c.x - 2.0, c.y, 1.0, 1.0, alpha(colour, 0.4));
        crate::kit::pixel::rect(c.x + 2.0, c.y, 1.0, 1.0, alpha(colour, 0.4));
    }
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
                    pip(text, p, tick, colour, theirs);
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
    hex_pip(p, 5.0, true, alpha(if theirs { NIGHT } else { INK }, 0.95));
    hex_pip(p, 5.0, false, colour);
    text.put(
        &format!("{}", tick + 1),
        p + vec2(1.0, 3.0),
        1,
        if theirs { colour } else { ICE },
        Align::Centre,
    );
}

/// The tram's next two rounds, on its rails.
pub fn tram_forecast(cam: &IsoCamera, board: &Board, text: &Text, steps: &[TramStep], clock: f32) {
    for (i, s) in steps.iter().enumerate() {
        let p = ground(cam, board, s.at);
        if s.halt {
            hazard(p + vec2(0.0, -4.0), clock);
            continue;
        }
        let pulse = 0.75 + 0.25 * ((clock * 4.0) - i as f32 * 0.6).sin();
        if s.round == 0 {
            let c = mix(TRAM, ICE, 0.2);
            hex_pip(p, 5.0, true, alpha(INK, 0.85));
            hex_pip(p, 5.0, false, alpha(c, pulse));
            text.put(
                &format!("{}", s.tick + 1),
                p + vec2(1.0, 3.0),
                1,
                c,
                Align::Centre,
            );
        } else {
            hex_pip(p, 3.0, false, alpha(TRAM, 0.45));
        }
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

/// A red diamond with a bang in it.
pub fn hazard(p: Vec2, clock: f32) {
    let r = 4.5 + (clock * 6.0).sin().abs();
    let pts = [
        p + vec2(0.0, -r),
        p + vec2(r, 0.0),
        p + vec2(0.0, r),
        p + vec2(-r, 0.0),
    ];
    fill(&pts, alpha(INK, 0.9));
    outline(&pts, DANGER);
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
