//! Lantern Line on its own: `cargo run -p lantern-line`, from the repository
//! root so it finds `assets/wnrpg/sfx/`.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::window::Conf;

fn conf() -> Conf {
    Conf {
        window_width: 1200,
        window_height: 900,
        ..game_shell::window("Lantern Line")
    }
}

#[macroquad::main(conf)]
async fn main() {
    game_shell::play(lantern_line::Game::load().await).await;
}
