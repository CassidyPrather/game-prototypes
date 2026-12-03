//! Words on the pixel canvas, in a pixel font.
//!
//! Text is drawn *into* the canvas, on the same pixel grid as the art,
//! in monogram (datagoblin, CC0): a 5x7 face with a 6-pixel advance and a
//! 10-pixel line, legible at one canvas pixel per font pixel and twice
//! that for titles. A smooth face over chunky art never sits right, and
//! it cannot be hidden by a card drawn over it; this can, because it is
//! just more pixels.
//!
//! Sizes are whole multiples of the font's own pixel: `put` takes a
//! scale, 1 for body text and 2 for titles. The large-text setting doubles
//! the text on cards that wrap (hover cards, notes, the log), where
//! there is room for it.
//!
//! monogram has no glyphs for typographic punctuation: keep strings to
//! plain ASCII (`-` not a dash, `...` not an ellipsis, `'` not a curly
//! quote).

use macroquad::color::Color;
use macroquad::math::Vec2;
use macroquad::text::{Font, TextParams, draw_text_ex, load_ttf_font_from_bytes};
use macroquad::texture::FilterMode;

use super::palette::{INK, alpha};

const FONT: &[u8] = include_bytes!("../../../../assets/fonts/monogram.ttf");

/// The font's design size, in pixels: drawn at a multiple of this it is
/// pixel-exact.
const EM: u16 = 16;
/// Horizontal advance of every glyph at scale 1 (monogram is monospaced).
pub const ADVANCE: f32 = 6.0;
/// Baseline distance from a line's top at scale 1.
pub const ASCENT: f32 = 11.0;
/// Line spacing at scale 1.
pub const LINE: f32 = 10.0;
/// Height of a capital at scale 1, from its top to the baseline.
pub const CAP: f32 = 7.0;

/// Where text sits relative to its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Centre,
    Right,
}

/// The pixel font.
pub struct Text {
    font: Font,
    /// Whether wrapped card text is drawn at twice the size.
    pub large: bool,
}

impl Text {
    #[must_use]
    pub fn new() -> Self {
        let mut font = load_ttf_font_from_bytes(FONT).expect("the vendored font parses");
        font.set_filter(FilterMode::Nearest);
        Self { font, large: false }
    }

    /// The scale for wrapped card text: 1, or 2 with large text on.
    #[must_use]
    pub const fn card(&self) -> u8 {
        if self.large { 2 } else { 1 }
    }

    /// Draw `text` with its baseline at `at` (canvas pixels), at a whole
    /// `scale`, with a one-pixel shadow.
    pub fn put(&self, text: &str, at: Vec2, scale: u8, color: Color, align: Align) {
        let s = f32::from(scale.max(1));
        let w = self.width(text, scale);
        let x = match align {
            Align::Left => at.x,
            Align::Centre => at.x - (w / 2.0).floor(),
            Align::Right => at.x - w,
        }
        .round();
        let y = at.y.round();
        let params = |color| TextParams {
            font: Some(&self.font),
            font_size: EM * u16::from(scale.max(1)),
            font_scale: 1.0,
            color,
            ..TextParams::default()
        };
        draw_text_ex(text, x + s, y + s, params(alpha(INK, 0.9 * color.a)));
        draw_text_ex(text, x, y, params(color));
    }

    /// Width of `text` at `scale`, in canvas pixels.
    #[must_use]
    pub fn width(&self, text: &str, scale: u8) -> f32 {
        text.chars().count() as f32 * ADVANCE * f32::from(scale.max(1))
    }

    /// Break `text` into lines no wider than `width` canvas pixels.
    #[must_use]
    pub fn wrap(&self, text: &str, scale: u8, width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split_whitespace() {
            let trial = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if self.width(&trial, scale) > width && !line.is_empty() {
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
}

impl Default for Text {
    fn default() -> Self {
        Self::new()
    }
}

/// Line spacing at a scale, in canvas pixels.
#[must_use]
pub fn line_height(scale: u8) -> f32 {
    LINE * f32::from(scale.max(1))
}
