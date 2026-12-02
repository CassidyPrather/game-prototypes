//! Crisp text over the pixel canvas.
//!
//! Pixel art reads well chunky; words do not. Text is queued while the
//! canvas is being drawn, in canvas coordinates, and then drawn at the
//! screen's own resolution over the finished canvas, in wirenook's body
//! face, Atkinson Hyperlegible: designed by the Braille Institute for low
//! vision, which is the right face for a game that wants to be readable.

use std::cell::RefCell;

use macroquad::color::Color;
use macroquad::math::Vec2;
use macroquad::text::{Font, TextParams, draw_text_ex, load_ttf_font_from_bytes, measure_text};

use super::Viewport;
use super::canvas::{SCALE, to_screen};

const FONT: &[u8] = include_bytes!("../../../../assets/fonts/AtkinsonHyperlegible-Bold.ttf");

/// Where text sits relative to its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Centre,
    Right,
}

#[derive(Clone, Debug)]
struct Cmd {
    text: String,
    at: Vec2,
    size: f32,
    color: Color,
    align: Align,
    shadow: bool,
}

/// Text queued during a frame, drawn over the canvas at its end.
pub struct Text {
    font: Font,
    queue: RefCell<Vec<Cmd>>,
    /// Multiplies every size: the large-text setting.
    pub zoom: f32,
}

impl Text {
    #[must_use]
    pub fn new() -> Self {
        let mut font = load_ttf_font_from_bytes(FONT).expect("the vendored font parses");
        font.set_filter(macroquad::texture::FilterMode::Linear);
        Self {
            font,
            queue: RefCell::new(Vec::new()),
            zoom: 1.0,
        }
    }

    /// Queue `text` at a canvas point (its baseline), `size` canvas
    /// pixels tall.
    pub fn put(&self, text: &str, at: Vec2, size: f32, color: Color, align: Align) {
        self.queue.borrow_mut().push(Cmd {
            text: text.to_owned(),
            at,
            size,
            color,
            align,
            shadow: true,
        });
    }

    /// The width of `text` at `size`, in canvas pixels, at a reference
    /// scale (close enough for layout at any window size).
    #[must_use]
    pub fn width(&self, text: &str, size: f32) -> f32 {
        let px = (size * self.zoom * SCALE * 2.0).round() as u16;
        measure_text(text, Some(&self.font), px.max(1), 1.0).width / (SCALE * 2.0)
    }

    /// Break `text` into lines no wider than `width` canvas pixels.
    #[must_use]
    pub fn wrap(&self, text: &str, size: f32, width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            let trial = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if self.width(&trial, size) > width && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
                word.clone_into(&mut line);
            } else {
                line = trial;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    /// Drop text queued so far that would show through a card drawn over
    /// `r` (canvas pixels): words have no depth, so a card has to hide
    /// what it covers.
    pub fn occlude(&self, r: macroquad::math::Rect) {
        self.queue.borrow_mut().retain(|c| !r.contains(c.at));
    }

    /// Draw everything queued, over the canvas.
    pub fn flush(&self, vp: Viewport) {
        let cmds = std::mem::take(&mut *self.queue.borrow_mut());
        for c in cmds {
            let px = (c.size * self.zoom * SCALE * vp.scale).round().max(6.0) as u16;
            let dims = measure_text(&c.text, Some(&self.font), px, 1.0);
            let mut p = to_screen(vp, c.at);
            match c.align {
                Align::Left => {}
                Align::Centre => p.x -= dims.width / 2.0,
                Align::Right => p.x -= dims.width,
            }
            let params = |color| TextParams {
                font: Some(&self.font),
                font_size: px,
                color,
                ..TextParams::default()
            };
            if c.shadow {
                let off = (vp.scale * 1.2).max(1.0);
                draw_text_ex(
                    &c.text,
                    p.x + off,
                    p.y + off,
                    params(Color::new(0.04, 0.03, 0.12, 0.85)),
                );
            }
            draw_text_ex(&c.text, p.x, p.y, params(c.color));
        }
    }
}

impl Default for Text {
    fn default() -> Self {
        Self::new()
    }
}

/// The canvas height of a line of text at `size`.
#[must_use]
pub fn line_height(size: f32) -> f32 {
    (size * 1.3).round()
}

/// A canvas point nudged to sit text's baseline inside a box top.
#[must_use]
pub fn baseline(top: f32, size: f32) -> f32 {
    top + size
}
