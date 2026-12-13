//! The embellished UI, in wirenook's dress, at pixel scale.
//!
//! wirenook's windows have a striped fill, a double border, chips along
//! the top line, tick rulers and four-pointed sparkles (see the menu, and
//! wirenook.net/style). Here they are redrawn for a night scene: dark
//! glass with violet stripes, an ice outer line and a violet inner one,
//! gems at the corners, and three chips set into the top line in the
//! panel's accent colour. The rulers belong to the drawing board, so they
//! run down the two sides of the map ([`ruler`]) and nowhere else.
//! Ornament is welcome; it never sits where words do.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::texture::Texture2D;

use super::palette::{ICE, INK, LAVENDER, NIGHT_HIGH, VIOLET, alpha, mix};
use super::pixel::{dot, fill, mask, pattern, rect};

/// Textures the chrome needs, made once.
pub struct Chrome {
    stripes: Texture2D,
    pub dither: Texture2D,
    pub dither_fine: Texture2D,
}

impl Chrome {
    #[must_use]
    pub fn new() -> Self {
        Self {
            stripes: mask(&[
                "##......", ".##.....", "..##....", "...##...", "....##..", ".....##.", "......##",
                "#......#",
            ]),
            dither: mask(&["#.#.", "....", ".#.#", "...."]),
            dither_fine: mask(&["#.", ".#"]),
        }
    }

    /// A panel: shadow, striped glass, double border, corner gems, and a
    /// run of chips on the top line in the accent colour.
    pub fn panel(&self, r: Rect, accent: Color, clock: f32) {
        let (x, y, w, h) = (r.x.floor(), r.y.floor(), r.w.round(), r.h.round());
        rect(x + 2.0, y + 2.0, w, h, alpha(INK, 0.7));
        rect(x, y, w, h, alpha(NIGHT_HIGH, 0.95));
        let quad = [
            vec2(x, y),
            vec2(x + w, y),
            vec2(x + w, y + h),
            vec2(x, y + h),
        ];
        pattern(&quad, &self.stripes, alpha(VIOLET, 0.35));
        // Double border.
        frame_lines(x, y, w, h, alpha(ICE, 0.85));
        frame_lines(x + 2.0, y + 2.0, w - 4.0, h - 4.0, alpha(VIOLET, 0.9));
        // The chips, long to short, set into the top line.
        let mut cx = x + 5.0;
        for (i, len) in [9.0, 5.0, 2.0].into_iter().enumerate() {
            rect(cx - 1.0, y, len + 2.0, 1.0, INK);
            rect(
                cx,
                y - 1.0,
                len,
                2.0,
                mix(accent, LAVENDER, i as f32 * 0.35),
            );
            cx += len + 2.0;
        }
        // Corner gems, one of which glints now and then.
        let corners = [
            vec2(x, y),
            vec2(x + w - 1.0, y),
            vec2(x, y + h - 1.0),
            vec2(x + w - 1.0, y + h - 1.0),
        ];
        let glint = ((clock * 0.7).floor() as usize) % 4;
        for (i, c) in corners.into_iter().enumerate() {
            gem(c, accent);
            if i == glint && (clock * 0.7).fract() < 0.25 {
                sparkle(c, 3.0, alpha(ICE, 0.9));
            }
        }
    }

