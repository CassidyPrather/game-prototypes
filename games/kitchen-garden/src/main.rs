//! Kitchen Garden on its own: `cargo run -p kitchen-garden`.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::window::Conf;

fn conf() -> Conf {
    game_shell::window("Kitchen Garden")
}

#[macroquad::main(conf)]
async fn main() {
    game_shell::play(kitchen_garden::Game::load().await).await;
}
