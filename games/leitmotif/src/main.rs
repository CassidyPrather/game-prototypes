//! Leitmotif on its own: `cargo run -p leitmotif`.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::window::Conf;

fn conf() -> Conf {
    game_shell::window("Leitmotif")
}

#[macroquad::main(conf)]
async fn main() {
    game_shell::play(leitmotif::Game::load().await).await;
}
