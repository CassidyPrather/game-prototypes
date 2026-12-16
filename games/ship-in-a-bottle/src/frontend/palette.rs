//! The inks. Every colour on screen is one of them, and every screen asks
//! for them here each frame, so the palette can change under the player's
//! hand.

use json_lite::Json;
use macroquad::color::Color;

/// Columns in a palette's lookup textures.
pub const COLUMNS: usize = 32;

#[derive(Clone, Debug)]
pub struct Palette {
    pub name: String,
    /// 0 is printed, 1 is painted.
    pub paint: f32,
    pub ink: Color,
    pub ship_line: Color,
    pub rim: Color,
    pub screen: Color,
    pub light: Color,
    pub sea: [Color; 3],
    pub hijackers: Color,
    pub crew: Color,
    pub alarm: Color,
    pub ground: Color,
    pub pick: Color,
    pub bar: Color,
    /// The water's own four tones.
    pub water: [Color; 4],
    /// Four rows of [`COLUMNS`], RGBA: each ship paint, deep to high.
    pub ship: Vec<u8>,
    /// Three rows: each costume ink, deep to base.
    pub cast: Vec<u8>,
    /// Named inks, for buttons.
    pub blue: Color,
    pub rust: Color,
    pub teal: Color,
    pub brass: Color,
    pub plum: Color,
}

/// Paper: the white of a caption box.
pub const PAPER: Color = Color::new(1.0, 0.992, 0.957, 1.0);

/// `#rrggbb`. Anything else is a loud pink, so that it gets noticed.
#[must_use]
pub fn hex(s: &str) -> Color {
    let part = |i: usize| {
        s.get(i..i + 2)
            .and_then(|p| u8::from_str_radix(p, 16).ok())
            .map(|v| f32::from(v) / 255.0)
    };
    match (part(1), part(3), part(5)) {
        (Some(r), Some(g), Some(b)) => Color::new(r, g, b, 1.0),
        _ => Color::new(1.0, 0.0, 1.0, 1.0),
    }
}

fn put(rows: &mut [u8], row: usize, col: usize, c: Color) {
    let at = (row * COLUMNS + col) * 4;
    let byte = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    if let Some(px) = rows.get_mut(at..at + 4) {
        px.copy_from_slice(&[byte(c.r), byte(c.g), byte(c.b), 255]);
    }
}

/// Every palette in `palettes.json`, given the order of the ship's paints.
#[must_use]
pub fn load(doc: &Json, keys: &[String]) -> Vec<Palette> {
    let costume: Vec<&str> = doc.get("costume").list().iter().map(Json::text).collect();
    let all = doc.get("palettes").list();
    all.iter().map(|p| one(p, keys, &costume)).collect()
}

/// The first of these that is a colour.
fn first(options: &[&Json]) -> Color {
    let found = options.iter().find(|j| !j.text().is_empty());
    hex(found.map_or("", |j| j.text()))
}

fn one(p: &Json, keys: &[String], costume: &[&str]) -> Palette {
    let colour = |name: &str| hex(p.get(name).text());
    let ui = |name: &str| hex(p.get("ui").get(name).text());
    let ship_tone = |key: &str, i: usize| first(&[p.get("ship").get(key).at(i), p.get("ink")]);
    let cast_tone = |key: &str, i: usize| {
        let cast = p.get("cast");
        first(&[cast.get(key).at(i), cast.get("ink").at(i), p.get("ink")])
    };
    // Not every palette names its inks the same way, so each of these falls
    // back to the costume that is nearest.
    let named =
        |ink: &str, cloth: &str| first(&[p.get("inks").get(ink), p.get("cast").get(cloth).at(2)]);
    let mut ship = vec![255; COLUMNS * 4 * 4];
    for (col, key) in keys.iter().enumerate() {
        for row in 0..4 {
            put(&mut ship, row, col, ship_tone(key, row));
        }
    }
    let mut cast = vec![255; COLUMNS * 3 * 4];
    for (col, key) in costume.iter().enumerate() {
        for row in 0..3 {
            put(&mut cast, row, col, cast_tone(key, row));
        }
    }
    Palette {
        name: p.get("name").text().to_owned(),
        paint: p.get("paint").f32(),
        ink: colour("ink"),
        ship_line: colour("ship_line"),
        rim: colour("rim"),
        screen: colour("screen"),
        light: colour("light"),
        sea: [0, 1, 2].map(|i| hex(p.get("sea").at(i).text())),
        hijackers: colour("hijackers"),
        crew: colour("crew"),
        alarm: colour("alarm"),
        ground: ui("ground"),
        pick: ui("pick"),
        bar: ui("bar"),
        water: [0, 1, 2, 3].map(|i| ship_tone("water", i)),
        ship,
        cast,
        blue: named("blue", "blue"),
        rust: named("rust", "mag"),
        teal: named("teal", "teal"),
        brass: named("brass", "banana"),
        plum: Color::new(0.42, 0.26, 0.43, 1.0),
    }
}