    /// A key cap: a bevelled button. `hot` when pointed at, `lit` when it
    /// is the thing to press now, `enabled` when pressing would do anything.
    pub fn button(&self, r: Rect, accent: Color, hot: bool, lit: bool, enabled: bool, clock: f32) {
        let (x, y, w, h) = (r.x.floor(), r.y.floor(), r.w.round(), r.h.round());
        let base = if enabled { INK } else { alpha(INK, 0.6) };
        rect(x + 1.0, y + 2.0, w, h, alpha(super::palette::NIGHT, 0.8));
        rect(x, y, w, h, base);
        rect(
            x + 1.0,
            y + 1.0,
            w - 2.0,
            1.0,
            alpha(ICE, if enabled { 0.35 } else { 0.1 }),
        );
        let edge = if hot || lit {
            mix(
                accent,
                ICE,
                if hot {
                    0.4
                } else {
                    0.5 + 0.5 * (clock * 4.0).sin() * 0.5
                },
            )
        } else if enabled {
            alpha(LAVENDER, 0.7)
        } else {
            alpha(LAVENDER, 0.25)
        };
        frame_lines(x, y, w, h, edge);
        if lit {
            let quad = [
                vec2(x + 1.0, y + 1.0),
                vec2(x + w - 1.0, y + 1.0),
                vec2(x + w - 1.0, y + h - 1.0),
                vec2(x + 1.0, y + h - 1.0),
            ];
            pattern(
                &quad,
                &self.dither_fine,
                alpha(accent, 0.18 + 0.1 * (clock * 4.0).sin()),
            );
            sparkle(
                vec2(x + w - 2.0, y + 1.0),
                2.0 + (clock * 3.0).sin().abs() * 1.5,
                alpha(ICE, 0.9),
            );
        }
    }
}

impl Default for Chrome {
    fn default() -> Self {
        Self::new()
    }
}

/// An engineering rule down one side of the map.
///
/// A tick every `unit` pixels, longer on the fives, marked off from `zero` and running from
/// `top` to `bottom`. `inward` is the way the ticks point, 1 or -1. It is
/// marked from a point on the map, so it slides as the map does.
pub fn ruler(x: f32, (top, bottom): (f32, f32), zero: f32, unit: f32, inward: f32) {
    let edge = if inward > 0.0 { x } else { x - 1.0 };
    rect(edge, top, 1.0, bottom - top, alpha(LAVENDER, 0.45));
    let first = ((top - zero) / unit).ceil() as i32;
    let last = ((bottom - zero) / unit).floor() as i32;
    for i in first..=last {
        let (len, strong) = match i.rem_euclid(10) {
            0 => (8.0, 0.85),
            5 => (5.0, 0.6),
            _ => (2.0, 0.4),
        };
        let y = (zero + i as f32 * unit).round();
        let from = if inward > 0.0 { x } else { x - len };
        rect(from, y, len, 1.0, alpha(LAVENDER, strong));
        if i == 0 {
            let tip = x + inward * 11.0;
            for k in 0..3 {
                let k = k as f32;
                rect(tip + inward * k, y - k, 1.0, 1.0 + 2.0 * k, alpha(ICE, 0.8));
            }
        }
    }
}

/// A one-pixel rectangle outline.
pub fn frame_lines(x: f32, y: f32, w: f32, h: f32, c: Color) {
    rect(x, y, w, 1.0, c);
    rect(x, y + h - 1.0, w, 1.0, c);
    rect(x, y, 1.0, h, c);
    rect(x + w - 1.0, y, 1.0, h, c);
}

/// A small diamond gem with a bright heart.
pub fn gem(p: Vec2, c: Color) {
    let p = p.floor();
    for (dx, dy) in [(0.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (0.0, 1.0)] {
        dot(p + vec2(dx, dy), c);
    }
    dot(p, ICE);
}

/// wirenook's four-pointed sparkle, `r` pixels to the tip.
pub fn sparkle(p: Vec2, r: f32, c: Color) {
    let p = p.floor();
    let n = r.round().max(1.0) as i32;
    dot(p, c);
    for i in 1..=n {
        let fade = alpha(c, c.a * (1.0 - i as f32 / (n as f32 + 1.0)));
        let d = i as f32;
        for off in [vec2(d, 0.0), vec2(-d, 0.0), vec2(0.0, d), vec2(0.0, -d)] {
            dot(p + off, fade);
        }
    }
}

/// A small pointy-topped hexagon, filled or hollow: a pip.
pub fn hex_pip(c: Vec2, r: f32, filled: bool, color: Color) {
    let pts: Vec<Vec2> = (0..6)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_6 + std::f32::consts::FRAC_PI_3 * i as f32
                - std::f32::consts::FRAC_PI_2
                + std::f32::consts::FRAC_PI_6;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    if filled {
        fill(&pts, color);
    }
    super::pixel::outline(&pts, if filled { mix(color, ICE, 0.4) } else { color });
}
