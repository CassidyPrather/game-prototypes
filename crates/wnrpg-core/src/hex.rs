//! Hexagons. Did I mention hexagons?
//!
//! Axial coordinates on a pointy-top grid, after Red Blob Games' guide
//! (<https://www.redblobgames.com/grids/hexagons/>). The third cube
//! coordinate is always `-q - r` and is computed, never stored.
//!
//! Maps are authored as text in "odd-r" offset rows (every odd row pushed
//! half a cell to the right), which reads naturally in a text editor;
//! [`Hex::from_offset`] and [`Hex::to_offset`] convert.

use std::ops::{Add, Sub};

/// One cell of a hex grid, in axial coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Hex {
    pub q: i32,
    pub r: i32,
}

/// One of the six neighbours, counter-clockwise from east on a pointy-top
/// grid drawn with y pointing down the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir {
    E,
    NE,
    NW,
    W,
    SW,
    SE,
}

impl Dir {
    /// Every direction, in turning order.
    pub const ALL: [Self; 6] = [Self::E, Self::NE, Self::NW, Self::W, Self::SW, Self::SE];

    /// The axial step this direction takes.
    #[must_use]
    pub const fn delta(self) -> Hex {
        match self {
            Self::E => Hex::new(1, 0),
            Self::NE => Hex::new(1, -1),
            Self::NW => Hex::new(0, -1),
            Self::W => Hex::new(-1, 0),
            Self::SW => Hex::new(-1, 1),
            Self::SE => Hex::new(0, 1),
        }
    }

    /// Position in [`Dir::ALL`].
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The direction `steps` sixths of a turn counter-clockwise from this
    /// one (negative turns clockwise).
    #[must_use]
    pub const fn turn(self, steps: i32) -> Self {
        Self::ALL[(self as i32 + steps).rem_euclid(6) as usize]
    }

    /// The way back.
    #[must_use]
    pub const fn opposite(self) -> Self {
        self.turn(3)
    }

    /// The direction from `a` to `b`, if they are neighbours.
    #[must_use]
    pub fn between(a: Hex, b: Hex) -> Option<Self> {
        let d = b - a;
        Self::ALL.into_iter().find(|dir| dir.delta() == d)
    }

    /// The angle of this direction on the plane [`Hex::to_plane`] maps to,
    /// in radians, with y pointing down.
    #[must_use]
    pub fn angle(self) -> f32 {
        -(self as i32 as f32) * std::f32::consts::FRAC_PI_3
    }
}

impl Hex {
    /// The cell at the grid's origin.
    pub const ORIGIN: Self = Self::new(0, 0);

    #[must_use]
    pub const fn new(q: i32, r: i32) -> Self {
        Self { q, r }
    }

    /// The third cube coordinate.
    #[must_use]
    pub const fn s(self) -> i32 {
        -self.q - self.r
    }

    /// The neighbour one step along `dir`.
    #[must_use]
    pub const fn step(self, dir: Dir) -> Self {
        let d = dir.delta();
        Self::new(self.q + d.q, self.r + d.r)
    }

    /// All six neighbours, in [`Dir::ALL`] order.
    #[must_use]
    pub fn neighbours(self) -> [Self; 6] {
        Dir::ALL.map(|d| self.step(d))
    }

    /// Steps between two cells.
    #[must_use]
    pub const fn distance(self, other: Self) -> i32 {
        let d = Self::new(self.q - other.q, self.r - other.r);
        (d.q.abs() + d.r.abs() + d.s().abs()) / 2
    }

    /// The cells exactly `radius` steps away, walking the ring once.
    #[must_use]
    pub fn ring(self, radius: i32) -> Vec<Self> {
        if radius <= 0 {
            return vec![self];
        }
        let mut out = Vec::with_capacity(6 * radius as usize);
        let mut at = Self::new(
            self.q + Dir::SW.delta().q * radius,
            self.r + Dir::SW.delta().r * radius,
        );
        for dir in Dir::ALL {
            for _ in 0..radius {
                out.push(at);
                at = at.step(dir);
            }
        }
        out
    }

    /// Every cell within `radius` steps, nearest first.
    #[must_use]
    pub fn spiral(self, radius: i32) -> Vec<Self> {
        (0..=radius).flat_map(|r| self.ring(r)).collect()
    }

    /// The cells on a straight line from `self` to `to`, both ends included.
    ///
    /// `nudge` breaks ties on lines that run exactly along a cell edge:
    /// `+1` leans one way, `-1` the other. Sight checks both, so a line
    /// that grazes a pillar is not blocked by it on only one side.
    #[must_use]
    pub fn line(self, to: Self, nudge: i32) -> Vec<Self> {
        let n = self.distance(to);
        if n == 0 {
            return vec![self];
        }
        let eps = 1e-6 * f64::from(nudge);
        let (aq, ar) = (f64::from(self.q) + eps, f64::from(self.r) + eps);
        let (bq, br) = (f64::from(to.q) + eps, f64::from(to.r) + eps);
        (0..=n)
            .map(|i| {
                let t = f64::from(i) / f64::from(n);
                Self::round(aq + (bq - aq) * t, ar + (br - ar) * t)
            })
            .collect()
    }

