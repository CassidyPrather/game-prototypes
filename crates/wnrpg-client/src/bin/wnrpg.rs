//! Lantern Line on its own, without the menu: `cargo run -p wnrpg-client`.
//!
//! Building only the wnrpg crates, this is the fast loop for working on
//! the pilot: a change here never rebuilds the other prototypes. Run it
//! from the repository root so it finds `assets/wnrpg/sfx/`.

use macroquad::color::BLACK;
use macroquad::time::get_frame_time;
use macroquad::window::{Conf, clear_background, next_frame};
use wnrpg_client::LanternLine;

fn conf() -> Conf {
    Conf {
        window_title: "Lantern Line".to_owned(),
        window_width: 1200,
        window_height: 900,
        high_dpi: true,
        ..Conf::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    let mut game = LanternLine::load().await;
    loop {
        clear_background(BLACK);
        game.update(get_frame_time());
        game.draw();
        next_frame().await;
    }
}
