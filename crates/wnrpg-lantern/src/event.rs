//! What happened, in order: the resolution's second output channel.
//!
//! The board after a turn is the first; this is the story of how it got
//! there, beat by beat, for the animation, the sound and the log. Like the
//! other prototypes' `Cue`s, a beat says what happened and to whom, never
//! how it should look or sound.

use wnrpg_core::{Dir, Hex};

use crate::action::Action;
use crate::map::Stop;
use crate::story::Line;
use crate::token::{Kind, Mood, TokenId};

/// Why a step or a push stopped short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bump {
    /// Into something solid, or too high to climb.
    Wall,
    /// Two or more into the same cell at once.
    Clash,
    /// Two trying to trade places.
    Swap,
    /// Into someone who stayed put.
    Occupied,
    /// The tram was there first.
    Tram,
}

/// Why someone was hurt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hurt {
    Bump,
    Fall,
    Fire,
    Tram,
    Pinched,
}

/// One beat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beat {
    /// A tick begins.
    Tick(u8),
    Moved {
        id: TokenId,
        from: Hex,
        to: Hex,
    },
    /// A step that did not happen: lunge and recoil.
    Bumped {
        id: TokenId,
        at: Hex,
        toward: Hex,
        why: Bump,
    },
    /// The tram hit someone and knocked them to `to`.
    Rammed {
        victim: TokenId,
        at: Hex,
        to: Hex,
    },
    /// The tram could not go on.
    Halted {
        at: Hex,
    },
    /// The tram came to the end of its line and changed ends: its last car
    /// is its front now, standing on `at`.
    Reversed {
        id: TokenId,
        at: Hex,
    },
    /// A crate went onto the tram's flatcar.
    Loaded {
        id: TokenId,
        tram: TokenId,
        at: Hex,
    },
    /// The tram left its crates at the end of a line.
    Delivered {
        tram: TokenId,
        at: Hex,
        crates: u8,
        stop: Stop,
    },
    /// The tram's horn: everyone near hears it.
    Honk {
        at: Hex,
    },
    /// Shoved along `path` (possibly empty), stopped by `end`.
    Pushed {
        id: TokenId,
        from: Hex,
        dir: Dir,
        path: Vec<Hex>,
        end: Option<Bump>,
    },
    Hurt {
        id: TokenId,
        at: Hex,
        hp: u8,
        cause: Hurt,
    },
    /// Crew knocked out.
    Down {
        id: TokenId,
        at: Hex,
    },
    /// A moth burnt up, or a scrapper limped home: off the board.
    Gone {
        id: TokenId,
        at: Hex,
        kind: Kind,
    },
    /// The rest of a plan was lost to a hit or a shove.
    Staggered {
        id: TokenId,
        at: Hex,
        lost: u8,
    },
    /// Came face to face with an enemy, and stopped moving.
    Engaged {
        id: TokenId,
        at: Hex,
    },
    /// An action that could not happen when its moment came.
    Fizzled {
        id: TokenId,
        at: Hex,
        action: Action,
    },
    /// An action that did.
    Acted {
        id: TokenId,
        at: Hex,
        action: Action,
    },
    Lit {
        at: Hex,
    },
    Dimmed {
        at: Hex,
        fuel: u8,
    },
    Ignited {
        at: Hex,
    },
    BurntOut {
        at: Hex,
        crate_lost: bool,
    },
    Grew {
        at: Hex,
    },
    Cleared {
        at: Hex,
    },
    Lifted {
        id: TokenId,
        from: Hex,
    },
    Dropped {
        id: TokenId,
        at: Hex,
        home: bool,
    },
    Given {
        from: TokenId,
        to: TokenId,
        at: Hex,
    },
    Stashed {
        id: TokenId,
        at: Hex,
    },
    Grabbed {
        id: TokenId,
        from: Hex,
        victim: Option<TokenId>,
    },
    Woke {
        id: TokenId,
        at: Hex,
    },
    Rallied {
        id: TokenId,
        at: Hex,
    },
    Switched {
        at: Hex,
        state: u8,
    },
    Whistled {
        at: Hex,
    },
    /// The night bell rang.
    Rang {
        at: Hex,
    },
    /// Someone looked out into the dark.
    Looked {
        id: TokenId,
        at: Hex,
    },
    WatchSprung {
        watcher: TokenId,
        target: TokenId,
        at: Hex,
    },
    Arrived {
        id: TokenId,
        at: Hex,
        kind: Kind,
    },
    /// A scrapper's feelings changed enough to show.
    Turned {
        id: TokenId,
        at: Hex,
        mood: Mood,
    },
    /// Something happened out of sight, loud enough to hear.
    Heard {
        at: Hex,
    },
    /// A mark earned.
    Mark {
        line: Line,
        tier: u8,
    },
    /// The night grew worse.
    Storm {
        level: u8,
    },
    /// The round is over.
    RoundEnd {
        round: u8,
    },
}

impl Beat {
    /// The cells it happens in, for deciding who saw it.
    #[must_use]
    pub fn cells(&self) -> Vec<Hex> {
        match self {
            Self::Tick(_) | Self::Mark { .. } | Self::Storm { .. } | Self::RoundEnd { .. } => {
                vec![]
            }
            Self::Moved { from, to, .. } => vec![*from, *to],
            Self::Bumped { at, toward, .. } => vec![*at, *toward],
            Self::Rammed { at, to, .. } => vec![*at, *to],
            Self::Pushed { from, path, .. } => {
                std::iter::once(*from).chain(path.iter().copied()).collect()
            }
            Self::Halted { at }
            | Self::Reversed { at, .. }
            | Self::Loaded { at, .. }
            | Self::Delivered { at, .. }
            | Self::Rang { at }
            | Self::Looked { at, .. }
            | Self::Honk { at }
            | Self::Hurt { at, .. }
            | Self::Down { at, .. }
            | Self::Gone { at, .. }
            | Self::Staggered { at, .. }
            | Self::Engaged { at, .. }
            | Self::Fizzled { at, .. }
            | Self::Acted { at, .. }
            | Self::Lit { at }
            | Self::Dimmed { at, .. }
            | Self::Ignited { at }
            | Self::BurntOut { at, .. }
            | Self::Grew { at }
            | Self::Cleared { at }
            | Self::Dropped { at, .. }
            | Self::Stashed { at, .. }
            | Self::Woke { at, .. }
            | Self::Rallied { at, .. }
            | Self::Switched { at, .. }
            | Self::Whistled { at }
            | Self::Arrived { at, .. }
            | Self::Turned { at, .. }
            | Self::Heard { at }
            | Self::Given { at, .. }
            | Self::WatchSprung { at, .. } => vec![*at],
            Self::Lifted { from, .. } | Self::Grabbed { from, .. } => vec![*from],
        }
    }

    /// How far it can be heard when it cannot be seen, in cells.
    #[must_use]
    pub const fn loudness(&self) -> i32 {
        match self {
            Self::Rang { .. } => crate::action::BELL_RANGE,
            Self::Honk { .. } | Self::Rammed { .. } => 5,
            Self::Whistled { .. } | Self::Ignited { .. } => 3,
            Self::Bumped { .. } | Self::Hurt { .. } | Self::Halted { .. } => 2,
            _ => 0,
        }
    }
}

/// A beat and when it happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub round: u8,
    /// `0..TICKS`, or `TICKS` for what the night does after everyone has
    /// acted.
    pub tick: u8,
    /// Which phase of the tick: 0 acts, 1 moves, 2 aftermath.
    pub phase: u8,
    pub beat: Beat,
}
