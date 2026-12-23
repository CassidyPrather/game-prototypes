//! A round, drawn as a page: one panel at a time, left to right and down.
//!
//! The rules hand over a list of moments, and say what each is worth. The
//! dull ones are merged or left out, the rest are laid out in rows, and each
//! lands, plays and holds still before the next one starts. How much room it
//! gets, how hard it lands, how loud it is and whether anybody shouts about
//! it all follow from what it is worth. When something goes wrong for a hijacker the
//! page stops on that panel and asks how it goes.

use macroquad::color::{Color, WHITE};
use macroquad::input::KeyCode;
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::shapes::draw_rectangle;
use wnrpg_heist::act::{Act, Mend, Outcome};
use wnrpg_heist::game::PEOPLE;
use wnrpg_heist::round::{Ask, Choice, Kind, Moment, Roll, Stop, Trouble, Way};
use wnrpg_heist::stakes::{Size, Stakes, stakes};
use wnrpg_heist::words::{self, Quote};
use wnrpg_heist::{Game, Id, Round, Side, bot};

use super::cry::{self, Tone};

use super::desk::Desk;
use super::dial;
use super::input::Input;
use super::kit::{self, Align, Face, Kit, fade, inset};
use super::layout::{Shape, shape, unit};
use super::letters;
use super::palette::{PAPER, Palette};
use super::printer::LURE;
use super::printer::View;
use super::scene;
use super::shots::{self, Bang, Heights, Shot};
use super::sound::{self, Cue};

/// A page never has more than this many.
const PANELS: usize = 8;

/// How long after a panel starts in before what is in it starts to move.
/// The more there is riding on it, the longer everybody holds their breath.
const fn wait(m: &Moment, size: Size) -> f32 {
    match (size, m.roll.is_some()) {
        (Size::Aside, _) => 0.12,
        (Size::Plain, _) | (_, false) => 0.3,
        (Size::Big, true) => 0.55,
        (Size::Splash, true) => 0.95,
    }
}

/// How a panel comes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entrance {
    Slam,
    Slide,
    Drop,
    Tilt,
    /// It is just there, like the panel before it.
    Appear,
}

/// Where something is put: turned about a middle, grown, and moved.
#[derive(Clone, Copy, Debug)]
struct Pose {
    about: Vec2,
    by: Vec2,
    turn: f32,
    grow: f32,
}

impl Pose {
    fn put(&self, p: Vec2) -> Vec2 {
        let d = (p - self.about) * self.grow;
        self.about + self.by + Vec2::from_angle(self.turn).rotate(d)
    }

    fn back(&self, p: Vec2) -> Vec2 {
        let d = p - self.about - self.by;
        self.about + Vec2::from_angle(-self.turn).rotate(d) / self.grow
    }
}

struct Panel {
    shot: Shot,
    view: Option<View>,
    /// Its corners, on the page.
    quad: Vec<Vec2>,
    entrance: Entrance,
    /// Which way it leans once it has landed, in radians.
    lean: f32,
    /// Seconds since it started in.
    age: f32,
    /// How long everybody in it waits before doing anything.
    wait: f32,
    stakes: Stakes,
    roll: Option<Roll>,
    side: Side,
    /// Something lettered over it.
    words: Option<Words>,
    said: Option<Said>,
    sound: Option<&'static str>,
    sounded: bool,
    /// The page stops here.
    asks: bool,
}

/// Words over a panel, and where there is room for them: 0 to 1 across the
/// panel, and down.
struct Words {
    text: String,
    room: Rect,
    tone: Tone,
}

/// Somebody saying something.
struct Said {
    quote: Quote,
    /// Whether the balloon is on the left.
    left: bool,
    /// Whose mouth it is coming out of, in the panel.
    mouth: Option<Vec2>,
}

impl Panel {
    /// The box round it.
    fn frame(&self) -> Rect {
        let low = self.quad.iter().copied().fold(self.quad[0], Vec2::min);
        let high = self.quad.iter().copied().fold(self.quad[0], Vec2::max);
        Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
    }

    /// Seconds into its shot.
    fn time(&self) -> f32 {
        (self.age - self.wait).clamp(0.0, self.shot.key + 0.8)
    }

    /// When the next one can start.
    fn landed(&self) -> f32 {
        let end = self.wait + self.shot.key;
        match self.stakes.size {
            Size::Aside => (end + 0.1).clamp(0.6, 1.4),
            Size::Plain => (end + 0.3).clamp(1.1, 2.6),
            Size::Big => (end + 0.65).clamp(1.6, 3.2),
            Size::Splash => (end + 1.1).clamp(2.3, 4.2),
        }
    }

    /// How hard it hits, if it hits anything.
    const fn force(&self) -> f32 {
        if !self.shot.kick {
            return 0.0;
        }
        match self.stakes.size {
            Size::Aside => 0.0,
            Size::Plain => 0.45,
            Size::Big => 1.0,
            Size::Splash => 1.8,
        }
    }

    const fn loud(&self) -> f32 {
        match self.stakes.size {
            Size::Aside => 0.3,
            Size::Plain => 0.55,
            Size::Big => 0.8,
            Size::Splash => 1.0,
        }
    }

    /// Whether its words are part of the drawing, instead of a caption.
    fn cries(&self) -> bool {
        self.stakes.size >= Size::Big
    }
}

/// Room left on the end of a row.
#[derive(Clone, Copy, Debug)]
struct Open {
    /// Its left edge, at the top and at the bottom.
    left: (f32, f32),
    y: f32,
    high: f32,
}

struct Asking {
    ask: Ask,
    panel: usize,
    since: f32,
    /// Which way has the keyboard's eye.
    choice: usize,
    /// How far it has come forward, 0 to 1.
    out: f32,
}

pub struct Page {
    round: Round,
    panels: Vec<Panel>,
    /// How many of the round's moments have been laid out.
    used: usize,
    /// How many panels have started in.
    shown: usize,
    asking: Option<Asking>,
    /// The panel that was last asked about, going back to its place.
    settling: Option<(usize, f32)>,
    window: Vec2,
    /// The bottom of what is laid out.
    foot: f32,
    open: Option<Open>,
    scroll: f32,
    /// Seconds since the last panel landed.
    over: f32,
    bangs: usize,
    heights: Heights,
    pub auto: bool,
    at: Vec2,
    hovers: bool,
    turn: usize,
    /// Sounds this frame.
    pub cues: Vec<Cue>,
}

