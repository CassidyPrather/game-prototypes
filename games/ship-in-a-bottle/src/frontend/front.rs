//! The cover, with the four things that can be set along the bottom of it. A
//! pause goes here too, and has room to say how it goes again.

use macroquad::input::KeyCode;
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::shapes::draw_rectangle;
use wnrpg_heist::{Game, Id};

use super::cast::Look;
use super::cry;
use super::desk::{Desk, show};
use super::input::Input;
use super::kit::{self, Align, Face, Kit, corners, icons, inset};
use super::layout::{Shape, shape, unit};
use super::palette::PAPER;
use super::prefs::Prefs;
use super::printer::View;
use super::shots::{self, Shot};

/// What somebody needs to know before their first round, and no more.
pub const HOW: [&str; 4] = [
    "Steer the ship where you want it. Four steps at the helm will do it.",
    "Give each of your three two things to do, then watch what comes of it.",
    "You see everything the crew does. Once their beacon is out, they only stall.",
    "Lose all three of you, or let command flood, and it’s over.",
];

/// Who says each of those, and the face they say it with.
const SAYING: [(Id, Look); 4] = [
    (0, Look::Glad),
    (1, Look::Talk),
    (4, Look::Calm),
    (2, Look::Wide),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Play,
    Again,
    Palette,
    Paint,
    Sound,
    Motion,
}

pub struct Front {
    ship: Game,
    shot: Shot,
    view: Option<View>,
    /// Somebody to say each of the things there are to say.
    faces: [(Shot, Option<View>); 4],
    window: Vec2,
    /// A voyage is waiting underneath.
    pub paused: bool,
    at: Vec2,
    hovers: bool,
    skip: usize,
    /// How much of the corner the menu wants.
    room: f32,
}

impl Front {
    #[must_use]
    pub fn new(g: &Game, paused: bool, desk: &Desk) -> Self {
        Self {
            shot: Self::shot(g, paused, 2.0),
            ship: g.clone(),
            view: None,
            faces: SAYING.map(|(who, look)| {
                let mut shot = shots::portrait(g, who, desk.head(who), 20.0, 0.6);
                shot.flat = true;
                shot.look(look);
                (shot, None)
            }),
            window: Vec2::ZERO,
            paused,
            at: vec2(-1.0, -1.0),
            hovers: false,
            skip: 0,
            room: 0.0,
        }
    }

    fn shot(g: &Game, paused: bool, aspect: f32) -> Shot {
        if paused {
            shots::outward(g, aspect)
        } else {
            shots::cover(g, aspect)
        }
    }

    fn picture(&self) -> Rect {
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        let e = u * 20.0;
        if !self.paused {
            let e = if shape(w, h) == Shape::Wide {
                e
            } else {
                e * 0.4
            };
            return Rect::new(e, e, e.mul_add(-2.0, w), e.mul_add(-2.0, h));
        }
        match shape(w, h) {
            Shape::Wide => Rect::new(e, e, e.mul_add(-2.0, w), h * 0.6),
            Shape::Tall => {
                // What the words and the buttons leave.
                let high = 392.0f32.mul_add(-u, h).clamp(h * 0.2, h * 0.54);
                Rect::new(e * 0.5, e * 0.5, w - e, high)
            }
            Shape::Short => Rect::new(e * 0.4, e * 0.4, w * 0.5, e.mul_add(-0.8, h)),
        }
    }

    /// Where the words and the buttons go.
    fn column(&self) -> Rect {
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        let p = self.picture();
        let (x, y, edge) = match shape(w, h) {
            Shape::Wide => (p.x, 18.0f32.mul_add(u, p.y + p.h), 20.0 * u),
            Shape::Tall => (p.x, 14.0f32.mul_add(u, p.y + p.h), 10.0 * u),
            Shape::Short => (14.0f32.mul_add(u, p.x + p.w), p.y, 8.0 * u),
        };
        Rect::new(x, y, w - x - edge, h - y - edge)
    }

