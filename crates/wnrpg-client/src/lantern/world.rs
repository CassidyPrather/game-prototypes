//! The world, drawn: a floating hexagon of night, its ground lit only
//! where light reaches, its features and tokens standing up as
//! billboards so the map can turn under them.
//!
//! Everything is drawn from a [`Scene`]: a board, what is known of it,
//! and [`Puppet`]s — tokens as the animation sees them, which during a
//! round's playback are part-way between where they were and where they
//! end up. Planning and playback share this module, so the picture of a
//! plan and the picture of it happening cannot disagree.
//!
//! Two edges must never be mistaken for each other. Land nobody has seen is
//! a low bank of cloud: something is under it. The edge of the island is a
//! lit rim over hanging rock: nothing is past it.

use std::collections::BTreeMap;

use macroquad::color::{Color, WHITE};
use macroquad::math::{Vec2, vec2};
use macroquad::shapes::{draw_circle, draw_ellipse};
use wnrpg_core::grid::Hexagon;
use wnrpg_core::{Dir, Hex};
use wnrpg_lantern::map::{Board, Feature, Ground};
use wnrpg_lantern::run::Sight;
use wnrpg_lantern::token::{Kind, Mood, Token, TokenId};

use super::art::{self, ink};
use crate::kit::chrome::{Chrome, hex_pip, sparkle};
use crate::kit::iso::IsoCamera;
use crate::kit::palette::{
    BANANA, DANGER, EARTH, FIRE, FOG, GRASS_DARK, GRASS_LIT, ICE, INK, LAMPLIGHT, LAVENDER, NIGHT,
    ORANGE, PAVING_DARK, PAVING_LIT, PINK, RAIL, SCORCH, SLEEPER, TRAM, WATER_DARK, WATER_LIT,
    alpha, mix, shade,
};
use crate::kit::pixel::{Sprites, fill, line, outline, pattern_at};

/// A token as the animation has it right now.
#[derive(Clone, Debug)]
pub struct Puppet {
    pub token: Token,
    /// Where it stands on the hex plane (cell units, fractional mid-move).
    pub at: (f32, f32),
    /// The ground's height under it, in levels.
    pub ground: f32,
    /// Extra height off the ground, in canvas pixels: hops and flutters.
    pub lift: f32,
    pub alpha: f32,
    /// A white flash, `0..1`, when hit.
    pub flash: f32,
    /// Which crew member it is, for its colour.
    pub crew: Option<usize>,
    /// The tram's other cars, from the front back.
    pub cars: Vec<Car>,
}

/// One of the tram's cars behind the first, as the animation has it.
#[derive(Clone, Copy, Debug)]
pub struct Car {
    pub at: (f32, f32),
    pub ground: f32,
}

impl Puppet {
    #[must_use]
    pub fn new(token: &Token, board: &Board, crew: Option<usize>) -> Self {
        Self {
            at: token.at.to_plane(),
            ground: f32::from(board.at(token.at).height),
            lift: 0.0,
            alpha: 1.0,
            flash: 0.0,
            crew,
            cars: token
                .tail
                .iter()
                .map(|h| Car {
                    at: h.to_plane(),
                    ground: f32::from(board.at(*h).height),
                })
                .collect(),
            token: token.clone(),
        }
    }

    /// The colour that marks it.
    #[must_use]
    pub fn colour(&self) -> Color {
        match self.token.kind {
            Kind::Lamplighter | Kind::Hauler | Kind::Surveyor => {
                art::crew_colour(self.crew.unwrap_or(0))
            }
            Kind::Moth => PINK,
            Kind::Scrapper => art::mood_colour(self.token.mood()),
            Kind::Tram => TRAM,
        }
    }
}

/// What to draw.
pub struct Scene<'a> {
    pub board: &'a Board,
    pub sight: &'a Hexagon<Sight>,
    pub puppets: &'a [Puppet],
    /// Show everything, as a GM would see it.
    pub omniscient: bool,
    /// How long the night has been opening, in seconds: the island rises
    /// out of the dark from its middle outward. Past [`RISEN`], all of it
    /// is up.
    pub rise: f32,
    /// Cells washed with a colour: where someone can walk, where the tram
    /// is going. Painted on the ground, under whatever stands there.
    pub wash: &'a BTreeMap<Hex, Color>,
}

/// Seconds until the whole island has risen.
pub const RISEN: f32 = 1.7;

