//! Drawing on the page: panels, words, icons, runes.
//!
//! Everything is in logical pixels. macroquad's shapes have hard edges, and
//! a comic is mostly edges, so lines and slanted panels here are drawn with
//! a soft pixel round them.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::models::{Mesh, Vertex, draw_mesh};
use macroquad::shapes::draw_rectangle;
use macroquad::text::{Font, TextParams, draw_text_ex, measure_text};
use macroquad::texture::Texture2D;

use super::assets::Fonts;
use super::palette::{PAPER, Palette};

/// How far apart runes are, for their size.
const RUNE: f32 = 1.3;

/// Where words hang from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Middle,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// Dela Gothic One: names, numbers and shouting.
    Shout,
    Plain,
    Bold,
    Black,
}

/// What everything is drawn with.
#[derive(Clone, Copy)]
pub struct Kit<'a> {
    pub fonts: &'a Fonts,
    pub ink: &'a Palette,
    /// Logical pixels to a unit of the design.
    pub u: f32,
}

/// The same colour, fainter.
#[must_use]
pub const fn fade(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

/// Part way from one colour to another.
#[must_use]
pub fn blend(a: Color, b: Color, t: f32) -> Color {
    let mix = |x: f32, y: f32| (y - x).mul_add(t, x);
    Color::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), mix(a.a, b.a))
}

fn vertex(p: Vec2, uv: Vec2, c: Color) -> Vertex {
    Vertex::new(p.x, p.y, 0.0, uv.x, uv.y, c)
}

fn send(vertices: Vec<Vertex>, indices: Vec<u16>, texture: Option<Texture2D>) {
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture,
    });
}

/// A convex shape, with its edge softened over a pixel.
pub fn fill(points: &[Vec2], colour: Color) {
    textured(points, colour, None, |_| Vec2::ZERO);
}

/// A convex shape with a picture in it. `uv` says which point of the picture
/// goes where.
pub fn picture(points: &[Vec2], texture: &Texture2D, colour: Color, uv: impl Fn(Vec2) -> Vec2) {
    textured(points, colour, Some(texture.clone()), uv);
}

fn textured(points: &[Vec2], colour: Color, texture: Option<Texture2D>, uv: impl Fn(Vec2) -> Vec2) {
    let n = points.len();
    if n < 3 {
        return;
    }
    let middle = points.iter().copied().sum::<Vec2>() / n as f32;
    let soft = 0.5;
    let mut vertices = Vec::with_capacity(n * 2);
    for i in 0..n {
        // Out along the corner: the average of the two edges' normals.
        let (a, p, b) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
        let out = |from: Vec2, to: Vec2| {
            let normal = (to - from).normalize_or_zero().perp();
            if normal.dot(p - middle) < 0.0 {
                -normal
            } else {
                normal
            }
        };
        let away = (out(a, p) + out(p, b)).normalize_or_zero() * soft;
        vertices.push(vertex(p - away, uv(p - away), colour));
        vertices.push(vertex(p + away, uv(p + away), fade(colour, 0.0)));
    }
    let mut indices = Vec::with_capacity(n * 9);
    let at = |i: usize| i as u16;
    for i in 1..n - 1 {
        indices.extend([0, at(i * 2), at(i * 2 + 2)]);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b, c, d) = (at(i * 2), at(i * 2 + 1), at(j * 2), at(j * 2 + 1));
        indices.extend([a, b, c, b, d, c]);
    }
    send(vertices, indices, texture);
}

/// A line through these points, with round ends and corners.
pub fn stroke(points: &[Vec2], width: f32, colour: Color) {
    let half = width * 0.5;
    for pair in points.windows(2) {
        let along = (pair[1] - pair[0]).normalize_or_zero();
        let (inner, outer) = (
            along.perp() * (half - 0.4).max(0.0),
            along.perp() * (half + 0.6),
        );
        let solid = [
            pair[0] - inner,
            pair[0] + inner,
            pair[1] + inner,
            pair[1] - inner,
        ];
        let faint = [
            pair[0] - outer,
            pair[0] + outer,
            pair[1] + outer,
            pair[1] - outer,
        ];
        let clear = fade(colour, 0.0);
        let vertices = solid
            .iter()
            .map(|&p| vertex(p, Vec2::ZERO, colour))
            .chain(faint.iter().map(|&p| vertex(p, Vec2::ZERO, clear)))
            .collect();
        send(
            vertices,
            vec![0, 1, 2, 0, 2, 3, 1, 5, 6, 1, 6, 2, 4, 0, 3, 4, 3, 7],
            None,
        );
    }
    if width > 1.6 {
        for &p in points {
            disc(p, half, colour);
        }
    }
}

