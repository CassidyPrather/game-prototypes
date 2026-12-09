//! Status modifiers: what is true of a token right now, as icons.
//!
//! A status is a small chip with an icon, drawn beside a crew member in
//! the timeline, over tokens on the map when details are on, and in hover
//! cards. Pointing at a chip names it. This replaces words in brackets
//! ("(asleep)") and scales: a new condition is one more variant here, and
//! anything with a count (hurt, for now) shows the count on the chip.
//!
//! Statuses are read off the token, not stored: the rules stay the single
//! source of truth.

use macroquad::color::Color;
use wnrpg_lantern::token::{Kind, Mood, Token};

use super::art::icon;
use crate::kit::palette::{BANANA, CYAN, DANGER, ICE, LAVENDER, MAGENTA, PINK};
use crate::kit::pixel::Rows;

/// One condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Asleep,
    Down,
    /// Hit points lost.
    Hurt(u8),
    Carrying,
    Friendly,
    Hostile,
    Spooked,
}

impl Status {
    #[must_use]
    pub const fn icon(self) -> Rows {
        match self {
            Self::Asleep => icon::SLEEP,
            Self::Down => icon::DOWN,
            Self::Hurt(_) => icon::HURT,
            Self::Carrying => icon::HAULER,
            Self::Friendly => icon::HEART,
            Self::Hostile => icon::SPIKE,
            Self::Spooked => icon::HEAR,
        }
    }

    #[must_use]
    pub const fn colour(self) -> Color {
        match self {
            Self::Asleep => ICE,
            Self::Down | Self::Hurt(_) => DANGER,
            Self::Carrying => BANANA,
            Self::Friendly => CYAN,
            Self::Hostile => MAGENTA,
            Self::Spooked => PINK,
        }
    }

    /// Its name, and what to do about it, tersely.
    #[must_use]
    pub fn name(self) -> String {
        match self {
            Self::Asleep => "Asleep. Rally.".to_owned(),
            Self::Down => "Down. Rally.".to_owned(),
            Self::Hurt(n) => format!("Hurt -{n}"),
            Self::Carrying => "Carrying".to_owned(),
            Self::Friendly => "Friendly".to_owned(),
            Self::Hostile => "Grudge".to_owned(),
            Self::Spooked => "Spooked".to_owned(),
        }
    }

    /// A count to print on the chip, if any.
    #[must_use]
    pub const fn count(self) -> Option<u8> {
        match self {
            Self::Hurt(n) => Some(n),
            _ => None,
        }
    }
}

/// Everything true of a token, most pressing first.
#[must_use]
pub fn of(t: &Token) -> Vec<Status> {
    let mut out = Vec::new();
    if t.asleep {
        out.push(Status::Asleep);
    }
    if t.down {
        out.push(Status::Down);
    }
    let lost = t.kind.max_hp().saturating_sub(t.hp);
    if lost > 0 && !t.down && !matches!(t.kind, Kind::Tram | Kind::Moth) {
        out.push(Status::Hurt(lost));
    }
    if t.carrying {
        out.push(Status::Carrying);
    }
    if t.kind == Kind::Scrapper {
        match t.mood() {
            Mood::Friendly => out.push(Status::Friendly),
            Mood::Hostile => out.push(Status::Hostile),
            Mood::Wary => {}
        }
    }
    if t.spooked {
        out.push(Status::Spooked);
    }
    out
}

/// Lavender, for chips' frames.
pub const FRAME: Color = LAVENDER;
