//! An isometric camera over a hex map that turns to any of six sides.
//!
//! The map is flat hexes on a plane, tilted away from the viewer
//! ([`SQUASH`]) and stood up in levels ([`LEVEL`] canvas pixels each).
//! Turning is a rotation of the plane by sixths of a turn, eased; because
//! a hexagon turned by a sixth is the same hexagon, every resting view is
//! as legible as the first. Tokens are billboards that stand upright at
//! any angle, so only the ground and things laid on it actually turn.

use std::f32::consts::{FRAC_PI_3, FRAC_PI_6};

use macroquad::math::{Vec2, vec2};
use wnrpg_core::{Dir, Hex};

/// How flat the ground looks: the vertical squash of the tilted plane.
pub const SQUASH: f32 = 0.58;
/// Canvas pixels per level of height.
pub const LEVEL: f32 = 6.0;

/// The camera.
#[derive(Clone, Copy, Debug)]
pub struct IsoCamera {
    /// Sixths of a turn it is heading for.
    pub turn: i32,
    /// The angle now, in radians, easing toward `turn`.
    pub angle: f32,
    /// Where the map's centre sits on the canvas.
    pub centre: Vec2,
    /// Canvas pixels from a cell's centre to its corner.
    pub size: f32,
}

impl IsoCamera {
    #[must_use]
    pub const fn new(centre: Vec2, size: f32) -> Self {
        Self {
            turn: 0,
            angle: 0.0,
            centre,
            size,
        }
    }

    /// Turn a sixth clockwise (`1`) or counter-clockwise (`-1`).
    pub const fn rotate(&mut self, by: i32) {
        self.turn += by;
    }

    /// Ease toward the target turn; `instant` snaps (reduced motion).
    pub fn update(&mut self, dt: f32, instant: bool) {
        let target = self.turn as f32 * FRAC_PI_3;
        if instant {
            self.angle = target;
        } else {
            let k = 1.0 - (-dt * 14.0).exp();
            self.angle += (target - self.angle) * k;
            if (target - self.angle).abs() < 1e-3 {
                self.angle = target;
            }
        }
    }

    /// Whether it is still turning.
    #[must_use]
    pub fn turning(&self) -> bool {
        (self.turn as f32 * FRAC_PI_3 - self.angle).abs() > 1e-3
    }

    /// A point of the hex plane (cell size 1) at a height in levels, on
    /// the canvas.
    #[must_use]
    pub fn project(&self, x: f32, y: f32, height: f32) -> Vec2 {
        let (s, c) = self.angle.sin_cos();
        let (rx, ry) = (x * c - y * s, x * s + y * c);
        vec2(
            self.centre.x + rx * self.size,
            self.centre.y + ry * self.size * SQUASH - height * LEVEL,
        )
    }

    /// The centre of a cell's top face.
    #[must_use]
    pub fn cell(&self, h: Hex, height: f32) -> Vec2 {
        let (x, y) = h.to_plane();
        self.project(x, y, height)
    }

    /// How near the viewer a point of the plane is: larger draws later.
    #[must_use]
    pub fn depth_xy(&self, x: f32, y: f32) -> f32 {
        let (s, c) = self.angle.sin_cos();
        x * s + y * c
    }

    /// How near the viewer a cell is.
    #[must_use]
    pub fn depth(&self, h: Hex) -> f32 {
        let (x, y) = h.to_plane();
        self.depth_xy(x, y)
    }

    /// The six corners of a cell's top face, inset by `inset` (0..1).
    #[must_use]
    pub fn corners(&self, h: Hex, height: f32, inset: f32) -> [Vec2; 6] {
        let (x, y) = h.to_plane();
        let r = 1.0 - inset;
        std::array::from_fn(|i| {
            let a = FRAC_PI_6 + FRAC_PI_3 * i as f32;
            self.project(x + a.cos() * r, y + a.sin() * r, height)
        })
    }

    /// Which way a direction points on the canvas, as a unit vector.
    #[must_use]
    pub fn screen_dir(&self, dir: Dir) -> Vec2 {
        let a = self.project(0.0, 0.0, 0.0);
        let (x, y) = Hex::ORIGIN.step(dir).to_plane();
        (self.project(x, y, 0.0) - a).normalize_or_zero()
    }

    /// The direction whose arrow on the canvas is nearest `want`.
    #[must_use]
    pub fn nearest_dir(&self, want: Vec2) -> Dir {
        Dir::ALL
            .into_iter()
            .max_by(|a, b| {
                self.screen_dir(*a)
                    .dot(want)
                    .total_cmp(&self.screen_dir(*b).dot(want))
            })
            .unwrap_or(Dir::E)
    }

    /// The cell under a canvas point: the nearest top face containing it,
    /// given each cell's height.
    pub fn pick(&self, p: Vec2, cells: impl Iterator<Item = (Hex, f32)>) -> Option<Hex> {
        let mut best: Option<(f32, Hex)> = None;
        for (h, height) in cells {
            if inside(p, &self.corners(h, height, 0.0)) {
                let d = self.depth(h);
                if best.is_none_or(|(bd, _)| d > bd) {
                    best = Some((d, h));
                }
            }
        }
        best.map(|(_, h)| h)
    }
}

/// Whether a point is inside a convex polygon.
#[must_use]
pub fn inside(p: Vec2, poly: &[Vec2]) -> bool {
    let n = poly.len();
    let mut sign = 0.0f32;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let cross = (b - a).perp_dot(p - a);
        if cross.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if (cross.signum() - sign).abs() > 0.5 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_picks_itself_at_any_turn() {
        let mut cam = IsoCamera::new(vec2(200.0, 150.0), 10.0);
        let cells: Vec<(Hex, f32)> = Hex::ORIGIN
            .spiral(4)
            .into_iter()
            .map(|h| (h, 0.0))
            .collect();
        for turn in 0..6 {
            cam.turn = turn;
            cam.update(0.0, true);
            for &(h, _) in &cells {
                let p = cam.cell(h, 0.0);
                assert_eq!(cam.pick(p, cells.iter().copied()), Some(h), "turn {turn}");
            }
        }
    }

    #[test]
    fn a_tall_cell_in_front_wins_the_pick() {
        let cam = IsoCamera::new(vec2(200.0, 150.0), 10.0);
        let front = Hex::new(0, 1);
        let back = Hex::ORIGIN;
        // Raise the front cell so its top overlaps the back cell's, and
        // point between the two centres, inside both faces.
        let p = cam.cell(back, 0.0).lerp(cam.cell(front, 2.0), 0.5);
        let cells = [(back, 0.0), (front, 2.0)];
        assert_eq!(cam.pick(p, cells.into_iter()), Some(front));
    }

    #[test]
    fn arrows_find_their_directions() {
        let cam = IsoCamera::new(vec2(0.0, 0.0), 10.0);
        assert_eq!(cam.nearest_dir(vec2(1.0, 0.0)), Dir::E);
        assert_eq!(cam.nearest_dir(vec2(-1.0, 0.0)), Dir::W);
    }
}