impl Scene<'_> {
    fn known(&self, h: Hex) -> Option<Sight> {
        if self.omniscient {
            return self.board.get(h).map(|_| Sight::Visible);
        }
        self.sight.get(h).copied().filter(|s| *s != Sight::Never)
    }

    /// How far up a cell has come, `0..=1`.
    fn risen(&self, h: Hex) -> f32 {
        let ring = h.distance(Hex::ORIGIN) as f32;
        ((self.rise - ring * 0.13) / 0.7).clamp(0.0, 1.0)
    }

    /// How far below its place a cell still is, in levels.
    fn sunk(&self, h: Hex) -> f32 {
        let k = 1.0 - self.risen(h);
        k * k * 9.0
    }

    /// Whether `h` is land nobody on the crew has seen.
    fn fogged(&self, h: Hex) -> bool {
        self.known(h).is_none() && self.board.get(h).is_some()
    }

    /// How lit a cell is, `0..1`, from lanterns, the beacon, fire and the
    /// Lamplighter's own lamp.
    #[must_use]
    pub fn light(&self, h: Hex) -> f32 {
        let mut l: f32 = 0.0;
        for (at, c) in self.board.iter() {
            let d = at.distance(h) as f32;
            if matches!(c.feature, Feature::Beacon { lit: true }) {
                l = l.max(1.0 - d / 6.0);
            } else if c.light() > 0 {
                l = l.max(1.0 - d / (2.5 + f32::from(c.light()) * 0.3));
            }
            if c.fire {
                l = l.max(1.0 - d / 2.5);
            }
        }
        for p in self.puppets {
            if p.token.kind == Kind::Lamplighter && p.token.active() {
                let (x, y) = h.to_plane();
                let d = (x - p.at.0).hypot(y - p.at.1) / 3f32.sqrt();
                l = l.max(0.55 - d * 0.28);
            }
        }
        l.clamp(0.0, 1.0)
    }
}

/// Cheap fixed hash of a cell, for decoration.
#[must_use]
pub const fn cell_hash(h: Hex, salt: u32) -> u32 {
    let mut x =
        (h.q as u32).wrapping_mul(0x9E37_79B1) ^ (h.r as u32).wrapping_mul(0x85EB_CA77) ^ salt;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x
}

/// Things drawn in depth order.
enum Item<'a> {
    Fog(Hex),
    Cell(Hex),
    Feature(Hex),
    Puppet(&'a Puppet),
    /// One of the tram's other cars.
    Car(&'a Puppet, usize),
}

/// Draw the world.
pub fn draw(scene: &Scene, cam: &IsoCamera, chrome: &Chrome, sprites: &Sprites, clock: f32) {
    let mut items: Vec<(f32, Item)> = Vec::new();
    for (h, _) in scene.board.iter() {
        let d = cam.depth(h);
        if scene.risen(h) <= 0.0 {
            continue;
        }
        if scene.fogged(h) {
            items.push((d, Item::Fog(h)));
        } else if scene.board.at(h).ground != Ground::Void {
            items.push((d, Item::Cell(h)));
            items.push((d + 0.05, Item::Feature(h)));
        }
    }
    for p in scene.puppets {
        if scene.risen(p.token.at) <= 0.0 {
            continue;
        }
        // The tram comes out of the dark a car at a time.
        for (i, h) in p.token.tail.iter().enumerate().take(p.cars.len()) {
            if scene.omniscient || scene.known(*h) == Some(Sight::Visible) {
                let (x, y) = p.cars[i].at;
                items.push((cam.depth_xy(x, y) + 0.3, Item::Car(p, i)));
            }
        }
        let visible = scene.omniscient
            || p.token.owner.is_some()
            || scene.known(p.token.at) == Some(Sight::Visible)
            || p.alpha < 1.0;
        if visible {
            items.push((cam.depth_xy(p.at.0, p.at.1) + 0.3, Item::Puppet(p)));
        }
    }
    items.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, item) in items {
        match item {
            Item::Fog(h) => draw_fog(scene, cam, chrome, h, clock),
            Item::Cell(h) => draw_cell(scene, cam, chrome, h, clock),
            Item::Feature(h) => draw_feature(scene, cam, sprites, h, clock),
            Item::Puppet(p) => {
                let mut p = p.clone();
                p.ground -= scene.sunk(p.token.at);
                draw_puppet(cam, sprites, &p, clock);
            }
            Item::Car(p, i) => draw_car(scene, cam, sprites, p, i, clock),
        }
    }
}

fn top_colour(scene: &Scene, h: Hex) -> Color {
    let c = scene.board.at(h);
    let l = scene.light(h);
    let base = match c.ground {
        Ground::Grass if c.scorched => mix(SCORCH, shade(GRASS_LIT, 0.5), l * 0.6),
        Ground::Grass => mix(GRASS_DARK, GRASS_LIT, l),
        Ground::Paving => mix(PAVING_DARK, PAVING_LIT, l),
        Ground::Water => mix(WATER_DARK, WATER_LIT, l),
        Ground::Void => NIGHT,
    };
    // A touch of variety so the ground is not one flat sheet.
    let v = (cell_hash(h, 7) % 5) as f32 * 0.012;
    shade(base, v)
}

