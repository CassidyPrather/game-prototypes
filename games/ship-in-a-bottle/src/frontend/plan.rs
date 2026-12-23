//! Planning a round: pick somebody, pick an action, see the odds, fill a
//! panel.
//!
//! The big panel shows the ship as it will be if everything before this
//! action goes well, with everybody who will have moved drawn as a hologram
//! where they will be. [`super::board`] draws all of it.

use macroquad::color::Color;
use macroquad::input::KeyCode;
use macroquad::math::{Rect, Vec2, Vec3, vec2, vec3};
use wnrpg_heist::act::{self, Act, Job, Mark, Mend, Plan, Turn};
use wnrpg_heist::deck::{self, DOORS, ROOMS, RoomId, Tile};
use wnrpg_heist::game::{Lamp, PEOPLE, ROLES, Wear};
use wnrpg_heist::{Game, Hatch, Id, Machine, Side, bot, brain, words};

use super::board::Card;
use super::camera::{LAMPS, floor, ground, tile_at};
use super::cast::Clip;
use super::desk::Desk;
use super::eye::{self, Eye, follow, inside};
use super::input::Input;
use super::kit::{fade, icons};
use super::layout::{Layout, Shape};
use super::palette::{PAPER, Palette};
use super::printer::{Corner, Lens, View};
use super::scene::{self, Pose};
use super::shots;

/// The buttons, in the order they never leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Walk,
    Engage,
    Shoot,
    Breach,
    Use,
    Mend,
    Order,
    Focus,
}

pub const VERBS: [Verb; 8] = [
    Verb::Walk,
    Verb::Engage,
    Verb::Shoot,
    Verb::Breach,
    Verb::Use,
    Verb::Mend,
    Verb::Order,
    Verb::Focus,
];

const KEYS: [KeyCode; 8] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
];

impl Verb {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Walk => "Walk",
            Self::Engage => "Engage",
            Self::Shoot => "Shoot",
            Self::Breach => "Breach",
            Self::Use => "Use",
            Self::Mend => "Mend",
            Self::Order => "Order",
            Self::Focus => "Focus",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            Self::Walk => icons::WALK,
            Self::Engage => icons::ENGAGE,
            Self::Shoot => icons::SHOOT,
            Self::Breach => icons::BREACH,
            Self::Use => icons::USE,
            Self::Mend => icons::MEND,
            Self::Order => icons::ORDER,
            Self::Focus => icons::FOCUS,
        }
    }

    pub const fn colour(self, p: &Palette) -> Color {
        match self {
            Self::Walk => p.blue,
            Self::Engage | Self::Shoot | Self::Breach => p.rust,
            Self::Use | Self::Mend => p.teal,
            Self::Order => p.plum,
            Self::Focus => p.ship_line,
        }
    }

    const fn of(act: &Act) -> Option<Self> {
        Some(match act {
            Act::Walk(_) => Self::Walk,
            Act::Engage(_) => Self::Engage,
            Act::Shoot(_) => Self::Shoot,
            Act::Breach(_) => Self::Breach,
            Act::Use(_) => Self::Use,
            Act::Mend(_) => Self::Mend,
            Act::Order(..) => Self::Order,
            Act::Focus => Self::Focus,
            Act::Busy => return None,
        })
    }
}

/// What in the picture an action is done to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Person(Id),
    Tile(Tile),
    Lamp(RoomId),
    Room(RoomId),
    Machine(wnrpg_heist::Machine),
    Door(usize),
    Leak(RoomId),
}

/// Which line of the card an action is on: the same thing done to something
/// else is the same line.
const fn line(act: &Act) -> &'static str {
    match act {
        Act::Engage(Mark::Tile(_)) => "Lie in wait",
        Act::Engage(_) => "Grab now",
        Act::Shoot(Mark::Tile(_)) => "Cover a spot",
        Act::Shoot(_) => "Shoot now",
        Act::Use(Job::Course) => "Set the course",
        Act::Use(Job::Jam) => "Jam the beacon",
        Act::Use(Job::Undo) => "Turn us back",
        Act::Use(Job::Beacon) => "Send the beacon",
        Act::Use(Job::Pump(_)) => "Pump a room",
        Act::Use(Job::Lamp(_)) => "Lights",
        Act::Use(Job::Lure) => "Light the lure",
        _ => "",
    }
}

fn spot(g: &Game, who: Id, act: &Act) -> Spot {
    match *act {
        Act::Walk(t) | Act::Engage(Mark::Tile(t)) | Act::Shoot(Mark::Tile(t)) => Spot::Tile(t),
        Act::Engage(Mark::Person(p))
        | Act::Shoot(Mark::Person(p))
        | Act::Mend(Mend::Person(p))
        | Act::Order(p, _) => Spot::Person(p),
        Act::Engage(Mark::Lamp(r)) | Act::Shoot(Mark::Lamp(r)) => Spot::Lamp(r),
        Act::Engage(Mark::Machine(m))
        | Act::Shoot(Mark::Machine(m))
        | Act::Mend(Mend::Machine(m)) => Spot::Machine(m),
        Act::Breach(d) => Spot::Door(d),
        Act::Use(Job::Pump(r) | Job::Lamp(r)) => Spot::Room(r),
        Act::Use(job) => job.machine(g, who).map_or(Spot::Person(who), Spot::Machine),
        Act::Mend(Mend::Leak(r)) => Spot::Leak(r),
        Act::Focus | Act::Busy => Spot::Person(who),
    }
}

