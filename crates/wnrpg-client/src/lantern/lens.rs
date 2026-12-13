//! Which part of the map is being looked at, and how closely.
//!
//! Planning happens close up, where a cell is big enough for everything
//! that can be on it, so the map is larger than its window and scrolls:
//! dragged, or pushed with the keys. The lens also moves by itself, but
//! only as far as it must to bring something into view that the player has
//! just asked about, so a map dragged somewhere stays there. A round plays
//! back framed around whoever is in it.

use macroquad::math::{Vec2, vec2};

use super::hud::layout;
use crate::kit::iso::{IsoCamera, SQUASH};

/// Canvas pixels from a cell's centre to its corner, for planning.
pub const CLOSE: f32 = 21.0;
/// The same with the whole island in view.
pub const WIDE: f32 = 13.0;
/// How far from the island's middle the lens goes, in cell sizes: close up,
/// and with everything in view.
const ROAM: (f32, f32) = (10.0, 3.0);

/// The lens.
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    /// The point of the hex plane in the middle of the window.
    look: Vec2,
    goal: Vec2,
    size: f32,
    goal_size: f32,
    /// Pulled back to see the whole island.
    pub wide: bool,
}

/// How far apart two points of the plane are on the canvas.
fn spread(cam: &IsoCamera, size: f32, d: Vec2) -> Vec2 {
    let (s, c) = cam.angle.sin_cos();
    vec2(d.x * c - d.y * s, (d.x * s + d.y * c) * SQUASH) * size
}

/// The other way about.
fn gather(cam: &IsoCamera, size: f32, d: Vec2) -> Vec2 {
    let (s, c) = cam.angle.sin_cos();
    let (x, y) = (d.x / size, d.y / size / SQUASH);
    vec2(x * c + y * s, y * c - x * s)
}

impl Lens {
    /// The whole island, from its middle.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            look: Vec2::ZERO,
            goal: Vec2::ZERO,
            size: WIDE,
            goal_size: WIDE,
            wide: false,
        }
    }

    /// The size planning is done at.
    const fn rest(self) -> f32 {
        if self.wide { WIDE } else { CLOSE }
    }

    fn aim(&mut self, at: Vec2) {
        // The wider the view, the less there is to go and look at.
        let close = ((self.goal_size - WIDE) / (CLOSE - WIDE)).clamp(0.0, 1.0);
        self.goal = at.clamp_length_max(ROAM.1 + (ROAM.0 - ROAM.1) * close);
    }

    /// Go to the distance planning is done at.
    pub fn settle(&mut self) {
        self.goal_size = self.rest();
        self.aim(self.goal);
    }

    pub fn zoom(&mut self, wide: bool) {
        self.wide = wide;
        self.settle();
    }

    /// Move the map by so many canvas pixels, at once.
    pub fn drag(&mut self, cam: &IsoCamera, by: Vec2) {
        self.aim(self.look - gather(cam, self.size, by));
        self.look = self.goal;
    }

    /// Scroll as little as it takes to have a point well inside the window.
    pub fn reveal(&mut self, cam: &IsoCamera, at: (f32, f32)) {
        let off = spread(cam, self.goal_size, Vec2::from(at) - self.goal);
        let half = layout::MAP.size() / 2.0 - vec2(78.0, 46.0);
        let over = off - off.clamp(-half, half);
        if over != Vec2::ZERO {
            self.aim(self.goal + gather(cam, self.goal_size, over));
        }
    }

    /// Get every one of these into the window, pulling back if they are too
    /// far apart for it.
    pub fn frame(&mut self, cam: &IsoCamera, points: impl Iterator<Item = (f32, f32)>) {
        let Some((lo, hi)) = points
            .map(|p| spread(cam, 1.0, Vec2::from(p)))
            .map(|p| (p, p))
            .reduce(|(lo, hi), (p, _)| (lo.min(p), hi.max(p)))
        else {
            return;
        };
        let room = layout::MAP.size() - vec2(90.0, 80.0);
        let fit = room / (hi - lo).max(Vec2::splat(0.01));
        self.goal_size = fit.min_element().clamp(WIDE, self.rest());
        // Stay put if they are all in sight from here.
        let half = room / 2.0 / self.goal_size;
        let (a, b) = (hi - half, lo + half);
        let to = spread(cam, 1.0, self.goal).clamp(a.min(b), a.max(b));
        self.aim(gather(cam, 1.0, to));
    }

    /// Ease toward where it is going, and set the camera.
    pub fn update(&mut self, cam: &mut IsoCamera, dt: f32, instant: bool) {
        let k = if instant {
            1.0
        } else {
            1.0 - (-dt * 7.0).exp()
        };
        self.look += (self.goal - self.look) * k;
        self.size += (self.goal_size - self.size) * k;
        if (self.size - self.goal_size).abs() < 0.02 {
            self.size = self.goal_size;
        }
        cam.size = self.size;
        cam.centre = (layout::MAP.center() - spread(cam, self.size, self.look)).round();
    }
}

impl Default for Lens {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lens close up on the middle of the island.
    fn close() -> (Lens, IsoCamera) {
        let mut cam = IsoCamera::new(Vec2::ZERO, CLOSE);
        let mut lens = Lens::new();
        lens.zoom(false);
        lens.update(&mut cam, 1.0, true);
        (lens, cam)
    }

    #[test]
    fn a_drag_takes_the_ground_with_it_at_any_turn() {
        for turn in 0..6 {
            let (mut lens, mut cam) = close();
            cam.turn = turn;
            cam.update(0.0, true);
            lens.update(&mut cam, 1.0, true);
            let before = cam.project(1.0, 2.0, 0.0);
            let by = vec2(30.0, -20.0);
            lens.drag(&cam, by);
            lens.update(&mut cam, 1.0, true);
            let moved = cam.project(1.0, 2.0, 0.0) - before;
            assert!((moved - by).length() < 1.5, "turn {turn}: {moved}");
        }
    }

    #[test]
    fn revealing_moves_only_when_it_has_to() {
        let (mut lens, mut cam) = close();
        lens.reveal(&cam, (1.0, 1.0));
        assert_eq!(lens.goal, Vec2::ZERO);
        lens.reveal(&cam, (9.0, -3.0));
        lens.update(&mut cam, 1.0, true);
        assert!(layout::MAP.contains(cam.project(9.0, -3.0, 0.0)));
    }

    #[test]
    fn a_frame_holds_everyone() {
        // Two side by side need no pulling back; two at opposite ends do.
        let (mut lens, mut cam) = close();
        lens.frame(&cam, [(0.0, 0.0), (1.7, 0.0)].into_iter());
        assert!((lens.goal_size - CLOSE).abs() < 0.01);
        let far = [(-9.0, 3.0), (9.0, -3.0)];
        lens.frame(&cam, far.into_iter());
        lens.update(&mut cam, 1.0, true);
        for (x, y) in far {
            assert!(layout::MAP.contains(cam.project(x, y, 0.0)), "{x},{y}");
        }
        assert!(cam.size < CLOSE);
    }
}