    fn buttons(&self) -> Vec<(Pick, Rect)> {
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        let gap = 8.0 * u;
        let c = if self.paused {
            self.column()
        } else {
            // On the picture, in from its edge.
            let e = if shape(w, h) == Shape::Wide {
                22.0
            } else {
                12.0
            } * u;
            let p = self.picture();
            Rect::new(p.x + e, p.y + e, e.mul_add(-2.0, p.w), e.mul_add(-2.0, p.h))
        };
        let foot = |high: f32, wide: f32, x: f32| Rect::new(x, c.y + c.h - high, wide, high);
        let (play, row) = match shape(w, h) {
            Shape::Wide if !self.paused => (
                foot(84.0 * u, 350.0 * u, c.x + c.w - 350.0 * u),
                foot(62.0 * u, 312.0 * u, c.x),
            ),
            Shape::Short if !self.paused => (
                foot(54.0 * u, c.w * 0.42, c.x + c.w * 0.58),
                foot(50.0 * u, c.w * 0.44, c.x),
            ),
            Shape::Wide => {
                // Down the right: the small ones over the big one.
                let wide = 340.0 * u;
                let x = c.x + c.w - wide;
                let high = (c.h - gap) * 0.5;
                (
                    Rect::new(x, c.y + high + gap, wide, high),
                    Rect::new(x, c.y, wide, high),
                )
            }
            form => {
                let high = if form == Shape::Tall { 64.0 } else { 54.0 } * u;
                let small = 54.0 * u;
                let y = c.y + c.h - high;
                (
                    Rect::new(c.x, y, c.w, high),
                    Rect::new(c.x, y - gap - small, c.w, small),
                )
            }
        };
        let mut out = Vec::new();
        if self.paused {
            let part = (play.w - gap) * 0.4;
            out.push((Pick::Again, Rect::new(play.x, play.y, part, play.h)));
            let x = play.x + part + gap;
            out.push((
                Pick::Play,
                Rect::new(x, play.y, play.w - part - gap, play.h),
            ));
        } else {
            out.push((Pick::Play, play));
        }
        let each = gap.mul_add(-3.0, row.w) / 4.0;
        let sets = [Pick::Palette, Pick::Paint, Pick::Sound, Pick::Motion];
        for (i, s) in sets.into_iter().enumerate() {
            let x = (each + gap).mul_add(i as f32, row.x);
            out.push((s, Rect::new(x, row.y, each, row.h)));
        }
        out
    }

    pub fn update(&mut self, desk: &Desk, input: &Input, window: Vec2, room: f32) -> Option<Pick> {
        self.window = window;
        self.at = input.at;
        self.hovers = input.hovers;
        self.room = room;
        let size = self.picture().size();
        let blank = !self.view.as_ref().is_some_and(|v| desk.fits(v, size));
        desk.fit(&mut self.view, size);
        if blank {
            self.shot = Self::shot(&self.ship, self.paused, size.x / size.y);
        }
        // The sea only has to be drawn now and then.
        self.skip = (self.skip + 1) % 6;
        if (blank || (self.skip == 0 && !desk.still))
            && let Some(v) = &mut self.view
        {
            desk.expose(v, &self.shot, desk.now);
        }
        if self.paused && shape(window.x, window.y) == Shape::Wide {
            for (i, (_, r)) in self.boxes().into_iter().enumerate() {
                let (shot, view) = &mut self.faces[i];
                if !view.as_ref().is_some_and(|v| desk.fits(v, r.size())) {
                    desk.fit(view, r.size());
                    if let Some(v) = view {
                        desk.expose(v, shot, 0.0);
                    }
                }
            }
        }
        if let Some(b) = self.buttons().iter().find(|b| input.tapped(b.1)) {
            return Some(b.0);
        }
        let go = input.key(KeyCode::Enter) || input.key(KeyCode::Space);
        // Escape only goes back to something.
        (go || (self.paused && input.key(KeyCode::Escape))).then_some(Pick::Play)
    }

    /// The inks have changed.
    pub fn stale(&mut self) {
        self.view = None;
        for f in &mut self.faces {
            f.1 = None;
        }
    }

    pub fn draw(&self, desk: &Desk, prefs: &Prefs) {
        let (w, h) = (self.window.x, self.window.y);
        let k = desk.kit(unit(w, h));
        draw_rectangle(0.0, 0.0, w, h, desk.ink.ground);
        self.title(&k);
        if self.paused {
            self.how(&k);
        }
        for (pick, b) in self.buttons() {
            let hot = self.hovers && b.contains(self.at);
            if matches!(pick, Pick::Play | Pick::Again) {
                self.big(&k, pick, b, hot);
            } else {
                self.small(&k, pick, b, hot, prefs);
            }
        }
    }

