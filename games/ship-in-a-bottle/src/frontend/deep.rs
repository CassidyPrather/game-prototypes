//! What is out there, and what it keeps things in.
//!
//! All of it is flat shapes standing in the water, square to the camera, a
//! long way behind the ship or just in front of it.

use std::f32::consts::{PI, TAU};

use macroquad::color::Color;
use macroquad::math::{Vec2, Vec3, vec2, vec3};

use super::kit::{blend, fade};
use super::palette::{PAPER, Palette};
use super::printer::Corner;
use super::shots::{square, triangle};

/// Hidden by whatever is in front of it, and not just dotted.
fn shy(c: Color) -> Color {
    fade(c, 254.0 / 255.0)
}

/// A plane to draw on: where its middle is, and which ways are right, up and
/// towards us.
#[derive(Clone, Copy)]
pub struct Sheet {
    pub at: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub back: Vec3,
}

impl Sheet {
    /// A point on it, `near` metres in front of it.
    fn put(&self, p: Vec2, near: f32) -> Vec3 {
        self.at + self.right * p.x + self.up * p.y + self.back * near
    }

    const fn moved(mut self, at: Vec3) -> Self {
        self.at = at;
        self
    }
}

/// A line through some points, as wide at each as it says.
fn ribbon(out: &mut Vec<Corner>, on: &Sheet, points: &[(Vec2, f32)], near: f32, c: Color) {
    let across = |i: usize| {
        let (a, b) = (
            points[i.saturating_sub(1)].0,
            points[(i + 1).min(points.len() - 1)].0,
        );
        (b - a).normalize_or_zero().perp()
    };
    let side = |i: usize, s: f32| on.put(points[i].0 + across(i) * (points[i].1 * s), near);
    for i in 1..points.len() {
        let shape = [
            side(i - 1, 1.0),
            side(i, 1.0),
            side(i, -1.0),
            side(i - 1, -1.0),
        ];
        square(out, shape, c);
    }
}

fn round(out: &mut Vec<Corner>, on: &Sheet, at: Vec2, r: Vec2, near: f32, c: Color) {
    const STEPS: i32 = 12;
    let p = |i: i32| {
        on.put(
            at + Vec2::from_angle(i as f32 * TAU / STEPS as f32) * r,
            near,
        )
    };
    for i in 0..STEPS {
        triangle(out, [on.put(at, near), p(i), p(i + 1)], c);
    }
}

/// An arm of it, coming up out of nowhere and curling over at the end.
#[derive(Clone, Copy)]
struct Arm {
    from: Vec2,
    /// Which way it sets off, in radians.
    way: f32,
    /// How far it turns on the way up, and how much more at the tip.
    bend: f32,
    curl: f32,
    long: f32,
    thick: f32,
    /// How far in front of the plane it is.
    near: f32,
}

fn arm(out: &mut Vec<Corner>, on: &Sheet, a: &Arm, t: f32, ink: &Palette) {
    const STEPS: usize = 26;
    let mut at = a.from;
    let mut way = a.way + 0.07 * (t * 1.1 + a.from.x).sin();
    let mut points = vec![(at, a.thick)];
    let step = a.long / STEPS as f32;
    for i in 1..=STEPS {
        let s = i as f32 / STEPS as f32;
        let sway = 0.35 * (t * 1.3 + s * 4.0 + a.from.x).sin();
        way += (a.bend + a.curl * 4.0 * s.powi(3) + sway) / STEPS as f32;
        at += Vec2::from_angle(way) * step;
        points.push((at, a.thick * (1.0 - s).powf(0.75) + 0.05));
    }
    limb(out, on, &points, -(a.bend + a.curl).signum(), a.near, ink);
}

/// Some length of it, through these points and as thick at each as it says,
/// with its suckers on the side that `inside` says.
fn limb(
    out: &mut Vec<Corner>,
    on: &Sheet,
    points: &[(Vec2, f32)],
    inside: f32,
    near: f32,
    ink: &Palette,
) {
    let steps = points.len() - 1;
    let grown = |by: f32| -> Vec<(Vec2, f32)> { points.iter().map(|p| (p.0, p.1 + by)).collect() };
    let thick = points[0].1;
    ribbon(out, on, &grown(0.15 * thick), near, shy(ink.ink));
    ribbon(out, on, points, near + 0.05, shy(ink.water[1]));
    // Lit along the back of it, and suckers down the inside.
    let normal = |i: usize| {
        (points[i + 1].0 - points[i - 1].0)
            .normalize_or_zero()
            .perp()
            * inside
    };
    let lit: Vec<_> = (1..steps)
        .map(|i| {
            (
                points[i].0 + normal(i) * points[i].1 * 0.62,
                points[i].1 * 0.24,
            )
        })
        .collect();
    ribbon(out, on, &lit, near + 0.1, shy(ink.water[2]));
    for i in (2..steps.max(2) - 1).step_by(2) {
        let (p, w) = points[i];
        let at = p - normal(i) * w * 0.55;
        round(out, on, at, vec2(w, w) * 0.42, near + 0.12, shy(ink.ink));
        round(
            out,
            on,
            at,
            vec2(w, w) * 0.28,
            near + 0.15,
            shy(ink.water[3]),
        );
    }
}

