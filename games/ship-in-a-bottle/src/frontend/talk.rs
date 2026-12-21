//! Between rounds: two faces at most, in a language nobody on the page will
//! explain, for three lines at most.
//!
//! Who says what comes from what has just happened. When nothing much has,
//! or when somebody has died, nobody says anything.

use macroquad::math::{Rect, Vec2, vec2};
use macroquad::shapes::draw_rectangle;
use wnrpg_heist::act::{Act, Outcome};
use wnrpg_heist::deck::ROOMS;
use wnrpg_heist::round::{Kind, Moment};
use wnrpg_heist::{Game, Id, Side};

use super::cast::Look;
use super::desk::{Desk, show};
use super::input::Input;
use super::kit::{self, corners, inset};
use super::layout::{Shape, shape, unit};
use super::printer::View;
use super::scene;
use super::shots::{self, Shot};
use super::sound;

/// Seconds a syllable, and between lines.
const BEAT: f32 = 0.13;
const PAUSE: f32 = 0.75;

const STOP: &str = "ko sisti";
const WHAT: &str = "ma fasnu";
const NO: &str = "mi na denpa";
const HELP: &str = "ko sidju mi";
const WATER: &str = "lo djacu";
const YES: &str = "ui sai";
const SEEN: &str = "mi viska do";