impl Spot {
    /// Its middle, and half its size: across and up.
    fn place(self, g: &Game, who: Id) -> (Vec3, f32, f32) {
        let up = |p: Vec3, z: f32| p + vec3(0.0, 0.0, z);
        match self {
            Self::Person(p) => (up(ground(g.people[p].at), 0.95), 0.5, 1.0),
            Self::Tile(t) => (up(ground(t), 0.05), 0.4, 0.4),
            Self::Lamp(r) => (LAMPS[r], 0.34, 0.3),
            Self::Room(r) => (up(ground(ROOMS[r].middle()), 1.0), 0.9, 0.6),
            Self::Machine(m) => {
                let from = g.people[who].at;
                let t = m.tiles().iter().min_by_key(|t| t.apart(from));
                let at = ground(t.copied().unwrap_or(from));
                (up(at, 1.0), 0.6, 0.6)
            }
            Self::Door(d) => (up(ground(DOORS[d].at), 1.1), 0.6, 1.0),
            Self::Leak(r) => (up(ground(ROOMS[r].leak), 1.1), 0.5, 0.5),
        }
    }
}

/// One of the small panels at the top.
#[derive(Default)]
pub struct Mini {
    pub view: Option<View>,
    pub drawn: bool,
}

#[derive(Clone)]
struct Memory {
    plans: Vec<Plan>,
    who: Id,
    beat: usize,
}

pub struct Planning {
    pub game: Game,
    pub(super) plans: Vec<Plan>,
    /// The hijackers, as they came aboard.
    pub(super) team: Vec<Id>,
    pub(super) intents: Vec<(Id, String)>,
    pub(super) who: Id,
    pub(super) beat: usize,
    /// The ship as this action will find it.
    pub(super) then: Game,
    pub(super) options: Vec<Vec<Act>>,
    pub(super) verb: Option<Verb>,
    /// Which of the verb's actions is on the card.
    pub(super) choice: usize,
    past: Vec<Memory>,
    pub(super) eye: Eye,
    pub(super) whole: bool,
    pub(super) visiting: Option<RoomId>,
    pub(super) big: Option<View>,
    pub(super) minis: Vec<[Mini; 2]>,
    pub(super) faces: Vec<Mini>,
    pub(super) layout: Layout,
    pub(super) at: Vec2,
    pub(super) hovers: bool,
    /// Asked to play with panels still empty.
    pub(super) sure: bool,
    /// How long Order has been on offer, for sliding in.
    pub(super) order: f32,
    /// What just happened, for a sound.
    pub noise: Option<&'static str>,
}

/// What came of a frame of planning.
pub enum Done {
    Not,
    Play(Vec<Plan>),
}

/// The keys for the hatches within reach, in the order of their buttons.
pub(super) const LATCH_KEYS: [(KeyCode, &str); 6] = [
    (KeyCode::Q, "Q"),
    (KeyCode::W, "W"),
    (KeyCode::E, "E"),
    (KeyCode::T, "T"),
    (KeyCode::Y, "Y"),
    (KeyCode::U, "U"),
];

impl Planning {
    #[must_use]
    pub fn new(game: Game) -> Self {
        let team: Vec<Id> = (0..PEOPLE)
            .filter(|&p| ROLES[p].side == Side::Hijackers)
            .collect();
        let who = team
            .iter()
            .copied()
            .find(|&p| Self::acts(&game, p, 0) || Self::acts(&game, p, 1))
            .unwrap_or(team[0]);
        let intents = brain::plan(&game)
            .into_iter()
            .map(|(p, _, i)| (p, words::intent(p, i)))
            .collect();
        let at = chest(&game, who);
        let mut out = Self {
            plans: vec![Plan::default(); PEOPLE],
            intents,
            who,
            beat: usize::from(!Self::acts(&game, who, 0)),
            then: game.clone(),
            options: vec![Vec::new(); VERBS.len()],
            verb: None,
            choice: 0,
            past: Vec::new(),
            eye: Eye::new(follow(at)),
            whole: false,
            visiting: None,
            big: None,
            minis: team.iter().map(|_| Default::default()).collect(),
            faces: team.iter().map(|_| Mini::default()).collect(),
            layout: Layout::new(1440.0, 810.0, false),
            at: vec2(-1.0, -1.0),
            hovers: false,
            sure: false,
            order: 0.0,
            noise: None,
            team,
            game,
        };
        out.refresh();
        out
    }

    /// Whether somebody can do anything with this action.
    pub(super) fn acts(g: &Game, who: Id, beat: usize) -> bool {
        g.up(who)
            && g.people[who].side == Side::Hijackers
            && usize::from(g.people[who].dazed) <= beat
    }

    /// The menu should leave Escape alone: there is something to close.
    #[must_use]
    pub const fn open(&self) -> bool {
        self.verb.is_some() || self.whole
    }

    /// New inks: every small picture has to be made again.
    pub fn stale(&mut self) {
        for m in self.minis.iter_mut().flatten().chain(&mut self.faces) {
            m.drawn = false;
        }
    }

    /// The ship as the `beat`th action finds it.
    pub(super) fn state(&self, beat: usize) -> Game {
        let all: Vec<(Id, &Plan)> = self.team.iter().map(|&i| (i, &self.plans[i])).collect();
        let mut g = act::foresee(&self.game, &all, beat);
        for (id, plan) in all {
            for t in plan.turns.iter().filter(|t| t.beat == beat) {
                if g.can_turn(id, t.door) {
                    act::flip(&mut g, t.door);
                }
            }
        }
        g
    }