/// An eye, `open` from 0 to 1, looking `towards` a point of the plane.
fn eye(out: &mut Vec<Corner>, on: &Sheet, size: f32, open: f32, towards: Vec2, ink: &Palette) {
    const STEPS: i32 = 28;
    let (wide, high) = (size, size * 0.52 * open + 0.15);
    let edge = move |x: f32| (1.0 - x * x).max(0.0).powf(1.15);
    let lid = |grow: f32, near: f32, c, out: &mut Vec<Corner>| {
        let p = |i: i32, side: f32| {
            let x = i as f32 / STEPS as f32 * 2.0 - 1.0;
            let y = edge(x) * (high + grow) * side;
            on.put(vec2(x * (wide + grow * 2.2), y), near)
        };
        for i in 0..STEPS {
            let shape = [p(i, 1.0), p(i + 1, 1.0), p(i + 1, -0.8), p(i, -0.8)];
            square(out, shape, c);
        }
    };
    // The skin round it, in folds, so that it is something's eye.
    for (i, c) in [(3, ink.water[0]), (2, ink.ink), (1, ink.water[1])] {
        let i = i as f32;
        lid(
            size * (0.10 * i + 0.02),
            -0.3 * i,
            shy(blend(c, ink.sea[0], 0.25)),
            out,
        );
    }
    lid(0.6, 0.0, shy(ink.ink), out);
    lid(0.0, 0.1, shy(ink.light), out);
    // The ball of it is behind the lids, so it never shows past them.
    let ball = |x: f32, y: f32, near: f32, c, out: &mut Vec<Corner>| {
        let p = |i: i32| {
            let d = Vec2::from_angle(i as f32 * TAU / STEPS as f32) * vec2(x, y) + towards;
            let most = edge(d.x / wide) * high;
            on.put(vec2(d.x, d.y.clamp(-0.8 * most, most)), near)
        };
        let middle = on.put(
            vec2(towards.x, towards.y.clamp(-0.7 * high, 0.9 * high)),
            near,
        );
        for i in 0..STEPS {
            triangle(out, [middle, p(i), p(i + 1)], c);
        }
    };
    let k = size / 15.0;
    ball(6.4 * k, 6.4 * k, 0.2, shy(ink.ink), out);
    ball(5.8 * k, 5.8 * k, 0.3, shy(ink.water[2]), out);
    ball(4.6 * k, 4.6 * k, 0.4, shy(ink.water[3]), out);
    ball(3.7 * k, 3.7 * k, 0.5, shy(ink.water[1]), out);
    // A pupil like a goat's: on its side, and wrong.
    ball(4.2 * k, 1.35 * k, 0.6, shy(ink.ink), out);
    round(
        out,
        on,
        towards + vec2(-2.6, 2.5) * k,
        vec2(0.9, 0.7) * k * open,
        0.7,
        shy(PAPER),
    );
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * 2.0f32.mul_add(-t, 3.0)
}

/// Something, a good deal bigger than the ship, a long way behind it.
pub fn watcher(out: &mut Vec<Corner>, on: Sheet, t: f32, ink: &Palette) {
    let middle = on.at;
    eye(
        out,
        &on.moved(middle - on.back * 18.0 + on.up * 5.6),
        17.0,
        ease((t - 0.25) / 1.5),
        vec2(-1.5, -1.6),
        ink,
    );
    let rise = ease((t + 0.3) / 1.6);
    for (x, way, bend, curl, long, near) in [
        (-19.0, 1.75, -0.8, -2.4, 41.0, -9.0),
        (21.0, 1.35, 0.7, 2.8, 39.0, -10.0),
        (15.0, 1.9, 0.4, 2.6, 27.0, 7.5),
    ] {
        let a = Arm {
            from: vec2(x, -27.0 - 6.0 * (1.0 - rise)),
            way,
            bend,
            curl,
            long: long * rise.max(0.05),
            thick: if near > 0.0 { 1.15 } else { 1.9 },
            near,
        };
        arm(out, &on, &a, t, ink);
    }
}

/// How many pieces a limb is drawn in.
const STEPS: usize = 46;
/// When it has hold of the lure, in seconds.
pub const BITE: f32 = 0.7;

