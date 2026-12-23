//! The planning screen, drawn. What it all does is in [`super::plan`].

use macroquad::color::Color;
use macroquad::math::{Rect, Vec2, Vec3, vec2, vec3};
use macroquad::shapes::{draw_poly, draw_rectangle, draw_triangle};
use wnrpg_heist::act::{self, Act};
use wnrpg_heist::deck::{ENGINE_LOW, ROOMS, RoomId};
use wnrpg_heist::game::{BEACON, COURSE, Lamp, ROLES};
use wnrpg_heist::{Hatch, Health, Id, Machine, Odds, Side, words};

use super::camera::ground;
use super::desk::{Desk, show};
use super::dial;
use super::kit::{self, Align, Face, Kit, blend, corners, fade, icons, inset};
use super::layout::{Layout, Shape};
use super::palette::{PAPER, Palette};
use super::plan::{LATCH_KEYS, Planning, Spot, VERBS, Verb};
use super::printer::Lens;
use super::scene;

/// A thing that could be done, on the card.
pub struct Choice {
    pub r: Rect,
    pub name: String,
    pub act: usize,
    pub odds: Option<i32>,
}

/// The card with the odds on it.
pub struct Card {
    pub r: Rect,
    title: String,
    /// The buttons after the title: the one before, the one after.
    pub turn: Option<(Rect, Rect)>,
    pub lines: Vec<Choice>,
    odds: Option<(Rect, Option<i32>)>,
    ends: Vec<(Rect, String, bool)>,
    why: Vec<(Vec2, i32, String)>,
    rule: Option<f32>,
    pub go: Rect,
}

/// How a card is set, for each shape of window.
struct Type {
    wide: f32,
    pad: f32,
    /// Choices and reasons side by side.
    cols: usize,
    row: f32,
    bar: f32,
    text: f32,
    why: f32,
    go: f32,
}

/// `more` is how many columns there have to be besides, for it all to fit.
const fn card_type(l: &Layout, more: usize) -> Type {
    match (l.shape, more) {
        (Shape::Wide, 1..) => Type {
            wide: 420.0,
            cols: 1 + more,
            ..card_type(l, 0)
        },
        (Shape::Short, 1..) => Type {
            wide: if more == 1 { 300.0 } else { 390.0 },
            cols: 1 + more,
            ..card_type(l, 0)
        },
        (Shape::Tall, 1..) => Type {
            cols: 1 + more,
            ..card_type(l, 0)
        },
        (Shape::Wide, 0) => Type {
            wide: 268.0,
            pad: 14.0,
            cols: 1,
            row: 38.0,
            bar: 58.0,
            text: 15.0,
            why: 20.0,
            go: 44.0,
        },
        (Shape::Tall, 0) => Type {
            wide: 0.0,
            pad: 12.0,
            cols: 2,
            row: 38.0,
            bar: 48.0,
            text: 15.0,
            why: 19.0,
            go: 46.0,
        },
        (Shape::Short, 0) => Type {
            wide: 226.0,
            pad: 10.0,
            cols: 2,
            row: 34.0,
            bar: 36.0,
            text: 13.0,
            why: 16.0,
            go: 38.0,
        },
    }
}

impl Planning {
    /// Lay the card out, in as few columns as keep it in the picture. Drawing
    /// it and pressing it have to agree.
    pub(super) fn card(&self, k: &Kit) -> Option<Card> {
        let big = self.layout.big;
        let fits = |c: &Card| c.r.y >= big.y && c.r.y + c.r.h <= big.y + big.h;
        let one = self.set(k, 0)?;
        if fits(&one) {
            return Some(one);
        }
        self.set(k, 1).filter(fits).or_else(|| self.set(k, 2))
    }