/// What a moment is worth showing, against the others.
fn worth(m: &Moment, later: &[Moment]) -> i32 {
    let again = |who: Id| {
        later.iter().any(|l| {
            l.who == Some(who)
                && matches!(
                    l.kind,
                    Kind::Did { .. } | Kind::Interrupted { .. } | Kind::Walked { .. }
                )
        })
    };
    let ours = m
        .who
        .is_some_and(|w| m.before.people[w].side == Side::Hijackers);
    let who = m.who.unwrap_or(0);
    match &m.kind {
        Kind::Walked {
            stopped: Some(Stop::Ambushed(_)),
            ..
        }
        | Kind::Loomed(_) => 8,
        // Where somebody went is in their next panel, if they have one.
        Kind::Walked { path, .. } if path.is_empty() || again(who) => 0,
        Kind::Walked { .. } => {
            if ours {
                4
            } else {
                1
            }
        }
        Kind::Did { act, outcome } => match (act, outcome) {
            (Act::Busy | Act::Focus, _) => i32::from(ours && !again(who)) * 2,
            (_, Outcome::Killed(_) | Outcome::StrayKilled(_)) => 10,
            _ if ours => 7,
            (Act::Engage(_) | Act::Shoot(_), _) => 7,
            (Act::Use(_), _) => 5,
            _ => 3,
        },
        Kind::Interrupted { .. }
        | Kind::Chose { .. }
        | Kind::Struck { .. }
        | Kind::Bitten
        | Kind::BeaconSent => 9,
        Kind::Staggered(_) => {
            if ours {
                6
            } else {
                3
            }
        }
        Kind::Turned { .. } => 1,
        Kind::Flooded { level, .. } => {
            if *level >= 2 {
                3
            } else {
                2
            }
        }
        Kind::Swept(_) => 6,
        Kind::Died(_) => 11,
        Kind::Mourned(_) => 10,
        Kind::Defected(_) => 12,
        Kind::Ended(_) => 0,
    }
}

/// How wide a panel wants to be, against the others in its row.
const fn weight(size: Size) -> f32 {
    match size {
        Size::Aside => 0.8,
        Size::Plain => 1.25,
        Size::Big => 1.9,
        Size::Splash => 3.0,
    }
}

/// How tall a row with one of these in it wants to be, against the others.
const fn height(size: Size) -> f32 {
    match size {
        Size::Aside => 0.7,
        Size::Plain => 1.0,
        Size::Big => 1.2,
        Size::Splash => 1.65,
    }
}

const fn entrance(k: &Kind, s: Stakes) -> Entrance {
    if matches!(k, Kind::Interrupted { .. }) {
        return Entrance::Tilt;
    }
    match s.size {
        Size::Aside => Entrance::Appear,
        _ if matches!(k, Kind::Defected(_)) => Entrance::Slide,
        _ if matches!(k, Kind::Died(_) | Kind::Mourned(_)) => Entrance::Appear,
        Size::Plain if s.good => Entrance::Slide,
        Size::Plain => Entrance::Tilt,
        Size::Big | Size::Splash => match k {
            Kind::Loomed(_) | Kind::Flooded { .. } | Kind::BeaconSent => Entrance::Drop,
            _ => Entrance::Slam,
        },
    }
}

/// Whose moment it was.
fn tone(m: &Moment, s: Stakes) -> Tone {
    let ours = m
        .who
        .is_some_and(|w| m.before.people[w].side == Side::Hijackers);
    if s.good {
        return Tone::Ours;
    }
    match &m.kind {
        Kind::Did { outcome, .. } => match outcome {
            Outcome::Caught(_) | Outcome::Slipped(_) => Tone::Theirs,
            _ if ours => Tone::Trouble,
            _ => Tone::Theirs,
        },
        Kind::Walked { .. } | Kind::BeaconSent => Tone::Theirs,
        _ => Tone::Trouble,
    }
}

/// The one sound a panel makes, on its key pose.
const fn heard(k: &Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Walked {
            stopped: Some(Stop::Ambushed(_)),
            ..
        }
        | Kind::Interrupted {
            trouble: Trouble::Grabbed(_),
            ..
        }
        | Kind::Chose {
            choice: Choice::BreakFree | Choice::CallFriend(_),
            ..
        } => "grab",
        Kind::Walked { .. } | Kind::Chose { .. } => "steps",
        Kind::Turned { .. } => "latch",
        Kind::Interrupted { .. } | Kind::Staggered(_) | Kind::Swept(_) => "stumble",
        Kind::Flooded { .. } => "water",
        Kind::Loomed(_) => "groan",
        Kind::Struck { .. } | Kind::Bitten => "strike",
        Kind::BeaconSent => "beacon",
        Kind::Did { act, outcome } => match (act, outcome) {
            (_, Outcome::Dark(_)) => "glass",
            (Act::Engage(_), Outcome::Waiting(_)) => return None,
            (Act::Engage(_), _) => "grab",
            (Act::Shoot(_), _) => "shot",
            (Act::Breach(_), _) => "breach",
            (Act::Use(_), _) => "keys",
            (Act::Mend(Mend::Person(_)), _) => "cloth",
            (Act::Mend(_), _) => "wrench",
            _ => return None,
        },
        // When somebody dies there is nothing to hear.
        Kind::Died(_) | Kind::Mourned(_) | Kind::Defected(_) | Kind::Ended(_) => return None,
    })
}

/// A box with its middle here.
fn around(at: Vec2, size: Vec2) -> Rect {
    Rect::new(at.x - size.x * 0.5, at.y - size.y * 0.5, size.x, size.y)
}

/// A box this big, all of it in a panel that goes from 0 to 1: at 0 it is
/// against one edge, and at 1 against the other.
fn boxed(at: Vec2, size: Vec2) -> Rect {
    let p = at * (Vec2::ONE - size);
    Rect::new(p.x, p.y, size.x, size.y)
}

/// What it sounds like, in runes.
const fn bang(k: &Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Struck { .. } => "brum",
        Kind::Bitten => "kram",
        Kind::Did { act, outcome } => match (act, outcome) {
            (_, Outcome::Dark(_) | Outcome::Wrecked(_) | Outcome::StrayWreck(_)) => "krac",
            (Act::Engage(_), Outcome::Pinned(_) | Outcome::Beaten(_) | Outcome::Caught(_)) => "dap",
            (Act::Shoot(_), _) => "fiuk",
            (Act::Breach(_), _) => "bang",
            _ => return None,
        },
        _ => return None,
    })
}

impl Page {
    #[must_use]
    pub fn new(mut round: Round, auto: bool) -> Self {
        round.run();
        Self {
            round,
            panels: Vec::new(),
            used: 0,
            shown: 0,
            asking: None,
            settling: None,
            window: Vec2::ZERO,
            foot: 0.0,
            open: None,
            scroll: 0.0,
            over: 0.0,
            bangs: 0,
            heights: [1.75; PEOPLE],
            auto,
            at: vec2(-1.0, -1.0),
            hovers: false,
            turn: 0,
            cues: Vec::new(),
        }
    }

    /// The ship after it all.
    #[must_use]
    pub const fn after(&self) -> &Game {
        &self.round.game
    }

    /// What happened, for whoever talks about it afterwards.
    #[must_use]
    pub fn moments(&self) -> &[Moment] {
        &self.round.moments
    }

    /// The ship as the panel that is playing has it.
    #[must_use]
    pub fn seen(&self) -> &Game {
        let p = self.shown.checked_sub(1).and_then(|i| self.panels.get(i));
        p.map_or(&self.round.game, |p| p.shot.ship(p.time()))
    }