    /// Something in the plan has changed: work out the odds of everything
    /// after it again, and drop whatever cannot happen any more.
    fn refresh(&mut self) {
        for beat in 0..2 {
            let g = self.state(beat);
            for &id in &self.team {
                let Some(old) = self.plans[id].acts[beat].clone() else {
                    continue;
                };
                // Setting a charge is only worth it if something is breached.
                let wasted = old.act == Act::Busy
                    && !self.plans[id].acts[1]
                        .as_ref()
                        .is_some_and(|b| matches!(b.act, Act::Breach(_)));
                let good = act::valid(&g, id, &old.act) && !wasted;
                self.plans[id].acts[beat] = good.then(|| act::plan(&g, id, old.act));
            }
        }
        self.then = self.state(self.beat);
        self.stale();
        self.offer();
    }

    /// Work out what the buttons can do.
    fn offer(&mut self) {
        for o in &mut self.options {
            o.clear();
        }
        let (g, who) = (&self.then, self.who);
        if !Self::acts(&self.game, who, self.beat) {
            return;
        }
        let mut all = act::offers(g, who);
        if self.beat == 1 {
            all.retain(|a| act::cost(g, who, a) == 1);
        }
        let tiles = deck::standable();
        let aimed = tiles
            .iter()
            .flat_map(|&t| [Act::Engage(Mark::Tile(t)), Act::Shoot(Mark::Tile(t))]);
        all.extend(aimed.filter(|a| act::valid(g, who, a)));
        all.extend(g.walks(who).into_iter().map(|w| Act::Walk(w.0)));
        for a in all {
            if let Some(v) = Verb::of(&a) {
                self.options[v as usize].push(a);
            }
        }
        // The best chance first, and people before things.
        for o in &mut self.options {
            o.sort_by_key(|a| {
                let chance = act::plan(g, who, *a).odds.map_or(0, |o| o.total());
                let kind = match a {
                    Act::Use(Job::Lamp(_)) => 3,
                    Act::Use(Job::Pump(_))
                    | Act::Engage(Mark::Tile(_))
                    | Act::Shoot(Mark::Tile(_)) => 2,
                    Act::Use(Job::Jam) | Act::Shoot(Mark::Lamp(_) | Mark::Machine(_)) => 1,
                    _ => 0,
                };
                (kind, -chance)
            });
        }
    }

    pub(super) fn acts_of(&self) -> &[Act] {
        self.verb.map_or(&[], |v| &self.options[v as usize])
    }

    pub(super) fn chosen(&self) -> Option<Act> {
        self.acts_of().get(self.choice).copied()
    }

    /// The lines of the card: what each says, and which action it is.
    pub(super) fn lines(&self) -> Vec<(String, usize)> {
        let Some(now) = self.chosen() else {
            return Vec::new();
        };
        let g = &self.then;
        if let Act::Order(p, _) = now {
            let demands = self.acts_of().iter().enumerate();
            return demands
                .filter_map(|(i, a)| match *a {
                    Act::Order(q, d) if p == q => Some((words::demand(g, q, d), i)),
                    _ => None,
                })
                .collect();
        }
        let mut out: Vec<(String, usize)> = Vec::new();
        for (i, a) in self.acts_of().iter().enumerate() {
            let name = line(a);
            match out.iter_mut().find(|l| l.0 == name) {
                Some(l) if i == self.choice => l.1 = i,
                Some(_) => {}
                None => out.push((name.to_owned(), i)),
            }
        }
        out
    }

    /// Everything the line that is picked could be done to.
    pub(super) fn marks(&self) -> Vec<(Spot, usize)> {
        let Some(now) = self.chosen() else {
            return Vec::new();
        };
        let mut out: Vec<(Spot, usize)> = Vec::new();
        for (i, a) in self.acts_of().iter().enumerate() {
            let s = spot(&self.then, self.who, a);
            if line(a) == line(&now) && !out.iter().any(|o| o.0 == s) {
                out.push((s, i));
            }
        }
        // Whatever is picked stands for its own mark.
        let here = spot(&self.then, self.who, &now);
        for o in &mut out {
            if o.0 == here {
                o.1 = self.choice;
            }
        }
        out
    }

    fn pick(&mut self, who: Id, beat: usize) {
        self.who = who;
        self.beat = beat;
        self.verb = None;
        self.choice = 0;
        self.whole = false;
        self.visiting = None;
        self.sure = false;
        self.then = self.state(beat);
        self.offer();
        self.look();
    }

    fn arm(&mut self, verb: Verb) {
        if self.options[verb as usize].is_empty() {
            return;
        }
        if verb == Verb::Focus {
            self.settle(Act::Focus);
            return;
        }
        self.noise = Some("tick");
        self.verb = Some(verb);
        self.choice = 0;
        self.whole = false;
        self.visiting = None;
        self.sure = false;
        self.look();
    }

    /// The part of the big panel that nothing is in front of.
    const fn safe(&self) -> Rect {
        match self.layout.shape {
            Shape::Wide => Rect::new(0.25, 0.12, 0.68, 0.74),
            Shape::Tall => Rect::new(0.1, 0.06, 0.8, 0.42),
            Shape::Short => Rect::new(0.5, 0.1, 0.45, 0.8),
        }
    }

    /// How far to move the picture over, in half-pictures, so that its middle
    /// is the middle of what the card leaves.
    fn shift(&self) -> Vec2 {
        if self.chosen().is_none() {
            return Vec2::ZERO;
        }
        match self.layout.shape {
            Shape::Wide => vec2(0.18, 0.0),
            Shape::Tall => vec2(0.0, 0.46),
            Shape::Short => vec2(0.46, 0.0),
        }
    }