    #[allow(clippy::too_many_lines)] // Top to bottom, one line of the card at a time.
    fn set(&self, k: &Kit, more: usize) -> Option<Card> {
        let a = self.chosen()?;
        let g = &self.then;
        let planned = act::plan(g, self.who, a);
        let (l, u) = (self.layout, k.u);
        let big = l.big;
        let rows = self.lines();
        let ty = card_type(&l, more);
        let w = if ty.wide > 0.0 {
            ty.wide * u
        } else {
            12.0f32.mul_add(-u, big.w)
        };
        let pad = ty.pad * u;
        let inner = pad.mul_add(-2.0, w);
        let cols = ty.cols as f32;
        let mut y = pad;
        let arrow = 44.0 * u;
        let turn = (self.marks().len() > 1).then(|| {
            let x = 4.0f32.mul_add(-u, w);
            (
                Rect::new(arrow.mul_add(-2.0, x), 0.0, arrow, arrow),
                Rect::new(x - arrow, 0.0, arrow, arrow),
            )
        });
        y += 28.0 * u;
        let mut lines = Vec::new();
        if rows.len() > 1 {
            let each = (cols - 1.0).mul_add(-6.0 * u, inner) / cols;
            for (n, (name, i)) in rows.into_iter().enumerate() {
                let (c, r) = ((n % ty.cols) as f32, (n / ty.cols) as f32);
                let at = Rect::new(
                    c.mul_add(6.0f32.mul_add(u, each), pad),
                    r.mul_add((ty.row + 4.0) * u, y),
                    each,
                    ty.row * u,
                );
                let odds = act::plan(g, self.who, self.acts_of()[i]).odds;
                lines.push(Choice {
                    r: at,
                    name,
                    act: i,
                    odds: odds.map(|o| o.total()),
                });
            }
            y = lines.last().map_or(y, |l| l.r.y + l.r.h) + 8.0 * u;
        }
        let mut odds = None;
        if !matches!(a, Act::Walk(_)) {
            let bar = Rect::new(pad, y, inner, ty.bar * u);
            odds = Some((bar, planned.odds.as_ref().map(Odds::total)));
            y += ty.bar.mul_add(u, 8.0 * u);
        }
        let mut ends = Vec::new();
        let (win, lose) = if let Act::Walk(t) = a {
            let far = g.reach(self.who).cost(t).unwrap_or(0);
            let all = ROLES[self.who].walk;
            let much = if far > all {
                "Wading: one tile is all".to_owned()
            } else {
                format!("{far} of {all} steps")
            };
            (much, String::new())
        } else {
            words::ends(g, self.who, &a)
        };
        for (t, good) in [(win, true), (lose, false)] {
            if t.is_empty() {
                continue;
            }
            let n = k.lines(&t, Face::Bold, ty.text, 20.0f32.mul_add(-u, inner));
            let high = n.len() as f32 * ty.text * 1.3 * u;
            ends.push((Rect::new(pad, y, inner, high), t, good));
            y += 3.0f32.mul_add(u, high);
        }
        let mut why = Vec::new();
        let mut rule = None;
        if let Some(o) = planned.odds.as_ref().filter(|o| !o.why.is_empty()) {
            y += 5.0 * u;
            rule = Some(y);
            y += 6.0 * u;
            let step = ty.why * u;
            let side = if more > 0 || l.shape == Shape::Tall {
                2
            } else {
                1
            };
            for (i, (by, w)) in o.why.iter().enumerate() {
                let (c, r) = ((i % side) as f32, (i / side) as f32);
                why.push((
                    vec2(
                        c.mul_add(inner * 0.5, pad),
                        r.mul_add(step, y) + step * 0.75,
                    ),
                    *by,
                    words::reason(self.who, &a, *w),
                ));
            }
            y += o.why.len().div_ceil(side) as f32 * step;
        }
        y += 6.0 * u;
        let go = Rect::new(pad, y, inner, ty.go * u);
        y += ty.go.mul_add(u, pad);
        let at = match l.shape {
            Shape::Wide => vec2(big.x + 18.0 * u, big.y + 18.0 * u),
            Shape::Tall => vec2(big.x + 6.0 * u, big.y + big.h - y - 6.0 * u),
            Shape::Short => vec2(big.x + 7.0 * u, big.y + 7.0 * u),
        };
        let shift = |r: Rect| Rect::new(r.x + at.x, r.y + at.y, r.w, r.h);
        for c in &mut lines {
            c.r = shift(c.r);
        }
        Some(Card {
            r: Rect::new(at.x, at.y, w, y),
            title: words::target(g, self.who, &a),
            turn: turn.map(|t| (shift(t.0), shift(t.1))),
            lines,
            odds: odds.map(|o| (shift(o.0), o.1)),
            ends: ends.into_iter().map(|e| (shift(e.0), e.1, e.2)).collect(),
            why: why.into_iter().map(|w| (w.0 + at, w.1, w.2)).collect(),
            rule: rule.map(|r| r + at.y),
            go: shift(go),
        })
    }

    pub fn draw(&self, desk: &Desk) {
        let l = self.layout;
        let k = desk.kit(l.u);
        let p = desk.ink;
        draw_rectangle(0.0, 0.0, l.window.x, l.window.y, p.ground);
        if let Some(f) = l.foot {
            draw_rectangle(f.x, f.y, f.w, f.h, p.sea[1]);
        }
        self.header(&k);
        for i in 0..self.team.len() {
            self.person(&k, i);
        }
        self.picture(&k);
        for v in VERBS {
            self.button(&k, v);
        }
        self.corner(&k, l.map, icons::BOAT, "Whole ship", self.whole);
        self.corner(&k, l.undo, icons::UNDO, "Undo", false);
        self.go(&k);
    }

    fn header(&self, k: &Kit) {
        let l = self.layout;
        let (u, p) = (k.u, k.ink);
        let g = &self.game;
        let wide = l.shape == Shape::Wide;
        let (mut x, y, size): (f32, f32, f32) = match l.shape {
            Shape::Wide => (20.0, 28.0, 26.0),
            Shape::Tall => (10.0, 25.0, 18.0),
            Shape::Short => (10.0, 15.0, 15.0),
        };
        x = x.mul_add(u, l.room);
        let y = y * u;
        let round = format!("Round {}", g.round);
        let at = vec2(x, size.mul_add(0.36 * u, y));
        let hot = self.hovers && self.corner_at().contains(self.at);
        let colour = if hot { p.rust } else { p.ink };
        k.text(&round, at, Face::Shout, size, colour, Align::Left);
        x += k.wide(&round, Face::Shout, size) + if wide { 30.0 } else { 12.0 } * u;
        let row = if l.shape == Shape::Short {
            x = 10.0f32.mul_add(u, l.room);
            36.0 * u
        } else {
            y
        };
        for (icon, name, done, all, colour) in [
            (icons::COURSE, "Course", g.course, COURSE, p.hijackers),
            (icons::BEACON, "Beacon", g.beacon, BEACON, p.crew),
        ] {
            let at = vec2(x + 9.0 * u, row);
            k.icon(icon, at, if wide { 20.0 } else { 18.0 }, p.ink, 2.0);
            x += if wide { 27.0 } else { 24.0 } * u;
            if wide {
                let at = vec2(x, row + 5.5 * u);
                k.text(name, at, Face::Bold, 16.0, p.ink, Align::Left);
                x += k.wide(name, Face::Bold, 16.0) + 14.0 * u;
            }
            let r = if wide { 7.5 } else { 6.5 } * u;
            x = gems(vec2(x, row), r, done, all, colour, p, u);
            x += if wide { 26.0 } else { 9.0 } * u;
        }
        if l.shape != Shape::Short {
            self.wet(k, x, y);
        }
    }