/// The way a cell's `i`th edge faces, counting as [`IsoCamera::corners`]
/// does.
#[must_use]
pub const fn edge_dir(i: usize) -> Dir {
    Dir::ALL[(5 - i) % 6]
}

/// The sides of a cell's top: every edge that faces the viewer drops to its
/// neighbour, or down into the sky under the island.
fn draw_sides(
    scene: &Scene,
    cam: &IsoCamera,
    chrome: &Chrome,
    h: Hex,
    top: &[Vec2; 6],
    height: f32,
    colour: Color,
) {
    for i in 0..6 {
        let dir = edge_dir(i);
        let (nx, ny) = Hex::ORIGIN.step(dir).to_plane();
        let n = h.step(dir);
        let ncell = scene.board.at(n);
        let brink = !scene.fogged(n) && ncell.ground == Ground::Void;
        let (a, b) = (top[i], top[(i + 1) % 6]);
        if cam.depth_xy(nx, ny) > 0.0 {
            let floor = if brink {
                -3.5
            } else if scene.fogged(n) {
                FOG_TOP
            } else {
                surface(&ncell)
            } - scene.sunk(n);
            if floor < height {
                let drop = vec2(0.0, (height - floor) * crate::kit::iso::LEVEL);
                let quad = [a, b, b + drop, a + drop];
                let facing = cam.screen_dir(dir).x;
                let side = mix(shade(colour, 0.45), EARTH, 0.55);
                let side = shade(side, if facing < 0.0 { 0.25 } else { 0.05 });
                fill(&quad, side);
                if brink {
                    // Rock, hanging in teeth over nothing.
                    let hang = 3.0 + (cell_hash(h, 31 + i as u32) % 7) as f32;
                    let tip = (a + b) * 0.5 + drop + vec2(0.0, hang);
                    fill(&[a + drop, b + drop, tip], shade(side, 0.2));
                    pattern_at(&quad, cam.centre, &chrome.dither, alpha(NIGHT, 0.4));
                    line(b, b + drop, alpha(INK, 0.4));
                }
            }
        }
        if brink {
            // The rim: the edge of the world catches what light there is.
            line(a, b, alpha(mix(LAVENDER, ICE, 0.5), 0.85));
            line(
                a + vec2(0.0, 1.0),
                b + vec2(0.0, 1.0),
                alpha(LAVENDER, 0.35),
            );
        }
    }
}

/// The height of a cell's top, in levels.
fn surface(cell: &wnrpg_lantern::map::Cell) -> f32 {
    f32::from(cell.height)
        - if cell.ground == Ground::Water {
            0.35
        } else {
            0.0
        }
}

/// How high the cloud over unseen land lies, in levels.
const FOG_TOP: f32 = 0.0;

/// Land nobody has seen: cloud, the same over everything, drifting.
fn draw_fog(scene: &Scene, cam: &IsoCamera, chrome: &Chrome, h: Hex, clock: f32) {
    let height = FOG_TOP - scene.sunk(h);
    let top = cam.corners(h, height, 0.0);
    draw_sides(scene, cam, chrome, h, &top, height, FOG);
    fill(&top, FOG);
    pattern_at(
        &top,
        cam.centre,
        &chrome.dither,
        alpha(shade(FOG, -0.18), 0.3),
    );
    if let Some(c) = scene.wash.get(&h) {
        fill(&top, *c);
    }
    let c = cam.cell(h, height);
    for k in 0..2u32 {
        let hsh = cell_hash(h, 41 + k);
        let sway = (clock * 0.35 + (hsh % 63) as f32 * 0.1).sin() * 2.5;
        let at = c + vec2(
            (hsh % 13) as f32 - 6.0 + sway,
            ((hsh >> 6) % 7) as f32 - 4.0,
        );
        let wide = 5.0 + ((hsh >> 10) % 4) as f32;
        draw_ellipse(at.x, at.y, wide, 2.0, 0.0, alpha(shade(FOG, -0.22), 0.32));
        draw_ellipse(
            at.x - 1.0,
            at.y - 1.0,
            wide * 0.6,
            1.0,
            0.0,
            alpha(shade(FOG, -0.35), 0.28),
        );
    }
}

