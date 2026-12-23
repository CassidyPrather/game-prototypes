//! Ship in a Bottle: the rules.
//!
//! Three hijackers have chartered a submarine and mean to take it somewhere
//! its three crew think will kill them all. Then something outside starts
//! trying to kill them all anyway. The player plans two actions for each
//! hijacker, everybody's round resolves together, and what comes out is a
//! list of [`Moment`](round::Moment)s for a frontend to draw as a comic page.
//!
//! Pure and deterministic like every simulation here: no macroquad, no
//! clock, and every roll comes from a stream seeded by the game, the round
//! and who is rolling.
//!
//! - [`deck`]: the ship as square tiles on two decks, and who can get where.
//! - [`game`]: everything that is true at one moment.
//! - [`odds`]: what a roll needs, and the reasons, as the player reads them.
//! - [`act`]: what anybody can do, and whether they can do it now.
//! - [`round`]: a round playing out, and the questions it stops to ask.
//! - [`tide`]: the ship's own turn. Water, the beacon, and what is outside.
//! - [`brain`]: what the crew want, and what they do about it.
//! - [`bot`]: somebody to play the hijackers when nobody is.
//! - [`stakes`]: how much any of it matters.
//! - [`words`]: the few words any of it needs.
//!
//! The rules as they were handed over are `docs/submarine/RULES.md`. What
//! was changed on the way, and why, is `docs/SHIP_IN_A_BOTTLE.md`.

// Tiles are tiny signed coordinates that index small arrays.
#![allow(clippy::cast_sign_loss, clippy::cast_possible_wrap)]
// The rules are lists of cases in the order the rulebook gives them, and a
// case is easier to check against the book when it is not folded into its
// neighbour or split off into a function of its own.
#![allow(clippy::match_same_arms, clippy::too_many_lines)]
// Sums about tiles and odds, where the names are the ones on the diagram.
#![allow(clippy::many_single_char_names, clippy::similar_names)]
// A role is a list of things somebody can or cannot do.
#![allow(clippy::struct_excessive_bools)]
// Nothing here is const on purpose; it would be noise on every getter.
#![allow(clippy::missing_const_for_fn, clippy::must_use_candidate)]

pub mod act;
pub mod bot;
pub mod brain;
pub mod deck;
pub mod game;
pub mod odds;
pub mod opening;
pub mod round;
pub mod stakes;
pub mod tide;
pub mod words;

#[cfg(test)]
mod tests;

pub use act::{Act, Demand, Job, Mark, Mend, Plan, Planned};
pub use deck::{DoorId, RoomId, Tile};
pub use game::{Game, Hatch, Health, Id, Lamp, Machine, Side};
pub use odds::{Odds, Why};
pub use round::{Ask, Kind, Moment, Round};
pub use stakes::{Luck, Size, Stakes};
