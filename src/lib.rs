//! The menu's own state, apart from the binary that draws it.
//!
//! The prototypes are crates of their own, under `games/`, and the binary
//! here links every one of them behind one menu. Each keeps the same split:
//! the *simulation* is pure, deterministic and dependency-light, and a thin
//! macroquad frontend turns input into a frame struct and state into shapes
//! and sound. The menu does too, and this is its pure half: [`shell`] says
//! which prototype it is pointing at.

pub mod shell;
