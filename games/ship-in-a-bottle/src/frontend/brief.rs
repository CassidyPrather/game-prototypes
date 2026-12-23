//! Inside the cover.
//!
//! First how it goes, as four pictures of it going that way. That is only
//! ever turned to before somebody's first voyage; a pause has the same four
//! lines in smaller boxes. Then, every voyage, who they are and where they
//! have got to.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::shapes::draw_rectangle;
use wnrpg_heist::act::{Act, Job, Mark};
use wnrpg_heist::deck::{self, COMMAND};
use wnrpg_heist::game::ROLES;
use wnrpg_heist::opening::Opening;
use wnrpg_heist::round::{Kind, Moment};
use wnrpg_heist::{Game, Id, Machine, words};

use super::cry::{self, Tone};
use super::desk::{Desk, show};
use super::front::HOW;
use super::input::Input;
use super::kit::{self, Face, Kit, corners, inset};
use super::layout::{Shape, shape, unit};
use super::printer::View;
use super::shots::{self, Shot};
use super::sound::{self, Cue};

/// Seconds between one panel and the next: about as long as one takes to
/// read.
const EACH: f32 = 2.6;
/// The same, for one with only somebody's name in it.
const NAMED: f32 = 0.7;

pub struct Brief {
    ship: Game,
    /// How it starts, if that is what this is about.
    how: Option<Opening>,
    shots: Vec<(Shot, Option<View>)>,
    /// When each of them came in.
    since: Vec<f32>,
    window: Vec2,
    pub cues: Vec<Cue>,
}

/// Stand somebody at a machine.
fn at(g: &mut Game, who: Id, m: Machine) {
    let spots = m.tiles()[0].beside();
    let here = |t: &deck::Tile| deck::can_stop(*t) && m.in_reach(*t) && g.on(*t).is_none();
    if let Some(t) = spots.into_iter().find(here) {
        g.people[who].at = t;
    }
}

/// What each line looks like: whoever it is about, doing it.
fn lessons(g: &Game, desk: &Desk, aspect: f32) -> Vec<Shot> {
    let tall = desk.heights();
    let mut helm = g.clone();
    at(&mut helm, 1, Machine::Helm);
    let mut radio = g.clone();
    at(&mut radio, 4, Machine::Radio);
    let dry = g.clone();
    let mut wet = g.clone();
    wet.places[COMMAND].water = 5;
    let sinking = Moment {
        beat: 2,
        who: None,
        room: COMMAND,
        kind: Kind::Flooded {
            room: COMMAND,
            level: 2,
        },
        roll: None,
        before: dry,
        after: wet,
    };
    vec![
        shots::planned(&helm, 1, &Act::Use(Job::Course), &tall, aspect, 0),
        shots::planned(g, 0, &Act::Engage(Mark::Person(3)), &tall, aspect, 1),
        shots::planned(&radio, 4, &Act::Use(Job::Beacon), &tall, aspect, 2),
        shots::shot(&sinking, &tall, aspect, 3),
    ]
}

impl Brief {
    #[must_use]
    pub fn new(g: &Game, how: Option<Opening>) -> Self {
        Self {
            ship: g.clone(),
            how,
            shots: Vec::new(),
            since: vec![0.0],
            window: Vec2::ZERO,
            cues: vec![(sound::LAND[0], 0.6)],
        }
    }

    /// Two by two, or three in a row, or one over another on a phone held
    /// upright. The gutters slant.
    fn panels(&self) -> Vec<[Vec2; 4]> {
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        let form = shape(w, h);
        let (edge, gap) = if form == Shape::Wide {
            (20.0 * u, 12.0 * u)
        } else {
            (9.0 * u, 7.0 * u)
        };
        let n = if self.how.is_some() { 3 } else { 4 };
        let cols = match (form, n) {
            (Shape::Tall, _) => 1,
            (_, 3) => 3,
            _ => 2,
        };
        let rows = n / cols;
        let wide = gap.mul_add(-(cols as f32 - 1.0), edge.mul_add(-2.0, w)) / cols as f32;
        let high = gap.mul_add(-(rows as f32 - 1.0), edge.mul_add(-2.0, h)) / rows as f32;
        let slant = if cols == 1 { 0.0 } else { 20.0 * u };
        (0..n)
            .map(|i| {
                let (c, r) = (i % cols, i / cols);
                let x = (wide + gap).mul_add(c as f32, edge);
                let y = (high + gap).mul_add(r as f32, edge);
                let mut q = corners(Rect::new(x, y, wide, high));
                let s = if (r + c * (rows % 2)) % 2 == 0 {
                    slant
                } else {
                    -slant
                };
                // A gutter leans the same way on both sides of it.
                let before = if rows % 2 == 1 { -s } else { s };
                if c > 0 {
                    q[0].x += before;
                    q[3].x -= before;
                }
                if c + 1 < cols {
                    q[1].x += s;
                    q[2].x -= s;
                }
                q
            })
            .collect()
    }