    /// Point the camera at what matters now.
    fn look(&mut self) {
        self.eye.shift = self.shift();
        let me = chest(&self.then, self.who);
        let shape = aspect(self.frame());
        let marks = self.marks();
        if marks.iter().any(|m| matches!(m.0, Spot::Room(_))) {
            self.eye.insist(eye::whole(aspect(self.frame())));
            return;
        }
        let aim = if matches!(self.verb, None | Some(Verb::Walk)) {
            let mut f = follow(me);
            if self.verb.is_some() {
                f.dist = 12.0;
                f.pitch = 0.7;
            }
            f
        } else if marks.len() > 8 {
            follow(me)
        } else {
            let near: Vec<Vec3> = marks
                .iter()
                .map(|m| m.0.place(&self.then, self.who).0)
                .collect();
            eye::best(me, &near, shape, self.safe(), self.shift())
        };
        self.eye.suggest(aim);
    }

    fn remember(&mut self) {
        self.past.push(Memory {
            plans: self.plans.clone(),
            who: self.who,
            beat: self.beat,
        });
    }

    /// Put an action in its panel and go on to the next.
    fn settle(&mut self, a: Act) {
        self.remember();
        self.noise = Some("panel");
        let (who, beat) = (self.who, self.beat);
        let planned = act::plan(&self.then, who, a);
        let acts = &mut self.plans[who].acts;
        if acts[0].as_ref().is_some_and(|p| p.act == Act::Busy) {
            *acts = [None, None];
        }
        if act::cost(&self.then, who, &a) == 2 {
            *acts = [Some(act::plan(&self.then, who, Act::Busy)), Some(planned)];
        } else {
            acts[beat] = Some(planned);
        }
        self.refresh();
        // The other half of this person's round, then whoever is next.
        let from = self.team.iter().position(|&t| t == who).unwrap_or(0);
        let next = (0..self.team.len())
            .map(|n| self.team[(from + n) % self.team.len()])
            .flat_map(|p| [(p, 0), (p, 1)])
            .find(|&(p, b)| Self::acts(&self.game, p, b) && self.plans[p].acts[b].is_none());
        let (who, beat) = next.unwrap_or((who, beat));
        self.pick(who, beat);
    }

    fn undo(&mut self) {
        if self.verb.is_some() {
            self.verb = None;
            self.look();
        } else if let Some(m) = self.past.pop() {
            self.noise = Some("tick");
            self.plans = m.plans;
            self.who = m.who;
            self.beat = m.beat;
            self.refresh();
            self.pick(m.who, m.beat);
        }
    }

    /// Panels that could still be filled.
    pub(super) fn empty(&self) -> usize {
        self.team
            .iter()
            .flat_map(|&p| [(p, 0), (p, 1)])
            .filter(|&(p, b)| Self::acts(&self.game, p, b) && self.plans[p].acts[b].is_none())
            .count()
    }

    fn play(&mut self) -> Done {
        if self.empty() > 0 && !self.sure {
            self.sure = true;
            self.noise = Some("tick");
            return Done::Not;
        }
        let mine: Vec<(Id, Plan)> = self
            .team
            .iter()
            .map(|&i| (i, self.plans[i].clone()))
            .collect();
        Done::Play(bot::everybody(&self.game, mine))
    }

    /// Turn a hatch for nothing, or take that back.
    fn turn(&mut self, door: usize) {
        self.remember();
        self.noise = Some("latch");
        let beat = self.beat;
        let turns = &mut self.plans[self.who].turns;
        let had = turns.len();
        turns.retain(|t| t.door != door || t.beat != beat);
        if turns.len() == had {
            turns.push(Turn { door, beat });
        }
        self.refresh();
    }

    pub(super) fn lens(&self) -> Lens {
        let r = self.frame();
        self.eye.camera(r.w / r.h).lens(r.w / r.h)
    }

    /// The picture inside the big panel's edge.
    pub(super) fn frame(&self) -> Rect {
        let e = 5.0 * self.layout.u;
        let b = self.layout.big;
        Rect::new(b.x + e, b.y + e, e.mul_add(-2.0, b.w), e.mul_add(-2.0, b.h))
    }

    /// A place in the ship, as a place on the screen.
    pub(super) fn put(&self, lens: &Lens, p: Vec3) -> Option<Vec2> {
        let r = self.frame();
        let e = 8.0 * self.layout.u;
        lens.project(p).map(|p| inside(p, r)).filter(|p| {
            p.x > r.x + e && p.x < r.x + r.w - e && p.y > r.y + e && p.y < r.y + r.h - e
        })
    }

    /// A mark's box on the screen.
    pub(super) fn bracket(&self, lens: &Lens, s: Spot) -> Option<Rect> {
        let (at, half, tall) = s.place(&self.then, self.who);
        let p = self.put(lens, at)?;
        let r = self.frame();
        let fov = self.eye.camera(r.w / r.h).fov;
        let scale = r.h * 0.5 / (fov * 0.5).to_radians().tan() / lens.eye.distance(at).max(0.5);
        let (w, h) = ((half * scale).max(14.0), (tall * scale).max(14.0));
        Some(Rect::new(p.x - w, p.y - h, w * 2.0, h * 2.0))
    }

    /// The tile under a place on the screen, on this deck.
    fn tile(&self, lens: &Lens, p: Vec2, level: u8) -> Option<Tile> {
        let r = self.frame();
        let way = lens.ray((p - r.point()) / r.size());
        let t = (floor(level) - lens.eye.z) / way.z;
        (t > 0.0).then(|| tile_at(lens.eye + way * t, level))
    }

