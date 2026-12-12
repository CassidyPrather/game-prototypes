//! What every prototype shares, and all that it needs to run on its own.
//!
//! - [`Game`] is what a prototype is, to whatever is running it.
//! - [`play`] runs one by itself. That is how wirenook.net serves them, one
//!   wasm file each, and how `cargo run -p <slug>` does.
//! - [`ui`] is the letterboxed frame they draw in.
//! - [`iris`] is the way in.
//! - [`back`] places the button that leaves a prototype for the menu. Only
//!   the menu (the `game-prototypes` binary) draws one, but a prototype has
//!   to leave room for it.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::color::BLACK;
use macroquad::time::get_frame_time;
use macroquad::window::{Conf, clear_background, next_frame, screen_height, screen_width};

pub mod back;
pub mod iris;
pub mod ui;

use crate::ui::{FRAME_H, FRAME_W, Frame, MqVec2};

/// What a prototype is to whatever runs it: [`play`], or the menu.
///
/// Deliberately thin: a prototype gathers its own input and owns its own
/// camera, palette and sound. Whatever runs it only decides *when* it runs and
/// hands it the frame to paint in.
pub trait Game {
    /// One frame of play, `dt` seconds long.
    fn update(&mut self, dt: f32);

    /// Paint inside the letterboxed frame.
    fn draw(&self, frame: &Frame);

    /// The player has left for the menu. The prototype stays in memory and
    /// will be updated again if they come back, but until then nothing
    /// calls it: this is the moment to stop anything that would otherwise
    /// go on sounding. Most have nothing to do.
    fn leave(&mut self) {}

    /// Whether Escape belongs to the prototype this frame rather than to the
    /// menu. Asked before every update; while it says yes, Escape is passed
    /// through to the prototype's own input and does not leave for the menu.
    /// For a prototype that uses Escape to close something of its own, and
    /// only while that something is open.
    fn wants_escape(&self) -> bool {
        false
    }

    /// Where the menu's back button sits when the window is too close to
    /// 4:3 to leave it a letterbox bar: the frame position of its centre,
    /// for a button up to [`back::ON_FRAME_SIDE`] across. The top-left
    /// corner, unless the prototype keeps something of its own there.
    fn back_spot(&self) -> MqVec2 {
        MqVec2::from(back::DEFAULT_SPOT)
    }
}

/// The window a prototype opens in, natively. The web ignores all of it.
#[must_use]
pub fn window(title: &str) -> Conf {
    Conf {
        window_title: title.to_owned(),
        window_width: FRAME_W as i32,
        window_height: FRAME_H as i32,
        high_dpi: true,
        ..Conf::default()
    }
}

/// Run one prototype, by itself, for as long as the window is open.
///
/// There is no menu to go back to, so there is no back button, Escape is the
/// prototype's own, and [`Game::leave`], [`Game::wants_escape`] and
/// [`Game::back_spot`] are never asked. On the web the way out is the
/// browser's.
pub async fn play(mut game: impl Game) {
    // Seconds since the prototype came on screen, while its iris is opening.
    let mut age = 0.0;
    loop {
        let dt = get_frame_time();
        let frame = Frame::fit(screen_width(), screen_height());
        clear_background(BLACK);
        game.update(dt);
        game.draw(&frame);
        if age < iris::REVEAL_SECS {
            iris::reveal(&frame, age);
            age += dt;
        }
        next_frame().await;
    }
}
