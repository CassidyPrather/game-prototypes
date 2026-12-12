//! Amoeba Roguelike Remastered on its own: `cargo run -p amoeba`.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::window::Conf;

fn conf() -> Conf {
    game_shell::window("Amoeba Roguelike Remastered")
}

#[macroquad::main(conf)]
async fn main() {
    game_shell::play(amoeba::Game::load().await).await;
}