fn draw_cell(scene: &Scene, cam: &IsoCamera, chrome: &Chrome, h: Hex, clock: f32) {
    let cell = scene.board.at(h);
    let height = surface(&cell) - scene.sunk(h);
    let top = cam.corners(h, height, 0.0);
    let remembered = scene.known(h) == Some(Sight::Remembered);
    let colour = top_colour(scene, h);
    draw_sides(scene, cam, chrome, h, &top, height, colour);

    fill(&top, colour);
    match cell.ground {
        Ground::Grass if !cell.scorched => {
            pattern_at(
                &top,
                cam.centre,
                &chrome.dither,
                alpha(shade(colour, 0.25), 0.55),
            );
        }
        Ground::Grass => pattern_at(&top, cam.centre, &chrome.dither, alpha(INK, 0.5)),
        Ground::Paving => pattern_at(
            &top,
            cam.centre,
            &chrome.dither_fine,
            alpha(shade(colour, 0.18), 0.35),
        ),
        Ground::Water => {
            let w = (clock * 1.5 + (cell_hash(h, 3) % 100) as f32 * 0.06).sin();
            let c = cam.cell(h, height);
            line(
                c + vec2(-3.0 + w, 0.0),
                c + vec2(1.0 + w, 0.0),
                alpha(ICE, 0.35),
            );
            line(
                c + vec2(1.0 - w, 2.0),
                c + vec2(4.0 - w, 2.0),
                alpha(ICE, 0.2),
            );
        }
        Ground::Void => {}
    }
    if cell.rail {
        draw_rails(scene, cam, h, height);
    }
    outline(&top, alpha(shade(colour, 0.4), 0.55));
    if remembered {
        // Memory, not sight: dimmed and stippled.
        fill(&top, alpha(NIGHT, 0.45));
        pattern_at(&top, cam.centre, &chrome.dither, alpha(NIGHT, 0.6));
    }
    if let Some(c) = scene.wash.get(&h) {
        fill(&top, *c);
    }
}

fn draw_rails(scene: &Scene, cam: &IsoCamera, h: Hex, height: f32) {
    let (cx, cy) = h.to_plane();
    for d in Dir::ALL {
        let n = h.step(d);
        if !scene.board.at(n).rail {
            continue;
        }
        let (nx, ny) = n.to_plane();
        let (mx, my) = ((cx + nx) / 2.0, (cy + ny) / 2.0);
        let (dx, dy) = ((nx - cx) / 3f32.sqrt(), (ny - cy) / 3f32.sqrt());
        let (px, py) = (-dy * 0.22, dx * 0.22);
        // Sleepers.
        for t in [0.25f32, 0.75] {
            let (sx, sy) = (
                cx + (mx - cx) * t * 2.0 * 0.5,
                cy + (my - cy) * t * 2.0 * 0.5,
            );
            line(
                cam.project(sx - px * 1.6, sy - py * 1.6, height),
                cam.project(sx + px * 1.6, sy + py * 1.6, height),
                alpha(SLEEPER, 0.9),
            );
        }
        for s in [-1.0f32, 1.0] {
            line(
                cam.project(cx + px * s, cy + py * s, height),
                cam.project(mx + px * s, my + py * s, height),
                alpha(RAIL, 0.6),
            );
        }
    }
    if let Some(sw) = scene.board.at(h).switch {
        // The way it is set, as a bright chevron.
        let (bx, by) = h.step(sw.branch()).to_plane();
        let tip = cam.project(cx + (bx - cx) * 0.4, cy + (by - cy) * 0.4, height);
        let base = cam.project(cx, cy, height);
        line(base, tip, crate::kit::palette::CYAN);
        sparkle(tip, 1.0, crate::kit::palette::CYAN);
    }
}

fn plain(c: char) -> Option<Color> {
    ink(c, LAVENDER)
}

