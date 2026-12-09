//! The prototypes the shell can launch, and the little they have in common.
//!
//! Each prototype is a module here with a `Game` and an `emblem`. The
//! library's [`GameId`] is the list; these two matches are where a new one
//! gets wired in.

pub mod amoeba;
pub mod kitchen_garden;
pub mod lantern_line;
pub mod leitmotif;
pub mod sand_nomad;
pub mod small_hours;
pub mod space_trucking;
pub mod windfall;

use game_prototypes::shell::{GameId, back};

use crate::ui::{Frame, MqVec2};

/// What the shell needs of a prototype.
///
/// Deliberately thin: a prototype gathers its own input and owns its own
/// camera, palette and sound. The shell only decides *when* it runs and
/// hands it the frame to paint in.
pub trait Game {
    /// One frame of play, `dt` seconds long.
    fn update(&mut self, dt: f32);

    /// Paint inside the shell's letterboxed frame.
    fn draw(&self, frame: &Frame);

    /// The player has left for the menu. The prototype stays in memory and
    /// will be updated again if they come back, but until then nothing
    /// calls it: this is the moment to stop anything that would otherwise
    /// go on sounding. Most have nothing to do.
    fn leave(&mut self) {}

    /// Whether Escape belongs to the prototype this frame rather than to the
    /// shell. Asked before every update; while it says yes, Escape is passed
    /// through to the prototype's own input and does not leave for the menu.
    /// For a prototype that uses Escape to close something of its own, and
    /// only while that something is open.
    fn wants_escape(&self) -> bool {
        false
    }

    /// Where the shell's back button sits when the window is too close to
    /// 4:3 to leave it a letterbox bar: the frame position of its centre,
    /// for a button up to [`back::ON_FRAME_SIDE`] across. The top-left
    /// corner, unless the prototype keeps something of its own there.
    fn back_spot(&self) -> MqVec2 {
        MqVec2::from(back::DEFAULT_SPOT)
    }
}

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
        GameId::LanternLine => Box::new(lantern_line::Game::load().await),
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
    }
}
