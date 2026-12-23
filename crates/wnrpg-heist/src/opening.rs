//! How they got aboard. The same people after the same thing, from a
//! different end of the ship.

use crate::deck::{BALLAST_STAR, CARGO, DORMS, MESS, Tile, bottom, top};
use crate::game::{Game, Hatch, Lamp};
use crate::tide::WAKES;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Opening {
    /// Already on both decks, and nobody has noticed.
    Aboard,
    /// In through the bow, all together, a long way from the helm.
    Cargo,
    /// Locked up below, with a ladder.
    Cells,
    /// One each at the stern, amidships and the bow.
    Apart,
    /// She was in trouble before they came.
    Holed,
}

pub const OPENINGS: [Opening; 5] = [
    Opening::Aboard,
    Opening::Cargo,
    Opening::Cells,
    Opening::Apart,
    Opening::Holed,
];

/// Who is in charge, by [`crate::game::Id`].
const CAPTAIN: usize = 3;

impl Opening {
    /// Where the three of them start.
    #[must_use]
    pub const fn starts(self) -> [Tile; 3] {
        match self {
            Self::Aboard | Self::Holed => [top(9, 6), top(13, 2), bottom(9, 6)],
            Self::Cargo => [bottom(17, 5), bottom(18, 5), bottom(17, 4)],
            Self::Cells => [bottom(9, 7), bottom(8, 7), bottom(8, 6)],
            Self::Apart => [top(3, 2), top(9, 7), top(18, 4)],
        }
    }

    /// The further there is to go, the longer there is before anything
    /// outside takes an interest.
    const fn wakes(self) -> u32 {
        match self {
            Self::Aboard => WAKES,
            Self::Cargo => WAKES + 2,
            Self::Cells => WAKES + 3,
            Self::Apart => WAKES,
            Self::Holed => WAKES + 1,
        }
    }

    /// Set the ship up for it.
    fn arrange(self, g: &mut Game) {
        for (p, at) in g.people.iter_mut().zip(self.starts()) {
            p.at = at;
        }
        match self {
            Self::Aboard | Self::Apart => {}
            // The way they came in.
            Self::Cargo => {
                g.hatches[13] = Hatch::Open;
                g.places[CARGO].breach = 1;
            }
            Self::Cells => {
                for d in [8, 9, 11] {
                    g.hatches[d] = Hatch::Locked;
                }
                // With them locked up, he has gone to bed.
                g.people[CAPTAIN].at = top(13, 2);
            }
            Self::Holed => {
                g.places[BALLAST_STAR].breach = 2;
                g.places[BALLAST_STAR].water = 2;
                for r in [MESS, DORMS] {
                    g.places[r].lamp = Lamp::Broken;
                }
            }
        }
        g.wakes = self.wakes();
        g.known = Default::default();
        g.look_around();
    }
}

impl Game {
    /// A fresh voyage that starts like this.
    #[must_use]
    pub fn open(seed: u64, how: Opening) -> Self {
        let mut g = Self::new(seed);
        how.arrange(&mut g);
        g
    }

    /// A fresh voyage, and how it starts.
    #[must_use]
    pub fn voyage(seed: u64) -> (Self, Opening) {
        let mut dice = Self::new(seed).dice(77);
        let how = dice.pick(&OPENINGS).copied().unwrap_or(Opening::Aboard);
        (Self::open(seed, how), how)
    }
}
