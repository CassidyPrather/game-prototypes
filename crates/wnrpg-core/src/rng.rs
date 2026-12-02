//! Seeded randomness that is the same on every machine and every build.
//!
//! `SplitMix64`: tiny, fast, and good enough for a tactics game. Streams are
//! forked by label so that adding a die roll in one system never shifts
//! the rolls of another — a replay or a networked peer stays in step as
//! long as both sides fork the same labels.

/// A deterministic random stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub const fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n`, or 0 when `n` is 0.
    // n is a small count; the modulo keeps the result below it.
    #[allow(clippy::cast_possible_truncation)]
    pub const fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as u32
    }

    /// True `num` times in `den`.
    pub const fn chance(&mut self, num: u32, den: u32) -> bool {
        self.below(den) < num
    }

    /// One of the items, or `None` from an empty slice.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        let n = u32::try_from(items.len()).ok()?;
        items.get(self.below(n) as usize)
    }

    /// An independent stream for a labelled purpose, without advancing
    /// this one.
    #[must_use]
    pub const fn fork(&self, label: u64) -> Self {
        let mut r = Self::new(self.state ^ label.wrapping_mul(0xD6E8_FEB8_6659_FD93));
        r.next_u64();
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_rolls_the_same_and_forks_differ() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let base = Rng::new(7);
        assert_ne!(base.fork(1).next_u64(), base.fork(2).next_u64());
        assert_eq!(base.fork(1), base.fork(1));
    }

    #[test]
    fn below_stays_below() {
        let mut r = Rng::new(1);
        for n in 1..20 {
            for _ in 0..50 {
                assert!(r.below(n) < n);
            }
        }
        assert_eq!(r.below(0), 0);
    }
}
