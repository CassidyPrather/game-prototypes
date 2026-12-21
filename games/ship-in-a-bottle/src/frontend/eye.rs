//! The camera in the big panel: the player's, with suggestions.

use std::f32::consts::{PI, TAU};

use macroquad::math::{Rect, Vec2, Vec3, vec2, vec3};

use super::camera::Camera;

/// How long after the player last turned it before it may be moved for them.
const PATIENCE: f32 = 4.0;

/// Somewhere to look from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub with: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    /// The near side of the ship is gone and both decks show.
    pub whole: bool,
}

/// Following somebody, from just outside the hull.
#[must_use]
pub const fn follow(with: Vec3) -> Aim {
    Aim {
        with,
        yaw: -1.02,
        pitch: 0.5,
        dist: 10.5,
        whole: false,
    }
}

/// The whole ship, filling a picture this shape.
#[must_use]
pub fn whole(aspect: f32) -> Aim {
    if aspect <= 1.0 {
        // There is more room up than across, so it goes away from us.
        return Aim {
            with: vec3(10.5, 4.5, 2.2),
            yaw: -2.35,
            pitch: 0.95,
            dist: 21.0,
            whole: true,
        };
    }
    Aim {
        with: vec3(10.5, 4.5, 2.2),
        yaw: -1.3,
        pitch: 0.55,
        dist: (42.0 / aspect).max(17.0),
        whole: true,
    }
}

#[derive(Debug)]
pub struct Eye {
    now: Aim,
    pub goal: Aim,
    suggested: Aim,
    /// Seconds since the player last moved it.
    since: f32,
    /// How far over the picture should be, and is, in half-pictures.
    pub shift: Vec2,
    over: Vec2,
}

impl Eye {
    #[must_use]
    pub const fn new(aim: Aim) -> Self {
        Self {
            now: aim,
            goal: aim,
            suggested: aim,
            since: 99.0,
            shift: Vec2::ZERO,
            over: Vec2::ZERO,
        }
    }

    /// Look from here, unless the player is busy with it. It always goes with
    /// whoever it should be with.
    pub fn suggest(&mut self, aim: Aim) {
        self.suggested = aim;
        if self.since > PATIENCE {
            self.goal = aim;
        } else {
            self.goal.with = aim.with;
        }
    }

    /// Look from here, whatever the player was doing.
    pub const fn insist(&mut self, aim: Aim) {
        self.suggested = aim;
        self.goal = aim;
        self.since = 99.0;
    }

    /// Back to the suggested angle.
    pub const fn reset(&mut self) {
        self.goal = self.suggested;
        self.since = 99.0;
    }

    /// Turn it, in radians.
    pub fn turn(&mut self, yaw: f32, pitch: f32) {
        self.goal.yaw += yaw;
        self.goal.pitch = (self.goal.pitch + pitch).clamp(0.08, 1.35);
        self.since = 0.0;
    }

    /// Pull in or out. More than 1 is further away.
    pub fn pull(&mut self, by: f32) {
        self.goal.dist = (self.goal.dist * by).clamp(4.0, 40.0);
        self.since = 0.0;
    }

    /// Ease towards where it is going. `still` goes there at once.
    pub fn tick(&mut self, dt: f32, still: bool) {
        self.since += dt;
        let k = if still { 1.0 } else { 1.0 - (-dt * 10.0).exp() };
        let way = (self.goal.yaw - self.now.yaw + PI).rem_euclid(TAU) - PI;
        // Close enough is there, so that a still camera really is still and
        // the ship is not drawn again for nothing.
        if still
            || way.abs() < 0.002
                && (self.goal.pitch - self.now.pitch).abs() < 0.002
                && (self.goal.dist - self.now.dist).abs() < 0.01
                && self.goal.with.distance(self.now.with) < 0.005
                && self.shift.distance(self.over) < 0.002
        {
            self.now = self.goal;
            self.over = self.shift;
            return;
        }
        self.now.yaw += way * k;
        self.now.pitch += (self.goal.pitch - self.now.pitch) * k;
        self.now.dist += (self.goal.dist - self.now.dist) * k;
        self.now.with = self.now.with.lerp(self.goal.with, k);
        self.now.whole = self.goal.whole;
        self.over = self.over.lerp(self.shift, k);
    }

    #[must_use]
    pub fn camera(&self, aspect: f32) -> Camera {
        let a = self.now;
        // A narrow panel needs to stand further back for the same width.
        let back = if aspect < 1.0 { 1.12 } else { 1.0 };
        let mut c = Camera::orbit(a.with, a.yaw, a.pitch, a.dist * back, aspect > 1.0);
        if a.whole {
            c.pulled = 1.0;
        }
        c.shift = self.over;
        c
    }
}

/// The best angle on somebody and everything they could aim at: all of it in
/// `safe`, the part of the picture nothing is in front of, and as close in as
/// that allows.
#[must_use]
pub fn best(me: Vec3, marks: &[Vec3], aspect: f32, safe: Rect, shift: Vec2) -> Aim {
    if marks.is_empty() {
        return follow(me);
    }
    let middle = marks.iter().copied().sum::<Vec3>() / marks.len() as f32;
    let with = me.lerp(middle, 0.5);
    let mut best = (f32::MIN, follow(me));
    for step in 0..16 {
        for pitch in [0.3, 0.5, 0.75] {
            for dist in [7.5, 9.0, 10.5, 13.0, 16.0, 20.0] {
                let turn = step as f32 * TAU / 16.0;
                let aim = Aim {
                    with,
                    yaw: turn - 1.02,
                    pitch,
                    dist,
                    whole: false,
                };
                let mut camera = Eye::new(aim).camera(aspect);
                camera.shift = shift;
                let lens = camera.lens(aspect);
                let at: Vec<Option<Vec2>> = marks
                    .iter()
                    .chain([&me])
                    .map(|&p| lens.project(p))
                    .collect();
                let seen = at.iter().flatten().filter(|p| safe.contains(**p)).count();
                let mut score = seen as f32 * 10.0 / at.len() as f32;
                // Two things on top of each other are hard to tell apart.
                let spread = at
                    .iter()
                    .enumerate()
                    .flat_map(|(i, a)| at[..i].iter().map(move |b| (a, b)))
                    .filter_map(|(a, b)| Some((*a)?.distance((*b)?)))
                    .fold(0.25, f32::min);
                score += spread * 5.0;
                score -= dist * 0.1;
                score -= (pitch - 0.5_f32).abs() * 1.2;
                score -= turn.min(TAU - turn) * 0.45;
                if score > best.0 {
                    best = (score, aim);
                }
            }
        }
    }
    best.1
}

/// A point in the picture, 0 to 1 each way, as a place in a box.
#[must_use]
pub fn inside(p: Vec2, r: Rect) -> Vec2 {
    vec2(p.x.mul_add(r.w, r.x), p.y.mul_add(r.h, r.y))
}