    /// Whether something is about to hit something: the quiet before it.
    #[must_use]
    pub fn hush(&self) -> bool {
        let p = self.shown.checked_sub(1).and_then(|i| self.panels.get(i));
        p.is_some_and(|p| {
            let left = p.wait + p.shot.turn - p.age;
            let long = if p.stakes.size == Size::Splash {
                0.3
            } else {
                0.12
            };
            p.cries() && p.shot.kick && (0.0..long).contains(&left)
        })
    }

    /// Lay out everything that has happened since the last time.
    #[allow(clippy::too_many_lines)] // Choosing, then rows, then heights.
    fn lay(&mut self) {
        let all = &self.round.moments;
        let new: Vec<usize> = (self.used..all.len()).collect();
        self.used = all.len();
        let asks = self.round.ask().is_some();
        let mut picked: Vec<(i32, usize)> = new
            .iter()
            .map(|&i| (worth(&all[i], &all[i + 1..]), i))
            .filter(|w| w.0 > 1)
            .collect();
        // Once is enough for rising water: the deepest of it.
        let depth = |i: usize| match all[i].kind {
            Kind::Flooded { level, .. } => Some(level),
            _ => None,
        };
        let deepest = picked
            .iter()
            .filter_map(|w| Some((depth(w.1)?, w.1)))
            .max_by_key(|d| d.0);
        picked.retain(|w| depth(w.1).is_none() || deepest.is_some_and(|d| d.1 == w.1));
        // Leave room for what is still to come.
        let spare = if asks { 3 } else { 0 };
        let room = PANELS.saturating_sub(self.panels.len() + spare).max(2);
        while picked.len() > room {
            let least = (0..picked.len())
                .min_by_key(|&i| (picked[i].0, usize::MAX - i))
                .unwrap_or(0);
            picked.remove(least);
        }
        if picked.is_empty() && self.panels.is_empty() && !asks {
            // Nothing much happened; the ship is still there.
            picked.extend(new.last().map(|&i| (0, i)));
        }
        let chosen: Vec<Moment> = picked.into_iter().map(|p| all[p.1].clone()).collect();
        if chosen.is_empty() {
            return;
        }
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        let tall = shape(w, h) == Shape::Tall;
        let (edge, gap) = if tall {
            (10.0 * u, 7.0 * u)
        } else {
            (18.0 * u, 10.0 * u)
        };
        let most = if tall { 2.2 } else { 4.6 };
        let sizes: Vec<Size> = chosen.iter().map(|m| stakes(m).size).collect();
        let weights: Vec<f32> = sizes.iter().map(|&s| weight(s).min(most)).collect();
        let edges = (edge, w - edge);
        // The last row may have been left with room on the end of it.
        let mut from = 0;
        if let Some(o) = self.open.take() {
            let room = (edges.1 - o.left.0.max(o.left.1)) / (edges.1 - edges.0) * most;
            from = if weights.len() > 1 && weights[0] + weights[1] <= room * 1.1 {
                2
            } else {
                1
            };
            let end = (edges.1, edges.1);
            self.row(&chosen[..from], (o.left, end), (o.y, o.high));
        }
        let rows = rows(&sizes[from..], most);
        let top = if self.panels.is_empty() {
            edge
        } else {
            self.foot + gap
        };
        let tallest = |row: &std::ops::Range<usize>| {
            let all = sizes[from..][row.clone()].iter();
            all.map(|&s| height(s)).fold(0.7, f32::max)
        };
        let n = rows.len() as f32;
        let all: f32 = rows.iter().map(tallest).sum();
        let even = gap.mul_add(-(n - 1.0), h - top - edge) / all;
        let usual = if tall {
            if asks { 0.0 } else { even }.clamp(168.0 * u, 230.0 * u)
        } else if asks {
            h * 0.4
        } else {
            even.clamp(h * 0.3, h * 0.46)
        };
        let mut y = top;
        let count = rows.len();
        for (n, row) in rows.into_iter().enumerate() {
            if row.is_empty() {
                continue;
            }
            let grow = tallest(&row);
            let row = row.start + from..row.end + from;
            let high = match chosen[row.start].kind {
                Kind::Defected(_) if tall => h * 0.6,
                Kind::Defected(_) => edge.mul_add(-2.0, h),
                _ => (usual * grow).min(edge.mul_add(-2.0, h)),
            };
            let total: f32 = cells(&sizes[row.clone()]).iter().map(|c| c.1).sum();
            // A row that stops to ask only takes what it needs, and what
            // comes of it goes on the end.
            let part = (total / (most * 0.63)).min(1.0);
            let end = if asks && !tall && n + 1 == count && part < 0.8 {
                let x = (edges.1 - edges.0).mul_add(part, edge);
                let s = (high * 0.09).min(26.0 * u);
                self.open = Some(Open {
                    left: (x - s + gap * 0.5, x + s + gap * 0.5),
                    y,
                    high,
                });
                (x - s - gap * 0.5, x + s - gap * 0.5)
            } else {
                (edges.1, edges.1)
            };
            self.row(&chosen[row], ((edge, edge), end), (y, high));
            y += high + gap;
            self.foot = y - gap;
        }
    }

    /// Lay out one row, between two edges that may slant: each is where it
    /// is at the top, and at the bottom.
    fn row(
        &mut self,
        all: &[Moment],
        (start, end): ((f32, f32), (f32, f32)),
        (y, high): (f32, f32),
    ) {
        let u = unit(self.window.x, self.window.y);
        let tall = shape(self.window.x, self.window.y) == Shape::Tall;
        let gap = if tall { 7.0 } else { 10.0 } * u;
        let sizes: Vec<Size> = all.iter().map(|m| stakes(m).size).collect();
        let cells = cells(&sizes);
        let total: f32 = cells.iter().map(|c| c.1).sum();
        let before = self.panels.len();
        let (from, to) = (f32::midpoint(start.0, start.1), f32::midpoint(end.0, end.1));
        let mut left = start;
        let mut sum = 0.0;
        let last = cells.len() - 1;
        for (i, (cell, wide)) in cells.into_iter().enumerate() {
            sum += wide;
            // The gutters slant, one way and then the other.
            let way = if (i + before) % 2 == 0 { -1.0 } else { 1.0 };
            let s = way * (high * 0.09).min(26.0 * u);
            let x = (to - from).mul_add(sum / total, from);
            let right = if i == last {
                end
            } else {
                (x + s - gap * 0.5, x - s - gap * 0.5)
            };
            // Small things one above another, beside something that matters.
            let n = cell.len() as f32;
            let each = gap.mul_add(-(n - 1.0), high) / n;
            for (j, at) in cell.enumerate() {
                let top = (each + gap) * j as f32;
                let along = |e: (f32, f32), t: f32| (e.1 - e.0).mul_add(t / high, e.0);
                let quad = vec![
                    vec2(along(left, top), y + top),
                    vec2(along(right, top), y + top),
                    vec2(along(right, top + each), y + top + each),
                    vec2(along(left, top + each), y + top + each),
                ];
                let panel = self.panel(&all[at], quad, before + at);
                self.panels.push(panel);
            }
            left = (right.0 + gap, right.1 + gap);
        }
    }