    /// Whatever could be picked here.
    fn under(&self, lens: &Lens, p: Vec2) -> Option<usize> {
        let marks = self.marks();
        let mine = self.then.people[self.who].at.deck;
        if marks.iter().any(|m| matches!(m.0, Spot::Tile(_))) {
            return [mine, 1 - mine].into_iter().find_map(|level| {
                let t = self.tile(lens, p, level)?;
                marks.iter().find(|m| m.0 == Spot::Tile(t)).map(|m| m.1)
            });
        }
        let least = 24.0 * self.layout.u.max(0.8);
        marks
            .iter()
            .filter_map(|&(s, i)| {
                let b = self.bracket(lens, s)?;
                let (w, h) = ((b.w * 0.5).max(least), (b.h * 0.5).max(least));
                let off = (p - b.center()).abs();
                (off.x < w && off.y < h).then(|| (off.length(), i))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|m| m.1)
    }

    /// The hatches whoever is picked could turn, and where their buttons go.
    pub(super) fn latches(&self, lens: &Lens) -> Vec<(usize, Rect)> {
        // On the map they would sit on top of the names.
        if self.verb.is_some() || self.whole || !Self::acts(&self.game, self.who, self.beat) {
            return Vec::new();
        }
        let s = (44.0 * self.layout.u.min(1.0)).max(38.0);
        let mine = &self.plans[self.who].turns;
        (0..DOORS.len())
            .filter(|&d| {
                self.then.can_turn(self.who, d)
                    || mine.iter().any(|t| t.door == d && t.beat == self.beat)
            })
            .filter_map(|d| {
                let p = self.put(lens, ground(DOORS[d].at) + vec3(0.0, 0.0, 1.15))?;
                Some((d, Rect::new(p.x - s * 0.5, p.y - s * 0.5, s, s)))
            })
            .collect()
    }

    /// Whether there is anything to say about a room besides its name.
    fn telling(&self, r: RoomId) -> bool {
        let place = &self.then.places[r];
        place.water > 0
            || place.breach > 0
            || place.lamp != Lamp::On
            || self.then.omen == Some(r)
            || self.wanted().any(|m| m.room() == r)
    }

    /// Rooms, when the whole ship is on show. Held upright, a phone has only
    /// the room for the names of those with something the matter, and `all`
    /// is every room just the same.
    pub(super) fn plates(&self, lens: &Lens, all: bool) -> Vec<(RoomId, Vec2)> {
        let tight = self.layout.shape == Shape::Tall && !all;
        let mut out: Vec<(RoomId, Vec2)> = (0..ROOMS.len())
            .filter(|&r| !tight || self.telling(r))
            .filter_map(|r| {
                let p = ground(ROOMS[r].middle()) + vec3(0.0, 0.0, 0.2);
                Some((r, self.put(lens, p)?))
            })
            .collect();
        // One deck is over the other, and their names must not be: whichever
        // two are closest to on top of each other give way, up and down.
        let u = self.layout.u;
        let small = self.layout.shape != Shape::Wide;
        let (letter, high): (f32, f32) = if small { (6.6, 25.0) } else { (8.4, 30.0) };
        let half = |r: RoomId| (ROOMS[r].name.len() as f32).mul_add(letter, 30.0) * u * 0.5;
        // Nor are they over anybody.
        let people: Vec<(Vec2, Vec2)> = self
            .then
            .people
            .iter()
            .filter(|p| !p.dead)
            .filter_map(|p| {
                let foot = self.put(lens, ground(p.at))?;
                let head = self.put(lens, ground(p.at) + vec3(0.0, 0.0, 1.9))?;
                Some((head.lerp(foot, 0.5), (foot - head).abs()))
            })
            .collect();
        for _ in 0..24 {
            for (r, at) in &mut out {
                for (middle, size) in &people {
                    let d = *at - *middle;
                    let over = (size.y + high * u) * 0.5 - d.y.abs();
                    if over > 0.0 && d.x.abs() < half(*r) + size.y * 0.15 {
                        at.y += over * if d.y < 0.0 { -0.5 } else { 0.5 };
                    }
                }
            }
            for i in 0..out.len() {
                for j in 0..i {
                    let d = out[i].1 - out[j].1;
                    let over = high.mul_add(u, -d.y.abs());
                    if over > 0.0 && d.x.abs() < half(out[i].0) + half(out[j].0) {
                        let way = if d.y < 0.0 { -0.5 } else { 0.5 };
                        out[i].1.y += over * way;
                        out[j].1.y -= over * way;
                    }
                }
            }
        }
        out
    }

    /// The machines this voyage is about.
    fn wanted(&self) -> impl Iterator<Item = Machine> {
        let beacon = !self.game.sent();
        // Once there is something out there to light it for.
        let gone = self.game.machines[Machine::Lure.index()] == Wear::Broken;
        let lure = self.game.stirs() && !gone;
        std::iter::once(Machine::Helm)
            .chain(beacon.then_some(Machine::Radio))
            .chain(lure.then_some(Machine::Lure))
    }

    /// What this voyage is about, where it is: the icon the header has for
    /// it, its machine, and the colour of whoever wants it.
    pub(super) fn goals(&self, p: &Palette) -> Vec<(&'static str, Machine, Color)> {
        self.wanted()
            .map(|m| match m {
                Machine::Radio => (icons::BEACON, m, p.crew),
                Machine::Lure => (icons::LURE, m, p.pick),
                _ => (icons::COURSE, m, p.hijackers),
            })
            .collect()
    }

    /// Where a goal's pin goes, and which way it points: down at the machine,
    /// or off the edge towards it.
    pub(super) fn pin(&self, lens: &Lens, m: Machine) -> (Vec2, Vec2) {
        let tiles = m.tiles();
        let at = tiles.iter().map(|&t| ground(t)).sum::<Vec3>() / tiles.len() as f32;
        let (u, r) = (self.layout.u, self.frame());
        let over = at + vec3(0.0, 0.0, 1.5);
        let reach = 26.0 * u;
        if let Some(p) = self.put(lens, over) {
            let p = p - vec2(0.0, reach);
            if p.y > r.y + reach {
                return (p, vec2(0.0, 1.0));
            }
        }
        let c = lens.all * over.extend(1.0);
        // Behind the camera everything is the wrong way round.
        let way = vec2(c.x, -c.y) * if c.w < 0.0 { -1.0 } else { 1.0 };
        let way = (way * r.size()).normalize_or(vec2(1.0, 0.0));
        let half = r.size() * 0.5 - reach;
        let k = (half.x / way.x.abs().max(1e-4)).min(half.y / way.y.abs().max(1e-4));
        (r.center() + way * k, way)
    }

    /// The next mark in a direction on the screen.
    fn step(&self, way: Vec2) -> Option<usize> {
        let lens = self.lens();
        let g = &self.then;
        let at = |s: Spot| lens.project(s.place(g, self.who).0);
        let now = self.chosen()?;
        let here = at(spot(g, self.who, &now))?;
        let shape = vec2(self.frame().w / self.frame().h, 1.0);
        self.marks()
            .into_iter()
            .filter_map(|(s, i)| {
                let d = (at(s)? - here) * shape;
                let along = d.dot(way);
                let off = d.dot(way.perp()).abs();
                (along > 0.004 && off < along * 2.5).then_some((off.mul_add(1.6, along), i))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|m| m.1)
    }

    /// The next one along, whichever way that is on the screen.
    fn cycle(&self, by: usize) -> Option<usize> {
        let marks = self.marks();
        let here = marks.iter().position(|m| m.1 == self.choice)?;
        marks.get((here + by) % marks.len()).map(|m| m.1)
    }

    fn choose(&mut self, i: usize) {
        if self.choice != i {
            let before = self.chosen().map(|a| line(&a));
            self.choice = i;
            if self.chosen().map(|a| line(&a)) != before {
                self.look();
            }
        }
    }

    pub fn update(&mut self, desk: &Desk, input: &Input, layout: &Layout, dt: f32) -> Done {
        self.noise = None;
        let reshaped = self.layout.shape != layout.shape;
        self.layout = *layout;
        if reshaped {
            self.look();
        }
        self.at = input.at;
        self.hovers = input.hovers;
        self.order = if self.options[Verb::Order as usize].is_empty() {
            0.0
        } else {
            self.order + dt
        };
        let card = self.card(&desk.kit(layout.u));
        self.steer(input, card.as_ref());
        let done = if self.keys(input) {
            Done::Not
        } else if input.key(KeyCode::Enter) || input.key(KeyCode::KpEnter) {
            self.enter()
        } else {
            self.point(input, card.as_ref())
        };
        self.eye.tick(dt, desk.still);
        self.print(desk);
        done
    }

    fn enter(&mut self) -> Done {
        match self.chosen() {
            Some(a) => {
                self.settle(a);
                Done::Not
            }
            None => self.play(),
        }
    }

    /// Turning and zooming.
    fn steer(&mut self, input: &Input, card: Option<&Card>) {
        let big = self.frame();
        if let Some(from) = input.grabbed
            && big.contains(from)
            && !card.is_some_and(|c| c.r.contains(from))
        {
            let k = 3.2 / big.h;
            self.eye.turn(-input.drag.x * k, input.drag.y * k);
        }
        if big.contains(input.at) || !input.hovers {
            if input.wheel.abs() > 0.01 {
                self.zoom((-input.wheel.signum() * 0.12).exp());
            }
            if (input.pinch - 1.0).abs() > 0.001 {
                self.zoom(1.0 / input.pinch);
            }
        }
        if input.key(KeyCode::R) {
            self.whole = false;
            self.visiting = None;
            self.look();
            self.eye.reset();
        }
    }

    /// Everything with a key to it, and its button. True if one was pressed.
    fn keys(&mut self, input: &Input) -> bool {
        let l = self.layout;
        if input.key(KeyCode::M) || input.tapped(l.map) {
            self.overview();
            return true;
        }
        for (verb, key) in VERBS.into_iter().zip(KEYS) {
            if input.key(key) || input.tapped(l.verbs[verb as usize]) {
                if self.verb == Some(verb) {
                    // Again: the next thing it could be done to.
                    if let Some(i) = self.cycle(1) {
                        self.choose(i);
                    }
                } else {
                    self.arm(verb);
                }
                return true;
            }
        }
        let latches = self.latches(&self.lens());
        for ((door, _), (key, _)) in latches.into_iter().zip(LATCH_KEYS) {
            if input.key(key) {
                self.turn(door);
                return true;
            }
        }
        if input.key(KeyCode::Tab) {
            let n = self.team.len();
            let from = self.team.iter().position(|&t| t == self.who).unwrap_or(0);
            let next = (1..=n)
                .map(|i| self.team[(from + i) % n])
                .find(|&p| self.game.up(p));
            if let Some(p) = next {
                self.meet(p);
            }
            return true;
        }
        if input.key(KeyCode::Escape) {
            self.verb = None;
            self.whole = false;
            self.visiting = None;
            self.look();
            self.eye.reset();
            return true;
        }
        if input.key(KeyCode::Backspace) || input.tapped(l.undo) {
            self.undo();
            return true;
        }
        let ways = [
            (KeyCode::Left, vec2(-1.0, 0.0)),
            (KeyCode::Right, vec2(1.0, 0.0)),
            (KeyCode::Up, vec2(0.0, -1.0)),
            (KeyCode::Down, vec2(0.0, 1.0)),
        ];
        let Some((_, way)) = ways.into_iter().find(|w| input.key(w.0)) else {
            return false;
        };
        let lines = self.lines();
        if self.verb.is_none() {
            self.eye.turn(way.x * 0.4, way.y * -0.15);
        } else if lines.len() > 1 && way.x == 0.0 {
            let n = lines.len();
            let here = lines.iter().position(|l| l.1 == self.choice).unwrap_or(0);
            let next = if way.y > 0.0 { here + 1 } else { here + n - 1 };
            self.choose(lines[next % n].1);
        } else {
            let n = self.marks().len();
            let round = if way.x > 0.0 { 1 } else { n.max(1) - 1 };
            let next = self
                .step(way)
                .or_else(|| (way.y == 0.0).then(|| self.cycle(round))?);
            if let Some(i) = next {
                self.choose(i);
            }
        }
        true
    }

    /// Whatever the pointer is doing.
    fn point(&mut self, input: &Input, card: Option<&Card>) -> Done {
        let l = self.layout;
        let lens = self.lens();
        let big = self.frame();
        let on_card = |p: Vec2| card.is_some_and(|c| c.r.contains(p));
        // A mouse shows what it is over, and a finger taps it twice.
        if input.hovers
            && self.verb.is_some()
            && big.contains(input.at)
            && !on_card(input.at)
            && input.grabbed.is_none()
            && let Some(i) = self.under(&lens, input.at)
        {
            self.choose(i);
        }
        let Some(tap) = input.tap else {
            return Done::Not;
        };
        if l.play.contains(tap) {
            return self.play();
        }
        self.sure = false;
        if let Some(c) = card.filter(|c| c.r.contains(tap)) {
            self.press(c, tap);
            return Done::Not;
        }
        for (i, p) in l.people.iter().enumerate() {
            let id = self.team[i];
            let panels = l.all() || id == self.who;
            if let Some(b) = p.acts.iter().position(|r| panels && r.contains(tap)) {
                self.noise = Some("tick");
                self.pick(id, b);
                return Done::Not;
            }
            if p.face.contains(tap) || p.name.contains(tap) {
                self.meet(id);
                return Done::Not;
            }
        }
        if !big.contains(tap) {
            return Done::Not;
        }
        if self.verb.is_none() {
            self.poke(&lens, tap, input.double);
        } else if let Some(i) = self.under(&lens, tap) {
            if i == self.choice {
                if let Some(a) = self.chosen() {
                    self.settle(a);
                }
            } else {
                self.choose(i);
            }
        }
        Done::Not
    }

    /// Something on the card.
    fn press(&mut self, c: &Card, tap: Vec2) {
        if c.go.contains(tap) {
            if let Some(a) = self.chosen() {
                self.settle(a);
            }
        } else if let Some(x) = c.lines.iter().find(|x| x.r.contains(tap)) {
            self.choose(x.act);
        } else if let Some((back, on)) = c.turn {
            let n = self.marks().len();
            let by = if back.contains(tap) {
                n - 1
            } else {
                usize::from(on.contains(tap))
            };
            if let Some(i) = self.cycle(by) {
                self.choose(i);
            }
        }
    }

    /// Something in the ship, with no action picked.
    fn poke(&mut self, lens: &Lens, tap: Vec2, double: bool) {
        let latch = self.latches(lens).into_iter().find(|l| l.1.contains(tap));
        if let Some((d, _)) = latch {
            self.turn(d);
            return;
        }
        if self.whole {
            let near = self
                .plates(lens, true)
                .into_iter()
                .min_by(|a, b| a.1.distance(tap).total_cmp(&b.1.distance(tap)));
            if let Some((r, _)) = near {
                self.visit(r);
            }
            return;
        }
        if double {
            self.visiting = None;
            self.look();
            self.eye.reset();
            return;
        }
        let pin = self
            .wanted()
            .find(|&m| self.pin(lens, m).0.distance(tap) < 22.0 * self.layout.u);
        if let Some(m) = pin {
            self.visit(m.room());
            return;
        }
        // Anybody on the team is picked by tapping them.
        let hit = self.team.iter().copied().find(|&p| {
            p != self.who
                && self.game.up(p)
                && self
                    .bracket(lens, Spot::Person(p))
                    .is_some_and(|b| b.contains(tap))
        });
        if let Some(p) = hit {
            self.meet(p);
        }
    }

    /// Go to somebody, and the first of their panels worth looking at.
    fn meet(&mut self, p: Id) {
        let beat = (0..2)
            .find(|&b| Self::acts(&self.game, p, b) && self.plans[p].acts[b].is_none())
            .or_else(|| (0..2).find(|&b| Self::acts(&self.game, p, b)))
            .unwrap_or(0);
        self.noise = Some("tick");
        self.pick(p, beat);
    }

    fn zoom(&mut self, by: f32) {
        self.eye.pull(by);
        // Pulled far enough back, it is the map.
        if self.eye.goal.dist > 20.0 && !self.whole && by > 1.0 {
            self.overview();
        } else if self.whole && by < 1.0 {
            self.whole = false;
            self.eye.goal.whole = false;
            self.eye.goal.dist = 15.0;
            self.eye.goal.with = chest(&self.then, self.who);
        }
    }

    fn overview(&mut self) {
        self.noise = Some("tick");
        if self.whole {
            self.whole = false;
            self.look();
            self.eye.reset();
        } else {
            self.whole = true;
            self.visiting = None;
            self.verb = None;
            self.eye.insist(eye::whole(aspect(self.frame())));
        }
    }

    fn visit(&mut self, r: RoomId) {
        self.whole = false;
        self.visiting = Some(r);
        let at = ground(ROOMS[r].middle()) + vec3(0.0, 0.0, 0.95);
        self.eye.insist(follow(at));
        self.noise = Some("tick");
    }

    /// Draw every picture that needs it.
    fn print(&mut self, desk: &Desk) {
        let frame = self.frame();
        desk.fit(&mut self.big, frame.size());
        let camera = self.eye.camera(frame.w / frame.h);
        // The light in the room it is coming for throbs: in steps, since
        // every change means lighting the ship again.
        let dread = if desk.still {
            0.6
        } else {
            let wave = (desk.now * 1.6).sin().mul_add(0.5, 0.5);
            (wave * 6.0).round() / 6.0
        };
        let ship = scene::scene(&self.then, dread);
        let mut poses = scene::resting(&self.game);
        for p in &mut poses {
            p.frame = if desk.still {
                0
            } else {
                (p.who as f32).mul_add(0.37, desk.now * 1.6) as usize
            };
        }
        for &id in &self.team {
            let was = self.game.people[id].at;
            let bound = match self.chosen() {
                Some(Act::Walk(t)) if id == self.who => t,
                _ => self.then.people[id].at,
            };
            if bound != was && self.game.up(id) {
                poses.push(Pose {
                    who: id,
                    at: ground(bound),
                    face: scene::facing(ground(was), ground(bound)),
                    clip: Clip::Idle,
                    frame: 0,
                    ghost: true,
                    grow: 1.0,
                });
            }
        }
        let a = desk.assets;
        let people = scene::figures(&self.game, &poses, &a.drawings, desk.ink, camera.eye);
        let mut marks = self.floor(desk.ink);
        shots::lamps(&mut marks, &self.then, &camera, desk.ink);
        if let Some(view) = &mut self.big {
            a.printer.print(
                view,
                &camera,
                &ship,
                &people,
                &a.sheets,
                &marks,
                desk.ink,
                if desk.still { 0.0 } else { desk.now },
                desk.dpi,
            );
        }
        for i in 0..self.team.len() {
            if self.small(desk, i) {
                // They change only with the plan, so one a frame will do.
                break;
            }
        }
    }

    /// Draw somebody's face or one of their panels, if any needs it.
    fn small(&mut self, desk: &Desk, i: usize) -> bool {
        let l = self.layout;
        let id = self.team[i];
        let place = l.people[i];
        let kept =
            |m: &Mini, r: Rect| m.drawn && m.view.as_ref().is_some_and(|v| desk.fits(v, r.size()));
        if !kept(&self.faces[i], place.face) {
            let tall = if l.shape == Shape::Wide { 0.95 } else { 0.62 };
            let shot = shots::portrait(&self.game, id, desk.head(id), 14.0, tall);
            let face = &mut self.faces[i];
            desk.fit(&mut face.view, place.face.size());
            if let Some(v) = &mut face.view {
                desk.expose(v, &shot, 0.0);
            }
            face.drawn = true;
            return true;
        }
        if !l.all() && id != self.who {
            return false;
        }
        for beat in 0..2 {
            let Some(p) = self.plans[id].acts[beat].clone() else {
                continue;
            };
            let r = place.acts[beat];
            if kept(&self.minis[i][beat], r) {
                continue;
            }
            let g = self.state(beat);
            let shot = shots::planned(&g, id, &p.act, &desk.heights(), r.w / r.h, i + beat);
            let mini = &mut self.minis[i][beat];
            desk.fit(&mut mini.view, r.size());
            if let Some(v) = &mut mini.view {
                desk.expose(v, &shot, shot.key);
            }
            mini.drawn = true;
            return true;
        }
        false
    }

    /// What is painted on the floor: where a walk could go, the way there,
    /// and where shots and waits are aimed.
    fn floor(&self, ink: &Palette) -> Vec<Corner> {
        let mut out = Vec::new();
        let pad = |out: &mut Vec<Corner>, t: Tile, r: f32, z: f32, c: Color| {
            let at = ground(t) + vec3(0.0, 0.0, z);
            let p = [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| at + vec3(x, y, 0.0));
            shots::square(out, p, c);
        };
        // Whoever is picked stands on a mark of their own.
        if self.verb.is_none() && !self.whole {
            let t = self.then.people[self.who].at;
            pad(&mut out, t, 0.46, 0.03, ink.ink);
            pad(&mut out, t, 0.40, 0.035, ink.hijackers);
        }
        let here = self.chosen().map(|a| spot(&self.then, self.who, &a));
        for (s, _) in self.marks() {
            if let Spot::Tile(t) = s {
                let on = here == Some(s);
                if on {
                    pad(&mut out, t, 0.46, 0.03, ink.ink);
                    pad(&mut out, t, 0.40, 0.035, ink.pick);
                } else {
                    pad(&mut out, t, 0.42, 0.03, fade(PAPER, 0.42));
                }
            }
        }
        if let Some(Act::Walk(t)) = self.chosen() {
            for s in self.then.reach(self.who).path(t) {
                pad(&mut out, s, 0.15, 0.04, ink.ink);
                pad(&mut out, s, 0.1, 0.045, ink.hijackers);
            }
        }
        out
    }

    /// Whether a hatch will have been turned by whoever is picked.
    pub(super) fn turned(&self, door: usize) -> bool {
        self.plans[self.who]
            .turns
            .iter()
            .any(|t| t.door == door && t.beat == self.beat)
    }

    /// Whether what Breach would do is force a hatch that is welded shut.
    pub(super) fn unseals(&self) -> bool {
        self.options[Verb::Breach as usize]
            .iter()
            .any(|a| matches!(a, Act::Breach(d) if self.then.hatches[*d] == Hatch::Sealed))
    }
}

fn aspect(r: Rect) -> f32 {
    r.w / r.h.max(1.0)
}

pub fn chest(g: &Game, who: Id) -> Vec3 {
    ground(g.people[who].at) + vec3(0.0, 0.0, 0.95)
}