/// A filled circle.
pub fn disc(at: Vec2, radius: f32, colour: Color) {
    let n = (radius * 1.6).clamp(8.0, 40.0) as usize;
    let points: Vec<Vec2> = (0..n)
        .map(|i| at + Vec2::from_angle(i as f32 / n as f32 * std::f32::consts::TAU) * radius)
        .collect();
    fill(&points, colour);
}

/// A rectangle's corners, clockwise from the top left.
#[must_use]
pub fn corners(r: Rect) -> [Vec2; 4] {
    [
        vec2(r.x, r.y),
        vec2(r.x + r.w, r.y),
        vec2(r.x + r.w, r.y + r.h),
        vec2(r.x, r.y + r.h),
    ]
}

/// Move every edge of a convex shape in by this much.
#[must_use]
pub fn inset(points: &[Vec2], by: f32) -> Vec<Vec2> {
    let n = points.len();
    let middle = points.iter().copied().sum::<Vec2>() / n as f32;
    let edge = |i: usize| {
        let (a, b) = (points[i], points[(i + 1) % n]);
        let along = (b - a).normalize_or_zero();
        let mut inward = along.perp();
        if inward.dot(middle - a) < 0.0 {
            inward = -inward;
        }
        (a + inward * by, along)
    };
    (0..n)
        .map(|i| {
            let ((p, u), (q, v)) = (edge((i + n - 1) % n), edge(i));
            let cross = u.perp_dot(v);
            if cross.abs() < 1e-4 {
                q
            } else {
                p + u * ((q - p).perp_dot(v) / cross)
            }
        })
        .collect()
}