fn draw_feature(scene: &Scene, cam: &IsoCamera, sprites: &Sprites, h: Hex, clock: f32) {
    let cell = scene.board.at(h);
    let height = f32::from(cell.height) - scene.sunk(h);
    let foot = cam.cell(h, height) + vec2(0.0, 2.0);
    let lit = scene.light(h);
    let tint = Color::new(0.55 + lit * 0.45, 0.6 + lit * 0.4, 0.75 + lit * 0.25, 1.0);
    let remembered = scene.known(h) == Some(Sight::Remembered);
    let tint = if remembered { shade(tint, 0.45) } else { tint };
    // Grass tufts.
    if cell.ground == Ground::Grass && !cell.scorched && matches!(cell.feature, Feature::None) {
        for k in 0..2 {
            let hsh = cell_hash(h, 11 + k);
            let off = vec2((hsh % 11) as f32 - 5.0, ((hsh >> 8) % 5) as f32 - 2.0);
            let rows = if hsh & 1 == 0 {
                art::TUFT_A
            } else {
                art::TUFT_B
            };
            sprites.draw(rows, 1, plain, foot + off, tint, hsh & 2 == 0);
        }
    }
    match cell.feature {
        Feature::Stone => sprites.draw(
            art::STONE_PILLAR,
            1,
            plain,
            foot + vec2(0.0, 1.0),
            tint,
            false,
        ),
        Feature::Lantern { fuel } => {
            if fuel > 0 {
                let flick = 1.0 + (clock * 7.0 + h.q as f32).sin() * 0.08;
                draw_ellipse(
                    foot.x,
                    foot.y - 1.0,
                    14.0 * flick,
                    7.0 * flick,
                    0.0,
                    alpha(LAMPLIGHT, 0.12),
                );
                draw_circle(foot.x, foot.y - 11.0, 5.0 * flick, alpha(LAMPLIGHT, 0.25));
                sprites.draw(
                    art::LANTERN_LIT,
                    1,
                    plain,
                    foot,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                    false,
                );
                // Fuel pips.
                for i in 0..fuel {
                    crate::kit::pixel::dot(
                        foot + vec2(-2.0 + f32::from(i) * 2.0, -16.0),
                        LAMPLIGHT,
                    );
                }
            } else {
                sprites.draw(art::LANTERN_DARK, 1, plain, foot, tint, false);
            }
        }
        Feature::Crate => sprites.draw(art::CRATE, 1, plain, foot, tint, false),
        Feature::Briar { crate_inside } => {
            if crate_inside {
                sprites.draw(
                    art::CRATE,
                    1,
                    plain,
                    foot + vec2(2.0, -1.0),
                    shade(tint, 0.3),
                    false,
                );
            }
            let hsh = cell_hash(h, 5);
            sprites.draw(
                art::BRIAR_A,
                1,
                plain,
                foot + vec2(-2.0, 0.0),
                tint,
                hsh & 1 == 0,
            );
            sprites.draw(
                art::BRIAR_B,
                1,
                plain,
                foot + vec2(3.0, 2.0),
                tint,
                hsh & 2 == 0,
            );
        }
        Feature::Beacon { lit } => {
            if lit {
                let flick = 1.0 + (clock * 5.0 + h.q as f32).sin() * 0.06;
                draw_circle(foot.x, foot.y - 12.0, 11.0 * flick, alpha(LAMPLIGHT, 0.14));
                draw_circle(foot.x, foot.y - 12.0, 7.0 * flick, alpha(LAMPLIGHT, 0.25));
                sprites.draw(art::BEACON_LIT, 1, plain, foot, WHITE, false);
            } else {
                sprites.draw(art::BEACON_DARK, 1, plain, foot, tint, false);
            }
        }
        Feature::Bell => sprites.draw(art::BELL, 1, plain, foot, tint, false),
        Feature::Depot => sprites.draw(art::DEPOT, 1, plain, foot, tint, false),
        Feature::Camp => sprites.draw(art::TENT, 1, plain, foot, tint, false),
        Feature::None => {}
    }
    if cell.fire && !remembered {
        let frames = [art::FLAME_A, art::FLAME_B, art::FLAME_C];
        draw_ellipse(foot.x, foot.y - 2.0, 11.0, 6.0, 0.0, alpha(FIRE, 0.18));
        for k in 0..3u32 {
            let f = ((clock * 9.0) as u32 + k + cell_hash(h, 2)) % 3;
            let off = vec2(k as f32 * 4.0 - 4.0, (k % 2) as f32 * 2.0);
            sprites.draw(
                frames[f as usize],
                2,
                plain,
                foot + off,
                Color::new(1.0, 1.0, 1.0, 0.95),
                k == 1,
            );
        }
    }
}