    fn title(&self, k: &Kit) {
        let form = shape(self.window.x, self.window.y);
        let (u, p) = (k.u, k.ink);
        let r = self.picture();
        let mut q = corners(r);
        if !self.paused {
        } else if form == Shape::Short {
            q[1].x -= 14.0 * u;
        } else {
            q[2].y -= 16.0 * u;
        }
        kit::fill(&q, p.ink);
        if let Some(v) = &self.view {
            show(v, &inset(&q, 4.0 * u), r);
        }
        let edge = if form == Shape::Wide { 30.0 } else { 14.0 } * u;
        // Clear of the menu's way out, if there is one.
        let x = r.x + edge + if form == Shape::Tall { 0.0 } else { self.room };
        let y = r.y
            + if form == Shape::Tall {
                edge.max(self.room)
            } else {
                edge
            };
        let wide = r.x + r.w - edge - x;
        let long: &[&[&str]] = &[&["Ship", "in a", "Bottle"]];
        let (rows, wide, high): (&[&[&str]], f32, f32) = match (form, self.paused) {
            (Shape::Tall, _) => (&[&["Ship", "in a"], &["Bottle"]], wide, r.h * 0.4),
            (Shape::Wide, true) => (long, wide * 0.62, r.h * 0.5),
            _ => (long, wide, r.h * 0.4),
        };
        let foot = cry::masthead(k, Rect::new(x, y, wide, high), rows);
        // What the crew call it.
        let size = if form == Shape::Wide { 20.0 } else { 11.0 };
        let name = "lo bloti pe ne'i lo botpi";
        let half = vec2(
            k.runes_wide(name, size) * 0.5 + size * 1.4 * u,
            size * 1.5 * u,
        );
        // Under whichever end of the title has nobody's face below it.
        let over = if form == Shape::Tall || self.paused {
            x + half.x + 4.0 * u
        } else {
            x + wide - half.x - 4.0 * u
        };
        let at = vec2(over, foot + half.y + 2.0 * u);
        let turn = -0.03;
        let about = |q: Vec2| at + Vec2::from_angle(turn).rotate(q);
        let band = corners(Rect::new(-half.x, -half.y, half.x * 2.0, half.y * 2.0)).map(about);
        kit::fill(&band, p.ink);
        k.runes(
            name,
            about(vec2(0.0, size * -0.12 * u)),
            size,
            p.pick,
            size * 0.17,
            turn,
        );
    }

    /// Going on, or starting again.
    fn big(&self, k: &Kit, pick: Pick, b: Rect, hot: bool) {
        let p = k.ink;
        let (name, size, fill) = match pick {
            Pick::Again => ("New voyage", 18.0, if hot { p.pick } else { PAPER }),
            _ => (
                if self.paused {
                    "Go on"
                } else {
                    "Take the ship"
                },
                27.0,
                if hot { p.hijackers } else { p.pick },
            ),
        };
        k.boxed(b, fill, 4.0);
        let size = fit(k, name, Face::Shout, size, 18.0f32.mul_add(-k.u, b.w));
        let at = b.center() + vec2(0.0, size * 0.36 * k.u);
        k.text(name, at, Face::Shout, size, p.ink, Align::Middle);
    }

    /// One of the settings.
    fn small(&self, k: &Kit, pick: Pick, b: Rect, hot: bool, prefs: &Prefs) {
        let (u, p) = (k.u, k.ink);
        let (icon, name, key) = match pick {
            Pick::Palette => (icons::INK, "Inks", "P"),
            Pick::Paint if p.paint > 0.5 => (icons::INK, "Painted", "O"),
            Pick::Paint => (icons::INK, "Printed", "O"),
            Pick::Sound if prefs.quiet => (icons::QUIET, "Muted", "N"),
            Pick::Sound => (icons::SOUND, "Sound", "N"),
            _ if prefs.still => (icons::CLOSE, "Still", "J"),
            _ => (icons::WATER, "Moving", "J"),
        };
        k.boxed(b, if hot { p.pick } else { PAPER }, 3.5);
        let mid = b.center();
        let tall = b.h > 70.0 * u;
        let up = if tall { 18.0 } else { 9.0 } * u;
        if pick == Pick::Palette {
            // The inks themselves say it better than an icon.
            let s = (b.w * 0.18).min(13.0 * u);
            let inks = [p.sea[0], p.hijackers, p.crew, p.alarm];
            for (i, c) in inks.into_iter().enumerate() {
                let x = (i as f32 - 2.0).mul_add(s, mid.x);
                draw_rectangle(x, s.mul_add(-0.5, mid.y - up), s + 0.5, s, c);
            }
        } else {
            k.icon(icon, mid - vec2(0.0, up), 22.0, p.ink, 2.1);
        }
        let room = 10.0f32.mul_add(-u, b.w);
        let size = fit(k, name, Face::Bold, 14.0, room);
        let y = mid.y + if tall { 14.0 } else { 18.0 } * u;
        let at = vec2(mid.x, y);
        k.text(name, at, Face::Bold, size, p.ink, Align::Middle);
        if tall && self.hovers {
            let at = vec2(mid.x, y + 20.0 * u);
            k.text(key, at, Face::Plain, 13.0, p.ink, Align::Middle);
        }
    }