    /// True once it has been read, or turned over.
    pub fn update(&mut self, desk: &Desk, input: &Input, window: Vec2, dt: f32) -> bool {
        self.window = window;
        let size = |q: &[Vec2; 4]| {
            let low = q.iter().copied().fold(q[0], Vec2::min);
            let high = q.iter().copied().fold(q[0], Vec2::max);
            high - low
        };
        let boxes: Vec<Vec2> = self.panels().iter().map(size).collect();
        let fits = |i: usize, v: &Option<View>| v.as_ref().is_some_and(|v| desk.fits(v, boxes[i]));
        if self.shots.is_empty() || !fits(0, &self.shots[0].1) {
            let aspect = |i: usize| boxes[i].x / boxes[i].y;
            let all = if self.how.is_some() {
                let tall = desk.heights();
                let who = |i: usize| shots::standing(&self.ship, i, &tall, aspect(i), i);
                (0..3).map(who).collect()
            } else {
                lessons(&self.ship, desk, aspect(0))
            };
            self.shots = all.into_iter().map(|s| (s, None)).collect();
        }
        for t in &mut self.since {
            *t += dt;
        }
        if desk.still {
            self.since = vec![9.0; boxes.len()];
        }
        let last = self.since.last().copied().unwrap_or(0.0);
        let all = self.since.len() == boxes.len();
        let next = input.any();
        let each = if self.how.is_some() { NAMED } else { EACH };
        if !all && (next || last > each) {
            self.cues.push((sound::LAND[self.since.len()], 0.6));
            self.since.push(0.0);
        }
        for (i, t) in self.since.iter().enumerate() {
            let (shot, view) = &mut self.shots[i];
            let blank = view.is_none();
            if blank || !desk.still {
                desk.fit(view, boxes[i]);
                if let Some(v) = view {
                    let t = if desk.still { shot.key + 0.5 } else { *t };
                    desk.expose(v, shot, t.min(shot.key + 0.8));
                }
            }
        }
        // Never on the same press that brought the last one in.
        all && next && last > 0.25
    }

    pub fn stale(&mut self) {
        for s in &mut self.shots {
            s.1 = None;
        }
    }

    pub fn draw(&self, desk: &Desk) {
        let (w, h) = (self.window.x, self.window.y);
        let k = desk.kit(unit(w, h));
        let (u, p) = (k.u, k.ink);
        draw_rectangle(0.0, 0.0, w, h, p.ground);
        let wide = shape(w, h) == Shape::Wide;
        for (i, (q, t)) in self.panels().into_iter().zip(&self.since).enumerate() {
            let come = if desk.still {
                1.0
            } else {
                1.0 - (1.0 - (t / 0.35).clamp(0.0, 1.0)).powi(3)
            };
            let way = if i % 2 == 0 { -1.0 } else { 1.0 };
            let q = q.map(|c| c + vec2(way * (1.0 - come) * w * 0.6, 0.0));
            let low = q.iter().copied().fold(q[0], Vec2::min);
            let high = q.iter().copied().fold(q[0], Vec2::max);
            let r = Rect::new(low.x, low.y, high.x - low.x, high.y - low.y);
            kit::fill(&q, p.ink);
            if let Some(v) = self.shots.get(i).and_then(|s| s.1.as_ref()) {
                show(v, &inset(&q, 4.0 * u), r);
            }
            if self.how.is_some() {
                introduce(&k, i, r, *t);
            } else {
                teach(&k, HOW[i], &q, r, wide);
            }
        }
        let all = self.since.len() == 3 && self.since[2] > 0.3;
        if let Some(how) = self.how.filter(|_| all) {
            let size = if wide { 26.0 } else { 15.0 };
            let most = w * 0.9;
            let at = vec2(w * 0.5, if wide { 44.0 } else { 22.0 } * u);
            cry::narrate(&k, words::opening(how), at, most, size);
        }
    }
}

/// Somebody's name, and what they are for.
fn introduce(k: &Kit, who: Id, r: Rect, t: f32) {
    let u = k.u;
    let size = (r.w / u * 0.055).clamp(11.0, 19.0);
    let across = (r.w * 0.8).min(330.0 * u);
    let high = (r.h * 0.17).min(100.0 * u);
    let left = r.w.mul_add(0.5, r.x) - across * 0.5;
    // Over their boots, and never their face.
    let foot = r.y + r.h - size * 4.6 * u;
    let name = Rect::new(left, foot - high, across, high);
    let turn = if who % 2 == 0 { -0.05 } else { 0.05 };
    cry::cry(k, ROLES[who].name, name, 80.0, Tone::Ours, false, turn, t);
    let at = vec2(r.x + r.w * 0.5, foot + size * 2.0 * u);
    cry::narrate(k, words::trade(who), at, r.w * 0.86, size);
}

/// A line of how it goes, along the bottom and clear of the slant.
fn teach(k: &Kit, text: &str, q: &[Vec2; 4], r: Rect, wide: bool) {
    let u = k.u;
    let size = if wide { 19.0 } else { 14.0 };
    let pad = if wide { 14.0 } else { 9.0 } * u;
    let room = (r.w * 0.62).max((300.0 * u).min(r.w * 0.86));
    let lines = k.lines(text, Face::Bold, size, pad.mul_add(-2.0, room));
    let long = lines.iter().map(|l| k.wide(l, Face::Bold, size));
    let long = long.fold(0.0, f32::max);
    let high = (lines.len() as f32 * size * 1.3).mul_add(u, pad * 1.7);
    let b = Rect::new(
        q[3].x.max(q[0].x) + 10.0 * u,
        r.y + r.h - high - 10.0 * u,
        pad.mul_add(2.0, long),
        high,
    );
    k.paper(b);
    let at = Rect::new(b.x + pad, pad.mul_add(0.8, b.y), long + 1.0, 0.0);
    k.wrapped(text, at, Face::Bold, size, k.ink.ink);
}
