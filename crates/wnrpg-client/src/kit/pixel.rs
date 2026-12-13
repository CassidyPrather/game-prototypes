//! Pixel-art helpers for the canvas: filled polygons, screen-space
//! patterns, and sprites drawn from rows of palette characters.

use std::cell::RefCell;
use std::collections::HashMap;

use macroquad::color::{Color, WHITE};
use macroquad::math::{Vec2, vec2};
use macroquad::models::{Mesh, Vertex, draw_mesh};
use macroquad::shapes::{draw_line, draw_rectangle, draw_triangle};
use macroquad::texture::{DrawTextureParams, FilterMode, Texture2D, draw_texture_ex};

/// A sprite: rows of palette characters, `.` for clear. Drawn standing on
/// the middle of its bottom row.
pub type Rows = &'static [&'static str];

/// Fill a convex polygon.
pub fn fill(points: &[Vec2], color: Color) {
    for i in 1..points.len().saturating_sub(1) {
        draw_triangle(points[0], points[i], points[i + 1], color);
    }
}

/// Outline a closed polygon with one-pixel lines.
pub fn outline(points: &[Vec2], color: Color) {
    for i in 0..points.len() {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        draw_line(a.x, a.y, b.x, b.y, 1.0, color);
    }
}

/// A one-pixel line.
pub fn line(a: Vec2, b: Vec2, color: Color) {
    draw_line(a.x, a.y, b.x, b.y, 1.0, color);
}

/// A dotted line: `on` pixels drawn, `off` skipped, starting `phase` in.
pub fn dotted(a: Vec2, b: Vec2, on: f32, off: f32, phase: f32, color: Color) {
    let len = a.distance(b);
    if len < 0.5 {
        return;
    }
    let dir = (b - a) / len;
    let mut t = -phase.rem_euclid(on + off);
    while t < len {
        let s = t.max(0.0);
        let e = (t + on).min(len);
        if e > s {
            line(a + dir * s, a + dir * e, color);
        }
        t += on + off;
    }
}

/// A filled rectangle snapped to whole pixels.
pub fn rect(x: f32, y: f32, w: f32, h: f32, color: Color) {
    draw_rectangle(x.floor(), y.floor(), w.round(), h.round(), color);
}

/// One pixel.
pub fn dot(p: Vec2, color: Color) {
    rect(p.x, p.y, 1.0, 1.0, color);
}

/// Lay a repeating texture over a convex polygon, in canvas space, so the
/// pattern lines up from cell to cell.
pub fn pattern(points: &[Vec2], texture: &Texture2D, tint: Color) {
    pattern_at(points, Vec2::ZERO, texture, tint);
}

/// The same, laid from `origin`: for things that scroll, so that the
/// pattern goes with them.
pub fn pattern_at(points: &[Vec2], origin: Vec2, texture: &Texture2D, tint: Color) {
    let size = vec2(texture.width(), texture.height());
    // Kept within one repeat of the canvas's corner: the texture only
    // repeats for coordinates above zero.
    let origin = vec2(origin.x.rem_euclid(size.x), origin.y.rem_euclid(size.y)) - size;
    let vertices: Vec<Vertex> = points
        .iter()
        .map(|p| {
            let uv = (*p - origin) / size;
            Vertex::new(p.x, p.y, 0.0, uv.x, uv.y, tint)
        })
        .collect();
    let mut indices = Vec::new();
    for i in 1..points.len().saturating_sub(1) {
        indices.extend_from_slice(&[0u16, i as u16, (i + 1) as u16]);
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: Some(texture.clone()),
    });
}

/// A small texture from rows of `#` (opaque) and `.` (clear), for patterns.
#[must_use]
pub fn mask(rows: &[&str]) -> Texture2D {
    let h = rows.len();
    let w = rows.first().map_or(0, |r| r.len());
    let mut rgba = Vec::with_capacity(w * h * 4);
    for row in rows {
        for c in row.chars() {
            let a = if c == '#' { 255 } else { 0 };
            rgba.extend_from_slice(&[255, 255, 255, a]);
        }
    }
    let t = Texture2D::from_rgba8(w as u16, h as u16, &rgba);
    t.set_filter(FilterMode::Nearest);
    t
}

/// Sprites baked into textures on first use.
#[derive(Default)]
pub struct Sprites {
    cache: RefCell<HashMap<u64, Texture2D>>,
}

fn key(rows: Rows, palette: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ palette;
    for row in rows {
        for b in row.bytes().chain(std::iter::once(b'|')) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

impl Sprites {
    /// Draw `rows` with its bottom-centre at `foot`, colours from
    /// `palette` (whose identity is `palette_id`), tinted and maybe
    /// mirrored.
    pub fn draw(
        &self,
        rows: Rows,
        palette_id: u64,
        palette: impl Fn(char) -> Option<Color>,
        foot: Vec2,
        tint: Color,
        flip: bool,
    ) {
        self.draw_scaled(rows, palette_id, palette, foot, tint, flip, 1);
    }

    /// [`Sprites::draw`] at a whole multiple of its size.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_scaled(
        &self,
        rows: Rows,
        palette_id: u64,
        palette: impl Fn(char) -> Option<Color>,
        foot: Vec2,
        tint: Color,
        flip: bool,
        scale: u8,
    ) {
        let k = key(rows, palette_id);
        let mut cache = self.cache.borrow_mut();
        let tex = cache.entry(k).or_insert_with(|| bake(rows, &palette));
        let k = f32::from(scale.max(1));
        let (w, h) = (tex.width() * k, tex.height() * k);
        draw_texture_ex(
            tex,
            (foot.x - (w / 2.0).floor()).round(),
            (foot.y - h).round(),
            tint,
            DrawTextureParams {
                flip_x: flip,
                dest_size: Some(vec2(w, h)),
                ..DrawTextureParams::default()
            },
        );
    }

    /// Size of a sprite, in pixels.
    #[must_use]
    pub fn size(rows: Rows) -> Vec2 {
        vec2(
            rows.first().map_or(0, |r| r.chars().count()) as f32,
            rows.len() as f32,
        )
    }
}

fn bake(rows: Rows, palette: &impl Fn(char) -> Option<Color>) -> Texture2D {
    let h = rows.len();
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let mut rgba = vec![0u8; w * h * 4];
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if let Some(col) = palette(c) {
                let i = (y * w + x) * 4;
                rgba[i] = (col.r * 255.0) as u8;
                rgba[i + 1] = (col.g * 255.0) as u8;
                rgba[i + 2] = (col.b * 255.0) as u8;
                rgba[i + 3] = (col.a * 255.0) as u8;
            }
        }
    }
    let t = Texture2D::from_rgba8(w as u16, h as u16, &rgba);
    t.set_filter(FilterMode::Nearest);
    t
}

/// White, for untinted sprites.
pub const PLAIN: Color = WHITE;
