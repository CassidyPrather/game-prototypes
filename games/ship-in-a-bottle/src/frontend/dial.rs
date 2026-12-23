//! Odds, as a pressure gauge: the coloured part of the scale is the chance,
//! and the needle stops exactly on what was rolled.
//!
//! The same gauge is on the card before anybody commits, at rest, and in the
//! panel afterwards, moving. It never says anything the rules did not: where
//! the colour ends is the number, and which side of that the needle is on is
//! what happened.

use std::f32::consts::PI;

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};
use wnrpg_heist::round::Roll;
use wnrpg_heist::stakes::{Luck, Size};
use wnrpg_heist::words;

use super::kit::{self, Align, Face, Kit, blend, corners, inset};
use super::palette::PAPER;

/// Where on the half circle a number out of a hundred is.
fn way(v: f32) -> Vec2 {
    Vec2::from_angle(PI * (1.0 + v / 100.0))
}

/// The gauge's face, with nothing on it yet. `hub` is the middle of its flat
/// side.
fn face(k: &Kit, hub: Vec2, r: f32, total: f32, win: Color) {
    let ink = k.ink.ink;
    let edge = (r * 0.09).max(2.0 * k.u);
    let half = |r: f32, drop: f32| -> Vec<Vec2> {
        let round = (0..=32).map(|i| hub + way(i as f32 / 0.32) * r);
        round
            .chain([hub + vec2(r, drop), hub + vec2(-r, drop)])
            .collect()
    };
    kit::fill(&half(r + edge, r * 0.13 + edge), ink);
    kit::fill(&half(r, r * 0.13), PAPER);
    let rest = blend(k.ink.ground, ink, 0.16);
    let scale = (r * 0.6, r * 0.93);
    let mark = PI * (1.0 + total / 100.0);
    kit::band(hub, scale, (PI, mark), win);
    kit::band(hub, scale, (mark, PI * 2.0), rest);
    for n in 1..10 {
        let at = way(n as f32 * 10.0);
        let long = if n == 5 { 0.74 } else { 0.83 };
        kit::stroke(&[hub + at * r * long, hub + at * r * 0.93], r * 0.022, ink);
    }
    let at = way(total);
    kit::stroke(&[hub + at * r * 0.55, hub + at * r * 0.97], r * 0.075, ink);
}

fn needle(k: &Kit, hub: Vec2, r: f32, at: f32) {
    let way = way(at);
    let side = way.perp() * r * 0.075;
    let tip = hub + way * r * 0.86;
    kit::fill(&[hub - side, tip, hub + side], k.ink.ink);
    kit::disc(hub, r * 0.15, k.ink.ink);
    kit::disc(hub, r * 0.055, PAPER);
}

/// The odds on a card, before anybody has committed to anything. Without any
/// it always works.
pub fn odds(k: &Kit, r: Rect, total: Option<i32>) {
    let (u, ink) = (k.u, k.ink.ink);
    let mid = r.y + r.h * 0.5;
    let Some(total) = total else {
        let size = r.h / u * 0.36;
        k.boxed(r, k.ink.hijackers, 3.0);
        let at = vec2(r.x + r.w * 0.5, size.mul_add(0.36 * u, mid));
        let mut size = size.min(20.0);
        while k.wide("Always works", Face::Shout, size) > r.w - 14.0 * u && size > 8.0 {
            size -= 0.5;
        }
        k.text("Always works", at, Face::Shout, size, ink, Align::Middle);
        return;
    };
    let round = r.h * 0.76;
    let hub = vec2(r.x + r.w - round * 1.1, r.y + r.h * 0.86);
    face(k, hub, round, total as f32, k.ink.hijackers);
    needle(k, hub, round, 0.0);
    let text = format!("{total}%");
    let room = r.w - round * 2.3;
    let mut size = r.h / u * 0.62;
    while k.wide(&text, Face::Shout, size) > room && size > 8.0 {
        size -= 0.5;
    }
    let at = vec2(r.x, size.mul_add(0.36 * u, mid));
    k.text(&text, at, Face::Shout, size, ink, Align::Left);
}

