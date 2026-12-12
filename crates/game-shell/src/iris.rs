//! The iris of night a prototype opens out of.

use macroquad::color::Color;

use crate::ui::{FRAME_H, FRAME_W, Frame, MqVec2, with_alpha};

/// Nightmode wallpaper, from wirenook's press kit.
pub const NIGHT: Color = Color::new(11.0 / 255.0, 12.0 / 255.0, 37.0 / 255.0, 1.0);
/// The rim of light around the opening.
pub const ICE: Color = Color::new(215.0 / 255.0, 251.0 / 255.0, 1.0, 1.0);

/// The iris opening onto a prototype once it has loaded.
pub const REVEAL_SECS: f32 = 0.45;

/// The iris opening onto a prototype that has just loaded, laid over its
/// first frames. `age` is seconds since it started.
pub fn reveal(frame: &Frame, age: f32) {
    draw(
        frame,
        MqVec2::new(FRAME_W * 0.5, FRAME_H * 0.5),
        1.0 - (1.0 - (age / REVEAL_SECS).clamp(0.0, 1.0)).powi(3),
    );
}

/// Night everywhere outside a circle around `centre`, in frame units, open
/// by `open`: `0` is shut, `1` clears the whole frame.
pub fn draw(frame: &Frame, centre: MqVec2, open: f32) {
    if open >= 1.0 {
        return;
    }
    let reach = cover(centre);
    let radius = open * reach;
    frame.arc(frame.at(centre), radius, reach, 0.0, 360.0, NIGHT);
    frame.arc(
        frame.at(centre),
        radius,
        3.0,
        0.0,
        360.0,
        with_alpha(ICE, 1.0 - open),
    );
}

/// How far a circle around `centre` has to reach to cover the frame.
#[must_use]
pub fn cover(centre: MqVec2) -> f32 {
    [
        MqVec2::ZERO,
        MqVec2::new(FRAME_W, 0.0),
        MqVec2::new(0.0, FRAME_H),
        MqVec2::new(FRAME_W, FRAME_H),
    ]
    .iter()
    .map(|&corner| corner.distance(centre))
    .fold(0.0, f32::max)
}