    /// The round's number, which is also the way back to the cover.
    #[must_use]
    pub fn corner_at(&self) -> Rect {
        let l = self.layout;
        let (w, h) = match l.shape {
            Shape::Wide => (150.0, 50.0),
            Shape::Tall => (96.0, 46.0),
            Shape::Short => (110.0, 26.0),
        };
        Rect::new(l.room, 0.0, w * l.u, h * l.u)
    }

    /// The rooms with water in them, and only those.
    fn wet(&self, k: &Kit, mut x: f32, y: f32) {
        let (l, u, p) = (self.layout, k.u, k.ink);
        let places = &self.game.places;
        let wide = l.shape == Shape::Wide;
        let wet: Vec<RoomId> = (0..ROOMS.len())
            .filter(|&r| places[r].water > 0 || places[r].breach > 0)
            .collect();
        let end = if wide {
            10.0f32.mul_add(-u, l.map.x)
        } else {
            8.0f32.mul_add(-u, l.window.x)
        };
        let high = if wide { 34.0 } else { 30.0 } * u;
        for (n, &r) in wet.iter().enumerate() {
            let name = ROOMS[r].name;
            let left = wet.len() - n;
            let w = if wide {
                k.wide(name, Face::Bold, 15.0) + 78.0 * u
            } else {
                44.0 * u
            };
            let more = if left > 1 { 34.0 * u } else { 0.0 };
            if x + w + more > end {
                let at = vec2(x + 4.0 * u, y + 5.5 * u);
                let t = format!("+{left}");
                k.text(&t, at, Face::Shout, 14.0, p.sea[1], Align::Left);
                return;
            }
            draw_rectangle(x, high.mul_add(-0.5, y), w, high, p.sea[1]);
            if wide {
                k.icon(icons::WATER, vec2(x + 18.0 * u, y), 18.0, p.crew, 2.0);
                let at = vec2(x + 34.0 * u, y + 5.5 * u);
                k.text(name, at, Face::Bold, 15.0, PAPER, Align::Left);
            }
            let at = vec2(x + w - 38.0 * u, y + 8.0 * u);
            gauge(at, places[r].water, places[r].breach > 0, p, u);
            x += 6.0f32.mul_add(u, w);
        }
    }