    /// On a wide screen: a box for each thing there is to know, and inside
    /// it where whoever is saying it goes.
    fn boxes(&self) -> [(Rect, Rect); 4] {
        let c = self.column();
        let u = unit(self.window.x, self.window.y);
        let buttons = self.buttons();
        let free = buttons.iter().fold(f32::MAX, |m, b| m.min(b.1.x));
        let gap = 10.0 * u;
        let each = (free - gap - c.x - gap) / 2.0;
        let tall = (c.h - gap) / 2.0;
        [0, 1, 2, 3].map(|i| {
            let r = Rect::new(
                (each + gap).mul_add((i % 2) as f32, c.x),
                (tall + gap).mul_add((i / 2) as f32, c.y),
                each,
                tall,
            );
            (r, Rect::new(r.x, r.y, (tall * 1.05).min(each * 0.32), tall))
        })
    }

    fn how(&self, k: &Kit) {
        let c = self.column();
        let (u, p) = (k.u, k.ink);
        let colours = [p.hijackers, p.pick, p.crew, p.alarm];
        let buttons = self.buttons();
        let high = |text: &str, size: f32, wide: f32| {
            k.lines(text, Face::Bold, size, wide).len() as f32 * size * 1.3 * u
        };
        if shape(self.window.x, self.window.y) == Shape::Wide {
            for (i, (line, (r, face))) in HOW.iter().zip(self.boxes()).enumerate() {
                k.boxed(r, PAPER, 4.0);
                // The side it leans to is the side that talks.
                let mut q = corners(face);
                q[1].x += 9.0 * u;
                q[2].x -= 9.0 * u;
                kit::fill(&q, p.ink);
                let q = inset(&q, 4.0 * u);
                kit::fill(&q, colours[i]);
                if let Some(v) = &self.faces[i].1 {
                    let mut q = inset(&q, 0.0);
                    q[1].x -= 5.0 * u;
                    q[2].x -= 5.0 * u;
                    show(v, &q, face);
                }
                let left = face.w + 22.0 * u;
                let wide = 14.0f32.mul_add(-u, r.w - left);
                let mut size = 19.0;
                while high(line, size, wide) > 24.0f32.mul_add(-u, r.h) && size > 11.0 {
                    size -= 0.5;
                }
                let y = (r.h - high(line, size, wide)).mul_add(0.5, r.y);
                let room = Rect::new(r.x + left, y, wide, r.h);
                k.wrapped(line, room, Face::Bold, size, p.ink);
            }
            return;
        }
        let free = buttons.iter().fold(f32::MAX, |m, b| m.min(b.1.y));
        let room = free - 10.0 * u - c.y;
        let wide = 22.0f32.mul_add(-u, c.w);
        let gap = 9.0 * u;
        let total = |size: f32| {
            let all: f32 = HOW.iter().map(|l| high(l, size, wide)).sum();
            gap.mul_add(3.0, all)
        };
        let mut size = 17.0;
        while total(size) > room && size > 10.0 {
            size -= 0.5;
        }
        let mut y = c.y;
        for (line, colour) in HOW.iter().zip(colours) {
            let r = Rect::new(22.0f32.mul_add(u, c.x), y, wide, 0.0);
            let high = k.wrapped(line, r, Face::Bold, size, p.ink);
            let bar = Rect::new(c.x, y, 11.0 * u, high);
            k.boxed(bar, colour, 2.5);
            y += high + gap;
        }
    }
}

/// The size that fits, no bigger than it was.
fn fit(k: &Kit, text: &str, face: Face, mut size: f32, room: f32) -> f32 {
    while k.wide(text, face, size) > room && size > 7.0 {
        size -= 0.5;
    }
    size
}
