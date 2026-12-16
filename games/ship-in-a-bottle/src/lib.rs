//! Ship in a Bottle: take a submarine from its crew, one comic page at a
//! time, while something outside takes it from you.
//!
//! The rules are `wnrpg-heist`, which is pure. This crate is the page they
//! are drawn on: it plans with them, plays a round of them, and turns the
//! list of moments that comes out into panels.

mod frontend;

pub use frontend::{Game, emblem};
