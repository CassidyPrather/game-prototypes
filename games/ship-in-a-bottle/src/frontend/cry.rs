//! Lettering: the words that belong to the drawing.
//!
//! Three voices, and which one a panel gets is up to how much it matters. A
//! caption is a narrator with their hands folded. A cry is drawn a letter at
//! a time, bigger as it goes if it went well and coming apart if it did not.
//! A splash is a cry that has burst.

use std::f32::consts::TAU;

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

/// A line of narration with its middle here.
pub fn narrate(k: &Kit, text: &str, at: Vec2, most: f32, size: f32) {
    let mut size = size;
    while k.wide(text, Face::Black, size) > most && size > 9.0 {
        size -= 0.5;
    }
    let half = vec2(
        size.mul_add(1.4 * k.u, k.wide(text, Face::Black, size)),
        size * 1.9 * k.u,
    ) * 0.5;
    let r = Rect::new(at.x - half.x, at.y - half.y, half.x * 2.0, half.y * 2.0);
    k.boxed(r, PAPER, 2.5);
    let at = at + vec2(0.0, size * 0.34 * k.u);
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
                    let a = i as f32 / n as f32 * TAU;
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
    let mut letters = Vec::new();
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
            letters.push(Letter {
                text: c.to_string(),
                at: middle + Vec2::from_angle(turn).rotate(at),
                size: size * grow * pop,
                turn: turn + lean,
                fill,
            });
        }
    }
    let deep = vec2(0.06, 0.085) * size * u;
    stamp(k, &letters, deep, size * u * 0.075);
}

/// One letter: its middle on the baseline, its size, how it leans, and its
/// colour.
struct Letter {
    text: String,
    at: Vec2,
    size: f32,
    turn: f32,
    fill: Color,
}

/// Letters with a block of ink behind them. All the ink goes down before any
/// of the letters, so that no letter bites into another.
fn stamp(k: &Kit, letters: &[Letter], deep: Vec2, edge: f32) {
    let steps = (deep.length() / (edge * 0.7).max(1.0)).ceil().max(1.0) as usize;
    for l in letters {
        for step in 0..=steps {
            let at = l.at + deep * (step as f32 / steps as f32);
            // The ends of the block have all their corners.
            let round = if step == 0 || step == steps { 10 } else { 4 };
            for i in 0..round {
                let off = Vec2::from_angle(i as f32 / round as f32 * TAU + 0.785) * edge;
                let ink = k.ink.ink;
                k.turned(
                    &l.text,
                    at + off,
                    Face::Shout,
                    l.size,
                    ink,
                    Align::Middle,
                    l.turn,
                );
            }
        }
    }
    for l in letters {
        k.turned(
            &l.text,
            l.at,
            Face::Shout,
            l.size,
            l.fill,
            Align::Middle,
            l.turn,
        );
    }
}

/// The name of it, over the top of its cover, in as many rows as there is
/// height for. Where the bottom of it came to.
pub fn masthead(k: &Kit, room: Rect, rows: &[&[&str]]) -> f32 {
    let u = k.u;
    // The little words are little.
    let small = |w: &str| w == "in a";
    let scale = |w: &str| if small(w) { 0.36 } else { 1.0 };
    let gap = 0.2;
    let mut top = room.y;
    let mut letters = Vec::new();
    let mut plates = Vec::new();
    let mut most = 0.0_f32;
    for row in rows {
        let word = |w: &str| k.wide(w, Face::Shout, 100.0) * scale(w) / (100.0 * u);
        let all: f32 = row.iter().map(|w| word(w)).sum::<f32>() + gap * (row.len() - 1) as f32;
        // Letters at the ends stand taller, so they take up more.
        let size = (room.w / (all * 1.13 * u)).min(room.h / (rows.len() as f32 * 1.05 * u));
        most = most.max(size);
        let base = size.mul_add(0.98 * u, top);
        let long = all * size * u;
        let middle = room.x + room.w * 0.5;
        let grow = |t: f32| 0.2f32.mul_add(t * t, 1.0);
        let place = |t: f32| (0.06f32.mul_add(t * t, 1.0) * t).mul_add(long * 0.53, middle);
        let mut x = 0.0;
        for w in *row {
            let wide = word(w) * size * u;
            if small(w) {
                let t = (x + wide * 0.5) / long * 2.0 - 1.0;
                plates.push((
                    *w,
                    vec2(place(t), size.mul_add(-0.36 * u, base)),
                    size * 0.36,
                ));
            } else {
                let fill = if *w == "Ship" { PAPER } else { k.ink.pick };
                let mut before = String::new();
                for c in w.chars() {
                    let from = k.wide(&before, Face::Shout, size);
                    before.push(c);
                    let to = k.wide(&before, Face::Shout, size);
                    let t = (x + f32::midpoint(from, to)) / long * 2.0 - 1.0;
                    letters.push(Letter {
                        text: c.to_string(),
                        at: vec2(place(t), size.mul_add(0.05 * u * t * t, base)),
                        size: size * grow(t),
                        turn: 0.0,
                        fill,
                    });
                }
            }
            x += gap.mul_add(size * u, wide);
        }
        top = size.mul_add(0.14 * u, base);
    }
    stamp(k, &letters, vec2(0.0, 0.1) * most * u, most * u * 0.055);
    for (w, at, size) in plates {
        let half = vec2(
            k.wide(w, Face::Shout, size) * 0.5 + size * 0.35 * u,
            size * 0.78 * u,
        );
        let turn = -0.1;
        let about = |q: Vec2| at + Vec2::from_angle(turn).rotate(q);
        let shape = kit::corners(Rect::new(-half.x, -half.y, half.x * 2.0, half.y * 2.0));
        let shape = shape.map(about);
        kit::fill(&shape, k.ink.ink);
        kit::fill(&kit::inset(&shape, size * 0.12 * u), k.ink.alarm);
        let at = about(vec2(0.0, size * 0.36 * u));
        k.turned(w, at, Face::Shout, size, PAPER, Align::Middle, turn);
    }
    top + most * 0.1 * u
}