    /// A word for how somebody is, if it is not fine.
    fn state_of(&self, id: Id) -> Option<&'static str> {
        let me = &self.game.people[id];
        if me.dead || me.health == Health::Down {
            Some("Down")
        } else if me.side == Side::Crew {
            Some("Gone")
        } else if me.health == Health::Hurt {
            Some("Hurt")
        } else {
            None
        }
    }

    /// Somebody's face and both their panels.
    fn person(&self, k: &Kit, i: usize) {
        let l = self.layout;
        let (u, p) = (k.u, k.ink);
        let id = self.team[i];
        let place = l.people[i];
        let mine = id == self.who;
        let wide = l.shape == Shape::Wide;
        let e = if wide { 4.0 } else { 3.0 };
        let ours = self.game.people[id].side == Side::Hijackers && self.game.up(id);
        let back = if mine { p.hijackers } else { PAPER };
        let state = self.state_of(id);
        let name = ROLES[id].name;
        if !wide {
            k.boxed(place.name, back, e);
        }
        let edge = corners(place.face);
        kit::fill(&edge, p.ink);
        let shape = inset(&edge, e * u);
        kit::fill(&shape, p.ground);
        if let Some(v) = self.faces[i].view.as_ref().filter(|_| ours) {
            show(v, &shape, place.face);
        }
        if wide {
            let r = place.name;
            k.boxed(r, back, e);
            let at = vec2(r.x + r.w * 0.5, r.y + 24.0 * u);
            k.text(name, at, Face::Bold, 15.0, p.ink, Align::Middle);
            if let Some(s) = state {
                draw_rectangle(r.x, place.face.y, r.w, 24.0 * u, p.alarm);
                let at = vec2(r.x + r.w * 0.5, place.face.y + 17.0 * u);
                k.text(s, at, Face::Black, 14.0, PAPER, Align::Middle);
            }
        } else {
            let x = place.face.x + place.face.w + 6.0 * u;
            let y = place.name.y;
            let at = vec2(x, y + 19.0 * u);
            k.text(name, at, Face::Bold, 14.0, p.ink, Align::Left);
            let mut x = x;
            for act in &self.plans[id].acts {
                if ours {
                    let full = act.is_some();
                    let r = Rect::new(x, y + 27.0 * u, 14.0 * u, 11.0 * u);
                    k.boxed(r, if full { p.rust } else { PAPER }, 2.0);
                    x += 17.0 * u;
                }
            }
            if let Some(s) = state {
                let at = vec2(x, y + 38.0 * u);
                k.text(s, at, Face::Black, 12.0, p.alarm, Align::Left);
            }
        }
        if l.all() || mine {
            for b in 0..2 {
                self.panel(k, i, b);
            }
        }
    }

    /// The shape of one of somebody's panels: the gutter between them slants.
    fn slant(&self, i: usize, b: usize) -> Vec<Vec2> {
        let l = self.layout;
        let u = l.u;
        let mut c = corners(l.people[i].acts[b]).to_vec();
        if l.shape != Shape::Short {
            let (lean, gap) = (9.0 * u, 4.0 * u);
            if b == 0 {
                c[1].x += lean - gap;
                c[2].x -= lean + gap;
            } else {
                c[0].x += lean + gap;
                c[3].x -= lean - gap;
            }
        }
        c
    }

    fn panel(&self, k: &Kit, i: usize, b: usize) {
        let (u, p) = (k.u, k.ink);
        let id = self.team[i];
        let r = self.layout.people[i].acts[b];
        let now = id == self.who && b == self.beat;
        let wide = self.layout.shape == Shape::Wide;
        let shape = self.slant(i, b);
        kit::fill(&shape, p.ink);
        let hole = inset(&shape, if wide { 4.0 } else { 3.0 } * u);
        let can = Self::acts(&self.game, id, b);
        let label = |text: &str, odds: Option<i32>| {
            let mut size = if wide { 14.0 } else { 13.0 };
            let chance = odds.map(|o| format!("{o}%"));
            let more = chance
                .as_ref()
                .map_or(0.0, |c| k.wide(c, Face::Shout, size) + 9.0 * u);
            while k.wide(text, Face::Bold, size) > r.w - more - 36.0 * u && size > 9.0 {
                size -= 0.5;
            }
            let w = k.wide(text, Face::Bold, size) + more + 20.0 * u;
            let x = r.x + if b == 1 { 8.0 } else { 2.0 } * u;
            let t = Rect::new(x, r.y + r.h - 37.0 * u, w, 30.0 * u);
            k.boxed(t, if now { p.pick } else { PAPER }, 3.0);
            let y = t.y + 20.0 * u;
            let at = vec2(t.x + 10.0 * u, y);
            k.text(text, at, Face::Bold, size, p.ink, Align::Left);
            if let Some(c) = chance {
                let at = vec2(t.x + t.w - 10.0 * u, y);
                k.text(&c, at, Face::Shout, 13.5, p.ink, Align::Right);
            }
        };
        if let Some(a) = &self.plans[id].acts[b] {
            kit::fill(&hole, p.ground);
            let mini = &self.minis[i][b];
            if let Some(v) = mini.view.as_ref().filter(|_| mini.drawn) {
                show(v, &hole, r);
            }
            let text = words::caption(&self.state(b), id, &a.act);
            label(&text, a.odds.as_ref().map(Odds::total));
        } else if can {
            let c = if now {
                blend(p.ground, p.pick, 0.5)
            } else {
                p.ground
            };
            kit::fill(&hole, c);
            let size = if wide { 44.0 } else { 32.0 };
            let at = r.center() + vec2(0.0, size * 0.36 * u);
            let c = fade(p.ink, if now { 0.9 } else { 0.3 });
            k.text(["1", "2"][b], at, Face::Shout, size, c, Align::Middle);
        } else {
            kit::fill(&hole, blend(p.ground, p.ink, 0.35));
            if self.game.up(id) && self.game.people[id].side == Side::Hijackers {
                label("Off balance", None);
            }
        }
        if self.plans[id].turns.iter().any(|t| t.beat == b) {
            let at = vec2(r.x + r.w - 26.0 * u, r.y + 20.0 * u);
            let s = 13.0 * u;
            k.boxed(Rect::new(at.x - s, at.y - s, s * 2.0, s * 2.0), p.pick, 2.5);
            k.icon(icons::OPEN, at, 16.0, p.ink, 2.2);
        }
    }

    /// The big panel, and everything drawn over it.
    fn picture(&self, k: &Kit) {
        let l = self.layout;
        let p = k.ink;
        let frame = self.frame();
        draw_rectangle(l.big.x, l.big.y, l.big.w, l.big.h, p.ink);
        if let Some(v) = &self.big {
            show(v, &corners(frame), frame);
        }
        let lens = self.lens();
        if self.verb.is_none() {
            if self.whole {
                for (r, at) in self.plates(&lens, false) {
                    self.plate(k, r, at);
                }
            } else {
                for (icon, m, c) in self.goals(p) {
                    self.goal(k, &lens, (icon, m, c));
                }
                self.names(k, &lens);
            }
        }
        for (i, (d, r)) in self.latches(&lens).into_iter().enumerate() {
            let hot = self.hovers && r.contains(self.at);
            let back = if self.turned(d) {
                p.pick
            } else if hot {
                p.ground
            } else {
                PAPER
            };
            k.boxed(r, back, 3.0);
            let icon = if self.then.hatches[d] == Hatch::Open {
                icons::OPEN
            } else {
                icons::LOCK
            };
            k.icon(icon, r.center(), r.w / k.u * 0.62, p.ink, 2.0);
            if let Some((_, name)) = LATCH_KEYS.get(i).filter(|_| self.hovers) {
                let at = r.point() + vec2(5.0, 12.0) * k.u;
                k.text(name, at, Face::Plain, 10.0, p.ink, Align::Left);
            }
        }
        for (s, i) in self.marks() {
            self.mark(k, &lens, s, i);
        }
        if let Some(c) = self.card(k) {
            self.draw_card(k, &c);
        }
    }

    /// Something that could be aimed at.
    fn mark(&self, k: &Kit, lens: &Lens, s: Spot, i: usize) {
        let (u, p) = (k.u, k.ink);
        if matches!(s, Spot::Tile(_)) {
            return;
        }
        let Some(b) = self.bracket(lens, s) else {
            return;
        };
        let on = i == self.choice;
        if let Spot::Room(r) = s {
            if on {
                let m = b.center();
                let r = Rect::new(m.x - 58.0 * u, m.y - 24.0 * u, 116.0 * u, 48.0 * u);
                brackets(r, 4.0 * u, p.pick, p.ink);
            }
            self.plate(k, r, b.center());
            return;
        }
        let c = if on { p.pick } else { PAPER };
        brackets(b, if on { 5.0 } else { 3.0 } * u, c, p.ink);
        let odds = act::plan(&self.then, self.who, self.acts_of()[i]).odds;
        if let Some(o) = odds.filter(|_| !on) {
            let t = format!("{}%", o.total());
            let w = k.wide(&t, Face::Shout, 13.0) + 12.0 * u;
            let r = Rect::new(b.center().x - w * 0.5, b.y - 12.0 * u, w, 22.0 * u);
            k.boxed(r, PAPER, 2.0);
            let at = vec2(r.x + r.w * 0.5, r.y + 15.5 * u);
            k.text(&t, at, Face::Shout, 12.0, p.ink, Align::Middle);
        }
    }

    /// A pin over something somebody wants.
    fn goal(&self, k: &Kit, lens: &Lens, (icon, m, c): (&str, Machine, Color)) {
        let (u, p) = (k.u, k.ink);
        let (at, way) = self.pin(lens, m);
        let hot = self.hovers && at.distance(self.at) < 22.0 * u;
        let c = if hot { p.pick } else { c };
        for (grow, c) in [(3.0, p.ink), (0.0, c)] {
            let r = (15.0 + grow) * u;
            draw_poly(at.x, at.y, 24, r, 0.0, c);
            let side = way.perp() * r * 0.62;
            let foot = at + way * r * 0.7;
            draw_triangle(
                foot + side,
                foot - side,
                at + way * (24.0 + grow * 1.6) * u,
                c,
            );
        }
        k.icon(icon, at, 19.0, p.ink, 2.2);
    }

    /// What everybody in sight is up to.
    fn names(&self, k: &Kit, lens: &Lens) {
        let (u, p) = (k.u, k.ink);
        let here = self.visiting.unwrap_or_else(|| self.then.room_of(self.who));
        let pins = self.goals(p).into_iter().map(|(_, m, _)| {
            let at = self.pin(lens, m).0;
            let r = 20.0 * u;
            Rect::new(at.x - r, at.y - r, r * 2.0, r * 2.3)
        });
        let mut taken: Vec<Rect> = pins.collect();
        for (id, person) in self.game.people.iter().enumerate() {
            let near = self.game.room_of(id) == here
                || self.game.sees(self.then.people[self.who].at, person.at);
            if person.dead || id == self.who || !near {
                continue;
            }
            let head: Vec3 = ground(person.at) + vec3(0.0, 0.0, 2.0);
            let Some(at) = self.put(lens, head) else {
                continue;
            };
            let name = match person.health {
                Health::Down => format!("{}, down", ROLES[id].name),
                Health::Hurt => format!("{}, hurt", ROLES[id].name),
                Health::Fine => ROLES[id].name.to_owned(),
            };
            let sub = self
                .intents
                .iter()
                .find(|i| i.0 == id)
                .filter(|_| person.side == Side::Crew && person.health > Health::Down)
                .map(|i| i.1.clone());
            let under = sub.as_ref().map_or(0.0, |s| k.wide(s, Face::Plain, 12.5));
            let w = k.wide(&name, Face::Black, 13.0).max(under) + 18.0 * u;
            let h = if sub.is_some() { 39.0 } else { 24.0 } * u;
            let mut r = Rect::new(at.x - w * 0.5, at.y - h, w, h);
            while taken.iter().any(|t| t.overlaps(&r)) && r.y > self.frame().y {
                r.y -= 8.0 * u;
            }
            taken.push(r);
            k.boxed(r, PAPER, 2.5);
            let side = scene::side_of(p, person.side);
            draw_rectangle(r.x + 2.5 * u, r.y + 2.5 * u, 4.0 * u, r.h - 5.0 * u, side);
            let x = r.x + 11.0 * u;
            let at = vec2(x, r.y + 16.0 * u);
            k.text(&name, at, Face::Black, 13.0, p.ink, Align::Left);
            if let Some(s) = sub {
                let at = vec2(x, r.y + 31.0 * u);
                k.text(&s, at, Face::Plain, 12.5, p.ink, Align::Left);
            }
        }
    }

    /// A room's name on the map, with whatever is wrong in it.
    fn plate(&self, k: &Kit, r: RoomId, at: Vec2) {
        let (u, p) = (k.u, k.ink);
        let place = &self.then.places[r];
        let small = self.layout.shape != Shape::Wide;
        let size = if small { 11.0 } else { 14.0 };
        let name = if small && r == ENGINE_LOW {
            "Engine"
        } else {
            ROOMS[r].name
        };
        let wet = place.water > 0 || place.breach > 0;
        let more = if wet { 38.0 } else { 0.0 };
        let goal = self.goals(p).into_iter().find(|g| g.1.room() == r);
        let lead = if goal.is_some() { 21.0 } else { 0.0 };
        let w = k.wide(name, Face::Bold, size) + (14.0 + more + lead) * u;
        let h = if small { 22.0 } else { 26.0 } * u;
        let b = Rect::new(w.mul_add(-0.5, at.x), h.mul_add(-0.5, at.y), w, h);
        let (back, fore) = if self.then.omen == Some(r) && !self.then.lured() {
            (p.alarm, PAPER)
        } else if wet {
            (p.sea[1], PAPER)
        } else if place.lamp != Lamp::On {
            (p.ink, PAPER)
        } else {
            (PAPER, p.ink)
        };
        k.boxed(b, back, 2.0);
        if let Some((icon, _, c)) = goal {
            draw_rectangle(b.x + 2.0 * u, b.y + 2.0 * u, 22.0 * u, b.h - 4.0 * u, c);
            k.icon(icon, vec2(b.x + 13.0 * u, at.y), 16.0, p.ink, 2.2);
        }
        let t = vec2(b.x + (7.0 + lead) * u, size.mul_add(0.36 * u, at.y));
        k.text(name, t, Face::Bold, size, fore, Align::Left);
        if wet {
            let at = vec2(b.x + b.w - 37.0 * u, at.y + 7.0 * u);
            gauge(at, place.water, place.breach > 0, p, u);
        }
    }

    fn draw_card(&self, k: &Kit, c: &Card) {
        let (u, p) = (k.u, k.ink);
        let ty = card_type(&self.layout, 0);
        let small = self.layout.shape == Shape::Short;
        let pad = ty.pad * u;
        let inner = pad.mul_add(-2.0, c.r.w);
        k.paper(c.r);
        let room = if c.turn.is_some() {
            82.0f32.mul_add(-u, inner)
        } else {
            inner
        };
        let mut size = if small { 17.0 } else { 21.0 };
        while k.wide(&c.title, Face::Shout, size) > room && size > 10.0 {
            size -= 0.5;
        }
        let at = vec2(c.r.x + pad, c.r.y + pad + 17.0 * u);
        k.text(&c.title, at, Face::Shout, size, p.ink, Align::Left);
        if let Some((back, on)) = c.turn {
            for (r, way) in [(back, 1.0), (on, -1.0)] {
                let m = r.center() + vec2(0.0, 2.0 * u);
                let s = 5.0 * u;
                let tip = [
                    m + vec2(s * way, -s * 1.3),
                    m - vec2(s * way, 0.0),
                    m + vec2(s * way, s * 1.3),
                ];
                kit::stroke(&tip, 3.0 * u, p.ink);
            }
        }
        for x in &c.lines {
            let on = x.act == self.choice;
            let hot = self.hovers && x.r.contains(self.at);
            let back = if on {
                p.pick
            } else if hot {
                p.ground
            } else {
                PAPER
            };
            k.boxed(x.r, back, 2.5);
            let y = x.r.y + x.r.h * 0.5 + 5.0 * u;
            let mut size = if small { 12.0 } else { 14.5 };
            let more = if x.odds.is_some() { 54.0 } else { 18.0 } * u;
            while k.wide(&x.name, Face::Bold, size) > x.r.w - more && size > 8.5 {
                size -= 0.5;
            }
            let at = vec2(x.r.x + 8.0 * u, y);
            k.text(&x.name, at, Face::Bold, size, p.ink, Align::Left);
            if let Some(o) = x.odds {
                let at = vec2(x.r.x + x.r.w - 8.0 * u, y);
                let t = format!("{o}%");
                k.text(&t, at, Face::Black, size.max(11.0), p.ink, Align::Right);
            }
        }
        if let Some((r, total)) = c.odds {
            dial::odds(k, r, total);
        }
        for (r, t, good) in &c.ends {
            let s = 11.0 * u;
            let top = ty.text.mul_add(0.68 * u, r.y) - s * 0.5;
            let b = Rect::new(r.x, top, s, s);
            k.boxed(b, if *good { p.hijackers } else { PAPER }, 2.0);
            let room = Rect::new(r.x + 20.0 * u, r.y, 20.0f32.mul_add(-u, r.w), r.h);
            k.wrapped(t, room, Face::Bold, ty.text, p.ink);
        }
        if let Some(y) = c.rule {
            draw_rectangle(c.r.x + pad, y, inner, 2.5 * u, p.ink);
        }
        let size = if small { 12.0 } else { 13.5 };
        // Two to a line, or one.
        let two = c.why.iter().any(|w| w.0.x > c.r.x + pad + u);
        let most = 38.0f32.mul_add(-u, if two { inner * 0.5 } else { inner });
        for (at, by, why) in &c.why {
            let n = if *by < 0 {
                format!("−{}", -by)
            } else {
                format!("+{by}")
            };
            k.text(&n, *at, Face::Bold, size, p.ink, Align::Left);
            let at = *at + vec2(32.0 * u, 0.0);
            let mut size = size;
            while k.wide(why, Face::Plain, size) > most && size > 9.0 {
                size -= 0.5;
            }
            k.text(why, at, Face::Plain, size, p.ink, Align::Left);
        }
        let hot = self.hovers && c.go.contains(self.at);
        let back = if hot { p.sea[1] } else { p.ink };
        draw_rectangle(c.go.x, c.go.y, c.go.w, c.go.h, back);
        let at = c.go.center() + vec2(0.0, 6.0 * u);
        k.text("Do it", at, Face::Shout, 16.0, PAPER, Align::Middle);
    }

    fn button(&self, k: &Kit, v: Verb) {
        let l = self.layout;
        let (u, p) = (k.u, k.ink);
        let mut r = l.verbs[v as usize];
        let can = !self.options[v as usize].is_empty();
        let on = self.verb == Some(v);
        let ground = if l.foot.is_some() { p.sea[1] } else { p.ground };
        if v == Verb::Order {
            if !can {
                // Its place is kept for it.
                let c = fade(if l.foot.is_some() { PAPER } else { p.ink }, 0.16);
                let shape = corners(r);
                for i in 0..4 {
                    kit::stroke(&[shape[i], shape[(i + 1) % 4]], 2.0 * u, c);
                }
                return;
            }
            let t = (self.order / 0.35).min(1.0);
            r.y += (1.0 - t).powi(3) * 60.0 * u;
        }
        let dim = if can { 1.0 } else { 0.38 };
        let hot = self.hovers && can && r.contains(self.at);
        if on {
            draw_rectangle(r.x, r.y - 8.0 * u, r.w, 10.0 * u, p.hijackers);
        }
        let back = if on {
            p.pick
        } else if hot {
            blend(PAPER, p.pick, 0.35)
        } else {
            PAPER
        };
        let e = if l.shape == Shape::Wide { 4.0 } else { 3.0 } * u;
        draw_rectangle(r.x, r.y, r.w, r.h, blend(ground, p.ink, dim));
        let hole = inset(&corners(r), e);
        kit::fill(&hole, blend(ground, back, dim));
        let (s, text): (f32, f32) = match l.shape {
            Shape::Wide => (21.0, 14.5),
            Shape::Tall => (18.0, 12.0),
            Shape::Short => (15.5, 11.5),
        };
        let s = s * u * if v == Verb::Focus { 0.72 } else { 1.0 };
        let m = vec2(
            r.x + r.w * 0.5,
            text.mul_add(-u, r.h).mul_add(0.5, r.y) - 1.0 * u,
        );
        badge(v, m, s, fade(v.colour(p), dim));
        let lift = if v == Verb::Order { 1.5 * u } else { 0.0 };
        let c = fade(PAPER, dim.max(0.7));
        k.icon(v.icon(), m - vec2(0.0, lift), s / u * 1.25, c, 2.1);
        let at = vec2(r.x + r.w * 0.5, r.y + r.h - 9.0 * u);
        let name = if v == Verb::Breach && self.unseals() {
            "Unseal"
        } else {
            v.name()
        };
        let c = if can { p.ink } else { fade(p.ink, 0.6) };
        k.text(name, at, Face::Bold, text, c, Align::Middle);
        if l.shape == Shape::Wide {
            let at = vec2(r.x + 11.0 * u, r.y + 19.0 * u);
            let n = (v as usize + 1).to_string();
            k.text(&n, at, Face::Bold, 12.0, c, Align::Left);
        }
    }

    /// The whole ship, and undo.
    fn corner(&self, k: &Kit, r: Rect, icon: &str, name: &str, on: bool) {
        let (u, p) = (k.u, k.ink);
        let hot = self.hovers && r.contains(self.at);
        if self.layout.shape == Shape::Wide {
            let c = if hot || on { p.rust } else { p.ink };
            let m = vec2(r.x + 14.0 * u, r.y + r.h * 0.5);
            k.icon(icon, m, 21.0, c, 2.0);
            let at = m + vec2(20.0 * u, 5.5 * u);
            k.text(name, at, Face::Bold, 16.0, c, Align::Left);
        } else {
            k.boxed(r, if on { p.pick } else { PAPER }, 3.0);
            k.icon(icon, r.center(), 24.0, p.ink, 2.0);
        }
    }

    fn go(&self, k: &Kit) {
        let (u, p) = (k.u, k.ink);
        let r = self.layout.play;
        let left = self.empty();
        let hot = self.hovers && r.contains(self.at);
        // Dark until everybody has something to do.
        let dark = left > 0 && !self.sure && !hot;
        let back = if self.sure || hot {
            p.hijackers
        } else if dark {
            p.ink
        } else {
            p.pick
        };
        k.boxed(r, back, 4.0);
        if self.layout.foot.is_some() && dark {
            let shape = corners(r);
            for i in 0..4 {
                kit::stroke(&[shape[i], shape[(i + 1) % 4]], 2.0 * u, PAPER);
            }
        }
        let fore = if dark { PAPER } else { p.ink };
        let m = r.center();
        if self.sure {
            let what = if left == 1 {
                "1 panel empty".to_owned()
            } else {
                format!("{left} panels empty")
            };
            k.text("Play anyway?", m, Face::Shout, 15.0, fore, Align::Middle);
            let at = m + vec2(0.0, 18.0 * u);
            k.text(&what, at, Face::Bold, 13.0, fore, Align::Middle);
            return;
        }
        let size = if self.layout.shape == Shape::Short {
            19.0
        } else {
            23.0
        };
        let w = k.wide("Play it", Face::Shout, size);
        let x = 24.0f32.mul_add(u, w).mul_add(-0.5, m.x);
        let s = 7.0 * u;
        let arrow = [vec2(x, m.y - s), vec2(x + s * 1.6, m.y), vec2(x, m.y + s)];
        kit::fill(&arrow, if dark { p.pick } else { p.ink });
        let at = vec2(x + 24.0 * u, size.mul_add(0.36 * u, m.y));
        k.text("Play it", at, Face::Shout, size, fore, Align::Left);
    }
}