impl Kit<'_> {
    const fn font(&self, face: Face) -> &Font {
        match face {
            Face::Shout => &self.fonts.shout,
            Face::Plain => &self.fonts.plain,
            Face::Bold => &self.fonts.bold,
            Face::Black => &self.fonts.black,
        }
    }

    /// How wide some words are. `size` is in design units.
    #[must_use]
    pub fn wide(&self, text: &str, face: Face, size: f32) -> f32 {
        let (font_size, font_scale) = Self::sized(size * self.u);
        measure_text(text, Some(self.font(face)), font_size, font_scale).width
    }

    /// Whole sizes only, so that the glyph cache stays small, and a scale for
    /// the rest.
    fn sized(px: f32) -> (u16, f32) {
        let whole = px.ceil().clamp(4.0, 200.0);
        (whole as u16, px / whole)
    }

    /// Words on a line. `at` is on the baseline.
    pub fn text(&self, text: &str, at: Vec2, face: Face, size: f32, colour: Color, align: Align) {
        self.turned(text, at, face, size, colour, align, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn turned(
        &self,
        text: &str,
        at: Vec2,
        face: Face,
        size: f32,
        colour: Color,
        align: Align,
        turn: f32,
    ) {
        let (font_size, font_scale) = Self::sized(size * self.u);
        let back = match align {
            Align::Left => 0.0,
            Align::Middle => self.wide(text, face, size) * 0.5,
            Align::Right => self.wide(text, face, size),
        };
        let at = at - Vec2::from_angle(turn) * back;
        draw_text_ex(
            text,
            at.x,
            at.y,
            TextParams {
                font: Some(self.font(face)),
                font_size,
                font_scale,
                rotation: turn,
                color: colour,
                ..TextParams::default()
            },
        );
    }

    /// Words with an outline, for shouting over a picture.
    pub fn shout(&self, text: &str, at: Vec2, size: f32, colour: Color, align: Align, turn: f32) {
        let out = size * self.u * 0.09;
        for i in 0..10 {
            let a = i as f32 * 0.628;
            let p = at + Vec2::from_angle(a) * out;
            self.turned(text, p, Face::Shout, size, self.ink.ink, align, turn);
        }
        self.turned(text, at, Face::Shout, size, colour, align, turn);
    }

    /// Words over as many lines as they need. How tall they came to.
    pub fn wrapped(&self, text: &str, r: Rect, face: Face, size: f32, colour: Color) -> f32 {
        let step = size * self.u * 1.3;
        let mut y = r.y + size * self.u;
        for line in self.lines(text, face, size, r.w) {
            self.text(&line, vec2(r.x, y), face, size, colour, Align::Left);
            y += step;
        }
        y - size * self.u - r.y
    }

    /// Words broken into lines no wider than this.
    #[must_use]
    pub fn lines(&self, text: &str, face: Face, size: f32, width: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let last = lines.last_mut().expect("there is always a line");
            let longer = if last.is_empty() {
                word.to_owned()
            } else {
                format!("{last} {word}")
            };
            if last.is_empty() || self.wide(&longer, face, size) <= width {
                *last = longer;
            } else {
                lines.push(word.to_owned());
            }
        }
        lines
    }

    /// A box with a heavy edge.
    pub fn boxed(&self, r: Rect, colour: Color, edge: f32) {
        let e = edge * self.u;
        draw_rectangle(r.x, r.y, r.w, r.h, self.ink.ink);
        draw_rectangle(
            r.x + e,
            r.y + e,
            e.mul_add(-2.0, r.w),
            e.mul_add(-2.0, r.h),
            colour,
        );
    }

    /// Paper with a heavy edge.
    pub fn paper(&self, r: Rect) {
        self.boxed(r, PAPER, 4.0);
    }

    /// An icon from a 24 by 24 grid, stroked.
    pub fn icon(&self, path: &str, at: Vec2, size: f32, colour: Color, weight: f32) {
        let k = size * self.u / 24.0;
        for line in trace(path) {
            let points: Vec<Vec2> = line
                .iter()
                .map(|&p| at + (p - vec2(12.0, 12.0)) * k)
                .collect();
            stroke(&points, weight * k, colour);
        }
    }

    /// A line of runes, `size` to a glyph, with its middle at `at`.
    pub fn runes(&self, text: &str, at: Vec2, size: f32, colour: Color, weight: f32, turn: f32) {
        let s = size * self.u;
        let gap = s * RUNE;
        let wide = gap * text.chars().count() as f32;
        let x = Vec2::from_angle(turn);
        let y = x.perp();
        for (i, c) in text.chars().enumerate().filter(|c| c.1 != ' ') {
            let left = (i as f32).mul_add(gap, -wide * 0.5) + s * 0.2;
            let points: Vec<Vec2> = rune(c)
                .iter()
                .map(|p| at + x * p.x.mul_add(s, left) + y * ((p.y - 0.5) * s * 1.4))
                .collect();
            stroke(&points, weight * self.u, colour);
        }
    }

    /// How wide a line of runes is.
    #[must_use]
    pub fn runes_wide(&self, text: &str, size: f32) -> f32 {
        text.chars().count() as f32 * size * RUNE * self.u
    }

    /// The odds, as a bar split at the chance of success. Without any it
    /// always works.
    pub fn odds(&self, r: Rect, total: Option<i32>, size: f32) {
        let e = 3.0 * self.u;
        draw_rectangle(r.x, r.y, r.w, r.h, self.ink.ink);
        let (x, y, w, h) = (r.x + e, r.y + e, e.mul_add(-2.0, r.w), e.mul_add(-2.0, r.h));
        draw_rectangle(x, y, w, h, PAPER);
        let chance = total.unwrap_or(100) as f32 / 100.0;
        draw_rectangle(x, y, w * chance, h, self.ink.hijackers);
        let base = size.mul_add(self.u * 0.36, r.y + r.h * 0.5);
        let Some(total) = total else {
            let at = vec2(x + 8.0 * self.u, base);
            self.text(
                "Always works",
                at,
                Face::Shout,
                size,
                self.ink.ink,
                Align::Left,
            );
            return;
        };
        draw_rectangle(w.mul_add(chance, x), y, e, h, self.ink.ink);
        let win = format!("{total}%");
        if w * chance > self.wide(&win, Face::Shout, size) + 10.0 * self.u {
            let at = vec2(8.0f32.mul_add(self.u, x), base);
            self.text(&win, at, Face::Shout, size, self.ink.ink, Align::Left);
        }
        let narrow = w.mul_add(chance, 0.0) <= self.wide(&win, Face::Shout, size) + 10.0 * self.u;
        if narrow {
            // No room in its own part: it goes just past it.
            let at = vec2(w.mul_add(chance, x) + 8.0 * self.u, base);
            self.text(&win, at, Face::Shout, size, self.ink.rust, Align::Left);
            return;
        }
        let lose = format!("{}%", 100 - total);
        let small = size * 0.8;
        if w * (1.0 - chance) > self.wide(&lose, Face::Shout, small) + 12.0 * self.u {
            let at = vec2(w.mul_add(chance, x) + 9.0 * self.u, base);
            self.text(&lose, at, Face::Shout, small, self.ink.ink, Align::Left);
        }
    }
}

