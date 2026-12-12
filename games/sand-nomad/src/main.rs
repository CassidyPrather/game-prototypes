//! Sand Nomad on its own: `cargo run -p sand-nomad`.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::window::Conf;

fn conf() -> Conf {
    game_shell::window("Sand Nomad")
}

#[macroquad::main(conf)]
async fn main() {
    game_shell::play(sand_nomad::Game::load().await).await;
}