/// It wants the light, and here it comes for it. `on` is square to the
/// camera, with the lure in the middle of it.
pub fn bite(out: &mut Vec<Corner>, on: Sheet, t: f32, ink: &Palette) {
    let far = on.moved(on.at - on.back * 15.0 + on.up * 1.2 - on.right * 2.0);
    let open = 0.55 + 0.45 * ease(t / BITE);
    eye(out, &far, 12.5, open, vec2(1.2, -0.8), ink);
    // Up from below, and then round and round it.
    let grown = ease(t / BITE);
    let squeeze = 0.22f32.mul_add(-ease((t - BITE) / 0.2), 1.0);
    let path = |s: f32| {
        let turn = 0.44;
        let (r, a) = if s < turn {
            let k = 1.0 - s / turn;
            (5.8f32.mul_add(k * k, 1.12), -1.3 * k - 0.9)
        } else {
            let k = (s - turn) / (1.0 - turn);
            (0.3f32.mul_add(-k, 1.12), 7.4f32.mul_add(k, -0.9))
        };
        Vec2::from_angle(a) * r * if s < turn { 1.0 } else { squeeze }
    };
    let points: Vec<(Vec2, f32)> = (0..=STEPS)
        .map(|i| i as f32 / STEPS as f32 * grown.max(0.06))
        .map(|s| {
            let tip = (s / grown.max(0.06)).powi(2);
            (path(s), 0.52 * (1.0 - s * 0.55) * (1.0 - tip * 0.85))
        })
        .collect();
    limb(out, &on, &points, 1.0, 1.0, ink);
}

/// Half the outline of the bottle, from the bottom of it to the lip: how far
/// along, and how far out.
const GLASS: [(f32, f32); 17] = [
    (-13.6, 0.0),
    (-13.4, 3.0),
    (-14.2, 6.6),
    (-13.6, 9.0),
    (-11.6, 10.3),
    (-8.0, 10.6),
    (4.0, 10.6),
    (18.0, 10.6),
    (27.0, 10.5),
    (31.5, 9.7),
    (34.8, 7.6),
    (37.0, 5.2),
    (39.4, 3.9),
    (43.0, 3.5),
    (47.0, 3.4),
    (47.4, 4.3),
    (49.4, 4.2),
];
/// How high its middle is.
const HIGH: f32 = 3.9;

/// The side-on plane down the middle of the ship, in the ship's own metres.
const SIDE: Sheet = Sheet {
    at: vec3(0.0, 4.5, 0.0),
    right: vec3(1.0, 0.0, 0.0),
    up: vec3(0.0, 0.0, 1.0),
    back: vec3(0.0, -1.0, 0.0),
};

/// The bottom of the sea, near enough flat.
fn bank(out: &mut Vec<Corner>, on: &Sheet, level: f32, near: f32, wave: f32, c: Color) {
    let y = |x: f32| wave.mul_add((x * 0.13 + near).sin() + 0.5 * (x * 0.31).sin(), level);
    for i in 0..30 {
        let (a, b) = (-90.0 + 7.0 * i as f32, -83.0 + 7.0 * i as f32);
        let p = |x: f32, y: f32| on.put(vec2(x, y), near);
        square(out, [p(a, y(a)), p(b, y(b)), p(b, -110.0), p(a, -110.0)], c);
    }
}

/// Where a ship ends up that nobody is steering: the far side of it.
pub fn beyond(out: &mut Vec<Corner>, ink: &Palette) {
    bank(out, &SIDE, -0.6, -13.0, 0.9, shy(ink.ink));
    bank(out, &SIDE, -1.0, -12.9, 0.9, shy(ink.sea[1]));
}

/// The near side of it, which hides where anything comes out of it.
pub fn floor(out: &mut Vec<Corner>, ink: &Palette) {
    let on = &SIDE;
    bank(out, on, -2.5, 8.8, 0.8, ink.ink);
    bank(out, on, -2.9, 8.9, 0.8, ink.sea[2]);
}