/// A speech balloon: its middle, half its size, and where its tail ends.
pub fn balloon(k: &Kit, at: Vec2, half: Vec2, tip: Vec2) {
    let round = |extra: f32| -> Vec<Vec2> {
        (0..32)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 32.0;
                // Rounder than a box and squarer than an oval.
                let soft = |v: f32| v.signum() * v.abs().powf(0.6);
                at + vec2(
                    soft(a.cos()) * (half.x + extra),
                    soft(a.sin()) * (half.y + extra),
                )
            })
            .collect()
    };
    let way = (tip - at).normalize_or_zero();
    let up = (tip.y - at.y).signum();
    let side = (tip.x - at.x).signum();
    let root = at + vec2(half.x * 0.3 * side, half.y * 0.55 * up);
    let broad = half.y * 0.42;
    let tail = |extra: f32| {
        [
            root - vec2(broad + extra, 0.0),
            root + vec2(broad + extra, 0.0),
            tip + way * extra * 1.8,
        ]
    };
    let e = 3.5 * k.u;
    fill(&round(e), k.ink.ink);
    fill(&tail(e), k.ink.ink);
    fill(&round(0.0), PAPER);
    fill(&tail(0.0), PAPER);
}

/// Space Trucking's alphabet: four points on a 4 by 5 grid for each letter,
/// from a hash of it, in a glyph one wide and one tall.
#[must_use]
pub fn rune(c: char) -> [Vec2; 4] {
    let mut z = 0x00AD_5111_u64
        .wrapping_add(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(u64::from(u32::from(c)).wrapping_mul(0xBF58_476D_1CE4_E5B9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    [0, 16, 32, 48].map(|n| {
        vec2(
            ((z >> n) % 4) as f32 / 3.0,
            ((z >> (n + 8)) % 5) as f32 / 4.0,
        )
    })
}

/// An SVG path, as lines. Every command the icons use.
#[must_use]
pub fn trace(path: &str) -> Vec<Vec<Vec2>> {
    let mut read = Reader { rest: path };
    let mut lines: Vec<Vec<Vec2>> = Vec::new();
    let (mut at, mut start, mut handle) = (Vec2::ZERO, Vec2::ZERO, None);
    let mut command = 'M';
    while let Some(next) = read.command(command) {
        command = next;
        let from = if command.is_lowercase() {
            at
        } else {
            Vec2::ZERO
        };
        let mut bend = None;
        match command.to_ascii_uppercase() {
            'Z' => {
                if let Some(l) = lines.last_mut() {
                    l.push(start);
                }
                at = start;
                lines.push(vec![at]);
            }
            'M' => {
                at = from + read.pair();
                start = at;
                lines.push(vec![at]);
                // Pairs after a move are lines.
                command = if command == 'M' { 'L' } else { 'l' };
            }
            kind => {
                let mut points = Vec::new();
                match kind {
                    'H' => points.push(vec2(from.x + read.number(), at.y)),
                    'V' => points.push(vec2(at.x, from.y + read.number())),
                    'C' | 'S' => {
                        let a = if kind == 'C' {
                            from + read.pair()
                        } else {
                            handle.map_or(at, |h: Vec2| at * 2.0 - h)
                        };
                        let (b, to) = (from + read.pair(), from + read.pair());
                        bend = Some(b);
                        curve(&mut points, at, a, b, to);
                    }
                    'A' => {
                        let radii = read.pair();
                        let _ = read.number();
                        let (large, sweep) = (read.flag(), read.flag());
                        arc(&mut points, at, radii, large, sweep, from + read.pair());
                    }
                    _ => points.push(from + read.pair()),
                }
                at = points.last().copied().unwrap_or(at);
                if let Some(l) = lines.last_mut() {
                    l.extend(points);
                }
            }
        }
        handle = bend;
    }
    lines.retain(|l| l.len() > 1);
    lines
}

fn curve(out: &mut Vec<Vec2>, p: Vec2, a: Vec2, b: Vec2, q: Vec2) {
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let s = 1.0 - t;
        out.push(p * s * s * s + a * 3.0 * s * s * t + b * 3.0 * s * t * t + q * t * t * t);
    }
}

/// Part of an ellipse, the way SVG describes one: by where it ends.
fn arc(out: &mut Vec<Vec2>, p: Vec2, radii: Vec2, large: bool, sweep: bool, q: Vec2) {
    let half = (p - q) * 0.5;
    let over = (half / radii).length();
    let r = if over > 1.0 { radii * over } else { radii };
    let k = half / r;
    let d = k.length_squared();
    let reach = ((1.0 - d) / d.max(1e-12)).max(0.0).sqrt();
    let side = if large == sweep { -reach } else { reach };
    let c = vec2(side * k.y, -side * k.x);
    let middle = c * r + (p + q) * 0.5;
    let (from, to) = ((k - c).to_angle(), (-k - c).to_angle());
    let mut turn = to - from;
    if sweep && turn < 0.0 {
        turn += std::f32::consts::TAU;
    } else if !sweep && turn > 0.0 {
        turn -= std::f32::consts::TAU;
    }
    let steps = (turn.abs() * 4.0).ceil().max(2.0);
    for i in 1..=steps as usize {
        out.push(middle + Vec2::from_angle(turn.mul_add(i as f32 / steps, from)) * r);
    }
}

struct Reader<'a> {
    rest: &'a str,
}

impl Reader<'_> {
    fn skip(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', ',', '\n']);
    }

    /// The next command, or the last one again if there are more numbers.
    fn command(&mut self, last: char) -> Option<char> {
        self.skip();
        let c = self.rest.chars().next()?;
        if c.is_ascii_alphabetic() {
            self.rest = &self.rest[1..];
            return Some(c);
        }
        Some(last)
    }

    fn number(&mut self) -> f32 {
        self.skip();
        let mut dot = false;
        let end = self
            .rest
            .char_indices()
            .find(|&(i, c)| {
                let first_dot = c == '.' && !dot;
                dot |= c == '.';
                !(c.is_ascii_digit() || first_dot || (i == 0 && c == '-'))
            })
            .map_or(self.rest.len(), |(i, _)| i);
        let (n, rest) = self.rest.split_at(end);
        // Step over anything that is not a number at all, or it would be
        // read for ever.
        self.rest = if end == 0 {
            rest.get(1..).unwrap_or("")
        } else {
            rest
        };
        n.parse().unwrap_or(0.0)
    }

    /// An arc's flags are one digit each, and may touch what follows.
    fn flag(&mut self) -> bool {
        self.skip();
        let on = self.rest.starts_with('1');
        self.rest = self.rest.get(1..).unwrap_or("");
        on
    }

    fn pair(&mut self) -> Vec2 {
        vec2(self.number(), self.number())
    }
}