    #[allow(clippy::too_many_lines)] // Everything that goes in it, one at a time.
    fn panel(&mut self, m: &Moment, quad: Vec<Vec2>, n: usize) -> Panel {
        let low = quad.iter().copied().fold(quad[0], Vec2::min);
        let high = quad.iter().copied().fold(quad[0], Vec2::max);
        let aspect = (high.x - low.x) / (high.y - low.y);
        let interrupted = matches!(m.kind, Kind::Interrupted { .. });
        let mut shot = shots::shot(m, &self.heights, aspect, n);
        let lean = match m.kind {
            Kind::Interrupted { .. } => -0.035,
            Kind::Staggered(_) => 0.02,
            _ => 0.0,
        };
        let u = unit(self.window.x, self.window.y);
        let worth = stakes(m);
        // One or two to a page, or they stop being loud.
        let room = match worth.size {
            Size::Aside => 0,
            Size::Plain => 1,
            Size::Big | Size::Splash => 2,
        };
        let noisy = bang(&m.kind).filter(|_| self.bangs < room);
        self.bangs += usize::from(noisy.is_some());
        let side = m.who.map_or(Side::Crew, |w| m.before.people[w].side);
        // Words and noises go where nobody's face is.
        let people = shot.people(&self.heights, aspect);
        let mut taken: Vec<(Rect, f32)> = Vec::new();
        for (head, body) in &people {
            taken.extend([(*head, 3.0), (*body, 0.7)]);
        }
        // Nor over what it came for, where there is hardly room for both.
        let bait = shot.camera.lens(aspect).project(LURE);
        if let Some(at) = bait.filter(|_| shot.jaws && aspect < 2.0) {
            taken.push((around(at, vec2(0.4 / aspect, 0.45)), 2.0));
        }
        let mut free = |size: Vec2, spots: &[Vec2]| -> Vec2 {
            let cost = |s: &Vec2| {
                let r = boxed(*s, size);
                let over = |t: &(Rect, f32)| t.0.intersect(r).map_or(0.0, |o| o.w * o.h * t.1);
                taken.iter().map(over).sum::<f32>()
            };
            let best = spots
                .iter()
                .copied()
                .min_by(|a, b| cost(a).total_cmp(&cost(b)));
            let best = best.unwrap_or(vec2(0.5, 0.5));
            taken.push((boxed(best, size), 4.0));
            best
        };
        // As wide as they are for the shape of the panel.
        let across = |w: f32| (w / aspect).min(0.9);
        let px = high - low;
        if m.roll.is_some() {
            free(
                dial::room(worth.size) * u * small(px.y, u) / px,
                &[vec2(0.0, 0.0)],
            );
        }
        let quote = words::quote(m).filter(|_| !people.is_empty());
        let said = quote.map(|quote| {
            let em = balloon_size(px.y, u);
            let long = letters::wide(quote.runes) * em * 0.075;
            let long = long.max(quote.means.chars().count() as f32 * em * 0.62) + em * 1.8;
            let room = (vec2(long, em * 4.3) * u / px).min(vec2(0.9, 0.6));
            let at = free(room, &[vec2(0.06, 0.1), vec2(0.94, 0.1)]);
            let mouth = shot.cast().iter().position(|&w| w == quote.who);
            let mouth = mouth.and_then(|i| people.get(i)).map(|p| p.0.center());
            Said {
                quote,
                left: at.x < 0.5,
                mouth,
            }
        });
        let words = words::callout(m).map(|text| {
            let long = text.chars().count() as f32;
            let (big, spots): (Vec2, &[Vec2]) = match worth.size {
                Size::Aside | Size::Plain => (
                    vec2(across(long.mul_add(0.04, 0.06)), 0.16),
                    &[vec2(0.0, 1.0), vec2(1.0, 1.0)],
                ),
                Size::Big => (
                    vec2(across(1.15).min(0.72), 0.33),
                    &[vec2(0.98, 0.98), vec2(0.02, 0.98), vec2(0.98, 0.02)],
                ),
                Size::Splash => (
                    vec2(across(1.5).min(0.6), 0.44),
                    &[vec2(1.0, 1.0), vec2(0.0, 1.0), vec2(1.0, 0.0)],
                ),
            };
            let at = free(big, spots);
            Words {
                text,
                room: boxed(at, big),
                tone: tone(m, worth),
            }
        });
        if let Some(text) = noisy {
            // Behind everybody, so it can be as big as it is loud.
            let long = letters::wide(text) / letters::DEEP * 1.25;
            let high = (0.62 * aspect / long).min(0.42);
            let room = vec2(high * long / aspect, high * 1.5);
            let at = free(
                room,
                &[
                    vec2(0.88, 0.3),
                    vec2(0.1, 0.4),
                    vec2(0.5, 0.1),
                    vec2(0.88, 0.65),
                    vec2(0.1, 0.75),
                ],
            );
            let middle = boxed(at, room).center();
            shot.bang = Some(Bang {
                text,
                at: (middle - 0.5) * vec2(2.0 * aspect, -2.0),
                size: high * 2.0,
                turn: if text.len() % 2 == 0 { 0.1 } else { -0.08 },
            });
        }
        Panel {
            wait: wait(m, worth.size),
            entrance: entrance(&m.kind, worth),
            stakes: worth,
            lean,
            age: 0.0,
            roll: m.roll.clone(),
            side,
            words,
            said,
            sound: heard(&m.kind),
            sounded: false,
            asks: interrupted && self.round.ask().is_some(),
            view: None,
            quad,
            shot,
        }
    }

    /// True when the player has finished with it.
    pub fn update(&mut self, desk: &Desk, input: &Input, window: Vec2, dt: f32) -> bool {
        self.cues.clear();
        self.at = input.at;
        self.hovers = input.hovers;
        if self.window != window {
            // A new shape of window: lay the whole page out again, with what
            // has been seen already in place.
            let was = self.shown;
            self.window = window;
            self.heights = desk.heights();
            self.panels.clear();
            self.used = 0;
            self.bangs = 0;
            self.foot = 0.0;
            self.open = None;
            self.lay();
            self.shown = was.min(self.panels.len());
            for p in &mut self.panels[..self.shown] {
                p.age = 99.0;
                p.sounded = true;
            }
            if let Some(a) = &mut self.asking {
                a.panel = self.panels.len().saturating_sub(1);
            }
        }
        if self.shown == 0 && !self.panels.is_empty() {
            self.start();
        }
        for p in &mut self.panels[..self.shown] {
            p.age += dt;
            let key = p.wait + p.shot.turn.min(p.shot.key);
            if !p.sounded && p.age >= key {
                p.sounded = true;
                self.cues.extend(p.sound.map(|s| (s, p.loud())));
            }
        }
        if let Some((_, t)) = &mut self.settling {
            *t -= dt * 3.5;
            if *t <= 0.0 {
                self.settling = None;
            }
        }
        let skip = input.key(KeyCode::Space) || input.key(KeyCode::Enter) || input.tap.is_some();
        let done = if self.asking.is_some() {
            self.answer(desk, input, dt);
            false
        } else {
            self.advance(skip, input.held, desk.still, dt)
        };
        self.follow(dt, desk.still);
        self.print(desk);
        done
    }