type Line = (Id, &'static str);

/// What there is to say about a round.
#[must_use]
pub fn lines(moments: &[Moment], g: &Game) -> Vec<Line> {
    let solemn = |m: &Moment| {
        matches!(
            m.kind,
            Kind::Died(_) | Kind::Mourned(_) | Kind::Defected(_) | Kind::Ended(_)
        )
    };
    if g.end.is_some() || moments.iter().any(solemn) {
        return Vec::new();
    }
    let last = |f: &dyn Fn(&Kind) -> bool| moments.iter().rev().find(|m| f(&m.kind));
    // Whoever is nearest a room speaks for their side.
    let voice = |side: Side, room: usize| {
        let middle = ROOMS[room].middle();
        (0..g.people.len())
            .filter(|&p| g.people[p].side == side && g.up(p))
            .min_by_key(|&p| g.people[p].at.apart(middle))
    };
    let both = |room: usize, crew: &'static str, us: &'static str| {
        [
            voice(Side::Crew, room).map(|p| (p, crew)),
            voice(Side::Hijackers, room).map(|p| (p, us)),
        ]
    };
    let refused = moments.iter().rev().find_map(|m| match m.kind {
        Kind::Did {
            act: Act::Order(..),
            outcome: Outcome::Refused(p),
        } => Some([m.who.map(|w| (w, STOP)), Some((p, NO))]),
        _ => None,
    });
    let held = (0..g.people.len()).find_map(|p| {
        let by = g.people[p].held?;
        g.up(p).then_some([Some((p, HELP)), Some((by, STOP))])
    });
    let wet = |k: &Kind| matches!(k, Kind::Struck { .. } | Kind::Flooded { level: 2.., .. });
    let done = |k: &Kind| {
        let act = matches!(
            k,
            Kind::Did {
                act: Act::Use(_),
                outcome: Outcome::Done(_)
            }
        );
        act || matches!(k, Kind::BeaconSent)
    };
    #[allow(clippy::option_if_let_else)] // The first that fits, in order.
    let said = if let Some(m) = last(&|k| matches!(k, Kind::Loomed(_))) {
        both(m.room, WHAT, SEEN)
    } else if let Some(pair) = refused.or(held) {
        pair
    } else if let Some(m) = last(&wet) {
        both(m.room, WATER, WHAT)
    } else if let Some(m) = last(&done) {
        let who = m.who.filter(|&w| g.up(w));
        let other = who.map(|w| match g.people[w].side {
            Side::Crew => Side::Hijackers,
            Side::Hijackers => Side::Crew,
        });
        [
            who.map(|w| (w, YES)),
            other.and_then(|s| voice(s, m.room)).map(|p| (p, STOP)),
        ]
    } else {
        [None, None]
    };
    said.into_iter().flatten().filter(|l| g.up(l.0)).collect()
}

/// How somebody looks saying this, and not saying it.
fn mood(text: &str) -> (Look, Look) {
    match text {
        STOP | NO => (Look::Shout, Look::Grit),
        HELP | WATER => (Look::Shout, Look::Wide),
        WHAT => (Look::Talk, Look::Wide),
        YES => (Look::Glad, Look::Calm),
        _ => (Look::Talk, Look::Calm),
    }
}

struct Face {
    who: Id,
    shot: Shot,
    view: Option<View>,
}

pub struct Talk {
    lines: Vec<Line>,
    faces: Vec<Face>,
    side: Vec<Side>,
    t: f32,
    /// How many syllables have been sounded.
    said: usize,
    window: Vec2,
    pub cues: Vec<&'static str>,
}

/// One for every vowel.
fn syllables(line: &str) -> usize {
    line.chars().filter(|c| "aeiou".contains(*c)).count()
}

impl Talk {
    /// Nothing, if there is nothing to say.
    #[must_use]
    pub fn new(moments: &[Moment], g: &Game, desk: &Desk) -> Option<Self> {
        let lines = lines(moments, g);
        if lines.is_empty() {
            return None;
        }
        let faces = lines.iter().enumerate().map(|(i, &(who, _))| {
            // Each looks towards the other.
            let turn = if i == 0 { -24.0 } else { 24.0 };
            let mut shot = shots::portrait(g, who, desk.head(who), turn, 0.8);
            shot.flat = true;
            Face {
                who,
                shot,
                view: None,
            }
        });
        Some(Self {
            faces: faces.collect(),
            side: g.people.iter().map(|p| p.side).collect(),
            lines,
            t: -0.35,
            said: 0,
            window: Vec2::ZERO,
            cues: Vec::new(),
        })
    }

    /// Which line it is, and how far into it.
    fn now(&self) -> (usize, f32) {
        let mut t = self.t;
        for (i, l) in self.lines.iter().enumerate() {
            let all = (syllables(l.1) as f32).mul_add(BEAT, PAUSE);
            if t < all {
                return (i, t);
            }
            t -= all;
        }
        (self.lines.len(), t)
    }

    /// True once it is over.
    pub fn update(&mut self, desk: &Desk, input: &Input, window: Vec2, dt: f32) -> bool {
        self.cues.clear();
        self.window = window;
        self.t += dt;
        let (line, into) = self.now();
        if let Some(&(who, text)) = self.lines.get(line).filter(|_| into >= 0.0) {
            let before: usize = self.lines[..line].iter().map(|l| syllables(l.1)).sum();
            let here = ((into / BEAT) as usize + 1).min(syllables(text));
            if self.said < before + here {
                self.said = before + here;
                // Up and down, and down at the end.
                let pitch = if here == syllables(text) {
                    0
                } else {
                    1 + (here * 7 + who) % 2
                };
                self.cues.push(sound::pip(who, pitch));
            }
        }
        let t = if desk.still { 0.0 } else { self.t.max(0.0) };
        for i in 0..self.faces.len() {
            let mine = self.lines.get(line).filter(|_| line == i && into >= 0.0);
            let look = self.look(i, mine.map(|l| l.1), into, t);
            self.faces[i].shot.look(look);
            let size = self.place(i).size();
            let f = &mut self.faces[i];
            desk.fit(&mut f.view, size);
            if let Some(v) = &mut f.view {
                desk.expose(v, &f.shot, t);
            }
        }
        input.any() || line >= self.lines.len()
    }

    /// The face to go with what is being said, or with hearing it.
    fn look(&self, i: usize, saying: Option<&str>, into: f32, t: f32) -> Look {
        let mood = mood(self.lines[i].1);
        let Some(text) = saying else {
            // They blink, not together.
            let blink = (t + i as f32 * 1.3) % 2.6 > 2.45;
            return if blink { Look::Shut } else { mood.1 };
        };
        let beat = into / BEAT;
        // Open on the beat and shut off it, until they have finished.
        if beat < syllables(text) as f32 && beat.fract() < 0.6 {
            mood.0
        } else {
            mood.1
        }
    }

    fn place(&self, i: usize) -> Rect {
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        let (e, g) = (14.0 * u, 10.0 * u);
        let inner = vec2(e.mul_add(-2.0, w), e.mul_add(-2.0, h));
        let f = i as f32;
        if self.faces.len() == 1 {
            Rect::new(e, e, inner.x, inner.y)
        } else if shape(w, h) == Shape::Tall {
            let lean = 12.0 * u;
            let high = (inner.y - g) * 0.5 + lean;
            Rect::new(e, (inner.y - high).mul_add(f, e), inner.x, high)
        } else {
            let wide = h.mul_add(0.07, (inner.x - g) * 0.5);
            Rect::new((inner.x - wide).mul_add(f, e), e, wide, inner.y)
        }
    }

    pub fn draw(&self, desk: &Desk) {
        let (w, h) = (self.window.x, self.window.y);
        let k = desk.kit(unit(w, h));
        let (u, p) = (k.u, desk.ink);
        draw_rectangle(0.0, 0.0, w, h, p.ground);
        let tall = shape(w, h) == Shape::Tall;
        for (i, f) in self.faces.iter().enumerate() {
            let mut r = self.place(i);
            if !desk.still {
                let t = ((i as f32).mul_add(-0.07, self.t + 0.35) / 0.3).clamp(0.0, 1.0);
                r.x += (1.0 - t).powi(3) * w * if i == 0 { -1.0 } else { 1.0 };
            }
            let mut q = corners(r);
            if self.faces.len() > 1 {
                let lean = if tall { 24.0 * u } else { h * 0.14 };
                match (i, tall) {
                    (0, false) => q[2].x -= lean,
                    (_, false) => q[0].x += lean,
                    (0, true) => q[2].y -= lean,
                    (_, true) => q[0].y += lean,
                }
            }
            kit::fill(&q, scene::side_of(p, self.side[f.who]));
            let q = inset(&q, 5.0 * u);
            kit::fill(&q, p.ink);
            if let Some(v) = &f.view {
                show(v, &inset(&q, 4.0 * u), r);
            }
        }
        let (line, into) = self.now();
        let Some(&(_, text)) = self.lines.get(line).filter(|_| into >= 0.0) else {
            return;
        };
        let r = self.place(line);
        // Runes grow with their size, so one step back is enough.
        let size = if tall { 19.0 } else { 28.0 };
        let size = size * (r.w * 0.7 / k.runes_wide(text, size)).min(1.0);
        let pop = if desk.still {
            1.0
        } else {
            (-into * 16.0).exp().mul_add(-0.35, 1.0)
        };
        let all = k.runes_wide(text, size);
        let half = vec2(size.mul_add(1.1 * u, all * 0.5), size * 1.5 * u) * pop;
        // Clear of the slant, and of their chin.
        let x = if tall || self.faces.len() == 1 {
            r.x + r.w * 0.5
        } else if line == 0 {
            r.x + r.w * 0.44
        } else {
            r.x + r.w * 0.56
        };
        let at = vec2(x, r.h.mul_add(if tall { 0.8 } else { 0.84 }, r.y));
        let tip = at + vec2(half.x * if line == 0 { 0.3 } else { -0.3 }, half.y * -1.8);
        kit::balloon(&k, at, half, tip);
        // As much of it as has been said.
        let letters = text.chars().count();
        let share = into / (syllables(text) as f32 * BEAT);
        let shown = ((share * letters as f32).ceil() as usize).clamp(1, letters);
        let part: String = text.chars().take(shown).collect();
        let x = all.mul_add(-0.5, at.x) + k.runes_wide(&part, size) * 0.5;
        k.runes(&part, vec2(x, at.y), size, p.ink, size * 0.13, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wnrpg_heist::{Round, bot};

    #[test]
    fn two_faces_at_most_and_nothing_said_over_the_dead() {
        let mut spoken = 0;
        for seed in 0..20 {
            let mut g = Game::new(seed);
            while g.end.is_none() && g.round < 20 {
                let plans = bot::everybody(&g, bot::plan(&g));
                let mut r = Round::new(g, plans);
                r.run();
                while let Some(ask) = r.ask().cloned() {
                    let way = bot::answer(&r, &ask);
                    r.choose(way);
                    r.run();
                }
                let said = lines(&r.moments, &r.game);
                assert!(said.len() <= 2);
                if r.moments.iter().any(|m| matches!(m.kind, Kind::Died(_))) {
                    assert_eq!(said, [], "somebody died");
                }
                spoken += usize::from(!said.is_empty());
                g = r.game;
            }
        }
        assert!(spoken > 20, "they never talk: {spoken}");
    }
}
