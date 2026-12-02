//! wnrpg: a framework for hex tactics with simultaneous turns.
//!
//! Pure, deterministic and std-only, like every simulation in this
//! repository: no macroquad, no clock, no ambient randomness. A game built
//! on it (the first is the pilot, `wnrpg-lantern`) owns its own state and
//! turn loop and borrows these pieces:
//!
//! - [`hex`]: axial coordinates, directions, rings, lines, rotation.
//! - [`grid`]: per-cell storage over a map drawn as offset rows.
//! - [`fov`]: line of sight over a height field.
//! - [`motion`]: simultaneous moves and pushes, with rigid rules for
//!   clashes, swaps, blocks and rams.
//! - [`plan`]: tick-by-tick plans, budgets and the order a tick's phases
//!   run in.
//! - [`rng`]: seeded, forkable randomness.
//! - [`host`]: seats, views and orders — the line between a client and the
//!   authority, where fog of war is enforced.
//!
//! See `docs/WNRPG.md` for the architecture and where it is going.

// Grid coordinates are small signed numbers that index small vectors and
// feed float geometry; the casts between them cannot overflow at map size.
#![allow(clippy::cast_sign_loss, clippy::cast_possible_wrap)]
// Geometry reads better as written than as mul_add chains.
#![allow(clippy::suboptimal_flops)]
// A resolver is a list of rules in order; splitting it hides the order.
#![allow(clippy::too_many_lines)]

pub mod fov;
pub mod grid;
pub mod hex;
pub mod host;
pub mod motion;
pub mod plan;
pub mod rng;

pub use hex::{Dir, Hex};