    /// Whether the last panel has landed, and there are no more to come.
    #[allow(clippy::missing_const_for_fn)] // `Vec::len` in a const is newer than our MSRV.
    fn done(&self) -> bool {
        self.asking.is_none() && self.shown == self.panels.len() && self.over > 0.35
    }

    /// Bring the next panel in.
    fn start(&mut self) {
        let loud = self.panels[self.shown].loud();
        self.cues.push((sound::LAND[self.shown.min(7)], loud));
        self.shown += 1;
    }

    fn advance(&mut self, skip: bool, held: bool, still: bool, dt: f32) -> bool {
        let Some(now) = self.shown.checked_sub(1) else {
            return true;
        };
        let p = &mut self.panels[now];
        let wait = if still { 1.2 } else { p.landed() };
        let wait = if held { 0.16 } else { wait };
        let skipped = skip && p.age < wait;
        if skipped {
            // To its key pose, at once.
            p.age = p.age.max(p.wait + p.shot.key + 0.3);
        }
        if p.age < wait && !skipped {
            return false;
        }
        if p.asks {
            if let Some(ask) = self.round.ask() {
                self.asking = Some(Asking {
                    ask: ask.clone(),
                    panel: now,
                    since: 0.0,
                    choice: 0,
                    out: 0.0,
                });
                self.cues.push(sound::cue("stop"));
                return false;
            }
        }
        if self.shown < self.panels.len() {
            self.start();
            return false;
        }
        self.over += dt;
        let ready = self.over > 0.35;
        (skip && !skipped && ready) || (self.auto && self.over > 1.6)
    }

    fn answer(&mut self, desk: &Desk, input: &Input, dt: f32) {
        let boxes = self.cards();
        let Some(a) = &mut self.asking else { return };
        a.since += dt;
        a.out = if desk.still {
            1.0
        } else {
            (a.out + dt * 4.0).min(1.0)
        };
        let n = a.ask.ways.len();
        let mut pick = None;
        for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
            .into_iter()
            .enumerate()
        {
            if i < n && input.key(key) {
                pick = Some(i);
            }
        }
        if input.key(KeyCode::Left) || input.key(KeyCode::Up) {
            a.choice = (a.choice + n - 1) % n;
        }
        if input.key(KeyCode::Right) || input.key(KeyCode::Down) || input.key(KeyCode::Tab) {
            a.choice = (a.choice + 1) % n;
        }
        if let Some(i) = boxes.iter().position(|r| input.over(*r)) {
            a.choice = i;
        }
        // Nobody should answer by skipping a panel a moment too late.
        if a.since > 0.35 {
            if input.key(KeyCode::Enter) {
                pick = Some(a.choice);
            }
            if let Some(i) = boxes.iter().position(|r| input.tapped(*r)) {
                pick = Some(i);
            }
        }
        if self.auto && a.since > 1.5 {
            pick = Some(bot::answer(&self.round, &a.ask));
        }
        if let Some(i) = pick {
            self.settling = Some((a.panel, 1.0));
            self.asking = None;
            self.cues.push(sound::cue("tick"));
            self.round.choose(i);
            self.round.run();
            self.lay();
            if self.shown < self.panels.len() {
                self.start();
            }
        }
    }

    /// Keep the panel that is playing in the window.
    fn follow(&mut self, dt: f32, still: bool) {
        let Some(p) = self.shown.checked_sub(1).and_then(|i| self.panels.get(i)) else {
            return;
        };
        let r = p.frame();
        let edge = 18.0 * unit(self.window.x, self.window.y);
        let goal = (r.y + r.h + edge - self.window.y).max(0.0);
        let k = if still { 1.0 } else { 1.0 - (-dt * 9.0).exp() };
        self.scroll += (goal - self.scroll) * k;
    }

    fn print(&mut self, desk: &Desk) {
        let last = self.shown.saturating_sub(1);
        // The one that is playing every frame, and one of the others, so that
        // water and screens keep moving.
        let spare = if last > 0 {
            self.turn = (self.turn + 1) % last;
            self.turn
        } else {
            last
        };
        for i in 0..self.shown {
            let p = &mut self.panels[i];
            let blank = p.view.is_none();
            if !blank && (desk.still || i != last && i != spare) {
                continue;
            }
            let size = p.frame().size();
            desk.fit(&mut p.view, size);
            let t = if desk.still {
                p.shot.key + 0.5
            } else {
                p.time()
            };
            if let Some(v) = &mut p.view {
                desk.expose(v, &p.shot, t);
            }
        }
    }

    /// Where a panel is now: coming in, landed, or being asked about.
    fn pose(&self, i: usize, still: bool) -> Pose {
        let p = &self.panels[i];
        let r = p.frame();
        let about = r.center();
        let up = vec2(0.0, -self.scroll);
        let mut pose = Pose {
            about,
            by: up,
            turn: p.lean,
            grow: 1.0,
        };
        let (w, h) = (self.window.x, self.window.y);
        if !still {
            let long = if p.entrance == Entrance::Tilt {
                0.6
            } else {
                0.42
            };
            let t = (p.age / long).clamp(0.0, 1.0);
            let out = 1.0 - (1.0 - t).powi(3);
            // Past the end and back, a little.
            let over = {
                let s = t - 1.0;
                2.2f32.mul_add(s, 1.2).mul_add(s * s, 1.0)
            };
            match p.entrance {
                Entrance::Slam => {
                    pose.grow = 0.5f32.mul_add(1.0 - over, 1.0);
                    pose.turn += 0.087 * (1.0 - over);
                }
                Entrance::Slide => pose.by.x += (1.0 - out) * (w - r.x),
                Entrance::Drop => {
                    pose.by.y -= (1.0 - over) * (r.y - self.scroll + r.h).max(h * 0.3);
                }
                Entrance::Appear => pose.grow = 0.04f32.mul_add(out - 1.0, 1.0),
                Entrance::Tilt => {
                    pose.by.x -= (1.0 - over) * (r.x + r.w);
                    pose.turn -= (1.0 - out) * 0.3;
                }
            }
            // Something hits something, and its panel feels it. If it was
            // big enough, so does the page.
            let hit = |p: &Panel| {
                let since = p.age - p.wait - p.shot.turn;
                let long = 0.28;
                if p.force() > 0.0 && (0.0..long).contains(&since) {
                    let k = (1.0 - since / long) * h * 0.012 * p.force();
                    let n = (since * 45.0).floor();
                    vec2((n * 2.4).sin(), (n * 3.7).cos()) * k
                } else {
                    Vec2::ZERO
                }
            };
            pose.by += hit(p);
            let last = self.shown.saturating_sub(1);
            if i != last && self.panels[last].stakes.size == Size::Splash {
                pose.by += hit(&self.panels[last]) * 0.5;
            }
        }
        // Being asked about, it comes forward.
        let out = self
            .asking
            .as_ref()
            .filter(|a| a.panel == i)
            .map(|a| a.out)
            .or_else(|| self.settling.filter(|s| s.0 == i).map(|s| s.1));
        if let Some(t) = out {
            let t = t * t * 2.0f32.mul_add(-t, 3.0);
            let held = self.held();
            let grow = (held.w / r.w).min(held.h / r.h).max(0.6);
            pose.grow += (grow - 1.0) * t;
            pose.by = pose.by.lerp(held.center() - about, t);
            pose.turn += (-0.045 - pose.turn) * t;
        }
        pose
    }

