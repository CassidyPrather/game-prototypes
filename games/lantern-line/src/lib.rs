//! Lantern Line, wnrpg's pilot, as a prototype.
//!
//! The pilot lives in its own crates (`crates/wnrpg-*`) so that working on
//! it never rebuilds the other prototypes; this is only the adapter from
//! the shell's [`Game`](game_shell::Game) to `wnrpg_client::LanternLine`. The
//! frontend letterboxes itself onto the same 800x600 frame the shell uses.

use game_shell::ui::{Frame, MqVec2};

/// The pilot, held by the shell.
pub struct Game {
    inner: wnrpg_client::LanternLine,
}

impl Game {
    /// Not async, unlike the other prototypes': nothing here waits.
    #[must_use]
    pub fn load() -> Self {
        Self {
            inner: wnrpg_client::LanternLine::load(),
        }
    }
}

impl game_shell::Game for Game {
    fn update(&mut self, dt: f32) {
        self.inner.update(dt);
    }

    fn draw(&self, _frame: &Frame) {
        self.inner.draw();
    }

    fn leave(&mut self) {
        self.inner.leave();
    }

    fn wants_escape(&self) -> bool {
        self.inner.wants_escape()
    }

    /// The top-left corner holds the night's gauge, so the back button
    /// sits in the gap at the top, between it and the aspiration.
    fn back_spot(&self) -> MqVec2 {
        MqVec2::new(268.0, 30.0)
    }
}

/// The menu's card: a little floating hexagon with a lantern lit.
pub fn emblem(frame: &Frame, centre: MqVec2, width: f32, clock: f32) {
    wnrpg_client::emblem(centre, width * frame.scale(), clock);
}
