//! Everything that moves: the crew, and the three neighbours who want
//! other things than they do.
//!
//! | Who | Wants | How predictable |
//! | --- | --- | --- |
//! | the **tram** | to keep its schedule, and drop its crates at the end of a line | entirely: rails and switches, forecast two rounds out |
//! | **moths** | light, any light, even fire | one round, and only if you can see them think |
//! | **scrappers** | salvage for their camp | one round; beyond that they weigh, remember and change their minds |
//!
//! The briar is a fourth neighbour that is not a token: it grows where it
//! is dark, by a rule you can read two rounds ahead.

use wnrpg_core::host::SeatId;
use wnrpg_core::{Dir, Hex};

/// A token's identity.
pub type TokenId = u32;

/// What kind of thing a token is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// Carries a flame: lights lanterns, sets fires.
    Lamplighter,
    /// Strong: shoves twice as far, clears briar by hand, carries at speed.
    Hauler,
    /// Sharp-eyed: sees far, throws switches from afar, whistles moths off.
    Surveyor,
    /// The night tram. Heavy, tireless, on rails.
    Tram,
    /// Drawn to light. Eats it.
    Moth,
    /// Wants salvage. Remembers who was kind.
    Scrapper,
}

impl Kind {
    /// The three crew kinds, in the order they join.
    pub const CREW: [Self; 3] = [Self::Lamplighter, Self::Hauler, Self::Surveyor];

    #[must_use]
    pub const fn is_crew(self) -> bool {
        matches!(self, Self::Lamplighter | Self::Hauler | Self::Surveyor)
    }

    #[must_use]
    pub const fn max_hp(self) -> u8 {
        match self {
            Self::Lamplighter | Self::Hauler => 3,
            Self::Surveyor | Self::Scrapper => 2,
            Self::Moth => 1,
            Self::Tram => 9,
        }
    }

    /// Steps a turn, unburdened.
    #[must_use]
    pub const fn moves(self) -> u8 {
        match self {
            Self::Lamplighter | Self::Hauler | Self::Surveyor | Self::Scrapper => 3,
            Self::Moth => 2,
            Self::Tram => 4,
        }
    }

    /// How far it sees. On open ground nobody on the crew sees less far than
    /// they can walk, so a round is never cut short just by the dark; where
    /// something is in the way they may still step into it, or look out.
    #[must_use]
    pub const fn sight(self) -> i32 {
        match self {
            Self::Lamplighter | Self::Hauler | Self::Scrapper => 3,
            Self::Surveyor => 4,
            Self::Moth | Self::Tram => 0,
        }
    }

    /// Never knocked about, never hurt, never stopped by other tokens.
    #[must_use]
    pub const fn heavy(self) -> bool {
        matches!(self, Self::Tram)
    }

    #[must_use]
    pub const fn flies(self) -> bool {
        matches!(self, Self::Moth)
    }

    /// What it is called, for labels and the log.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lamplighter => "Lamplighter",
            Self::Hauler => "Hauler",
            Self::Surveyor => "Surveyor",
            Self::Tram => "Night tram",
            Self::Moth => "Moth",
            Self::Scrapper => "Scrapper",
        }
    }
}

/// How a scrapper feels about the crew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Wary,
    Friendly,
    Hostile,
}

/// Trust at or above this is friendship.
pub const FRIENDLY: i8 = 2;
/// Trust at or below this is a grudge.
pub const HOSTILE: i8 = -2;

/// One token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub id: TokenId,
    pub kind: Kind,
    pub at: Hex,
    pub hp: u8,
    /// The seat that gives it orders, if any.
    pub owner: Option<SeatId>,
    /// Holding a crate.
    pub carrying: bool,
    /// Not yet woken (crew who start the night asleep).
    pub asleep: bool,
    /// Knocked out: crew at zero, until rallied.
    pub down: bool,
    /// Off the board for good: a moth burnt up, a scrapper gone home.
    pub gone: bool,
    /// Which way it last went: the tram's direction of travel.
    pub heading: Dir,
    /// A scrapper's regard for the crew.
    pub trust: i8,
    /// A moth spooked by noise: it flees next round.
    pub spooked: bool,
    /// The cells its other cars stand on, from the front back. Only the
    /// tram has any.
    pub tail: Vec<Hex>,
    /// Crates on the tram's flatcar.
    pub cargo: u8,
}

/// The most crates the tram's flatcar holds.
pub const CARGO_MAX: u8 = 4;

impl Token {
    #[must_use]
    pub const fn new(id: TokenId, kind: Kind, at: Hex) -> Self {
        Self {
            id,
            kind,
            at,
            hp: kind.max_hp(),
            owner: None,
            carrying: false,
            asleep: false,
            down: false,
            gone: false,
            heading: Dir::E,
            trust: 0,
            spooked: false,
            tail: Vec::new(),
            cargo: 0,
        }
    }

    /// Every cell it fills, front first.
    pub fn cells(&self) -> impl Iterator<Item = Hex> + '_ {
        std::iter::once(self.at).chain(self.tail.iter().copied())
    }

    /// Whether any part of it stands on `h`.
    #[must_use]
    pub fn covers(&self, h: Hex) -> bool {
        self.at == h || self.tail.contains(&h)
    }

    /// On the board and able to do anything at all.
    #[must_use]
    pub const fn active(&self) -> bool {
        !self.gone && !self.down && !self.asleep
    }

    /// Steps it may take this turn.
    #[must_use]
    pub const fn moves(&self) -> u8 {
        let base = self.kind.moves();
        if self.carrying && !matches!(self.kind, Kind::Hauler) {
            base - 1
        } else {
            base
        }
    }

    #[must_use]
    pub const fn mood(&self) -> Mood {
        if self.trust >= FRIENDLY {
            Mood::Friendly
        } else if self.trust <= HOSTILE {
            Mood::Hostile
        } else {
            Mood::Wary
        }
    }

    /// Whether these two would come to blows: crew and a hostile scrapper.
    #[must_use]
    pub fn enemies(&self, other: &Self) -> bool {
        let grudge = |s: &Self, c: &Self| {
            s.kind == Kind::Scrapper && s.mood() == Mood::Hostile && c.kind.is_crew()
        };
        grudge(self, other) || grudge(other, self)
    }
}
