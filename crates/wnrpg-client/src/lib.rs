//! wnrpg's client: what a seat sees and how it plays.
//!
//! - [`kit`] is the reusable part of the framework's frontend: wirenook's
//!   palette, a pixel canvas, an isometric hex camera that turns to any of
//!   six sides, the embellished UI pieces, crisp text over pixel art, and
//!   a sound bank loaded from files.
//! - [`lantern`] is the pilot's frontend, Lantern Line, built from the kit.
//!
//! Like every frontend in this repository, nothing here is unit-tested
//! against macroquad (its globals panic under `cargo test`); the rules it
//! shows live in `wnrpg-lantern`, and this crate only turns them into
//! pictures and sound. The pure helpers that *can* be tested are.

// Pixel and screen geometry converts between small floats and integers all
// the time; the values are bounded by the canvas.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss
)]
// Drawing code reads as the geometry it is; fused multiply-adds hide it.
#![allow(clippy::suboptimal_flops)]
// Pixel drawing is x, y, w, h and a colour, over and over.
#![allow(clippy::many_single_char_names)]
// Midpoints of small canvas coordinates cannot overflow.
#![allow(clippy::manual_midpoint)]
// A token's drawn state is a handful of independent flags.
#![allow(clippy::struct_excessive_bools)]
// Ticks along a ruler and dots along a line step a float to its end.
#![allow(clippy::while_float)]
// A frontend draws a lot of things in one place, in order.
#![allow(clippy::too_many_lines)]
// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

pub mod kit;
pub mod lantern;

pub use kit::Viewport;
pub use lantern::{LanternLine, emblem};
