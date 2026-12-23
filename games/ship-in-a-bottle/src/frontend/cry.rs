//! Lettering: the words that belong to the drawing.
//!
//! Three voices, and which one a panel gets is up to how much it matters. A
//! caption is a narrator with their hands folded. A cry is drawn a letter at
//! a time, bigger as it goes if it went well and coming apart if it did not.
//! A splash is a cry that has burst.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};

use super::kit::{self, Align, Face, Kit};
use super::palette::PAPER;

/// Whose moment it is, which is its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Ours,
    Theirs,
    /// Nobody's: the sea's, or bad luck's.
    Trouble,
}

const fn colour(k: &Kit, tone: Tone) -> Color {
    match tone {
        Tone::Ours => k.ink.hijackers,
        Tone::Theirs => k.ink.crew,
        Tone::Trouble => k.ink.alarm,
    }
}

/// A line of narration, in a corner. Which corner is up to `right`.
pub fn caption(k: &Kit, text: &str, corner: Vec2, right: bool, most: f32, size: f32) {
    let u = k.u;
    let text = text.trim_end_matches('!');
    let mut size = size;
    while k.wide(text, Face::Black, size) > most && size > 9.0 {
        size -= 0.5;
    }
    let (w, h) = (
        size.mul_add(1.1 * u, k.wide(text, Face::Black, size)),
        size * 1.75 * u,
    );
    let r = Rect::new(corner.x - if right { w } else { 0.0 }, corner.y - h, w, h);
    k.boxed(r, PAPER, 2.5);
    let at = r.center() + vec2(0.0, size * 0.34 * u);
    k.text(text, at, Face::Black, size, k.ink.ink, Align::Middle);
}

/// The words over one line, or over as many as makes them biggest.
fn set(k: &Kit, text: &str, room: Vec2) -> (Vec<String>, f32) {
    let words: Vec<&str> = text.split(' ').collect();
    let mut best = (vec![text.to_owned()], 0.0);
    // Every way of breaking it in up to three lines.
    for cuts in 0..1u32 << (words.len() - 1) {
        if cuts.count_ones() > 2 {
            continue;
        }
        let mut lines = vec![String::new()];
        for (i, w) in words.iter().enumerate() {
            let last = lines.len() - 1;
            if !lines[last].is_empty() {
                lines[last].push(' ');
            }
            lines[last].push_str(w);
            if cuts >> i & 1 == 1 {
                lines.push(String::new());
            }
        }
        // They spread as they are drawn, so leave some of it.
        let wide = lines
            .iter()
            .map(|l| k.wide(l, Face::Shout, 100.0))
            .fold(1.0, f32::max);
        let high = (lines.len() as f32).mul_add(0.92, 0.3) * 100.0 * k.u;
        let size = (room.x / (wide * 1.12)).min(room.y / high) * 100.0;
        if size > best.1 {
            best = (lines, size);
        }
    }
    best
}

/// A little chance, the same every time.
fn odd(i: usize) -> f32 {
    ((i * 7919 + 13) % 97) as f32 / 48.0 - 1.0
}

/// Something shouted, as big as there is room for. `since` is seconds from
/// when it happened.
#[allow(clippy::too_many_arguments)] // What it is, where, and when.
pub fn cry(
    k: &Kit,
    text: &str,
    room: Rect,
    most: f32,
    tone: Tone,
    burst: bool,
    turn: f32,
    since: f32,
) {
    let (u, ink) = (k.u, k.ink.ink);
    let inner = if burst { 0.8 } else { 1.0 };
    let (lines, size) = set(k, text, room.size() * inner);
    let size = size.min(most);
    let middle = room.center();
    let fill = colour(k, tone);
    if burst {
        let pop = (since * 14.0).min(1.0);
        let wide = lines
            .iter()
            .map(|l| k.wide(l, Face::Shout, size))
            .fold(0.0, f32::max);
        let half = vec2(
            wide.mul_add(0.62, size * 0.5 * u),
            (lines.len() as f32).mul_add(0.62, 0.42) * size * u,
        ) * pop;
        let star = |grow: f32| -> Vec<Vec2> {
            let n = 30;
            (0..n)
                .map(|i| {
                    let a = i as f32 / n as f32 * std::f32::consts::TAU;
                    let out = if i % 2 == 0 {
                        odd(i).mul_add(0.09, 1.2)
                    } else {
                        0.95
                    };
                    // Squarer than an oval, since words are.
                    let soft = |v: f32| v.signum() * v.abs().powf(0.75);
                    let p = vec2(soft(a.cos()), soft(a.sin())) * out * half;
                    let p = p + p.normalize_or_zero() * grow;
                    middle + Vec2::from_angle(turn).rotate(p)
                })
                .collect()
        };
        kit::fan(middle, &star(size * 0.13 * u), ink);
        kit::fan(middle, &star(0.0), PAPER);
    }
    let bad = tone != Tone::Ours;
    let rows = lines.len() as f32;
    let mut said = 0;
    let mut letters: Vec<(String, Vec2, f32, f32)> = Vec::new();
    for (row, line) in lines.iter().enumerate() {
        let wide = k.wide(line, Face::Shout, size);
        let mut before = String::new();
        for c in line.chars() {
            let x = k.wide(&before, Face::Shout, size);
            before.push(c);
            let across = k.wide(&before, Face::Shout, size) - x;
            if c == ' ' {
                continue;
            }
            // -1 at the start of the line, 1 at the end.
            let t = (across.mul_add(0.5, x) / wide).mul_add(2.0, -1.0);
            let age = 0.022f32.mul_add(-(said as f32), since);
            said += 1;
            if age < 0.0 {
                continue;
            }
            let pop = (-age * 18.0).exp().mul_add(1.1, 1.0);
            let (grow, lift, lean) = if bad {
                // It has lost its footing.
                (
                    0.08f32.mul_add(odd(said), 1.0),
                    0.07 * odd(said + 5) + 0.1 * t * t,
                    0.09 * odd(said + 11) + 0.05 * t,
                )
            } else {
                (
                    0.13f32.mul_add(t, 1.05),
                    -0.1 * t - 0.05 * (1.0 - t * t),
                    -0.05 * t,
                )
            };
            let y = (row as f32 - (rows - 1.0) * 0.5).mul_add(0.94, 0.36 + lift);
            let at = vec2(t * wide * 0.53, y * size * u);
            letters.push((
                c.to_string(),
                middle + Vec2::from_angle(turn).rotate(at),
                size * grow * pop,
                turn + lean,
            ));
        }
    }
    // The block behind, then the outline, then the letters: all of each
    // before any of the next, so that no letter bites into another.
    let deep = vec2(0.06, 0.085) * size * u;
    let edge = size * u * 0.075;
    for (c, at, s, a) in &letters {
        for step in 0..=2 {
            let at = *at + deep * (step as f32 / 2.0);
            for i in 0..8 {
                let off = Vec2::from_angle(i as f32 * 0.785) * edge;
                k.turned(c, at + off, Face::Shout, *s, ink, Align::Middle, *a);
            }
        }
    }
    for (c, at, s, a) in &letters {
        k.turned(c, *at, Face::Shout, *s, fill, Align::Middle, *a);
    }
}