/// The ship, where it was going: `t` counts from when it starts to show.
/// Everything here is where it is in the ship's own metres, seen from the
/// side.
pub fn bottle(out: &mut Vec<Corner>, t: f32, ink: &Palette) {
    let on = SIDE;
    let line = |s: f32| -> Vec<Vec2> {
        let curve = |i: usize, f: f32| {
            let at = |i: usize| Vec2::from(GLASS[i.min(GLASS.len() - 1)]);
            let (a, b, c, d) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
            0.5 * (2.0 * b
                + (c - a) * f
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
                + (3.0 * b - a - 3.0 * c + d) * f * f * f)
        };
        (0..(GLASS.len() - 1) * 4)
            .map(|i| curve(i / 4, (i % 4) as f32 / 4.0))
            .map(|p| vec2(p.x, HIGH + s * p.y))
            .collect()
    };
    let (top, low) = (line(1.0), line(-1.0));
    // What is looking in.
    let far = on.moved(vec3(13.0, 30.0, 12.5));
    let open = ease((t - 1.6) / 1.4);
    if t > 0.9 {
        eye(out, &far, 24.0, open, vec2(1.5, -3.6), ink);
    }
    let floor = HIGH - 10.4;
    let bank = |lift, near, wave, c, out: &mut Vec<Corner>| {
        bank(out, &on, floor + lift, near, wave, c);
    };
    bank(3.2, -14.0, 0.8, shy(ink.ink), out);
    bank(2.8, -13.9, 0.8, shy(ink.sea[1]), out);
    // Glass, with the ship behind it.
    let tint = fade(ink.rim, 0.08);
    for i in 1..top.len() {
        let p = |v: Vec2| on.put(v, 9.0);
        square(
            out,
            [p(top[i - 1]), p(top[i]), p(low[i]), p(low[i - 1])],
            tint,
        );
    }
    let thick =
        |points: &[Vec2], w: f32| -> Vec<(Vec2, f32)> { points.iter().map(|&p| (p, w)).collect() };
    for side in [&top, &low] {
        ribbon(out, &on, &thick(side, 0.42), 9.1, ink.ink);
        // The inside face of it, a little way in.
        let inner: Vec<Vec2> = side[6..side.len() - 8]
            .iter()
            .map(|p| vec2(p.x, HIGH + (p.y - HIGH) * 0.925))
            .collect();
        ribbon(out, &on, &thick(&inner, 0.11), 9.1, fade(ink.rim, 0.75));
    }
    let rim: Vec<Vec2> = (0..=16)
        .map(|i| Vec2::from_angle(i as f32 * TAU / 16.0) * vec2(1.0, 4.2) + vec2(49.4, HIGH))
        .collect();
    ribbon(out, &on, &thick(&rim, 0.34), 9.2, ink.ink);
    // Shine: one long stroke, broken once, and a short one to answer it.
    let shine = |from: f32, to: f32, r: f32, w: f32, out: &mut Vec<Corner>| {
        let points: Vec<(Vec2, f32)> = (0..=10)
            .map(|i| {
                let f = i as f32 / 10.0;
                let x = (to - from).mul_add(f, from);
                (vec2(x, HIGH + r), w * (f * PI).sin().sqrt())
            })
            .collect();
        ribbon(out, &on, &points, 9.3, fade(PAPER, 0.8));
    };
    shine(-9.0, 15.0, 8.7, 0.5, out);
    shine(17.0, 21.5, 8.7, 0.5, out);
    shine(38.5, 45.5, 2.2, 0.3, out);
    shine(14.0, 27.0, -8.6, 0.28, out);
    // What is holding it.
    let reach = ease((t - 2.4) / 1.6);
    if reach > 0.0 {
        for (x, way, bend, curl, long) in
            [(-24.0, 1.2, -1.1, -2.0, 33.0), (37.0, 1.9, 1.0, 2.2, 29.0)]
        {
            let a = Arm {
                from: vec2(x, floor - 9.0),
                way,
                bend,
                curl,
                long: long * reach.max(0.05),
                thick: 2.0,
                near: 9.7,
            };
            arm(out, &on, &a, t, ink);
        }
    }
    // Half sunk in the sand, which has come over the front of it.
    bank(1.7, 10.0, 0.55, ink.ink, out);
    bank(1.25, 10.1, 0.55, ink.sea[2], out);
    cork(out, &on, vec2(1.0, floor - 5.2), ink);
}

/// The cork, which it will not be needing.
fn cork(out: &mut Vec<Corner>, on: &Sheet, at: Vec2, ink: &Palette) {
    let turned = |x: f32, y: f32| at + Vec2::from_angle(0.32).rotate(vec2(x, y));
    let bark = blend(ink.pick, ink.ink, 0.38);
    for (more, near, c) in [(0.42, 10.3, ink.ink), (0.0, 10.4, bark)] {
        let (long, thin, wide) = (3.6 + more, 1.75 + more, 2.5 + more);
        let q = [(-long, -thin), (long, -wide), (long, wide), (-long, thin)];
        square(out, q.map(|(x, y)| on.put(turned(x, y), near)), c);
        // The end that stuck out, seen a little from the side.
        let end = if more > 0.0 {
            c
        } else {
            blend(ink.pick, PAPER, 0.35)
        };
        round(
            out,
            on,
            turned(long - more, 0.0),
            vec2(1.1 + more, wide),
            near + 0.02,
            end,
        );
    }
    for (x, y) in [
        (-2.4, 0.6),
        (-1.0, -0.9),
        (0.3, 1.2),
        (-0.6, 0.2),
        (1.2, -1.3),
    ] {
        let fleck = [(-0.45, 0.0), (0.0, -0.14), (0.45, 0.0), (0.0, 0.14)];
        square(
            out,
            fleck.map(|(a, b)| on.put(turned(x + a, y + b), 10.5)),
            ink.ink,
        );
    }
}