/// How big one is in a panel, for what the panel is worth: its radius, in
/// units. Nothing for an aside, which only gets a line.
#[must_use]
pub const fn radius(size: Size) -> f32 {
    match size {
        Size::Aside => 0.0,
        Size::Plain => 31.0,
        Size::Big => 42.0,
        Size::Splash => 58.0,
    }
}

/// How much room one takes up, from its top left corner.
#[must_use]
pub fn room(size: Size) -> Vec2 {
    if size == Size::Aside {
        return vec2(74.0, 26.0);
    }
    let r = radius(size);
    vec2(r * 2.25, r * 1.95)
}

/// Where the needle is, this long before or after it lands. `whole` is how
/// long it has been going by then.
fn swing(end: f32, total: f32, since: f32, whole: f32, tense: bool) -> f32 {
    let t = (1.0 + since / whole.max(0.1)).clamp(0.0, 1.0);
    let settle = |to: f32, t: f32, wide: f32| {
        let left = 1.0 - t;
        (t * 13.0).cos().mul_add(-wide * left * left, to)
    };
    if !tense {
        return settle(end, t, end + 25.0).clamp(0.0, 100.0);
    }
    // Up to the line, where it can't make its mind up.
    let split = 0.8;
    if t < split {
        let shake = (t * 70.0).sin() * 1.3 * (t / split);
        (settle(total, t / split, total + 30.0) + shake).clamp(0.0, 100.0)
    } else {
        let t = (t - split) / (1.0 - split);
        (end - total).mul_add(1.0 - (1.0 - t).powi(3), total)
    }
}

