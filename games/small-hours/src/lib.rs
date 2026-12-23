//! Small Hours: keep one fire lit through one night, with nobody to help
//! but yourself, again.
//!
//! - [`night`] is the rules: the grid, the keepers, the shades, and the
//!   night lived once per keeper.
//! - [`nights`] is the eight nights, hand-made.
//! - [`solve`] is the exhaustive search that proves each night's par.
//! - [`ideas`] is what each night cannot be kept without.
//! - [`sfx`] is what it sounds like.
//!
//! Design, reasoning and open questions: `docs/SMALL_HOURS.md`.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

mod frontend;
pub mod ideas;
pub mod night;
pub mod nights;
pub mod sfx;
pub mod solve;

pub use frontend::{Game, emblem};
