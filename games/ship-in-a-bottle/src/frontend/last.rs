//! The last page: one picture of where it ended, and whoever is left to look
//! pleased about it.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::shapes::draw_rectangle;
use wnrpg_heist::game::End;
use wnrpg_heist::{Game, Id, Side, words};

use super::cast::Look;
use super::desk::{Desk, show};
use super::input::Input;
use super::kit::{self, Align, Face, corners, inset};
use super::layout::{Shape, shape, unit};
use super::palette::PAPER;
use super::printer::View;
use super::scene;
use super::shots::{self, Shot};

/// Seconds to pull back, and when the words land.
const BACK: f32 = 2.8;
const WORDS: f32 = 3.0;

struct Bust {
    shot: Shot,
    view: Option<View>,
    side: Side,
}

pub struct Last {
    ship: Game,
    end: End,
    shot: Shot,
    view: Option<View>,
    faces: Vec<Bust>,
    window: Vec2,
    t: f32,
}

impl Last {
    #[must_use]
    pub fn new(g: &Game, end: End, desk: &Desk) -> Self {
        let left = |side: Side| -> Vec<Id> {
            (0..g.people.len())
                .filter(|&p| g.people[p].side == side && !g.people[p].dead)
                .collect()
        };
        let (who, look) = match end {
            End::Arrived => (left(Side::Hijackers), Look::Glad),
            End::Overrun => (left(Side::Crew), Look::Glad),
            // Nobody comes out of this one well.
            End::Sunk => ((0..g.people.len()).collect(), Look::Wide),
        };
        let faces = who.into_iter().map(|p| {
            let mut shot = shots::portrait(g, p, desk.head(p), 20.0, 0.74);
            shot.flat = true;
            shot.look(look);
            Bust {
                shot,
                view: None,
                side: g.people[p].side,
            }
        });
        Self {
            faces: faces.collect(),
            shot: shots::ending(g, end, 1.8),
            ship: g.clone(),
            end,
            view: None,
            window: Vec2::ZERO,
            t: 0.0,
        }
    }

    fn picture(&self) -> Rect {
        let (w, h) = (self.window.x, self.window.y);
        let e = unit(w, h)
            * if shape(w, h) == Shape::Wide {
                18.0
            } else {
                10.0
            };
        Rect::new(e, e, e.mul_add(-2.0, w), e.mul_add(-2.0, h))
    }

    /// The little panels, along the bottom.
    fn places(&self) -> Vec<Rect> {
        let r = self.picture();
        let u = unit(self.window.x, self.window.y);
        let tall = shape(self.window.x, self.window.y) == Shape::Tall;
        // Six abreast is too many for a phone.
        let row = if tall { 3 } else { 6 };
        let rows = self.faces.len().div_ceil(row);
        let n = self.faces.len().clamp(1, row) as f32;
        let high = r.h * if tall { 0.15 } else { 0.25 };
        let gap = 10.0 * u;
        let most = r.w * if tall { 0.94 } else { 0.52 };
        let wide = (gap.mul_add(-(n - 1.0), most) / n).min(high * 1.15);
        let all = (wide + gap).mul_add(n, -gap);
        let y = r.y + r.h - high - 16.0 * u;
        let x = 18.0f32.mul_add(-u, r.x + r.w - all);
        (0..self.faces.len())
            .map(|i| {
                let up = (rows - 1 - i / row) as f32;
                let x = (wide + gap).mul_add((i % row) as f32, x);
                Rect::new(x, (high + gap).mul_add(-up, y), wide, high)
            })
            .collect()
    }

    /// True once it has been seen.
    pub fn update(
        &mut self,
        desk: &Desk,
        input: &Input,
        window: Vec2,
        dt: f32,
        auto: bool,
    ) -> bool {
        self.window = window;
        self.t = if desk.still { 9.0 } else { self.t + dt };
        let size = self.picture().size();
        let aspect = size.x / size.y;
        let blank = !self.view.as_ref().is_some_and(|v| desk.fits(v, size));
        if blank {
            self.shot = shots::ending(&self.ship, self.end, aspect);
        }
        desk.fit(&mut self.view, size);
        let camera = shots::backing(&self.shot.camera, self.end, aspect, (self.t - 0.5) / BACK);
        self.shot.camera = camera;
        if (blank || !desk.still)
            && let Some(v) = &mut self.view
        {
            desk.expose(v, &self.shot, self.t);
        }
        for (i, r) in self.places().into_iter().enumerate() {
            let f = &mut self.faces[i];
            if !f.view.as_ref().is_some_and(|v| desk.fits(v, r.size())) {
                desk.fit(&mut f.view, r.size());
                if let Some(v) = &mut f.view {
                    desk.expose(v, &f.shot, 0.0);
                }
            }
        }
        if input.any() && self.t < WORDS {
            // Straight to the end of it first.
            self.t = WORDS + 1.0;
            return false;
        }
        input.any() || (auto && self.t > WORDS + 4.0)
    }

    pub fn draw(&self, desk: &Desk) {
        let (w, h) = (self.window.x, self.window.y);
        let k = desk.kit(unit(w, h));
        let (u, p) = (k.u, desk.ink);
        draw_rectangle(0.0, 0.0, w, h, p.ground);
        let r = self.picture();
        kit::fill(&corners(r), p.ink);
        if let Some(v) = &self.view {
            show(v, &inset(&corners(r), 4.0 * u), r);
        }
        let landed = |late: f32| ((self.t - WORDS - late) / 0.3).clamp(0.0, 1.0);
        for (i, (f, b)) in self.faces.iter().zip(self.places()).enumerate() {
            let t = landed(0.12f32.mul_add(i as f32, 0.35));
            if t <= 0.0 {
                continue;
            }
            let mut b = b;
            b.y += (1.0 - t).powi(3) * b.h * 1.4;
            let lean = b.w * 0.09;
            let mut q = corners(b);
            q[0].x += lean;
            q[2].x -= lean;
            kit::fill(&q, p.ink);
            let q = inset(&q, 3.5 * u);
            kit::fill(&q, scene::side_of(p, f.side));
            if let Some(v) = &f.view {
                show(v, &inset(&q, 4.0 * u), b);
            }
        }
        let t = landed(0.0);
        if t > 0.0 {
            let text = words::end(self.end);
            let wide = shape(w, h) == Shape::Wide;
            let mut size: f32 = if wide { 88.0 } else { 46.0 };
            while k.wide(text, Face::Shout, size) > r.w * 0.9 && size > 12.0 {
                size -= 2.0;
            }
            let size = size * (1.0 - t).mul_add(0.5, 1.0);
            let at = vec2(
                r.x + 34.0 * u,
                size.mul_add(1.1 * u, k.wide(text, Face::Shout, size).mul_add(0.04, r.y))
                    + 10.0 * u,
            );
            k.shout(text, at, size, PAPER, Align::Left, -0.04);
        }
    }
}