    /// The cell a fractional axial position falls in.
    // Rounding to the nearest cell is the point of the cast.
    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn round(q: f64, r: f64) -> Self {
        let s = -q - r;
        let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
        let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
        if dq > dr && dq > ds {
            rq = -rr - rs;
        } else if dr > ds {
            rr = -rq - rs;
        }
        Self::new(rq as i32, rr as i32)
    }

    /// Rotated `steps` sixths of a turn counter-clockwise about the origin.
    #[must_use]
    pub const fn rotate(self, steps: i32) -> Self {
        let (mut q, mut r) = (self.q, self.r);
        let mut k = steps.rem_euclid(6);
        while k > 0 {
            // Counter-clockwise on screen (y down) is (q, r, s) -> (-s, -q, -r).
            let s = -q - r;
            (q, r) = (-s, -q);
            k -= 1;
        }
        Self::new(q, r)
    }

    /// The centre of this cell on a plane where cells are one unit from
    /// centre to corner, y pointing down.
    #[must_use]
    pub fn to_plane(self) -> (f32, f32) {
        let sqrt3 = 3f32.sqrt();
        (
            sqrt3 * (self.q as f32 + self.r as f32 * 0.5),
            1.5 * self.r as f32,
        )
    }

    /// The cell containing a point of [`Hex::to_plane`]'s plane.
    #[must_use]
    pub fn from_plane(x: f32, y: f32) -> Self {
        let sqrt3 = 3f64.sqrt();
        let (x, y) = (f64::from(x), f64::from(y));
        let q = (sqrt3 / 3.0).mul_add(x, -y / 3.0);
        let r = 2.0 / 3.0 * y;
        Self::round(q, r)
    }

    /// From odd-r offset coordinates: column and row as a text map lays
    /// them out.
    #[must_use]
    pub const fn from_offset(col: i32, row: i32) -> Self {
        Self::new(col - (row - (row & 1)) / 2, row)
    }

    /// To odd-r offset coordinates, `(col, row)`.
    #[must_use]
    pub const fn to_offset(self) -> (i32, i32) {
        (self.q + (self.r - (self.r & 1)) / 2, self.r)
    }
}

impl Add for Hex {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.q + o.q, self.r + o.r)
    }
}

impl Sub for Hex {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.q - o.q, self.r - o.r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_one_step_away_and_opposites_undo() {
        let h = Hex::new(3, -2);
        for dir in Dir::ALL {
            assert_eq!(h.distance(h.step(dir)), 1);
            assert_eq!(h.step(dir).step(dir.opposite()), h);
            assert_eq!(Dir::between(h, h.step(dir)), Some(dir));
        }
    }

    #[test]
    fn rings_have_six_r_cells_at_distance_r() {
        for r in 1..5 {
            let ring = Hex::ORIGIN.ring(r);
            assert_eq!(ring.len(), 6 * r as usize);
            assert!(ring.iter().all(|h| h.distance(Hex::ORIGIN) == r));
        }
        assert_eq!(Hex::ORIGIN.spiral(2).len(), 19);
    }

    #[test]
    fn lines_are_connected_and_as_long_as_the_distance() {
        let a = Hex::new(-2, 1);
        for b in a.spiral(5) {
            for nudge in [-1, 1] {
                let line = a.line(b, nudge);
                assert_eq!(line.len() as i32, a.distance(b) + 1);
                assert_eq!(line[0], a);
                assert_eq!(*line.last().unwrap(), b);
                for w in line.windows(2) {
                    assert_eq!(w[0].distance(w[1]), 1);
                }
            }
        }
    }

    #[test]
    fn six_rotations_come_home_and_keep_distance() {
        for h in Hex::ORIGIN.spiral(3) {
            assert_eq!(h.rotate(6), h);
            assert_eq!(h.rotate(1).distance(Hex::ORIGIN), h.distance(Hex::ORIGIN));
            assert_eq!(h.rotate(2), h.rotate(1).rotate(1));
        }
        // A step east, turned once counter-clockwise, is a step north-east.
        assert_eq!(Dir::E.delta().rotate(1), Dir::NE.delta());
        assert_eq!(Dir::E.turn(1), Dir::NE);
        assert_eq!(Dir::E.turn(-1), Dir::SE);
    }

    #[test]
    fn offset_and_plane_round_trip() {
        for h in Hex::ORIGIN.spiral(6) {
            let (c, r) = h.to_offset();
            assert_eq!(Hex::from_offset(c, r), h);
            let (x, y) = h.to_plane();
            assert_eq!(Hex::from_plane(x, y), h);
            assert_eq!(Hex::from_plane(x + 0.4, y - 0.4), h);
        }
    }

    #[test]
    fn direction_angles_point_at_their_neighbours() {
        for dir in Dir::ALL {
            let (x, y) = Hex::ORIGIN.step(dir).to_plane();
            let a = dir.angle();
            let (ex, ey) = (a.cos() * 3f32.sqrt(), a.sin() * 3f32.sqrt());
            assert!((x - ex).abs() < 1e-4 && (y - ey).abs() < 1e-4, "{dir:?}");
        }
    }
}
