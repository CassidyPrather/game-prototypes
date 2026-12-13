//! Looping demonstrations: what a thing does, acted out in three cells.
//!
//! Hover cards show a name and a little scene instead of a sentence: the
//! tram knocking someone off the rails, a moth eating a lantern, a shove
//! sliding someone a cell. Each demo is a two-second loop drawn with the
//! game's own sprites, so learning what a thing does looks like the thing
//! doing it.

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, vec2};
use wnrpg_lantern::action::Action;
use wnrpg_lantern::map::Feature;
use wnrpg_lantern::token::Kind;

use super::art::{self, icon, ink};
use super::overlay::badge;
use crate::kit::chrome::sparkle;
use crate::kit::palette::{
    BANANA, CYAN, FIRE, GRASS_DARK, GRASS_LIT, ICE, INK, LAMPLIGHT, LAVENDER, LEAF, PAVING_DARK,
    PINK, SCORCH, SLEEPER, TRAM, alpha, mix, shade,
};
use crate::kit::pixel::{PLAIN, Rows, Sprites, fill, line, outline, rect};

/// Width and height a demo needs, in canvas pixels.
pub const SIZE: Vec2 = vec2(54.0, 30.0);

/// One demonstration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demo {
    Tram,
    Moth,
    Scrapper,
    Briar,
    Fire,
    Shove,
    Light,
    Burn,
    Clear,
    Lift,
    Drop,
    Give,
    Rally,
    Switch,
    Whistle,
    Watch,
    Signal,
    Look,
    Ring,
    Load,
    /// The tram leaving its crates at the depot.
    Cargo,
}

impl Demo {
    #[must_use]
    pub const fn for_kind(kind: Kind) -> Option<Self> {
        match kind {
            Kind::Tram => Some(Self::Tram),
            Kind::Moth => Some(Self::Moth),
            Kind::Scrapper => Some(Self::Scrapper),
            // Each of the crew, at the thing nobody else does.
            Kind::Lamplighter => Some(Self::Light),
            Kind::Hauler => Some(Self::Shove),
            Kind::Surveyor => Some(Self::Signal),
        }
    }

    #[must_use]
    pub const fn for_action(a: Action) -> Self {
        match a {
            Action::Shove(_) | Action::Heave(_) => Self::Shove,
            Action::Light(_) => Self::Light,
            Action::Burn(_) => Self::Burn,
            Action::Clear(_) | Action::Cut(_) => Self::Clear,
            Action::Lift(_) | Action::Grab(_) => Self::Lift,
            Action::Drop(_) | Action::Stash(_) => Self::Drop,
            Action::Give(_) => Self::Give,
            Action::Rally(_) => Self::Rally,
            Action::Throw => Self::Switch,
            Action::Signal(_) => Self::Signal,
            Action::Load(_) => Self::Load,
            Action::Ring(_) => Self::Ring,
            Action::Look => Self::Look,
            Action::Whistle => Self::Whistle,
            Action::Watch => Self::Watch,
            Action::Nibble(_) => Self::Moth,
        }
    }

    #[must_use]
    pub const fn for_feature(f: Feature, fire: bool) -> Option<Self> {
        if fire {
            return Some(Self::Fire);
        }
        match f {
            Feature::Briar { .. } => Some(Self::Briar),
            Feature::Lantern { .. } | Feature::Beacon { .. } => Some(Self::Light),
            Feature::Bell => Some(Self::Ring),
            Feature::Depot => Some(Self::Cargo),
            _ => None,
        }
    }
}

/// The three cells' feet, left to right.
fn cells(r: Rect) -> [Vec2; 3] {
    let c = vec2((r.x + r.w / 2.0).floor(), (r.y + r.h - 8.0).floor());
    [c - vec2(17.0, 0.0), c, c + vec2(17.0, 0.0)]
}

fn tile(at: Vec2, colour: Color) {
    let pts: Vec<Vec2> = (0..6)
        .map(|i| {
            let a = std::f32::consts::FRAC_PI_6 + std::f32::consts::FRAC_PI_3 * i as f32;
            at + vec2(a.cos() * 9.0, a.sin() * 5.5)
        })
        .collect();
    fill(&pts, colour);
    outline(&pts, shade(colour, 0.35));
}

fn who(sprites: &Sprites, rows: Rows, colour: Color, foot: Vec2, tint: Color) {
    let id = 3000
        + (colour.r * 255.0) as u64 * 65536
        + (colour.g * 255.0) as u64 * 256
        + (colour.b * 255.0) as u64;
    sprites.draw(rows, id, |c| ink(c, colour), foot.round(), tint, false);
}