/// The shape behind a button's icon: a circle to move, a diamond for force, a
/// square for machines, a speech bubble for an order.
fn badge(v: Verb, m: Vec2, s: f32, c: Color) {
    let square =
        |w: f32, up: f32, down: f32| corners(Rect::new(m.x - w, m.y - up, w * 2.0, up + down));
    match v {
        Verb::Walk | Verb::Focus => kit::disc(m, s, c),
        Verb::Engage | Verb::Shoot | Verb::Breach => diamond(m, s * 1.22, c),
        Verb::Use | Verb::Mend => kit::fill(&square(s * 0.92, s * 0.92, s * 0.92), c),
        Verb::Order => {
            kit::fill(&square(s, s * 0.85, s * 0.65), c);
            let tail = [
                m + vec2(-s * 0.7, s * 0.6),
                m + vec2(0.0, s * 0.6),
                m + vec2(-s * 0.7, s * 1.15),
            ];
            kit::fill(&tail, c);
        }
    }
}

fn diamond(at: Vec2, r: f32, c: Color) {
    let shape = [
        at - vec2(0.0, r),
        at + vec2(r, 0.0),
        at + vec2(0.0, r),
        at - vec2(r, 0.0),
    ];
    kit::fill(&shape, c);
}

/// Steps of a job, half a diamond to a half step. Where the next thing goes.
fn gems(at: Vec2, r: f32, done: u8, all: u8, c: Color, p: &Palette, u: f32) -> f32 {
    let mut x = at.x + r;
    for i in 0..all / 2 {
        let m = vec2(x, at.y);
        let hole = r - 2.2 * u;
        diamond(m, r, p.ink);
        diamond(m, hole, p.ground);
        let full = done.saturating_sub(i * 2).min(2);
        if full > 0 {
            let side = if full == 2 { hole } else { 0.0 };
            let shape = [
                m - vec2(0.0, hole),
                m + vec2(side, 0.0),
                m + vec2(0.0, hole),
                m - vec2(hole, 0.0),
            ];
            kit::fill(&shape, c);
        }
        x += r.mul_add(2.0, 2.0 * u);
    }
    x - r
}