    /// Where a panel goes while the page asks about it.
    fn held(&self) -> Rect {
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        match shape(w, h) {
            Shape::Wide => Rect::new(w * 0.04, h * 0.07, w * 0.52, h * 0.5),
            Shape::Tall => Rect::new(w * 0.04, 78.0 * u, w * 0.92, h * 0.34),
            Shape::Short => Rect::new(w * 0.02, 66.0 * u, w * 0.45, h * 0.72),
        }
    }

    /// The choices' boxes.
    fn cards(&self) -> Vec<Rect> {
        let Some(a) = &self.asking else {
            return Vec::new();
        };
        let (w, h) = (self.window.x, self.window.y);
        let u = unit(w, h);
        let n = a.ask.ways.len();
        (0..n)
            .map(|i| {
                let f = i as f32;
                match shape(w, h) {
                    Shape::Wide => {
                        let why = a.ask.ways.iter().filter_map(|w| w.odds.as_ref());
                        let why = why.map(|o| o.why.len()).max().unwrap_or(0) as f32;
                        let ch = why.min(6.0).mul_add(19.0, 230.0) * u;
                        let cw = 262.0 * u;
                        let x = (cw + 16.0 * u).mul_add(f - n as f32, w - 34.0 * u);
                        Rect::new(x, h - ch - 34.0 * u, cw, ch)
                    }
                    Shape::Tall => {
                        let ch = 118.0 * u;
                        let y = (ch + 8.0 * u).mul_add(f - n as f32, h - 8.0 * u);
                        Rect::new(10.0 * u, y, w - 20.0 * u, ch)
                    }
                    Shape::Short => {
                        let x = w * 0.5;
                        let ch = (h - 26.0 * u) / 3.0;
                        Rect::new(
                            x,
                            (ch + 5.0 * u).mul_add(f - n as f32, h - 3.0 * u),
                            w - x - 10.0 * u,
                            ch,
                        )
                    }
                }
            })
            .collect()
    }

    pub fn draw(&self, desk: &Desk) {
        let (w, h) = (self.window.x, self.window.y);
        let k = desk.kit(unit(w, h));
        draw_rectangle(0.0, 0.0, w, h, desk.ink.ground);
        let front = self
            .asking
            .as_ref()
            .map(|a| a.panel)
            .or_else(|| self.settling.map(|s| s.0));
        for i in (0..self.shown).filter(|&i| Some(i) != front) {
            self.draw_panel(desk, &k, i);
        }
        // Whatever is shouted is over the panels, and may be over their
        // edges.
        for i in (0..self.shown).filter(|&i| Some(i) != front) {
            self.draw_words(desk, &k, i);
        }
        if let Some(i) = front.filter(|&i| i < self.shown) {
            if let Some(a) = &self.asking {
                draw_rectangle(0.0, 0.0, w, h, fade(desk.ink.ink, 0.55 * a.out));
            }
            self.draw_panel(desk, &k, i);
            self.draw_words(desk, &k, i);
        }
        if let Some(a) = &self.asking {
            self.draw_ask(desk, &k, a);
        } else if self.done() && !self.auto {
            let u = k.u;
            // Over the last words, if they have the corner.
            let r = Rect::new(w - 118.0 * u, h - 62.0 * u, 100.0 * u, 46.0 * u);
            let last = self.panels.last();
            let under = last.and_then(|p| Some((p.frame(), p.words.as_ref()?.room)));
            let lift = under.map_or(0.0, |(f, at)| {
                let top = at.y.mul_add(f.h, f.y) - self.scroll;
                let end = (at.x + at.w).mul_add(f.w, f.x);
                let foot = f.y + f.h - self.scroll;
                if end > r.x && foot > r.y {
                    (r.y + r.h + 4.0 * u - top).max(0.0)
                } else {
                    0.0
                }
            });
            let r = Rect::new(r.x, r.y - lift, r.w, r.h);
            let hot = self.hovers && r.contains(self.at);
            k.boxed(
                r,
                if hot {
                    desk.ink.hijackers
                } else {
                    desk.ink.pick
                },
                4.0,
            );
            let at = r.center() + vec2(0.0, 6.5 * u);
            k.text("Next", at, Face::Shout, 18.0, desk.ink.ink, Align::Middle);
        }
    }

    fn draw_panel(&self, desk: &Desk, k: &Kit, i: usize) {
        let p = &self.panels[i];
        let (u, ink) = (k.u, desk.ink);
        let pose = self.pose(i, desk.still);
        let r = p.frame();
        let put = |points: &[Vec2]| points.iter().map(|&q| pose.put(q)).collect::<Vec<_>>();
        let t = p.time();
        kit::fill(&put(&p.quad), ink.ink);
        let hole = put(&inset(&p.quad, 4.0 * u));
        if let Some(v) = &p.view {
            let close = if desk.still {
                1.0
            } else {
                push(&p.shot, p.force(), t)
            };
            kit::picture(&hole, &v.picture, WHITE, |q| {
                let at = (pose.back(q) - r.point()) / r.size();
                let at = (at - 0.5) / close + 0.5;
                // Render textures are the other way up.
                vec2(at.x, 1.0 - at.y)
            });
        }
        if let Some(s) = p.said.as_ref().filter(|_| t > 0.25 || desk.still) {
            let come = if desk.still { 1.0 } else { pop(t - 0.25) };
            let size = balloon_size(r.h, u);
            let print = size * 0.92;
            let long =
                k.runes_wide(s.quote.runes, size)
                    .max(k.wide(&s.quote.means, Face::Black, print));
            let half = vec2(long + size * 1.8 * u, size * 4.1 * u) * 0.5;
            // Clear of the slant.
            let x = if s.left {
                let edge = p.quad[0].x.max(p.quad[3].x);
                r.w.mul_add(0.05, edge) + half.x
            } else {
                let edge = p.quad[1].x.min(p.quad[2].x);
                r.w.mul_add(-0.05, edge) - half.x
            };
            // Beside the odds, if they have the corner.
            let clear = if s.left && p.roll.is_some() {
                dial::room(p.stakes.size).x * u * small(r.h, u)
            } else {
                0.0
            };
            let middle = vec2(x + clear, r.h.mul_add(0.07, r.y) + half.y);
            let at = pose.put(middle);
            let grow = pose.grow * come.min(1.15);
            // At a mouth, or off to whoever is out of the picture.
            let tip = s.mouth.map_or_else(
                || middle + vec2(if s.left { 0.7 } else { -0.7 } * half.x, half.y * 1.9),
                |m| {
                    let m = r.point() + m * r.size();
                    let from = middle + vec2(0.0, half.y);
                    let to = m - (m - from).normalize_or_zero() * r.h * 0.13;
                    vec2(to.x, to.y.max(half.y.mul_add(1.25, middle.y)))
                },
            );
            kit::balloon(k, at, half * grow, pose.put(tip));
            let line = |y: f32| pose.put(middle + vec2(0.0, y * size * u));
            let runes = line(-0.72);
            k.runes(
                s.quote.runes,
                runes,
                size * grow,
                ink.ink,
                2.3 * grow,
                pose.turn,
            );
            let means = line(1.42);
            k.turned(
                &s.quote.means,
                means,
                Face::Black,
                print * grow,
                ink.ink,
                Align::Middle,
                pose.turn,
            );
        }
        if let Some(roll) = &p.roll {
            let at = pose.put(vec2(r.x, r.y) + corner(p));
            let less = Kit {
                u: u * small(r.h, u),
                ..*k
            };
            let luck = p.stakes.luck.filter(|_| p.stakes.size > Size::Aside);
            dial::rolled(
                &less,
                at,
                roll,
                (p.stakes.size, luck),
                scene::side_of(ink, p.side),
                t - p.shot.turn - (p.wait - p.age).max(0.0),
                p.wait + p.shot.turn,
                desk.still,
            );
        }
    }