fn draw_puppet(cam: &IsoCamera, sprites: &Sprites, p: &Puppet, clock: f32) {
    let t = &p.token;
    let foot = cam.project(p.at.0, p.at.1, p.ground) + vec2(0.0, 1.0);
    let colour = p.colour();
    let a = p.alpha;
    if t.kind == Kind::Tram {
        draw_tram(cam, p, clock);
        return;
    }
    // Shadow and the faction's mark on the ground: shape first, colour second.
    draw_ellipse(foot.x, foot.y, 5.0, 2.5, 0.0, alpha(INK, 0.55 * a));
    match t.kind {
        Kind::Lamplighter | Kind::Hauler | Kind::Surveyor => {
            let pts: Vec<Vec2> = (0..6)
                .map(|i| {
                    let ang = std::f32::consts::FRAC_PI_3 * i as f32 + cam.angle;
                    foot + vec2(ang.cos() * 7.0, ang.sin() * 7.0 * crate::kit::iso::SQUASH)
                })
                .collect();
            outline(&pts, alpha(colour, 0.8 * a));
        }
        Kind::Scrapper => {
            let pts = [
                foot + vec2(-6.0, 0.0),
                foot + vec2(0.0, -3.5),
                foot + vec2(6.0, 0.0),
                foot + vec2(0.0, 3.5),
            ];
            outline(&pts, alpha(colour, 0.85 * a));
            if t.mood() == Mood::Hostile {
                // Spikes: a grudge you can see without colour.
                for s in [-1.0, 1.0] {
                    line(
                        foot + vec2(7.0 * s, 0.0),
                        foot + vec2(9.0 * s, 0.0),
                        alpha(colour, a),
                    );
                }
            }
        }
        _ => {}
    }
    let lift = vec2(0.0, -p.lift);
    let flash = p.flash.clamp(0.0, 1.0);
    let tint = mix(
        Color::new(1.0, 1.0, 1.0, a),
        Color::new(1.0, 0.55, 0.65, a),
        flash,
    );
    let tint = if t.asleep || t.down {
        mix(tint, Color::new(0.45, 0.45, 0.7, a), 0.5)
    } else {
        tint
    };
    let pal_id = 1000
        + (colour.r * 255.0) as u64 * 65536
        + (colour.g * 255.0) as u64 * 256
        + (colour.b * 255.0) as u64;
    let pal = |c| ink(c, colour);
    let flip = matches!(t.heading, Dir::W | Dir::NW | Dir::SW);
    let rows = match t.kind {
        Kind::Lamplighter => art::LAMPLIGHTER,
        Kind::Hauler => art::HAULER,
        Kind::Surveyor => art::SURVEYOR,
        Kind::Scrapper => art::SCRAPPER,
        Kind::Moth => {
            if ((clock * 10.0) as u32 + t.id) % 2 == 0 {
                art::MOTH_A
            } else {
                art::MOTH_B
            }
        }
        Kind::Tram => return,
    };
    if t.down {
        // Lying flat.
        sprites.draw(
            rows,
            pal_id,
            pal,
            foot + lift + vec2(0.0, 4.0),
            shade(tint, 0.2),
            flip,
        );
        crate::kit::pixel::rect(foot.x - 5.0, foot.y - 6.0, 10.0, 6.0, alpha(INK, 0.5 * a));
    } else if t.kind == Kind::Moth {
        let bob = (clock * 3.0 + t.id as f32).sin() * 1.5;
        draw_circle(
            foot.x,
            foot.y - 9.0 + bob - p.lift,
            4.0,
            alpha(PINK, 0.15 * a),
        );
        sprites.draw(
            rows,
            pal_id,
            pal,
            foot + lift + vec2(0.0, -6.0 + bob),
            tint,
            flip,
        );
    } else {
        sprites.draw(rows, pal_id, pal, foot + lift, tint, flip);
    }
    if t.carrying {
        sprites.draw(
            art::CRATE,
            1,
            plain,
            foot + lift + vec2(0.0, -12.0),
            Color::new(1.0, 1.0, 1.0, a),
            false,
        );
    }
    if t.asleep {
        let z = (clock * 1.2 + t.id as f32).fract();
        let zp = foot + vec2(4.0 + z * 4.0, -16.0 - z * 6.0);
        crate::kit::pixel::rect(zp.x, zp.y, 3.0, 1.0, alpha(ICE, 1.0 - z));
        crate::kit::pixel::rect(zp.x + 1.0, zp.y + 1.0, 1.0, 1.0, alpha(ICE, 1.0 - z));
        crate::kit::pixel::rect(zp.x, zp.y + 2.0, 3.0, 1.0, alpha(ICE, 1.0 - z));
    }
    // Hit points, when short of full.
    if t.hp < t.kind.max_hp() && !t.down && t.kind != Kind::Moth {
        for i in 0..t.kind.max_hp() {
            let c = foot
                + lift
                + vec2(
                    f32::from(i) * 4.0 - f32::from(t.kind.max_hp() - 1) * 2.0,
                    -19.0,
                );
            hex_pip(
                c,
                1.6,
                i < t.hp,
                alpha(if i < t.hp { colour } else { INK }, a),
            );
        }
    }
}

/// A box on the rails: `ahead` is the way it points, and lengths are in
/// cells along and across it.
struct Frame<'a> {
    cam: &'a IsoCamera,
    at: (f32, f32),
    ahead: (f32, f32),
    ground: f32,
    alpha: f32,
}