/// How full a room is: a bar for each level, with the level it is filling to
/// outlined while the hull is open.
pub fn gauge(at: Vec2, halves: u8, open: bool, p: &Palette, u: f32) {
    for i in 0..3u8 {
        let n = f32::from(i);
        let h = (n + 1.0).mul_add(5.0, 2.0) * u;
        let r = Rect::new(n.mul_add(11.0 * u, at.x), at.y - h, 9.0 * u, h);
        let full = halves.saturating_sub(i * 2).min(2);
        draw_rectangle(r.x, r.y, r.w, r.h, fade(PAPER, 0.22));
        let part = r.h * f32::from(full) * 0.5;
        draw_rectangle(r.x, r.y + r.h - part, r.w, part, p.crew);
        if open && halves / 2 == i {
            let c = corners(r);
            for n in 0..4 {
                kit::stroke(&[c[n], c[(n + 1) % 4]], 1.8 * u, PAPER);
            }
        }
    }
}

/// Four corners round something, with an edge of ink.
fn brackets(r: Rect, width: f32, c: Color, ink: Color) {
    let long = (r.w.min(r.h) * 0.3).max(8.0);
    for (w, c) in [(width + 3.0, ink), (width, c)] {
        for (p, x, y) in [
            (vec2(r.x, r.y), 1.0, 1.0),
            (vec2(r.x + r.w, r.y), -1.0, 1.0),
            (vec2(r.x + r.w, r.y + r.h), -1.0, -1.0),
            (vec2(r.x, r.y + r.h), 1.0, -1.0),
        ] {
            let line = [p + vec2(long * x, 0.0), p, p + vec2(0.0, long * y)];
            kit::stroke(&line, w, c);
        }
    }
}
