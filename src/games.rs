//! The prototypes the menu can launch.
//!
//! Each is a crate under `games/` with a `Game` and an `emblem`. The
//! library's [`GameId`] is the list; these two matches are where a new one
//! gets wired in.

use game_prototypes::shell::GameId;
use game_shell::Game;
use game_shell::ui::{Frame, MqVec2};

/// Start a prototype.
///
/// Async because a prototype's sound bank is synthesised here and decoded by
/// the browser over several frames; the shell keeps what this returns so
/// that only happens once.
pub async fn load(id: GameId) -> Box<dyn Game> {
    match id {
        GameId::Leitmotif => Box::new(leitmotif::Game::load().await),
        GameId::SandNomad => Box::new(sand_nomad::Game::load().await),
        GameId::SpaceTrucking => Box::new(space_trucking::Game::load().await),
        GameId::KitchenGarden => Box::new(kitchen_garden::Game::load().await),
        GameId::Amoeba => Box::new(amoeba::Game::load().await),
        GameId::SmallHours => Box::new(small_hours::Game::load().await),
        GameId::Windfall => Box::new(windfall::Game::load().await),
        GameId::LanternLine => Box::new(lantern_line::Game::load()),
        GameId::ShipInABottle => Box::new(ship_in_a_bottle::Game::load()),
    }
}

/// Draw a prototype's mark, `width` frame units across and centred on
/// `centre`, a pixel position, without loading it. The menu is a picture book, so every
/// prototype draws its own page.
pub fn emblem(id: GameId, frame: &Frame, centre: MqVec2, width: f32, clock: f32) {
    match id {
        GameId::Leitmotif => leitmotif::emblem(frame, centre, width, clock),
        GameId::SandNomad => sand_nomad::emblem(frame, centre, width, clock),
        GameId::SpaceTrucking => space_trucking::emblem(frame, centre, width, clock),
        GameId::KitchenGarden => kitchen_garden::emblem(frame, centre, width, clock),
        GameId::Amoeba => amoeba::emblem(frame, centre, width, clock),
        GameId::SmallHours => small_hours::emblem(frame, centre, width, clock),
        GameId::Windfall => windfall::emblem(frame, centre, width, clock),
        GameId::LanternLine => lantern_line::emblem(frame, centre, width, clock),
        GameId::ShipInABottle => ship_in_a_bottle::emblem(frame, centre, width, clock),
    }
}
