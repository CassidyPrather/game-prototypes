//! Small Hours on its own: `cargo run -p small-hours`.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::window::Conf;

fn conf() -> Conf {
    game_shell::window("Small Hours")
}

#[macroquad::main(conf)]
async fn main() {
    game_shell::play(small_hours::Game::load().await).await;
}