    /// What is written over a panel.
    fn draw_words(&self, desk: &Desk, k: &Kit, i: usize) {
        let p = &self.panels[i];
        let Some(w) = &p.words else { return };
        let since = p.time() - p.shot.turn;
        if since < 0.0 && !desk.still {
            return;
        }
        let (u, r) = (k.u, p.frame());
        let pose = self.pose(i, desk.still);
        if !p.cries() {
            let size = (r.h * 0.062 / u).clamp(11.5, 15.0);
            let right = w.room.x > 0.01;
            let x = if right {
                r.h.mul_add(-0.04, p.quad[2].x)
            } else {
                r.h.mul_add(0.04, p.quad[3].x)
            };
            let at = pose.put(vec2(x, r.h.mul_add(-0.045, r.y + r.h)));
            cry::caption(k, &w.text, at, right, r.w * 0.86, size);
            return;
        }
        let burst = p.stakes.size == Size::Splash;
        let mut room = Rect::new(
            w.room.x.mul_add(r.w, r.x),
            w.room.y.mul_add(r.h, r.y),
            w.room.w * r.w,
            w.room.h * r.h,
        );
        if burst {
            // Out over the edge it is nearest, as far as the page goes.
            let out = room.center() - r.center();
            let by = r.h * 0.06;
            let edge = 4.0 * u;
            room.x = by
                .mul_add(out.x.signum(), room.x)
                .clamp(edge, self.window.x - room.w - edge);
            room.y += by * out.y.signum();
        }
        let middle = pose.put(room.center());
        let size = room.size() * pose.grow;
        let room = Rect::new(
            middle.x - size.x * 0.5,
            middle.y - size.y * 0.5,
            size.x,
            size.y,
        );
        let since = if desk.still { 9.0 } else { since - 0.04 };
        let most = if burst { 76.0 } else { 46.0 };
        cry::cry(
            k,
            &w.text,
            room,
            most,
            w.tone,
            burst,
            pose.turn - 0.05,
            since,
        );
    }

    fn draw_ask(&self, desk: &Desk, k: &Kit, a: &Asking) {
        let (w, h) = (self.window.x, self.window.y);
        let (u, p) = (k.u, desk.ink);
        let g = &self.round.game;
        let come = |i: usize| {
            if desk.still {
                return 1.0;
            }
            let t = ((a.since - 0.12 - i as f32 * 0.08) / 0.28).clamp(0.0, 1.0);
            1.0 - (1.0 - t).powi(3)
        };
        let cards = self.cards();
        let shout = words::trouble(g, &a.ask);
        let (at, mut size, room) = match shape(w, h) {
            Shape::Wide => (vec2(w * 0.78, h * 0.3), 58.0, w * 0.4),
            Shape::Tall => (vec2(w * 0.5, 52.0 * u), 36.0, w * 0.92),
            Shape::Short => (vec2(w * 0.245, 46.0 * u), 30.0, w * 0.45),
        };
        while k.wide(&shout, Face::Shout, size) > room && size > 12.0 {
            size -= 1.0;
        }
        k.shout(&shout, at, size * come(0), PAPER, Align::Middle, -0.05);
        for (i, (way, r)) in a.ask.ways.iter().zip(&cards).enumerate() {
            let mut r = *r;
            r.y += (1.0 - come(i)) * h * 0.5;
            let on = a.choice == i && (self.hovers || a.since > 0.0);
            way_card(k, p, g, &a.ask, way, r, i, on);
        }
    }
}

/// How a row's panels stand: which of them share a place in it, and how wide
/// that is. Two asides next to something bigger go one above the other.
fn cells(sizes: &[Size]) -> Vec<(std::ops::Range<usize>, f32)> {
    let stack = sizes.iter().any(|&s| s >= Size::Big);
    let mut out = Vec::new();
    let mut i = 0;
    while i < sizes.len() {
        let two = stack && sizes[i] == Size::Aside && sizes.get(i + 1) == Some(&Size::Aside);
        let n = if two { 2 } else { 1 };
        out.push((i..i + n, if two { 1.1 } else { weight(sizes[i]) }));
        i += n;
    }
    out
}

/// Break panels into rows no heavier than `most`, keeping their order: rows
/// that are about full, with things of a size together.
fn rows(sizes: &[Size], most: f32) -> Vec<std::ops::Range<usize>> {
    let cost = |row: &[Size]| {
        let cells = cells(row);
        let sum: f32 = cells.iter().map(|c| c.1).sum();
        if sum > most && cells.len() > 1 {
            return f32::INFINITY;
        }
        let tall = row.iter().map(|&s| height(s)).fold(0.0, f32::max);
        let wasted: f32 = cells
            .iter()
            .filter(|c| c.0.len() == 1)
            .map(|c| tall - height(row[c.0.start]))
            .sum();
        let short = (1.0 - sum / most).max(0.0);
        (short * short).mul_add(2.5, 0.25) + wasted * 0.35
    };
    // The best way to do the first so many of them, and where its last row
    // starts.
    let mut best = vec![(0.0, 0)];
    for end in 1..=sizes.len() {
        let options = (0..end).map(|start| (best[start].0 + cost(&sizes[start..end]), start));
        let least = options.min_by(|a, b| a.0.total_cmp(&b.0));
        best.push(least.unwrap_or((0.0, 0)));
    }
    let mut out = Vec::new();
    let mut end = sizes.len();
    while end > 0 {
        let start = best[end].1;
        out.push(start..end);
        end = start;
    }
    out.reverse();
    out
}

/// How much smaller than usual the odds are in a panel this tall, or they
/// are all there is to see.
fn small(high: f32, u: f32) -> f32 {
    (high / u / 270.0).clamp(0.62, 1.15)
}

