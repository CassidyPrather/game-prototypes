//! A hex map's storage: a rectangle of odd-r offset rows, which is the
//! shape a text map is drawn in.

use crate::hex::Hex;

/// A value per cell over a `w` by `h` rectangle of offset rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    w: i32,
    h: i32,
    cells: Vec<T>,
}

impl<T: Clone> Grid<T> {
    /// A grid with every cell set to `fill`.
    #[must_use]
    pub fn new(w: i32, h: i32, fill: T) -> Self {
        let len = usize::try_from(w.max(0) * h.max(0)).unwrap_or(0);
        Self {
            w,
            h,
            cells: vec![fill; len],
        }
    }
}

impl<T> Grid<T> {
    /// Build a grid by asking `f` for each cell, row by row.
    #[must_use]
    pub fn from_fn(w: i32, h: i32, mut f: impl FnMut(Hex) -> T) -> Self {
        let mut cells = Vec::new();
        for row in 0..h {
            for col in 0..w {
                cells.push(f(Hex::from_offset(col, row)));
            }
        }
        Self { w, h, cells }
    }

    /// Columns.
    #[must_use]
    pub const fn width(&self) -> i32 {
        self.w
    }

    /// Rows.
    #[must_use]
    pub const fn height(&self) -> i32 {
        self.h
    }

    // Bounds are checked first, so the index is never negative.
    #[allow(clippy::cast_sign_loss)]
    fn index(&self, hex: Hex) -> Option<usize> {
        let (col, row) = hex.to_offset();
        (col >= 0 && row >= 0 && col < self.w && row < self.h)
            .then(|| (row * self.w + col) as usize)
    }

    /// Whether the cell is inside the rectangle.
    #[must_use]
    pub fn contains(&self, hex: Hex) -> bool {
        self.index(hex).is_some()
    }

    #[must_use]
    pub fn get(&self, hex: Hex) -> Option<&T> {
        self.index(hex).map(|i| &self.cells[i])
    }

    pub fn get_mut(&mut self, hex: Hex) -> Option<&mut T> {
        self.index(hex).map(|i| &mut self.cells[i])
    }

    /// Every cell with its coordinates, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Hex, &T)> {
        let w = self.w;
        self.cells.iter().enumerate().map(move |(i, v)| {
            let i = i32::try_from(i).unwrap_or(i32::MAX);
            (Hex::from_offset(i % w, i / w), v)
        })
    }

    /// Every coordinate, row by row.
    pub fn hexes(&self) -> impl Iterator<Item = Hex> + use<T> {
        let (w, h) = (self.w, self.h);
        (0..h).flat_map(move |row| (0..w).map(move |col| Hex::from_offset(col, row)))
    }

    /// The same shape, with each value mapped.
    #[must_use]
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            w: self.w,
            h: self.h,
            cells: self.cells.iter().map(f).collect(),
        }
    }
}

/// A value per cell over a hexagon of `radius` rings around the origin:
/// the natural shape for a map you can turn to any of six sides and
/// still have it fill the same footprint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hexagon<T> {
    radius: i32,
    cells: Vec<T>,
}

impl<T> Hexagon<T> {
    /// Build by asking `f` for each cell, nearest ring first.
    #[must_use]
    pub fn from_fn(radius: i32, f: impl FnMut(Hex) -> T) -> Self {
        let cells = Hex::ORIGIN.spiral(radius).into_iter().map(f).collect();
        Self { radius, cells }
    }

    /// Rings around the origin.
    #[must_use]
    pub const fn radius(&self) -> i32 {
        self.radius
    }

    /// Index into ring order: ring `k` starts after `1 + 3k(k-1)` cells.
    fn index(&self, h: Hex) -> Option<usize> {
        let d = h.distance(Hex::ORIGIN);
        if d > self.radius {
            return None;
        }
        if d == 0 {
            return Some(0);
        }
        let start = 1 + 3 * d * (d - 1);
        // Walk position on the ring, matching `Hex::ring`'s order.
        let corner = Hex::new(-d, d);
        let side = [
            (h.r == d, h.q - corner.q),
            (h.s() == -d, d + (h.q)),
            (h.q == d, 2 * d + (-h.r)),
            (h.r == -d, 3 * d + (d - h.q)),
            (h.s() == d, 4 * d + (-h.q)),
            (h.q == -d, 5 * d + (h.r)),
        ];
        let offset = side.iter().find(|(on, _)| *on).map(|(_, o)| *o)?;
        Some((start + offset.rem_euclid(6 * d)) as usize)
    }

    #[must_use]
    pub const fn contains(&self, h: Hex) -> bool {
        h.distance(Hex::ORIGIN) <= self.radius
    }

    #[must_use]
    pub fn get(&self, h: Hex) -> Option<&T> {
        self.index(h).map(|i| &self.cells[i])
    }

    pub fn get_mut(&mut self, h: Hex) -> Option<&mut T> {
        self.index(h).map(|i| &mut self.cells[i])
    }

    /// Every cell, nearest ring first.
    pub fn iter(&self) -> impl Iterator<Item = (Hex, &T)> {
        Hex::ORIGIN
            .spiral(self.radius)
            .into_iter()
            .zip(self.cells.iter())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hexagon_indexes_every_cell_once_in_ring_order() {
        let g = Hexagon::from_fn(4, |h| h);
        assert_eq!(g.iter().count(), 61);
        for (i, (h, v)) in g.iter().enumerate() {
            assert_eq!(h, *v);
            assert_eq!(g.index(h), Some(i), "{h:?}");
        }
        assert!(g.get(Hex::new(5, 0)).is_none());
    }

    #[test]
    fn every_hex_in_the_rectangle_is_reachable_once() {
        let g = Grid::from_fn(5, 4, |h| h);
        let mut seen = 0;
        for (hex, v) in g.iter() {
            assert_eq!(hex, *v);
            assert_eq!(g.get(hex), Some(&hex));
            seen += 1;
        }
        assert_eq!(seen, 20);
        assert_eq!(g.hexes().count(), 20);
        assert!(!g.contains(Hex::from_offset(5, 0)));
        assert!(!g.contains(Hex::from_offset(0, -1)));
    }
}
