//! The world, drawn: a floating hexagon of night, its ground lit only
//! where light reaches, its features and tokens standing up as
//! billboards so the map can turn under them.
//!
//! Everything is drawn from a [`Scene`]: a board, what is known of it,
//! and [`Puppet`]s — tokens as the animation sees them, which during a
//! round's playback are part-way between where they were and where they
//! end up. Planning and playback share this module, so the picture of a
//! plan and the picture of it happening cannot disagree.

use std::collections::BTreeMap;

use macroquad::color::Color;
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
    EARTH, FIRE, GRASS_DARK, GRASS_LIT, ICE, INK, LAMPLIGHT, LAVENDER, NIGHT, PAVING_DARK,
    PAVING_LIT, PINK, RAIL, SCORCH, SLEEPER, TRAM, WATER_DARK, WATER_LIT, alpha, mix, shade,
};
use crate::kit::pixel::{Sprites, fill, line, outline, pattern};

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
}

impl Scene<'_> {
    fn known(&self, h: Hex) -> Option<Sight> {
        if self.omniscient {
            return self.board.get(h).map(|_| Sight::Visible);
        }
        self.sight.get(h).copied().filter(|s| *s != Sight::Never)
    }

    /// How lit a cell is, `0..1`, from lanterns, fire and the
    /// Lamplighter's own lamp.
    #[must_use]
    pub fn light(&self, h: Hex) -> f32 {
        let mut l: f32 = 0.0;
        for (at, c) in self.board.iter() {
            let d = at.distance(h) as f32;
            if c.light() > 0 {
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
    Cell(Hex),
    Feature(Hex),
    Puppet(&'a Puppet),
}

/// Draw the world.
pub fn draw(scene: &Scene, cam: &IsoCamera, chrome: &Chrome, sprites: &Sprites, clock: f32) {
    let mut items: Vec<(f32, Item)> = Vec::new();
    for (h, _) in scene.board.iter() {
        if scene.known(h).is_some() && scene.board.at(h).ground != Ground::Void {
            let d = cam.depth(h);
            items.push((d, Item::Cell(h)));
            items.push((d + 0.05, Item::Feature(h)));
        }
    }
    for p in scene.puppets {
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
            Item::Cell(h) => draw_cell(scene, cam, chrome, h, clock),
            Item::Feature(h) => draw_feature(scene, cam, sprites, h, clock),
            Item::Puppet(p) => draw_puppet(cam, sprites, p, clock),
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

fn draw_cell(scene: &Scene, cam: &IsoCamera, chrome: &Chrome, h: Hex, clock: f32) {
    let cell = scene.board.at(h);
    let water = cell.ground == Ground::Water;
    let height = f32::from(cell.height) - if water { 0.35 } else { 0.0 };
    let top = cam.corners(h, height, 0.0);
    let remembered = scene.known(h) == Some(Sight::Remembered);
    let colour = top_colour(scene, h);

    // Sides: every edge that faces the viewer drops to its neighbour, or
    // down into the sky under the island.
    for i in 0..6 {
        let dir = Dir::ALL[(5 - i) % 6];
        let (nx, ny) = Hex::ORIGIN.step(dir).to_plane();
        if cam.depth_xy(nx, ny) <= 0.0 {
            continue;
        }
        let n = h.step(dir);
        let ncell = scene.board.at(n);
        let floor = if scene.known(n).is_some() && ncell.ground != Ground::Void {
            f32::from(ncell.height)
                - if ncell.ground == Ground::Water {
                    0.35
                } else {
                    0.0
                }
        } else {
            -3.5
        };
        if floor >= height {
            continue;
        }
        let a = top[i];
        let b = top[(i + 1) % 6];
        let drop = (height - floor) * crate::kit::iso::LEVEL;
        let quad = [a, b, b + vec2(0.0, drop), a + vec2(0.0, drop)];
        let facing = cam.screen_dir(dir).x;
        let side = mix(shade(colour, 0.45), EARTH, 0.55);
        let side = shade(side, if facing < 0.0 { 0.25 } else { 0.05 });
        fill(&quad, side);
        if floor < 0.0 {
            // The island's underside fades into the sky.
            pattern(&quad, &chrome.dither, alpha(NIGHT, 0.5));
        }
        line(a, b, alpha(shade(colour, -0.15), 0.6));
    }

    fill(&top, colour);
    match cell.ground {
        Ground::Grass if !cell.scorched => {
            pattern(&top, &chrome.dither, alpha(shade(colour, 0.25), 0.55));
        }
        Ground::Grass => pattern(&top, &chrome.dither, alpha(INK, 0.5)),
        Ground::Paving => pattern(&top, &chrome.dither_fine, alpha(shade(colour, 0.18), 0.35)),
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
        pattern(&top, &chrome.dither, alpha(NIGHT, 0.6));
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
    let height = f32::from(cell.height);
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

fn draw_tram(cam: &IsoCamera, p: &Puppet, clock: f32) {
    let ang = p.token.heading.angle();
    let (fx, fy) = (ang.cos(), ang.sin());
    let (sx, sy) = (-fy, fx);
    let (len, wid) = (0.72, 0.42);
    let (cx, cy) = p.at;
    let base = p.ground + 0.1;
    let roof = base + 1.6;
    let corner = |a: f32, b: f32| {
        (
            cx + fx * len * a + sx * wid * b,
            cy + fy * len * a + sy * wid * b,
        )
    };
    let foot = [
        corner(1.0, 1.0),
        corner(1.0, -1.0),
        corner(-1.0, -1.0),
        corner(-1.0, 1.0),
    ];
    // Headlamp beam on the ground ahead.
    let tip = (cx + fx * 2.6, cy + fy * 2.6);
    let beam = [
        cam.project(foot[0].0, foot[0].1, base),
        cam.project(foot[1].0, foot[1].1, base),
        cam.project(tip.0 + sx * 0.8, tip.1 + sy * 0.8, base),
        cam.project(tip.0 - sx * 0.8, tip.1 - sy * 0.8, base),
    ];
    fill(
        &[beam[0], beam[1], beam[3], beam[2]],
        alpha(LAMPLIGHT, 0.14 + 0.03 * (clock * 5.0).sin()),
    );
    let shadow: Vec<Vec2> = foot
        .iter()
        .map(|&(x, y)| cam.project(x, y, p.ground))
        .collect();
    fill(&shadow, alpha(INK, 0.5));
    // Sides that face the viewer, back to front.
    let mut sides: Vec<(f32, usize)> = (0..4)
        .map(|i| {
            let (a, b) = (foot[i], foot[(i + 1) % 4]);
            let (mx, my) = ((a.0 + b.0) / 2.0 - cx, (a.1 + b.1) / 2.0 - cy);
            (cam.depth_xy(mx, my), i)
        })
        .collect();
    sides.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (d, i) in sides {
        if d <= 0.0 {
            continue;
        }
        let (a, b) = (foot[i], foot[(i + 1) % 4]);
        let quad = [
            cam.project(a.0, a.1, base),
            cam.project(b.0, b.1, base),
            cam.project(b.0, b.1, roof),
            cam.project(a.0, a.1, roof),
        ];
        let front = i == 0;
        let colour = shade(
            TRAM,
            if front {
                0.15
            } else {
                0.35 + 0.1 * (i % 2) as f32
            },
        );
        fill(&quad, alpha(colour, p.alpha));
        outline(&quad, alpha(INK, 0.8 * p.alpha));
        // Lit windows along the sides; the lamp on the front.
        if front {
            let m = (quad[0] + quad[1]) * 0.5 + vec2(0.0, -4.0);
            crate::kit::pixel::rect(m.x - 1.0, m.y - 1.0, 3.0, 2.0, crate::kit::palette::BANANA);
        } else if i % 2 == 1 {
            for k in 0..3 {
                let t = 0.2 + k as f32 * 0.3;
                let wa = quad[0]
                    .lerp(quad[1], t)
                    .lerp(quad[3].lerp(quad[2], t), 0.35);
                crate::kit::pixel::rect(wa.x - 1.0, wa.y - 1.0, 2.0, 2.0, alpha(LAMPLIGHT, 0.9));
            }
        }
    }
    let top: Vec<Vec2> = foot.iter().map(|&(x, y)| cam.project(x, y, roof)).collect();
    fill(&top, alpha(shade(TRAM, -0.2), p.alpha));
    outline(&top, alpha(INK, 0.8 * p.alpha));
    // A pantograph spark, now and then.
    if (clock * 1.7).fract() < 0.08 {
        let c = cam.project(cx, cy, roof + 1.5);
        sparkle(c, 2.0, crate::kit::palette::CYAN);
    }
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