/// How big the runes are in a panel this tall.
fn balloon_size(high: f32, u: f32) -> f32 {
    (high * 0.055 / u).clamp(11.0, 17.0)
}

/// How far the camera has pushed in: slowly through the wind-up, all at once
/// on the impact, and back a little.
fn push(shot: &Shot, force: f32, t: f32) -> f32 {
    let lead = (t / shot.turn.clamp(0.2, 3.0)).clamp(0.0, 1.0);
    let slow = 0.05f32.mul_add(lead, 1.0);
    if force <= 0.0 || t < shot.turn {
        return slow;
    }
    let since = t - shot.turn;
    (-since * 7.0).exp().mul_add(0.08 * force, 0.02) + slow
}

/// Bigger than it should be for a moment, and then the right size.
fn pop(t: f32) -> f32 {
    if t < 0.0 {
        0.01
    } else {
        (-t * 14.0).exp().mul_add(0.7, 1.0)
    }
}

/// Where in a panel its roll goes: clear of the slant.
fn corner(p: &Panel) -> Vec2 {
    let r = p.frame();
    let x = p.quad[0].x.max(p.quad[3].x) - r.x;
    let top = p.quad[0].x - r.x;
    vec2(
        if top > 1.0 { top } else { x * 0.2 } + r.h * 0.04,
        r.h * 0.05,
    )
}

/// What a way of going on would have them do.
const fn act_of(ask: &Ask, way: &Way) -> Act {
    match way.choice {
        Choice::Switch(act) => act,
        Choice::Force(d) => Act::Breach(d),
        _ => ask.act,
    }
}

/// One way it could go.
#[allow(clippy::too_many_arguments)]
fn way_card(k: &Kit, p: &Palette, g: &Game, ask: &Ask, way: &Way, r: Rect, i: usize, on: bool) {
    let u = k.u;
    let (name, gain, cost) = words::way(g, ask, way.choice);
    let total = way.odds.as_ref().map(wnrpg_heist::Odds::total);
    if on {
        let e = 5.0 * u;
        let glow = Rect::new(r.x - e, r.y - e, r.w + e * 2.0, r.h + e * 2.0);
        draw_rectangle(glow.x, glow.y, glow.w, glow.h, p.pick);
    }
    k.paper(r);
    let upright = r.h > r.w * 0.7;
    let pad = if upright { 16.0 } else { 12.0 } * u;
    let n = (i + 1).to_string();
    let inner = r.w - pad * 2.0;
    let line = |at: Vec2, text: &str, good: bool, size: f32, wide: f32| -> f32 {
        let s = 11.0 * u;
        let b = Rect::new(at.x, at.y + size * 0.68 * u - s * 0.5, s, s);
        let c: Color = if good { p.hijackers } else { PAPER };
        k.boxed(b, c, 2.0);
        let room = Rect::new(at.x + 20.0 * u, at.y, wide - 20.0 * u, 0.0);
        k.wrapped(text, room, Face::Bold, size, p.ink)
    };
    if upright {
        let at = vec2(r.x + r.w - 14.0 * u, r.y + 26.0 * u);
        k.text(&n, at, Face::Bold, 13.0, fade(p.ink, 0.6), Align::Right);
        let mut y = r.y + pad;
        let lines = k.lines(&name, Face::Shout, 23.0, inner - 14.0 * u);
        for l in &lines {
            y += 25.0 * u;
            let at = vec2(r.x + pad, y);
            k.text(l, at, Face::Shout, 23.0, p.ink, Align::Left);
        }
        y += 16.0 * u;
        dial::odds(k, Rect::new(r.x + pad, y, inner, 66.0 * u), total);
        y += 78.0 * u;
        y += line(vec2(r.x + pad, y), &gain, true, 16.0, inner) + 8.0 * u;
        y += line(vec2(r.x + pad, y), &cost, false, 16.0, inner) + 10.0 * u;
        if let Some(o) = way.odds.as_ref().filter(|o| !o.why.is_empty()) {
            draw_rectangle(r.x + pad, y, inner, 2.5 * u, p.ink);
            y += 20.0 * u;
            for (by, why) in &o.why {
                let sign = if *by < 0 { "−" } else { "+" };
                let t = format!("{sign}{}", by.abs());
                let at = vec2(r.x + pad, y);
                k.text(&t, at, Face::Bold, 13.5, p.ink, Align::Left);
                let why = words::reason(ask.who, &act_of(ask, way), *why);
                let at = vec2(r.x + pad + 32.0 * u, y);
                k.text(&why, at, Face::Plain, 13.5, p.ink, Align::Left);
                y += 19.0 * u;
            }
        }
        return;
    }
    let mut size = 18.0;
    let bar = 124.0 * u;
    while k.wide(&name, Face::Shout, size) > inner - bar - 10.0 * u && size > 9.0 {
        size -= 0.5;
    }
    let at = vec2(r.x + pad, r.y + pad + 19.0 * u);
    k.text(&name, at, Face::Shout, size, p.ink, Align::Left);
    let odds = Rect::new(r.x + r.w - pad - bar, r.y + pad * 0.5, bar, 38.0 * u);
    dial::odds(k, odds, total);
    let text = if r.h < 112.0 * u { 13.0 } else { 15.0 };
    let mut y = r.y + pad + 34.0 * u;
    y += line(vec2(r.x + pad, y), &gain, true, text, inner) + 3.0 * u;
    line(vec2(r.x + pad, y), &cost, false, text, inner);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_keep_their_order_and_their_limit() {
        use Size::{Aside, Big, Plain, Splash};
        let sizes = [Aside, Plain, Plain, Big, Aside, Aside, Splash, Plain];
        for most in [2.2, 4.6] {
            let out = rows(&sizes, most);
            assert_eq!(out.first().map(|r| r.start), Some(0));
            assert_eq!(out.last().map(|r| r.end), Some(sizes.len()));
            for pair in out.windows(2) {
                assert_eq!(pair[0].end, pair[1].start);
            }
            for r in &out {
                let cells = cells(&sizes[r.clone()]);
                let sum: f32 = cells.iter().map(|c| c.1).sum();
                assert!(sum <= most || cells.len() == 1, "{r:?}");
            }
        }
    }

    #[test]
    fn a_page_shows_everything_the_hijackers_did() {
        for seed in 0..12 {
            let mut g = Game::new(seed);
            for _ in 0..6 {
                if g.end.is_some() {
                    break;
                }
                let plans = bot::everybody(&g, bot::plan(&g));
                let mut page = Page::new(Round::new(g.clone(), plans), true);
                page.window = vec2(1440.0, 810.0);
                page.lay();
                while let Some(ask) = page.round.ask().cloned() {
                    let way = bot::answer(&page.round, &ask);
                    page.round.choose(way);
                    page.round.run();
                    page.lay();
                }
                assert!(!page.panels.is_empty(), "an empty page");
                assert!(page.panels.len() <= PANELS + 3, "{}", page.panels.len());
                for p in &page.panels {
                    let r = p.frame();
                    assert!(r.w > 100.0 && r.h > 100.0, "{r:?}");
                }
                g = page.round.game;
            }
        }
    }
}