impl Frame<'_> {
    /// A point `along` and `across` the car, `z` levels up, on the canvas.
    fn point(&self, along: f32, across: f32, z: f32) -> Vec2 {
        let (fx, fy) = self.ahead;
        self.cam.project(
            self.at.0 + fx * along - fy * across,
            self.at.1 + fy * along + fx * across,
            self.ground + z,
        )
    }

    /// A box, `len` and `wid` from the middle to the sides. Draws its top
    /// and the sides that face the viewer, and hands back those sides: which
    /// one (0 front, 2 back, 1 and 3 flanks) and its corners, bottom first.
    fn block(
        &self,
        (len, wid): (f32, f32),
        (z0, z1): (f32, f32),
        side: Color,
        top: Color,
    ) -> Vec<(usize, [Vec2; 4])> {
        let corners = [(len, wid), (len, -wid), (-len, -wid), (-len, wid)];
        let (fx, fy) = self.ahead;
        let mut faces: Vec<(f32, usize)> = [(1.0, 0.0), (0.0, -1.0), (-1.0, 0.0), (0.0, 1.0)]
            .into_iter()
            .map(|(a, b): (f32, f32)| self.cam.depth_xy(fx * a - fy * b, fy * a + fx * b))
            .zip(0..)
            .filter(|(d, _)| *d > 0.01)
            .collect();
        faces.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut out = Vec::new();
        for (d, i) in faces {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let quad = [
                self.point(a.0, a.1, z0),
                self.point(b.0, b.1, z0),
                self.point(b.0, b.1, z1),
                self.point(a.0, a.1, z1),
            ];
            fill(&quad, alpha(shade(side, 0.3 - 0.25 * d), self.alpha));
            out.push((i, quad));
        }
        let lid = corners.map(|(a, b)| self.point(a, b, z1));
        fill(&lid, alpha(top, self.alpha));
        out
    }
}

/// Wheels and running gear: the same under every car.
fn draw_truck(f: &Frame, len: f32, clock: f32, moving: bool) {
    let shadow = [(len, 0.4), (len, -0.4), (-len, -0.4), (-len, 0.4)];
    fill(
        &shadow.map(|(a, b)| f.point(a, b, 0.0)),
        alpha(INK, 0.55 * f.alpha),
    );
    f.block((len * 0.92, 0.3), (0.12, 0.45), INK, INK);
    for along in [-0.5f32, 0.5] {
        for across in [-0.34f32, 0.34] {
            let hub = f.point(along, across, 0.2);
            draw_circle(hub.x, hub.y, 2.0, alpha(INK, f.alpha));
            let spin = if moving { clock * 12.0 } else { 0.7 };
            crate::kit::pixel::dot(hub + vec2(spin.cos(), spin.sin()), alpha(RAIL, f.alpha));
        }
    }
}

/// The front car: cream over blue, a lit row of windows, a clerestory roof
/// and a trolley pole.
fn draw_tram(cam: &IsoCamera, p: &Puppet, clock: f32) {
    let ang = p.token.heading.angle();
    let f = Frame {
        cam,
        at: p.at,
        ahead: (ang.cos(), ang.sin()),
        ground: p.ground,
        alpha: p.alpha,
    };
    // Headlamp beam on the ground ahead.
    let beam = [
        f.point(0.8, 0.2, 0.0),
        f.point(0.8, -0.2, 0.0),
        f.point(2.7, -0.85, 0.0),
        f.point(2.7, 0.85, 0.0),
    ];
    fill(&beam, alpha(LAMPLIGHT, 0.14 * p.alpha));
    fill(
        &[
            beam[0],
            beam[1],
            f.point(1.9, -0.45, 0.0),
            f.point(1.9, 0.45, 0.0),
        ],
        alpha(LAMPLIGHT, 0.12 * p.alpha),
    );
    draw_truck(&f, 0.78, clock, p.token.at.to_plane() != p.at);
    let body = mix(TRAM, crate::kit::palette::BLUE, 0.35);
    for (i, q) in f.block((0.78, 0.4), (0.4, 1.15), body, body) {
        // A pinstripe where the blue meets the glass.
        line(q[3], q[2], alpha(BANANA, 0.9 * p.alpha));
        if i == 0 {
            let lamp = q[0].lerp(q[1], 0.5) + vec2(0.0, -2.0);
            draw_circle(lamp.x, lamp.y, 3.0, alpha(LAMPLIGHT, 0.4 * p.alpha));
            crate::kit::pixel::rect(lamp.x - 1.0, lamp.y - 1.0, 2.0, 2.0, alpha(WHITE, p.alpha));
        } else if i != 2 {
            // The door, amidships.
            let at = |t: f32, up: f32| q[0].lerp(q[1], t).lerp(q[3].lerp(q[2], t), up);
            fill(
                &[at(0.44, 0.0), at(0.56, 0.0), at(0.56, 1.0), at(0.44, 1.0)],
                alpha(INK, 0.55 * p.alpha),
            );
        }
    }
    for (i, q) in f.block((0.75, 0.38), (1.15, 1.8), INK, INK) {
        let panes = if i % 2 == 0 { 2 } else { 5 };
        for k in 0..panes {
            let (t0, t1) = (
                (k as f32 + 0.16) / panes as f32,
                (k as f32 + 0.84) / panes as f32,
            );
            let at = |t: f32, up: f32| q[0].lerp(q[1], t).lerp(q[3].lerp(q[2], t), up);
            let glow = 0.82 + 0.06 * (clock * 3.0 + k as f32).sin();
            fill(
                &[at(t0, 0.12), at(t1, 0.12), at(t1, 0.9), at(t0, 0.9)],
                alpha(LAMPLIGHT, glow * p.alpha),
            );
        }
    }
    let roof = mix(TRAM, ICE, 0.45);
    f.block((0.86, 0.45), (1.8, 1.98), shade(roof, 0.35), roof);
    f.block(
        (0.5, 0.17),
        (1.98, 2.25),
        shade(roof, 0.5),
        shade(roof, 0.12),
    );
    // The trolley pole, trailing.
    line(
        f.point(0.1, 0.0, 2.25),
        f.point(-0.75, 0.0, 3.3),
        alpha(RAIL, 0.9 * p.alpha),
    );
}

