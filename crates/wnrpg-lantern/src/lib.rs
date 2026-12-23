//! Lantern Line: wnrpg's pilot.
//!
//! A night shift on an overgrown tram line. Three lamplighters, a hexagon
//! of land, nine rounds until dawn, and three neighbours who want other
//! things: a tram that keeps its schedule, moths that want light, and
//! scrappers who want salvage. Briar grows wherever it is dark.
//!
//! Everyone plans at once and then it all happens together, tick by tick,
//! under rigid rules (see [`run`]). There is no objective handed out: the
//! night watches what the crew keeps doing and asks for more of it (see
//! [`story`]).
//!
//! Pure and deterministic like the framework under it: a seed and the
//! orders in, the board and a list of [`event::Event`]s out.
//!
//! - [`map`]: the hand-made board, its cells and rails.
//! - [`token`]: who is on it.
//! - [`action`]: what each can do, offered by context.
//! - [`run`]: the night, and how a round plays out.
//! - [`brain`]: how the neighbours decide; forecasts and intents.
//! - [`story`]: the adaptive aspirations and the marks.
//! - [`bots`]: players for the tests.
//! - [`event`]: the beats a round is told in.

// Board coordinates and counts are small; casts between them are safe.
#![allow(
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation
)]
// A token's state is a handful of independent flags (asleep, down, gone,
// carrying, spooked); an enum would make impossible combinations possible
// to forget, not impossible to write.
#![allow(clippy::struct_excessive_bools)]
// Rules read better as one list in order than split to please a counter.
#![allow(clippy::too_many_lines)]

pub mod action;
pub mod bots;
pub mod brain;
pub mod event;
pub mod map;
pub mod run;
pub mod story;
pub mod token;

#[cfg(test)]
mod tests;

pub use action::Action;
pub use run::{Orders, Run, Settings, View};
