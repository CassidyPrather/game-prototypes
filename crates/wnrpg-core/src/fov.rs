//! Who can see what: line of sight over a height field.
//!
//! The map is 2.5D. A viewer's eye sits one level above the ground it
//! stands on, a target is seen at half a level above its ground, and every
//! cell on the line between them has a *blocking height* (its ground, plus
//! whatever stands on it). The sight line is straight in that height
//! space, so high ground sees over low walls and a pillar hides what is
//! behind it. A line that grazes a cell corner is tried both ways and
//! counts as clear if either is, so sight is never blocked by rounding.

use std::collections::BTreeSet;

use crate::hex::Hex;

/// How tall the eye is above the ground it stands on.
pub const EYE: f32 = 1.0;
/// How high above its ground a target has to be seen.
pub const TARGET: f32 = 0.5;

/// What sight needs to know about a map.
pub trait Terrain {
    /// Whether the cell exists at all.
    fn on_map(&self, hex: Hex) -> bool;
    /// Height of the ground, in levels.
    fn ground(&self, hex: Hex) -> f32;
    /// Height of whatever blocks sight in this cell: the ground plus
    /// anything standing on it.
    fn blocking(&self, hex: Hex) -> f32;
}

/// Whether `to` can be seen from an eye standing at `from`.
#[must_use]
pub fn sees(map: &impl Terrain, from: Hex, to: Hex) -> bool {
    if from == to {
        return true;
    }
    let eye = map.ground(from) + EYE;
    let aim = map.ground(to) + TARGET;
    [1, -1].into_iter().any(|nudge| {
        let line = from.line(to, nudge);
        let n = line.len() - 1;
        line.iter().enumerate().skip(1).take(n - 1).all(|(i, &h)| {
            let t = i as f32 / n as f32;
            let sight = (aim - eye).mul_add(t, eye);
            map.on_map(h) && map.blocking(h) <= sight
        })
    })
}

/// Every on-map cell within `radius` of `from` that it can see.
#[must_use]
pub fn visible(map: &impl Terrain, from: Hex, radius: i32) -> BTreeSet<Hex> {
    from.spiral(radius)
        .into_iter()
        .filter(|&h| map.on_map(h) && sees(map, from, h))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Flat {
        pillars: Vec<Hex>,
        hill: Option<Hex>,
    }

    impl Terrain for Flat {
        fn on_map(&self, h: Hex) -> bool {
            h.distance(Hex::ORIGIN) <= 6
        }
        fn ground(&self, h: Hex) -> f32 {
            if Some(h) == self.hill { 3.0 } else { 0.0 }
        }
        fn blocking(&self, h: Hex) -> f32 {
            self.ground(h) + if self.pillars.contains(&h) { 2.0 } else { 0.0 }
        }
    }

    #[test]
    fn open_ground_sees_everything_in_range() {
        let map = Flat {
            pillars: vec![],
            hill: None,
        };
        assert_eq!(visible(&map, Hex::ORIGIN, 3).len(), 37);
    }

    #[test]
    fn a_pillar_hides_what_is_straight_behind_it() {
        let p = Hex::new(1, 0);
        let map = Flat {
            pillars: vec![p],
            hill: None,
        };
        assert!(sees(&map, Hex::ORIGIN, p));
        assert!(!sees(&map, Hex::ORIGIN, Hex::new(3, 0)));
        assert!(sees(&map, Hex::ORIGIN, Hex::new(0, 3)));
    }

    #[test]
    fn high_ground_sees_over_a_pillar() {
        let p = Hex::new(1, 0);
        let map = Flat {
            pillars: vec![p],
            hill: Some(Hex::ORIGIN),
        };
        assert!(sees(&map, Hex::ORIGIN, Hex::new(3, 0)));
    }
}