/// How a roll came out, in the corner of its panel.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // What it is, and when.
pub fn rolled(
    k: &Kit,
    at: Vec2,
    roll: &Roll,
    (size, luck): (Size, Option<Luck>),
    win: Color,
    since: f32,
    whole: f32,
    still: bool,
) {
    let (u, ink) = (k.u, k.ink);
    let total = roll.odds.total();
    let done = since >= 0.0 || still;
    let since = if still { 9.0 } else { since };
    let text = format!("{total}%");
    let verdict = |m: Vec2, s: f32| {
        if roll.won {
            let tick = [vec2(-1.0, 0.0), vec2(-0.2, 0.9), vec2(1.1, -1.0)];
            kit::stroke(&tick.map(|p| m + p * s), s * 0.6, ink.ink);
        } else {
            kit::stroke(&[m - vec2(s, s), m + vec2(s, s)], s * 0.6, ink.alarm);
            kit::stroke(&[m + vec2(s, -s), m + vec2(-s, s)], s * 0.6, ink.alarm);
        }
    };
    if size == Size::Aside {
        let r = Rect::new(at.x, at.y, 74.0 * u, 26.0 * u);
        k.boxed(r, PAPER, 2.5);
        let at = r.point() + vec2(8.0, 17.5) * u;
        k.text(&text, at, Face::Shout, 12.5, ink.ink, Align::Left);
        if done {
            verdict(r.point() + vec2(60.0, 13.0) * u, 4.2 * u);
        }
        return;
    }
    // The needle rests on the middle of its number, so that landing on the
    // last one that wins is on the winning side of the line.
    let end = roll.rolled as f32 - 0.5;
    let big = size >= Size::Big;
    let tense = big && (end - total as f32).abs() < 25.0;
    let spot = if done {
        end
    } else {
        swing(end, total as f32, since, whole, tense)
    };
    // It jumps when it lands, whichever way it went.
    let jump = if done { (-since * 11.0).exp() } else { 0.0 };
    let r = radius(size) * u * jump.mul_add(0.16, 1.0);
    let knock = if done && !roll.won {
        vec2((since * 60.0).sin(), (since * 47.0).cos()) * jump * r * 0.12
    } else {
        Vec2::ZERO
    };
    let hub = at + vec2(1.12, 1.12) * radius(size) * u + knock;
    if done && roll.won && big {
        // Something to look at, for as long as anybody is looking.
        let out = (since * 9.0).min(1.0);
        for i in 0..11 {
            let way = way(i as f32 * 10.0);
            let long = if i % 2 == 0 { 1.42 } else { 1.3 };
            let (a, b) = (r * 1.16, r * 0.16f32.mul_add(1.0, long) * out);
            if b > a {
                kit::stroke(&[hub + way * a, hub + way * b], r * 0.11, ink.ink);
                kit::stroke(&[hub + way * a, hub + way * b], r * 0.055, ink.pick);
            }
        }
    }
    face(k, hub, r, total as f32, win);
    // Under it, the number, which is the one thing that has to be read.
    let plate = Rect::new(hub.x - r * 0.98, hub.y + r * 0.1, r * 1.96, r * 0.66);
    k.boxed(plate, PAPER, 3.0);
    let letters = r / u * 0.47;
    let base = letters.mul_add(0.36 * u, plate.y + plate.h * 0.5);
    let x = plate.x + plate.w * 0.09;
    k.text(
        &text,
        vec2(x, base),
        Face::Shout,
        letters,
        ink.ink,
        Align::Left,
    );
    needle(k, hub, r, spot);
    if !done {
        return;
    }
    let m = vec2(plate.x + plate.w * 0.83, plate.y + plate.h * 0.5);
    verdict(m, r * 0.155 * jump.mul_add(1.2, 1.0));
    if !roll.won && big {
        // The glass goes, from wherever the needle hit.
        let from = hub + way(spot) * r * 0.8;
        let cracks: &[[(f32, f32); 3]] = &[
            [(0.0, 0.0), (0.22, 0.16), (0.3, 0.42)],
            [(0.0, 0.0), (-0.25, 0.1), (-0.52, 0.3)],
            [(0.0, 0.0), (0.05, -0.12), (0.2, -0.2)],
        ];
        for c in cracks {
            let line = c.map(|(x, y)| from + vec2(x, y) * r);
            let inside: Vec<Vec2> = line
                .into_iter()
                .map(|p| {
                    let p = hub + (p - hub).clamp_length_max(r * 0.97);
                    vec2(p.x, p.y.min(hub.y))
                })
                .collect();
            kit::stroke(&inside, r * 0.035, ink.ink);
        }
    }
    if let Some(l) = luck.filter(|_| since > 0.28) {
        let since = since - 0.28;
        let text = words::luck(l);
        let size = (r / u * 0.36).max(11.0) * (-since * 14.0).exp().mul_add(0.6, 1.0);
        let wide = k.wide(text, Face::Shout, size);
        let (w, h) = (wide + size * 0.9 * u, size * 1.6 * u);
        let turn = -0.07;
        let m = vec2(at.x + w * 0.5, plate.y + plate.h + h * 0.42);
        let about = |q: Vec2| m + Vec2::from_angle(turn).rotate(q);
        let shape = corners(Rect::new(-w * 0.5, -h * 0.5, w, h)).map(about);
        let back = if roll.won { win } else { ink.alarm };
        kit::fill(&shape, ink.ink);
        kit::fill(&inset(&shape, 2.5 * u), back);
        let m = about(vec2(0.0, size * 0.36 * u));
        let colour = if roll.won { ink.ink } else { PAPER };
        k.turned(text, m, Face::Shout, size, colour, Align::Middle, turn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_needle_stops_on_what_was_rolled() {
        for total in [5, 35, 70, 95] {
            for rolled in 1..=100 {
                let (end, line) = (rolled as f32 - 0.5, total as f32);
                for tense in [false, true] {
                    let at = swing(end, line, 0.0, 0.8, tense);
                    assert!((at - end).abs() < 0.01, "{at} for {rolled}");
                    assert_eq!(at < line, rolled <= total);
                }
            }
        }
    }

    #[test]
    fn the_needle_stays_on_its_scale() {
        for i in 0..=100 {
            let at = swing(99.5, 95.0, i as f32 / 100.0 - 1.0, 1.0, i % 2 == 0);
            assert!((0.0..=100.0).contains(&at), "{at}");
        }
    }
}
