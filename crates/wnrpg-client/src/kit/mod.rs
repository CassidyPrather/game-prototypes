//! The framework's frontend kit, in wirenook's dress.

pub mod audio;
pub mod canvas;
pub mod chrome;
pub mod iso;
pub mod palette;
pub mod pixel;
pub mod text;

use macroquad::math::{Vec2, vec2};

/// The letterboxed design frame, in frame units.
pub const FRAME_W: f32 = 800.0;
/// See [`FRAME_W`].
pub const FRAME_H: f32 = 600.0;

/// Where the 800x600 design frame sits on the window: the same letterbox
/// the menu shell uses, so a game drawn through this lines up with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// Top-left of the frame, in screen pixels.
    pub origin: Vec2,
    /// Screen pixels per frame unit.
    pub scale: f32,
    /// The whole window, in screen pixels.
    pub window: Vec2,
}

impl Viewport {
    /// Fit the frame into a window of this size.
    #[must_use]
    pub fn fit(w: f32, h: f32) -> Self {
        let scale = (w / FRAME_W).min(h / FRAME_H).max(f32::EPSILON);
        Self {
            origin: vec2((w - FRAME_W * scale) * 0.5, (h - FRAME_H * scale) * 0.5),
            scale,
            window: vec2(w, h),
        }
    }

    /// The current window's viewport.
    #[must_use]
    pub fn current() -> Self {
        Self::fit(
            macroquad::window::screen_width(),
            macroquad::window::screen_height(),
        )
    }

    /// A frame position, in screen pixels.
    #[must_use]
    pub fn at(&self, frame: Vec2) -> Vec2 {
        self.origin + frame * self.scale
    }

    /// A screen position, in frame units.
    #[must_use]
    pub fn frame_pos(&self, screen: Vec2) -> Vec2 {
        (screen - self.origin) / self.scale
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_letterboxes_and_maps_back() {
        let vp = Viewport::fit(1600.0, 900.0);
        assert!((vp.scale - 1.5).abs() < 1e-6);
        assert!((vp.origin.x - 200.0).abs() < 1e-4);
        let p = vec2(123.0, 456.0);
        assert!((vp.frame_pos(vp.at(p)) - p).length() < 1e-3);
    }
}