/// The icons, on a 24 by 24 grid.
pub mod icons {
    pub const WALK: &str = "M13.5 4.2a1.6 1.6 0 1 0 .1 0M12.5 8.5 9 11l-2 .5M12.5 8.5l.5 5-3 2.5-1.5 4.5M13 13.5l3 2 1 5M12.8 9l2.7 2.6 2.8-.4";
    pub const ENGAGE: &str = "M4 12h9M9.5 7.5 14 12l-4.5 4.5M17 5v14M20.5 5v14";
    pub const BREACH: &str =
        "M5 4v16M5 4h6M5 20h6M11 12h9M16.5 8.5 20 12l-3.5 3.5M9 8l2 2M9 16l2-2";
    pub const SHOOT: &str =
        "M3 13h11l4-3M14 13v3H9l-1.5 4H5l1-4M20 5l1.5-1.5M20.5 9H22.5M17.5 5 17 3";
    pub const USE: &str = "M4 5h16v10H4zM8 19h8M12 15v4M8 9l2 1.5L8 12M12.5 12H16";
    pub const MEND: &str = "M4.5 14.5l10-10a3.5 3.5 0 0 1 5 5l-10 10a3.5 3.5 0 0 1-5-5zM9.5 9.5l5 5M11 13h.01M13 11h.01";
    pub const ORDER: &str = "M4 5h16v10h-8l-4.5 4v-4H4zM12 7.5v3.2M12 12.6v.1";
    pub const FOCUS: &str = "M12 8.5a3.5 3.5 0 1 0 .01 0M12 3v2.5M12 18.5V21M3 12h2.5M18.5 12H21";
    pub const COURSE: &str = "M12 3a9 9 0 1 0 .01 0M15.5 8.5l-2 5-5 2 2-5z";
    pub const BEACON: &str = "M12 13v8M9 21h6M12 9.5a1.8 1.8 0 1 0 .01 0M7.5 15a6 6 0 0 1 0-8.5M16.5 15a6 6 0 0 0 0-8.5M4.5 18a10.2 10.2 0 0 1 0-14.5M19.5 18a10.2 10.2 0 0 0 0-14.5";
    pub const UNDO: &str = "M9 7 4.5 11.5 9 16M4.5 11.5H15a4.5 4.5 0 0 1 0 9h-3";
    pub const LOCK: &str = "M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 0 1 7 0v3M12 14.5v2.5";
    pub const OPEN: &str = "M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 0 1 6.8-1.2M12 14.5v2.5";
    pub const BOAT: &str = "M21 12.5c-1-3-4.500-5-9-5-3.500 0-6 1.500-7.500 3.500L2 8v9l2.500-3C6 16.500 8.500 18 12 18c3.500 0 6.500-1.500 8-3.500l-6-.5zM16 11h.01M8 12.500h.01M11 12.500h.01M12 7.500c.5-3 4-5 8-3.500v2.500";
    pub const WATER: &str = "M3 9c2 0 2-1.5 4.5-1.5S10 9 12 9s2-1.5 4.5-1.5S19 9 21 9M3 14c2 0 2-1.5 4.5-1.5S10 14 12 14s2-1.5 4.5-1.5S19 14 21 14M3 19c2 0 2-1.5 4.5-1.5S10 19 12 19s2-1.5 4.5-1.5S19 19 21 19";
    pub const CLOSE: &str = "M6 6l12 12M18 6 6 18";
    pub const SOUND: &str =
        "M4 9.5v5h3.5L12 19V5L7.5 9.5zM15.5 9a4 4 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11";
    pub const QUIET: &str = "M4 9.5v5h3.5L12 19V5L7.5 9.5zM16 9.5l5 5M21 9.5l-5 5";
    pub const INK: &str =
        "M12 3s6.5 7 6.5 11.5a6.5 6.5 0 0 1-13 0C5.5 10 12 3 12 3zM9 15a3 3 0 0 0 3 3";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_stay_on_their_grid() {
        let all = [
            icons::WALK,
            icons::ENGAGE,
            icons::BREACH,
            icons::SHOOT,
            icons::USE,
            icons::MEND,
            icons::ORDER,
            icons::FOCUS,
            icons::COURSE,
            icons::BEACON,
            icons::UNDO,
            icons::LOCK,
            icons::OPEN,
            icons::BOAT,
            icons::WATER,
            icons::CLOSE,
            icons::SOUND,
            icons::QUIET,
            icons::INK,
        ];
        for path in all {
            let lines = trace(path);
            assert!(!lines.is_empty(), "{path} is blank");
            for p in lines.iter().flatten() {
                assert!(
                    (0.0..=24.0).contains(&p.x) && (0.0..=24.0).contains(&p.y),
                    "{path} goes to {p}"
                );
            }
        }
    }

    #[test]
    fn a_shape_moved_in_keeps_its_slant() {
        let slanted = [
            vec2(0.0, 0.0),
            vec2(100.0, 0.0),
            vec2(80.0, 100.0),
            vec2(0.0, 100.0),
        ];
        let smaller = inset(&slanted, 5.0);
        assert!((smaller[0] - vec2(5.0, 5.0)).length() < 0.01);
        let (a, b) = (slanted[2] - slanted[1], smaller[2] - smaller[1]);
        assert!(a.normalize().perp_dot(b.normalize()).abs() < 0.001);
    }
}
