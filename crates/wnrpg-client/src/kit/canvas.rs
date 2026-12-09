//! The pixel canvas, laid over the frame whole.
//!
//! A small render target everything pixel-art is drawn into at one canvas
//! pixel per art pixel, so every pixel on screen is the same size. Crisp
//! text goes over it afterwards, at the screen's own resolution (see
//! [`super::text`]).

use macroquad::camera::{Camera2D, set_camera, set_default_camera};
use macroquad::color::{Color, WHITE};
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::texture::{
    DrawTextureParams, FilterMode, RenderTarget, RenderTargetParams, draw_texture_ex,
    render_target_ex,
};
use macroquad::window::clear_background;

use super::{FRAME_H, FRAME_W, Viewport};

/// Canvas size, in canvas pixels.
pub const W: f32 = 400.0;
/// See [`W`].
pub const H: f32 = 300.0;
/// Frame units per canvas pixel.
pub const SCALE: f32 = FRAME_W / W;

/// A render target the size of the canvas.
pub struct Canvas {
    target: RenderTarget,
}

impl Canvas {
    #[must_use]
    pub fn new() -> Self {
        let target = render_target_ex(
            W as u32,
            H as u32,
            // No multisampling: WebGL 1 has no resolve pass, and pixel art
            // wants hard edges anyway.
            RenderTargetParams {
                sample_count: 0,
                depth: false,
            },
        );
        target.texture.set_filter(FilterMode::Nearest);
        Self { target }
    }

    /// Draw into the canvas until [`Canvas::end`].
    pub fn begin(&self, background: Color) {
        let mut camera = Camera2D::from_display_rect(Rect::new(0.0, 0.0, W, H));
        camera.render_target = Some(self.target.clone());
        // A render target's rows run the other way from the screen's.
        camera.zoom.y = -camera.zoom.y;
        set_camera(&camera);
        clear_background(background);
    }

    /// Back to the screen, with the canvas laid over the frame.
    pub fn end(&self, vp: Viewport) {
        set_default_camera();
        draw_texture_ex(
            &self.target.texture,
            vp.origin.x,
            vp.origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(FRAME_W, FRAME_H) * vp.scale),
                flip_y: false,
                ..DrawTextureParams::default()
            },
        );
    }
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}

/// A canvas position, in screen pixels.
#[must_use]
pub fn to_screen(vp: Viewport, p: Vec2) -> Vec2 {
    vp.at(p * SCALE)
}

/// A screen position, in canvas pixels.
#[must_use]
pub fn from_screen(vp: Viewport, p: Vec2) -> Vec2 {
    vp.frame_pos(p) / SCALE
}