fn thing(sprites: &Sprites, rows: Rows, foot: Vec2) {
    sprites.draw(rows, 1, |c| ink(c, LAVENDER), foot.round(), PLAIN, false);
}

const fn lamp() -> Color {
    art::crew_colour(0)
}

/// Draw `demo` in `r` at `t` seconds into its loop.
pub fn draw(demo: Demo, r: Rect, t: f32, sprites: &Sprites) {
    let p = (t / 2.2).fract();
    let [a, b, c] = cells(r);
    let ground = match demo {
        Demo::Tram | Demo::Switch | Demo::Signal | Demo::Load | Demo::Cargo => PAVING_DARK,
        Demo::Light | Demo::Moth | Demo::Whistle | Demo::Watch => mix(GRASS_DARK, GRASS_LIT, 0.4),
        _ => GRASS_DARK,
    };
    for at in [a, b, c] {
        tile(at, ground);
    }
    // The tram's two cars, the first of them standing on `at`.
    let tram = |at: Vec2, crates: usize| {
        rect(at.x - 7.0, at.y - 9.0, 14.0, 9.0, TRAM);
        rect(at.x - 8.0, at.y - 11.0, 16.0, 2.0, shade(TRAM, -0.4));
        for i in 0..3 {
            rect(at.x - 5.0 + i as f32 * 4.0, at.y - 7.0, 3.0, 3.0, LAMPLIGHT);
        }
        rect(at.x + 7.0, at.y - 4.0, 1.0, 2.0, BANANA);
        rect(at.x - 24.0, at.y - 3.0, 14.0, 3.0, SLEEPER);
        rect(at.x - 10.0, at.y - 2.0, 3.0, 1.0, ICE);
        for i in 0..crates {
            thing(sprites, art::CRATE, at + vec2(-20.0 + i as f32 * 7.0, -3.0));
        }
    };
    let at_ = |x: f32| a.lerp(c, x / 2.0);
    let ease = |from: f32, to: f32| ((p - from) / (to - from)).clamp(0.0, 1.0);
    match demo {
        Demo::Tram => {
            line(a - vec2(10.0, 1.0), c + vec2(10.0, -1.0), alpha(ICE, 0.5));
            line(a + vec2(-10.0, 1.0), c + vec2(10.0, 1.0), alpha(ICE, 0.5));
            let hit = 0.45;
            let x = -0.6 + p * 4.4;
            // The one in the way, thrown aside when the tram arrives.
            let k = ease(hit, hit + 0.15);
            let victim =
                b.lerp(b + vec2(8.0, -11.0), k) - vec2(0.0, (k * std::f32::consts::PI).sin() * 6.0);
            if p < 0.9 {
                who(sprites, art::LAMPLIGHTER, lamp(), victim, PLAIN);
            }
            if x < 2.4 {
                tram(at_(x), 1);
            }
            if (hit..hit + 0.12).contains(&p) {
                sparkle(b + vec2(0.0, -8.0), 4.0, ICE);
            }
        }
        Demo::Moth => {
            thing(sprites, art::LANTERN_LIT, c);
            let fuel = if p < 0.6 { 3 } else { 2 };
            for i in 0..fuel {
                rect(c.x - 2.0 + i as f32 * 2.0, c.y - 16.0, 1.0, 1.0, LAMPLIGHT);
            }
            let m = a.lerp(b, ease(0.0, 0.45)) + vec2(0.0, -8.0 + (t * 9.0).sin() * 1.5);
            let rows = if (t * 10.0) as u32 % 2 == 0 {
                art::MOTH_A
            } else {
                art::MOTH_B
            };
            thing(sprites, rows, m);
            if (0.55..0.75).contains(&p) {
                badge(sprites, icon::BITE, c + vec2(0.0, -20.0), PINK, false);
            }
        }
        Demo::Scrapper => {
            let s = a.lerp(b, ease(0.0, 0.45));
            let grabbed = p > 0.6;
            if !grabbed {
                thing(sprites, art::CRATE, c);
            }
            who(sprites, art::SCRAPPER, LAVENDER, s, PLAIN);
            if grabbed {
                thing(sprites, art::CRATE, s + vec2(0.0, -11.0));
            }
        }
        Demo::Briar | Demo::Fire | Demo::Burn | Demo::Clear => {
            let lit = matches!(demo, Demo::Burn).then(|| {
                who(sprites, art::LAMPLIGHTER, lamp(), a, PLAIN);
            });
            let hauler = matches!(demo, Demo::Clear).then(|| {
                who(sprites, art::HAULER, art::crew_colour(1), a, PLAIN);
            });
            let first = usize::from(lit.is_some() || hauler.is_some());
            for (i, at) in [a, b, c].into_iter().enumerate().skip(first) {
                let step = (i - first) as f32;
                let (grow_at, burn_at) = (0.25 + step * 0.3, 0.3 + step * 0.3);
                let shown = match demo {
                    Demo::Briar => i == 0 || p > grow_at,
                    Demo::Clear => !(i == 1 && p > 0.4),
                    _ => true,
                };
                let burning =
                    matches!(demo, Demo::Fire | Demo::Burn) && p > burn_at && p < burn_at + 0.3;
                let burnt = matches!(demo, Demo::Fire | Demo::Burn) && p >= burn_at + 0.3;
                if burnt {
                    tile(at, SCORCH);
                } else if shown {
                    thing(sprites, art::BRIAR_B, at);
                }
                if burning {
                    let f = [art::FLAME_A, art::FLAME_B, art::FLAME_C][(t * 9.0) as usize % 3];
                    thing(sprites, f, at);
                }
                if matches!(demo, Demo::Clear) && i == 1 && (0.4..0.7).contains(&p) {
                    let k = (p - 0.4) / 0.3;
                    for j in 0..4 {
                        let q = at + vec2((j as f32 - 1.5) * k * 6.0, -4.0 - k * 6.0);
                        rect(q.x, q.y, 2.0, 1.0, alpha(LEAF, 1.0 - k));
                    }
                }
            }
        }
        Demo::Shove => {
            let lunge = (((p - 0.25) / 0.15).clamp(0.0, 1.0) * std::f32::consts::PI).sin() * 4.0;
            who(
                sprites,
                art::HAULER,
                art::crew_colour(1),
                a + vec2(lunge, 0.0),
                PLAIN,
            );
            let k = ease(0.3, 0.5);
            who(sprites, art::SCRAPPER, LAVENDER, b.lerp(c, k), PLAIN);
            if (0.3..0.42).contains(&p) {
                sparkle(b + vec2(-5.0, -8.0), 3.0, ICE);
            }
        }
        Demo::Light => {
            who(sprites, art::LAMPLIGHTER, lamp(), a, PLAIN);
            if p > 0.4 {
                macroquad::shapes::draw_circle(b.x, b.y - 11.0, 6.0, alpha(LAMPLIGHT, 0.3));
                thing(sprites, art::LANTERN_LIT, b);
            } else {
                thing(sprites, art::LANTERN_DARK, b);
            }
            if (0.4..0.55).contains(&p) {
                sparkle(b + vec2(0.0, -11.0), 4.0, LAMPLIGHT);
            }
        }
        Demo::Lift | Demo::Drop => {
            who(sprites, art::HAULER, art::crew_colour(1), a, PLAIN);
            let up = matches!(demo, Demo::Lift) == (p > 0.4);
            if up {
                thing(sprites, art::CRATE, a + vec2(0.0, -12.0));
            } else {
                thing(sprites, art::CRATE, b);
            }
        }
        Demo::Give => {
            who(sprites, art::HAULER, art::crew_colour(1), a, PLAIN);
            who(sprites, art::SCRAPPER, CYAN, b, PLAIN);
            let k = ease(0.3, 0.5);
            thing(sprites, art::CRATE, (a.lerp(b, k)) + vec2(0.0, -12.0));
            if p > 0.55 {
                badge(sprites, icon::HEART, b + vec2(0.0, -24.0), CYAN, false);
            }
        }
        Demo::Rally => {
            who(sprites, art::LAMPLIGHTER, lamp(), a, PLAIN);
            let awake = p > 0.4;
            let tint = if awake {
                PLAIN
            } else {
                Color::new(0.5, 0.5, 0.75, 1.0)
            };
            who(sprites, art::HAULER, art::crew_colour(1), b, tint);
            if !awake {
                badge(sprites, icon::SLEEP, b + vec2(7.0, -16.0), ICE, false);
            } else if p < 0.6 {
                sparkle(b + vec2(0.0, -14.0), 4.0, ICE);
            }
        }
        Demo::Switch => {
            line(a, b, alpha(ICE, 0.6));
            let to = if p < 0.45 { c } else { c + vec2(-6.0, -9.0) };
            line(b, to, crate::kit::palette::CYAN);
            sparkle(to, 1.0, CYAN);
            badge(sprites, icon::SWITCH, b + vec2(0.0, -11.0), ICE, false);
        }
        Demo::Signal => {
            // Thrown from where they stand: a flash runs out to it.
            who(sprites, art::SURVEYOR, art::crew_colour(2), a, PLAIN);
            let to = if p < 0.5 {
                c + vec2(8.0, 4.0)
            } else {
                c + vec2(8.0, -6.0)
            };
            line(c - vec2(8.0, 0.0), c, alpha(ICE, 0.6));
            line(c, to, CYAN);
            sparkle(to, 1.0, CYAN);
            let k = ease(0.2, 0.5);
            let lens = a + vec2(5.0, -8.0);
            if k > 0.0 && k < 1.0 {
                sparkle(lens.lerp(c, k), 3.0, BANANA);
            }
            crate::kit::pixel::dotted(lens, c, 1.0, 3.0, 0.0, alpha(BANANA, 0.45));
        }
        Demo::Look => {
            who(sprites, art::LAMPLIGHTER, lamp(), a, PLAIN);
            let k = ease(0.3, 0.6);
            for (i, at) in [b, c].into_iter().enumerate() {
                if k < 0.4 + i as f32 * 0.5 {
                    tile(at, crate::kit::palette::FOG);
                    badge(sprites, icon::HEAR, at + vec2(0.0, -4.0), LAVENDER, false);
                }
            }
            badge(sprites, icon::EYE, a + vec2(0.0, -19.0), ICE, false);
        }
        Demo::Ring => {
            thing(sprites, art::BELL, a);
            let rung = p > 0.3;
            let tint = if rung {
                PLAIN
            } else {
                Color::new(0.5, 0.5, 0.75, 1.0)
            };
            who(sprites, art::HAULER, art::crew_colour(1), c, tint);
            if rung && p < 0.7 {
                let k = (p - 0.3) / 0.4;
                macroquad::shapes::draw_circle_lines(
                    a.x,
                    a.y - 6.0,
                    4.0 + k * 34.0,
                    1.0,
                    alpha(BANANA, 1.0 - k),
                );
            } else if !rung {
                badge(sprites, icon::SLEEP, c + vec2(7.0, -16.0), ICE, false);
            }
        }
        Demo::Load => {
            let up = p > 0.4;
            tram(c + vec2(4.0, 0.0), usize::from(up));
            who(sprites, art::HAULER, art::crew_colour(1), a, PLAIN);
            if !up {
                thing(sprites, art::CRATE, a + vec2(0.0, -12.0));
            }
        }
        Demo::Cargo => {
            let x = ease(0.0, 0.4) * 1.3;
            thing(sprites, art::DEPOT, c + vec2(4.0, 0.0));
            tram(at_(x) + vec2(0.0, 1.0), if p < 0.5 { 2 } else { 0 });
            if (0.5..0.75).contains(&p) {
                sparkle(c + vec2(4.0, -11.0), 4.0, BANANA);
            }
        }
        Demo::Whistle | Demo::Watch => {
            let whistle = matches!(demo, Demo::Whistle);
            who(
                sprites,
                if whistle {
                    art::SURVEYOR
                } else {
                    art::LAMPLIGHTER
                },
                art::crew_colour(if whistle { 2 } else { 0 }),
                a,
                PLAIN,
            );
            let (spring, back) = if whistle { (0.2, 0.25) } else { (0.45, 0.5) };
            let come = if whistle { 1.0 } else { ease(0.0, spring) };
            let m = if p > back {
                b.lerp(c, ease(back, back + 0.2))
            } else {
                c.lerp(b, come)
            };
            let rows = if (t * 10.0) as u32 % 2 == 0 {
                art::MOTH_A
            } else {
                art::MOTH_B
            };
            thing(sprites, rows, m + vec2(0.0, -8.0));
            if (spring..spring + 0.2).contains(&p) {
                let k = (p - spring) / 0.2;
                macroquad::shapes::draw_circle_lines(
                    a.x,
                    a.y - 8.0,
                    4.0 + k * 14.0,
                    1.0,
                    alpha(ICE, 1.0 - k),
                );
            }
        }
    }
    let _ = (INK, FIRE);
}
