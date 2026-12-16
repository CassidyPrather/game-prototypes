//! Ship in a Bottle on its own: `cargo run -p ship-in-a-bottle`, from the
//! repository root so that it finds `assets/submarine/`.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::window::Conf;

fn conf() -> Conf {
    let size = |name: &str, or: i32| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(or)
    };
    Conf {
        window_width: size("SHIP_WIDTH", 1440),
        window_height: size("SHIP_HEIGHT", 810),
        ..game_shell::window("Ship in a Bottle")
    }
}

#[macroquad::main(conf)]
async fn main() {
    game_shell::play(ship_in_a_bottle::Game::load()).await;
}