/// The flatcar: a deck between two end racks, and whatever is on it.
fn draw_car(scene: &Scene, cam: &IsoCamera, sprites: &Sprites, p: &Puppet, i: usize, clock: f32) {
    let car = p.cars[i];
    let ahead = if i == 0 { p.at } else { p.cars[i - 1].at };
    let (dx, dy) = (ahead.0 - car.at.0, ahead.1 - car.at.1);
    let len = dx.hypot(dy).max(0.01);
    let f = Frame {
        cam,
        at: car.at,
        ahead: (dx / len, dy / len),
        ground: car.ground - scene.sunk(p.token.tail[i]),
        alpha: p.alpha,
    };
    let moving = p.token.tail[i].to_plane() != car.at;
    // The coupling.
    line(
        f.point(0.7, 0.0, 0.35),
        f.point(1.1, 0.0, 0.35),
        alpha(RAIL, p.alpha),
    );
    draw_truck(&f, 0.7, clock, moving);
    let wood = mix(SLEEPER, ORANGE, 0.28);
    f.block((0.72, 0.4), (0.4, 0.62), shade(wood, 0.25), wood);
    for along in [-0.35f32, 0.0, 0.35] {
        line(
            f.point(along, -0.4, 0.62),
            f.point(along, 0.4, 0.62),
            alpha(shade(wood, 0.35), p.alpha),
        );
    }
    let rack = |along: f32| {
        for across in [-0.36f32, 0.0, 0.36] {
            line(
                f.point(along, across, 0.62),
                f.point(along, across, 1.3),
                alpha(RAIL, p.alpha),
            );
        }
        line(
            f.point(along, -0.36, 1.3),
            f.point(along, 0.36, 1.3),
            alpha(ICE, 0.8 * p.alpha),
        );
    };
    // The far rack, then the load, then the near one.
    let near = if cam.depth_xy(f.ahead.0, f.ahead.1) > 0.0 {
        0.68
    } else {
        -0.68
    };
    rack(-near);
    let spots = [
        (-0.3, 0.0, 0.6),
        (0.3, 0.0, 0.6),
        (0.0, 0.0, 1.6),
        (0.0, 0.0, 2.6),
    ];
    let mut load: Vec<Vec2> = spots
        .iter()
        .take(usize::from(p.token.cargo))
        .map(|&(a, b, z)| f.point(a, b, z) + vec2(0.0, 2.0))
        .collect();
    if load.len() >= 2 && load[0].y > load[1].y {
        load.swap(0, 1);
    }
    for at in load {
        sprites.draw(
            art::CRATE,
            1,
            plain,
            at,
            alpha(mix(WHITE, LAVENDER, 0.15), p.alpha),
            false,
        );
    }
    rack(near);
    let tail = f.point(-0.72, 0.0, 0.5);
    crate::kit::pixel::rect(tail.x - 1.0, tail.y - 1.0, 2.0, 2.0, alpha(DANGER, p.alpha));
}

/// Every token in a view as puppets, crew numbered in joining order.
#[must_use]
pub fn puppets(tokens: &[Token], board: &Board) -> Vec<Puppet> {
    let crew: BTreeMap<TokenId, usize> = tokens
        .iter()
        .filter(|t| t.kind.is_crew())
        .map(|t| (t.id, crew_index(t.kind)))
        .collect();
    tokens
        .iter()
        .filter(|t| !t.gone)
        .map(|t| Puppet::new(t, board, crew.get(&t.id).copied()))
        .collect()
}

/// A crew member's place in the colours: by kind, so it never changes.
#[must_use]
pub const fn crew_index(kind: Kind) -> usize {
    match kind {
        Kind::Hauler => 1,
        Kind::Surveyor => 2,
        _ => 0,
    }
}
