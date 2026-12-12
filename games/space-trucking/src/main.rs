//! Space Trucking on its own: `cargo run -p space-trucking`.
//!
//! `--replay <file>` plays a flight-recorder tape back instead, and `--dev`
//! unlocks fast-forward (see `docs/SPACE_TRUCKING.md`). The web has no
//! arguments, so neither triggers there.

// macroquad runs everything on its one thread; nothing here is sent anywhere.
#![allow(clippy::future_not_send)]

use macroquad::window::Conf;

fn conf() -> Conf {
    game_shell::window("Space Trucking")
}

#[macroquad::main(conf)]
async fn main() {
    // Scoped so the non-Send `Args` iterator never lives across an await.
    let (replay_mode, replay_path) = {
        let mut args = std::env::args();
        (args.nth(1).as_deref() == Some("--replay"), args.next())
    };
    if replay_mode {
        space_trucking::replay_session(replay_path).await;
        return;
    }
    game_shell::play(space_trucking::Game::load().await).await;
}
