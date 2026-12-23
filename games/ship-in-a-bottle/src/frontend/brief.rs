//! Inside the cover: how it goes, once, as four pictures of it going that
//! way. It is only ever turned to before somebody's first voyage; a pause
//! has the same four lines in smaller boxes.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::shapes::draw_rectangle;
use wnrpg_heist::act::{Act, Job, Mark};
use wnrpg_heist::deck::{self, COMMAND};
use wnrpg_heist::round::{Kind, Moment};
use wnrpg_heist::{Game, Id, Machine};

use super::desk::{Desk, show};
use super::front::HOW;
use super::input::Input;
use super::kit::{self, Face, corners, inset};
use super::layout::{Shape, shape, unit};
use super::printer::View;
use super::shots::{self, Shot};
use super::sound::{self, Cue};

/// Seconds between one panel and the next: about as long as one takes to
/// read.
const EACH: f32 = 2.6;

pub struct Brief {
    ship: Game,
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
fn pictures(g: &Game, desk: &Desk, aspect: f32) -> [Shot; 4] {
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
    [
        shots::planned(&helm, 1, &Act::Use(Job::Course), &tall, aspect, 0),
        shots::planned(g, 0, &Act::Engage(Mark::Person(3)), &tall, aspect, 1),
        shots::planned(&radio, 4, &Act::Use(Job::Beacon), &tall, aspect, 2),
        shots::shot(&sinking, &tall, aspect, 3),
    ]
}

impl Brief {
    #[must_use]
    pub fn new(g: &Game) -> Self {
        Self {
            ship: g.clone(),
            shots: Vec::new(),
            since: vec![0.0],
            window: Vec2::ZERO,
            cues: vec![(sound::LAND[0], 0.6)],
        }
    }

    /// Two by two, or one over another on a phone held upright. The gutters
    /// slant.
    fn panels(&self) -> [[Vec2; 4]; 4] {
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        let form = shape(w, h);
        let (edge, gap) = if form == Shape::Wide {
            (20.0 * u, 12.0 * u)
        } else {
            (9.0 * u, 7.0 * u)
        };
        let (cols, rows) = if form == Shape::Tall { (1, 4) } else { (2, 2) };
        let wide = (gap.mul_add(-(cols - 1) as f32, edge.mul_add(-2.0, w))) / cols as f32;
        let high = (gap.mul_add(-(rows - 1) as f32, edge.mul_add(-2.0, h))) / rows as f32;
        [0, 1, 2, 3].map(|i| {
            let (c, r) = (i % cols, i / cols);
            let x = (wide + gap).mul_add(c as f32, edge);
            let y = (high + gap).mul_add(r as f32, edge);
            let mut q = corners(Rect::new(x, y, wide, high));
            if cols == 2 {
                let s = 20.0 * u * if r == 0 { 1.0 } else { -1.0 };
                let (top, foot) = if c == 0 { (1, 2) } else { (0, 3) };
                q[top].x += s;
                q[foot].x -= s;
            }
            q
        })
    }

    /// True once it has been read, or turned over.
    pub fn update(&mut self, desk: &Desk, input: &Input, window: Vec2, dt: f32) -> bool {
        self.window = window;
        let boxes = self.panels().map(|q| {
            let low = q.iter().copied().fold(q[0], Vec2::min);
            let high = q.iter().copied().fold(q[0], Vec2::max);
            high - low
        });
        let fits = |i: usize, v: &Option<View>| v.as_ref().is_some_and(|v| desk.fits(v, boxes[i]));
        if self.shots.is_empty() || !fits(0, &self.shots[0].1) {
            let all = pictures(&self.ship, desk, boxes[0].x / boxes[0].y);
            self.shots = all.into_iter().map(|s| (s, None)).collect();
        }
        for t in &mut self.since {
            *t += dt;
        }
        if desk.still {
            self.since = vec![9.0; 4];
        }
        let last = self.since.last().copied().unwrap_or(0.0);
        let all = self.since.len() == 4;
        let next = input.any();
        if !all && (next || last > EACH) {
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
            let size = if wide { 19.0 } else { 14.0 };
            let pad = if wide { 14.0 } else { 9.0 } * u;
            let room = (r.w * 0.62).max((300.0 * u).min(r.w * 0.86));
            let lines = k.lines(HOW[i], Face::Bold, size, pad.mul_add(-2.0, room));
            let long = lines.iter().map(|l| k.wide(l, Face::Bold, size));
            let long = long.fold(0.0, f32::max);
            let box_high = (lines.len() as f32 * size * 1.3).mul_add(u, pad * 1.7);
            // Along the bottom, clear of the slant.
            let x = q[3].x.max(q[0].x) + 10.0 * u;
            let b = Rect::new(
                x,
                r.y + r.h - box_high - 10.0 * u,
                pad.mul_add(2.0, long),
                box_high,
            );
            k.paper(b);
            let at = Rect::new(b.x + pad, pad.mul_add(0.8, b.y), long + 1.0, 0.0);
            k.wrapped(HOW[i], at, Face::Bold, size, p.ink);
        }
    }
}
