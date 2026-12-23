//! A moment of the round, as a picture that moves.
//!
//! A [`Shot`] is a camera that stays where it is, people who hit their poses
//! at set times, and marks that fly about. The panel it is shown in does the
//! pushing in and the shaking, so the ship only has to be drawn once or twice
//! for each.
//!
//! People act on threes: a wind-up held long, one or two quick drawings, an
//! impact held, and a settle.

use macroquad::math::{Rect, Vec2, Vec3, vec2, vec3};
use wnrpg_heist::act::{Act, Demand, Job, Mark, Mend, Outcome};
use wnrpg_heist::deck::{self, DOORS, Ground, ROOMS, RoomId, Tile, WEAPONS};
use wnrpg_heist::game::{End, Lamp, PEOPLE, ROLES, room_near};
use wnrpg_heist::round::{Choice, Kind, Moment, Stop, Trouble};
use wnrpg_heist::stakes::{Size, stakes};
use wnrpg_heist::{Game, Health, Id};

use super::camera::{Camera, LAMPS, floor, ground};
use super::cast::{Clip, Look};
use super::deep;
use super::letters;
use super::palette::{PAPER, Palette};
use super::printer::{Corner, LURE};
use super::scene::{self, Pose, facing, resting};

/// Drawings a second. Holding one longer looks better than adding more.
const DRAWINGS: f32 = 10.0;

/// Somebody's part in a shot.
#[derive(Clone, Debug)]
pub struct Track {
    pub who: Id,
    /// Where they are, and when.
    path: Vec<(f32, Vec3)>,
    /// Which way they face, from when.
    face: Vec<(f32, f32)>,
    /// Which drawing, from when.
    cells: Vec<(f32, Clip, usize)>,
    /// A clip that runs on once the last drawing has been reached.
    going: Option<(Clip, f32)>,
    grow: f32,
}

impl Track {
    fn still(who: Id, at: Vec3, face: f32, clip: Clip) -> Self {
        Self {
            who,
            path: vec![(0.0, at)],
            face: vec![(0.0, face)],
            cells: vec![(0.0, clip, 0)],
            going: None,
            grow: 1.0,
        }
    }

    fn then(mut self, t: f32, clip: Clip, frame: usize) -> Self {
        self.cells.push((t, clip, frame));
        self
    }

    fn to(mut self, t: f32, at: Vec3) -> Self {
        self.path.push((t, at));
        self
    }

    fn turn(mut self, t: f32, face: f32) -> Self {
        self.face.push((t, face));
        self
    }

    const fn run(mut self, clip: Clip, fps: f32) -> Self {
        self.going = Some((clip, fps));
        self
    }

    fn pose(&self, t: f32) -> Pose {
        // On tens, so that it reads as drawings and not as sliding.
        let t = (t * DRAWINGS).floor() / DRAWINGS;
        let at = match self.path.iter().position(|p| p.0 > t) {
            None => self.path.last().map_or(Vec3::ZERO, |p| p.1),
            Some(0) => self.path[0].1,
            Some(i) => {
                let (a, b) = (self.path[i - 1], self.path[i]);
                a.1.lerp(b.1, (t - a.0) / (b.0 - a.0).max(0.001))
            }
        };
        let face = self.face.iter().rev().find(|f| f.0 <= t);
        let cell = self.cells.iter().rposition(|c| c.0 <= t).unwrap_or(0);
        let (from, mut clip, mut frame) = self.cells[cell];
        if let Some((going, fps)) = self.going
            && cell + 1 == self.cells.len()
        {
            clip = going;
            frame = ((t - from).max(0.0) * fps) as usize;
        }
        Pose {
            who: self.who,
            at,
            face: face.map_or(0.0, |f| f.1),
            clip,
            frame,
            ghost: false,
            grow: self.grow,
        }
    }
}

/// Something that is not a person.
#[derive(Clone, Copy, Debug)]
pub enum Fx {
    /// A harpoon in the air.
    Bolt { at: f32, from: Vec3, to: Vec3 },
    /// A flash, where something hit.
    Burst { at: f32, middle: Vec3, size: f32 },
    /// Water coming in through the hull, until it is stopped.
    Spray {
        from: f32,
        until: f32,
        hole: Vec3,
        strength: f32,
    },
    /// Somebody moving fast, this way.
    Speed { until: f32, at: Vec3, way: Vec3 },
    /// A signal going out.
    Rings { at: f32, middle: Vec3 },
}

/// How tall everybody is, hats and all.
pub type Heights = [f32; PEOPLE];

/// A noise, in runes as big as there is room for, behind whoever made it.
#[derive(Clone, Debug)]
pub struct Bang {
    pub text: &'static str,
    /// Its middle, in half-pictures from the middle and up, with both ways
    /// measured by how tall the picture is.
    pub at: Vec2,
    /// How deep a letter is, in half-pictures.
    pub size: f32,
    /// Radians.
    pub turn: f32,
}

/// What there is in the water besides the ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sea {
    Open,
    Floor,
    /// Where it was going.
    Bottle,
}

#[derive(Clone, Debug)]
#[allow(clippy::struct_excessive_bools)] // Independent facts about one picture.
pub struct Shot {
    pub camera: Camera,
    pub before: Game,
    pub after: Game,
    /// When the ship goes from how it was to how it is.
    pub turn: f32,
    /// When it has happened, and the next panel can begin.
    pub key: f32,
    /// Something hits something.
    pub kick: bool,
    tracks: Vec<Track>,
    fx: Vec<Fx>,
    /// Nobody in it but whoever has a part.
    pub alone: bool,
    /// The thing outside is watching.
    pub eye: bool,
    /// It has come for the lure.
    pub jaws: bool,
    /// What else there is, seen from outside.
    pub sea: Sea,
    /// The room is only a shape in two tones.
    pub flat: bool,
    pub bang: Option<Bang>,
}

/// How close a shot is: metres from top to bottom.
#[derive(Clone, Copy, Debug)]
struct Style {
    tall: f32,
    /// How high the camera is.
    height: f32,
    /// How high it looks.
    look: f32,
    fov: f32,
    roll: f32,
    /// How much it wants to see the subject's face, against seeing both of
    /// them side on.
    front: f32,
}

impl Style {
    /// Level and well back for what does not matter. For what does, close,
    /// low, and leaning.
    fn worth(self, size: Size) -> Self {
        let (tall, height, roll, wide) = match size {
            Size::Aside => (1.12, 1.0, 0.2, 0.0),
            Size::Plain => (1.0, 1.0, 0.7, 0.0),
            Size::Big => (0.94, 0.85, 1.3, 3.0),
            Size::Splash => (0.88, 0.6, 1.7, 8.0),
        };
        Self {
            tall: self.tall * tall,
            height: self.height * height,
            roll: self.roll * roll,
            fov: self.fov + wide,
            ..self
        }
    }
}

const CLOSE: Style = Style {
    tall: 1.25,
    height: 1.4,
    look: 1.4,
    fov: 42.0,
    roll: 4.0,
    front: 1.0,
};
const WAIST: Style = Style {
    tall: 1.75,
    height: 1.2,
    look: 1.15,
    fov: 50.0,
    roll: 5.0,
    front: 0.8,
};
const BOTH: Style = Style {
    tall: 1.95,
    height: 1.05,
    look: 1.1,
    fov: 54.0,
    roll: 8.0,
    front: 0.25,
};
const LOW: Style = Style {
    tall: 2.0,
    height: 0.45,
    look: 1.15,
    fov: 58.0,
    roll: 9.0,
    front: 0.6,
};
const HERO: Style = Style {
    tall: 2.15,
    height: 0.8,
    look: 0.85,
    fov: 50.0,
    roll: 5.0,
    front: 1.4,
};
const ROOM: Style = Style {
    tall: 4.6,
    height: 2.1,
    look: 0.6,
    fov: 62.0,
    roll: 3.0,
    front: 0.0,
};

/// How far apart two people can be and both be in a picture this shape, at a
/// size worth looking at.
fn reach(aspect: f32) -> f32 {
    3.6f32.mul_add(aspect, -1.3).max(2.5)
}

/// Somewhere to stand the camera, so that nothing is in the way.
///
/// `a` is who the shot is about and which way they face; `b` is whatever else
/// has to be in it. Walls the camera is behind are not drawn, so it can stand
/// back through one.
fn place(
    g: &Game,
    a: Vec3,
    face: f32,
    b: Option<Vec3>,
    style: Style,
    aspect: f32,
    lean: f32,
) -> Camera {
    // Somebody a long way off is a voice from out of the picture, which only
    // leaves room on that side for them.
    let b = b.map(|b| {
        if b.distance(a) > reach(aspect) {
            a + (b - a).clamp_length_max(0.9)
        } else {
            b
        }
    });
    let middle = b.map_or(a, |b| a.lerp(b, 0.5));
    let apart = b.map_or(Vec3::ZERO, |b| (b - a) * vec3(1.0, 1.0, 0.0));
    let span = apart.length();
    let tall = if b.is_some() {
        style.tall.max((span + 1.3) / aspect)
    } else {
        style.tall
    };
    let deck = g_deck(a);
    let base = floor(deck);
    let look = vec3(middle.x, middle.y, middle.z + style.look);
    let mut best = (f32::MIN, look, style.fov);
    // Where it ought to be, then closer in with a wider lens.
    for (near, cost) in [(1.0, 0.0), (0.7, 0.3)] {
        let half = (style.fov * 0.5).to_radians().tan() / near;
        let dist = tall / (2.0 * half);
        for step in 0..32 {
            let angle = step as f32 * std::f32::consts::TAU / 32.0;
            let way = vec3(angle.cos(), angle.sin(), 0.0);
            let eye = vec3(look.x, look.y, base + style.height) + way * dist;
            let score = judge(g, (a, face, b), look, eye, style, deck) - cost;
            if score > best.0 {
                best = (score, eye, half.atan().to_degrees() * 2.0);
            }
        }
    }
    Camera {
        eye: best.1,
        look,
        fov: best.2,
        roll: style.roll * lean,
        inside: true,
        with: look,
        pulled: 0.0,
        shift: macroquad::math::Vec2::ZERO,
    }
}

/// How good a place to stand the camera is.
fn judge(
    g: &Game,
    (a, face, b): (Vec3, f32, Option<Vec3>),
    look: Vec3,
    eye: Vec3,
    style: Style,
    deck: u8,
) -> f32 {
    let base = floor(deck);
    let level = vec3(1.0, 1.0, 0.0);
    let way = ((eye - look) * level).normalize_or_zero();
    let apart = b.map_or(Vec3::ZERO, |b| (b - a) * level);
    let span = apart.length();
    let here = room_near(super::camera::tile_at(look, deck));
    let face = face.to_radians();
    let mut score = vec3(face.cos(), face.sin(), 0.0).dot(way) * style.front;
    if span > 0.3 {
        // Side on to the pair of them, but not flat side on.
        let across = 1.0 - (way.dot(apart / span).abs() - 0.22).abs();
        score += across * (1.6 - style.front);
        // One of them right behind the other is no picture of the two.
        if way.dot(apart / span).abs() > 0.8 {
            score -= 1.2;
        }
    }
    if deck::room_at(super::camera::tile_at(eye, deck)) == Some(here) {
        score += 0.45;
    }
    // Whatever stands between it and each of them. Things well in front
    // dissolve. What somebody is right behind does not, and hides them.
    for who in [Some(a), b].into_iter().flatten() {
        let chest = vec3(who.x, who.y, who.z + 1.1);
        let steps = (eye.distance(chest) * 6.0) as usize;
        let (mut near, mut off) = (0.0_f32, 0.0_f32);
        for i in 1..steps {
            let p = eye.lerp(chest, i as f32 / steps as f32);
            let left = p.distance(chest);
            if left < 0.45 {
                break;
            }
            let t = super::camera::tile_at(p, deck);
            let tall = match deck::ground(t) {
                Ground::Wall => 1.0,
                Ground::Tall => 0.6,
                // The torpedo tubes. Anything else this high is a desk.
                Ground::Low if here == WEAPONS && p.z < base + 1.5 => 0.8,
                _ if deck::door_at(t).is_some() => 0.5,
                _ => continue,
            };
            if left < 1.7 {
                near = near.max(tall);
            } else {
                off = off.max(tall);
            }
        }
        score -= near.mul_add(1.7, off * 0.2);
    }
    // Something to see behind them.
    for i in 1..5 {
        let p = look - way * (i as f32 * 0.8);
        if deck::room_at(super::camera::tile_at(p, deck)) == Some(here) {
            score += 0.07;
        }
    }
    // Anybody else in front of them is left out, which is a pity.
    let shy = |p: &&wnrpg_heist::game::Person| {
        let p = ground(p.at);
        p.distance(a) > 0.6 && in_front(p, a, eye)
    };
    score - g.people.iter().filter(|p| !p.dead).filter(shy).count() as f32 * 0.25
}

/// Whether somebody stands between the camera and whoever a shot is about.
fn in_front(p: Vec3, subject: Vec3, eye: Vec3) -> bool {
    let level = vec3(1.0, 1.0, 0.0);
    let to = (subject - eye) * level;
    let far = to.length();
    let way = to / far.max(0.01);
    let along = ((p - eye) * level).dot(way);
    (p.z - subject.z).abs() < 1.0 && along < far - 0.45 && along > -0.5
}

/// Where somebody who has hold of whoever is at `at` stands. The rules let go
/// of nobody for being a few steps off; a picture of it has them in reach.
fn beside(at: Vec3, by: Vec3) -> Vec3 {
    at + (by - at).clamp_length_max(1.15)
}

fn chest(p: Vec3) -> Vec3 {
    p + vec3(0.0, 0.0, 1.25)
}

/// The face of a hatch, where somebody hits it.
fn hatch(d: usize) -> Vec3 {
    ground(DOORS[d].at) + vec3(0.0, 0.0, 1.1)
}

/// Where a leak comes through the hull: the wall nearest whoever would patch
/// it.
fn hole(r: RoomId) -> Vec3 {
    let t = ROOMS[r].leak;
    let room = &ROOMS[r];
    let at = ground(t);
    let out = if t.y * 2 < room.y * 2 + room.h {
        0.62
    } else {
        -0.62
    };
    at + vec3(0.0, out, 1.15)
}

/// Where a machine is, about where the hands go.
fn works(m: wnrpg_heist::Machine, from: Tile) -> Vec3 {
    let near = m
        .tiles()
        .iter()
        .filter(|t| t.deck == from.deck)
        .min_by_key(|t| t.apart(from));
    ground(near.copied().unwrap_or(from))
}

/// Everything that has to be decided about a shot except where everybody who
/// is not in it is standing.
struct Draft {
    subject: Vec3,
    face: f32,
    other: Option<Vec3>,
    style: Style,
    turn: f32,
    key: f32,
    kick: bool,
    tracks: Vec<Track>,
    fx: Vec<Fx>,
}

impl Draft {
    fn of(who: Id, at: Vec3, face: f32, clip: Clip, style: Style) -> Self {
        Self {
            subject: at,
            face,
            other: None,
            style,
            turn: 0.5,
            key: 0.9,
            kick: false,
            tracks: vec![Track::still(who, at, face, clip)],
            fx: Vec::new(),
        }
    }
}

/// Whoever got the beacon out, and pleased with it.
fn sent(g: &Game, who: Id) -> Draft {
    let tile = g.people[who].at;
    let (at, radio) = (ground(tile), works(wnrpg_heist::Machine::Radio, tile));
    let mut d = Draft::of(who, at, facing(at, radio), Clip::Point, WAIST);
    d.tracks[0] = d.tracks[0].clone().then(0.75, Clip::Cheer, 0);
    d.key = 1.3;
    d.fx.push(Fx::Rings {
        at: 0.35,
        middle: radio + vec3(0.0, 0.0, 1.7),
    });
    d
}

/// Make a moment into a shot, for a panel this much wider than it is tall.
/// `n` is how many panels have come before it, so that they lean by turns.
#[must_use]
pub fn shot(m: &Moment, tall: &Heights, aspect: f32, n: usize) -> Shot {
    let g = &m.before;
    let who = m.who.unwrap_or(0);
    let draft = match &m.kind {
        Kind::Walked { path, run, stopped } => walked(m, who, path, *run, *stopped),
        Kind::Did { act, outcome } => did(m, who, act, *outcome),
        Kind::Interrupted { trouble, .. } | Kind::Staggered(trouble) => caught(g, who, *trouble),
        Kind::Chose { choice, won, .. } => chose(m, who, *choice, *won),
        Kind::Turned { door, .. } => {
            let at = ground(g.people[who].at);
            let face = facing(at, hatch(*door));
            let mut d = Draft::of(who, at, face, Clip::Use, WAIST);
            let near = at.distance(hatch(*door)) < 4.0;
            if near {
                d.other = Some(ground(DOORS[*door].at));
            }
            d.tracks[0] = d.tracks[0].clone().run(Clip::Use, 5.0);
            d.key = 0.7;
            d
        }
        Kind::Swept(p) | Kind::Died(p) | Kind::Mourned(p) | Kind::Defected(p) => somebody(m, *p),
        Kind::BeaconSent => sent(g, who),
        Kind::Flooded { .. }
        | Kind::Loomed(_)
        | Kind::Struck { .. }
        | Kind::Bitten
        | Kind::Ended(_) => room(m),
    };
    let lean = if n % 2 == 0 { 1.0 } else { -1.0 };
    let style = match m.kind {
        // These have a way of looking that is theirs.
        Kind::Interrupted { .. } | Kind::Died(_) | Kind::Mourned(_) | Kind::Defected(_) => {
            draft.style
        }
        _ => draft.style.worth(stakes(m).size),
    };
    let mut camera = place(
        g,
        draft.subject,
        draft.face,
        draft.other,
        style,
        aspect,
        lean,
    );
    if m.kind == Kind::Bitten {
        return bitten(m, aspect);
    }
    if let Kind::Did { act, .. } = m.kind
        && act == Act::Use(Job::Lure)
    {
        over(&mut camera, draft.subject);
    }
    let eye = matches!(m.kind, Kind::Loomed(_));
    let key = if eye {
        camera = outside(m.room);
        camera.shift.y = -0.3;
        1.9
    } else {
        draft.key
    };
    if !eye && !draft.tracks.is_empty() {
        // Nobody's head goes under the roll, or over the top.
        let most = if m.roll.is_some() { 0.17 } else { 0.05 };
        let people: Vec<Pose> = draft
            .tracks
            .iter()
            .map(|k| k.pose(draft.key))
            .filter(|p| p.at.distance(draft.subject) < reach(aspect) + 0.3)
            .collect();
        frame(&mut camera, &people, tall, most, aspect);
    }
    let mut fx = draft.fx;
    drip(m, &camera, &mut fx);
    Shot {
        camera,
        before: m.before.clone(),
        after: m.after.clone(),
        turn: draft.turn,
        key,
        kick: draft.kick,
        tracks: draft.tracks,
        fx,
        alone: false,
        eye,
        jaws: false,
        sea: Sea::Open,
        flat: false,
        bang: None,
    }
}

/// Leaks nobody is at still spray.
fn drip(m: &Moment, camera: &Camera, fx: &mut Vec<Fx>) {
    let g = &m.before;
    for r in g.leaks() {
        let struck = matches!(m.kind, Kind::Struck { room, .. } if room == r);
        let seen = fx
            .iter()
            .any(|f| matches!(f, Fx::Spray { hole: h, .. } if h.distance(hole(r)) < 0.1));
        if !seen
            && !struck
            && r == room_near(super::camera::tile_at(camera.look, g_deck(camera.look)))
        {
            fx.push(Fx::Spray {
                from: -1.0,
                until: 99.0,
                hole: hole(r),
                strength: if g.places[r].slowed { 0.4 } else { 1.0 },
            });
        }
    }
}

/// Look at whoever is at the lever over the top of the torpedo tube.
fn over(camera: &mut Camera, who: Vec3) {
    let on = who + vec3(0.4, 0.0, 1.2);
    camera.eye = on + vec3(1.1, -2.7, 1.25);
    camera.look = on;
    camera.with = on;
    camera.fov = 38.0;
}

/// How high the top of somebody's head is, doing this.
fn top(clip: Clip, tall: f32) -> f32 {
    match clip {
        Clip::Down => 0.5,
        Clip::Kneel | Clip::Crouch => tall * 0.72,
        _ => tall,
    }
}

/// Move the picture over, and stand back if that is not enough, until nobody
/// it is about has lost their head. `most` is how high up the top of a head
/// may be, 0 to 1 from the top.
fn frame(camera: &mut Camera, people: &[Pose], tall: &Heights, most: f32, aspect: f32) {
    let first = camera.fov;
    let side = (0.05 / aspect).min(0.04);
    for _ in 0..10 {
        camera.shift = Vec2::ZERO;
        let lens = camera.lens(aspect);
        let (mut low, mut high) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for p in people {
            let head = p.at + vec3(0.0, 0.0, top(p.clip, tall[p.who]));
            for off in [-0.3, 0.3] {
                if let Some(q) = lens.project(head + lens.right * off) {
                    low = low.min(q);
                    high = high.max(q);
                }
            }
        }
        if !low.is_finite() {
            return;
        }
        // Down only as far as leaves something under the lowest chin.
        let down = (most - low.y).max(0.0);
        let over = if high.x - low.x > side.mul_add(-2.0, 1.0) {
            0.5 - f32::midpoint(low.x, high.x)
        } else {
            (side - low.x).max(0.0) - (high.x - 1.0 + side).max(0.0)
        };
        camera.shift = vec2(over * 2.0, -down * 2.0);
        let fits = down < 0.3 && high.y + down < 0.72 && high.x - low.x < 1.0;
        if fits || camera.fov > first * 1.3 {
            camera.shift.y = camera.shift.y.max(-0.7);
            return;
        }
        camera.fov *= 1.05;
    }
}

const fn g_deck(p: Vec3) -> u8 {
    if p.z > 2.9 { 0 } else { 1 }
}

fn walked(m: &Moment, who: Id, path: &[Tile], run: bool, stopped: Option<Stop>) -> Draft {
    let from = m.before.people[who].at;
    let mut steps = vec![from];
    steps.extend(path);
    // However far they went, the panel shows the end of it.
    let last = steps[steps.len().saturating_sub(4)..].to_vec();
    let end = ground(*last.last().expect("they started somewhere"));
    let way = last
        .iter()
        .rev()
        .nth(1)
        .map_or(end - vec3(0.5, 0.0, 0.0), |t| ground(*t));
    let face = facing(way, end);
    let (clip, pace) = if run {
        (Clip::Run, 0.2)
    } else {
        (Clip::Walk, 0.3)
    };
    let mut track = Track::still(who, ground(last[0]), face, clip);
    for (i, pair) in last.windows(2).enumerate() {
        let (a, b) = (ground(pair[0]), ground(pair[1]));
        let t = i as f32 * pace;
        track = track.turn(t, facing(a, b)).to(t + pace, b);
    }
    let arrive = last.len().saturating_sub(1) as f32 * pace;
    let count = (arrive * DRAWINGS) as usize;
    track.cells = (0..=count)
        .map(|i| (i as f32 / DRAWINGS, clip, i))
        .collect();
    let mut d = Draft::of(who, end, face, clip, if run { LOW } else { WAIST });
    if run {
        d.fx.push(Fx::Speed {
            until: arrive,
            at: end,
            way: (end - way).normalize_or_zero(),
        });
    }
    d.key = arrive + 0.1;
    d.turn = 0.0;
    match stopped {
        Some(Stop::Ambushed(by)) => {
            let from = ground(m.after.people[by].at);
            let there = beside(end, from);
            track = track
                .turn(arrive, facing(end, there))
                .then(arrive, Clip::Stagger, 0)
                .then(arrive + 0.12, Clip::Stagger, 2);
            d.tracks.push(
                Track::still(by, from, facing(from, end), Clip::Crouch)
                    .to(arrive - 0.15, from)
                    .to(arrive, there)
                    .then(arrive - 0.1, Clip::Grab, 1)
                    .then(arrive, Clip::Grab, 2),
            );
            d.other = Some(there);
            d.style = BOTH;
            d.kick = true;
            d.key = arrive + 0.35;
        }
        Some(Stop::Blocked(_)) if path.is_empty() => {
            track = Track::still(who, end, face, Clip::Idle).then(0.4, Clip::Stagger, 0);
        }
        _ => track = track.then(arrive, Clip::Idle, 0),
    }
    d.tracks[0] = track;
    d
}

/// Getting hold of somebody: whoever wins grabs, and whoever loses staggers.
fn scuffle(m: &Moment, who: Id, other: Id, won: bool) -> Draft {
    let (from, to) = (
        ground(m.before.people[who].at),
        ground(m.after.people[who].at),
    );
    let there = ground(m.before.people[other].at);
    let (face, back) = (facing(to, there), facing(there, to));
    let hit = 0.55;
    let near = to.lerp(there, 0.22);
    let mine = Track::still(who, from, facing(from, to), Clip::Run)
        .then(0.1, Clip::Run, 1)
        .then(0.2, Clip::Run, 2)
        .then(0.3, Clip::Run, 3)
        .to(0.4, to)
        .turn(0.4, face)
        .then(0.4, Clip::Grab, 0);
    let mine = if from.distance(to) < 0.1 {
        // Already beside them: a wind-up instead.
        Track::still(who, to, face, Clip::Grab)
    } else {
        mine
    };
    let theirs = Track::still(other, there, back, Clip::Idle);
    let (mine, theirs) = if won {
        (
            mine.then(hit - 0.08, Clip::Grab, 1)
                .then(hit, Clip::Grab, 2)
                .to(hit, near),
            theirs
                .then(hit, Clip::Stagger, 0)
                .then(hit + 0.1, Clip::Stagger, 1)
                .then(hit + 0.35, Clip::Stagger, 2)
                .to(hit, there)
                .to(hit + 0.15, there + (there - to) * 0.12),
        )
    } else {
        (
            mine.then(hit, Clip::Stagger, 0)
                .then(hit + 0.1, Clip::Stagger, 1)
                .then(hit + 0.35, Clip::Stagger, 2),
            theirs
                .then(hit - 0.12, Clip::Grab, 1)
                .then(hit, Clip::Grab, 2)
                .to(hit - 0.1, there)
                .to(hit, there.lerp(to, 0.2)),
        )
    };
    let mut d = Draft::of(who, to, face, Clip::Grab, BOTH);
    d.other = Some(there);
    d.tracks = vec![mine, theirs];
    d.fx.push(Fx::Burst {
        at: hit,
        middle: chest(to.lerp(there, 0.5)),
        size: 0.5,
    });
    d.turn = hit;
    d.key = 1.0;
    d.kick = true;
    d
}

fn shooting(m: &Moment, who: Id, mark: Mark, outcome: Outcome) -> Draft {
    let g = &m.before;
    let at = ground(g.people[who].at);
    let aimed = match mark {
        Mark::Person(p) => chest(ground(g.people[p].at)),
        Mark::Tile(t) => chest(ground(t)),
        Mark::Lamp(r) => LAMPS[r],
        Mark::Machine(x) => works(x, g.people[who].at) + vec3(0.0, 0.0, 1.0),
    };
    // It goes where it really went, not where it was pointed.
    let hit = match outcome {
        Outcome::Stray(p) | Outcome::StrayKilled(p) => chest(ground(g.people[p].at)),
        Outcome::StrayWreck(x) => works(x, g.people[who].at) + vec3(0.0, 0.0, 1.0),
        Outcome::Holed(_) => aimed + (aimed - chest(at)).normalize_or_zero() * 1.4,
        _ => aimed,
    };
    let face = facing(at, aimed);
    let fly = 0.5;
    let mut d = Draft::of(who, at, face, Clip::Shoot, BOTH);
    d.tracks[0] =
        d.tracks[0]
            .clone()
            .then(fly - 0.05, Clip::Shoot, 1)
            .then(fly + 0.35, Clip::Shoot, 0);
    d.fx.push(Fx::Bolt {
        at: fly,
        from: chest(at) + (aimed - chest(at)).normalize_or_zero() * 0.5,
        to: hit,
    });
    d.fx.push(Fx::Burst {
        at: fly + 0.1,
        middle: hit,
        size: 0.6,
    });
    if let Outcome::Hit(p) | Outcome::Killed(p) | Outcome::Stray(p) | Outcome::StrayKilled(p) =
        outcome
    {
        let there = ground(g.people[p].at);
        let end = if m.after.people[p].health == Health::Down {
            Clip::Down
        } else {
            Clip::Stagger
        };
        d.tracks.push(
            Track::still(p, there, facing(there, at), Clip::Idle)
                .then(fly + 0.1, Clip::Stagger, 0)
                .then(fly + 0.2, Clip::Stagger, 1)
                .then(fly + 0.5, end, 2),
        );
    } else if let Mark::Person(p) = mark {
        let there = ground(g.people[p].at);
        d.tracks
            .push(Track::still(p, there, facing(there, at), Clip::Idle).then(fly, Clip::Crouch, 0));
    }
    d.other = Some(hit * vec3(1.0, 1.0, 0.0) + vec3(0.0, 0.0, at.z));
    if matches!(mark, Mark::Lamp(_)) {
        // From under it, with the shooter small beyond.
        d.style = Style {
            tall: 2.5,
            height: 0.6,
            look: 1.45,
            roll: 6.0,
            ..BOTH
        };
    }
    d.turn = fly + 0.1;
    d.key = 1.0;
    d.kick = true;
    d
}

fn did(m: &Moment, who: Id, act: &Act, outcome: Outcome) -> Draft {
    let g = &m.before;
    let tile = g.people[who].at;
    let at = ground(tile);
    match *act {
        Act::Engage(mark) => match outcome {
            Outcome::Pinned(p) | Outcome::Beaten(p) => scuffle(m, who, p, true),
            Outcome::Caught(p) | Outcome::Slipped(p) => scuffle(m, who, p, false),
            _ => {
                let to = ground(m.after.people[who].at);
                let spot = ground(mark.place(g).0);
                let face = facing(to, spot);
                let mut d = Draft::of(who, to, face, Clip::Crouch, WAIST);
                d.tracks[0] = Track::still(who, at, facing(at, to), Clip::Run)
                    .then(0.1, Clip::Run, 2)
                    .then(0.2, Clip::Run, 3)
                    .to(0.35, to)
                    .turn(0.35, face)
                    .then(0.35, Clip::Crouch, 0);
                d
            }
        },
        Act::Shoot(mark) => shooting(m, who, mark, outcome),
        Act::Breach(door) => {
            let there = ground(DOORS[door].at);
            let face = facing(at, there);
            let mut d = Draft::of(who, at, face, Clip::Swing, LOW);
            let near = at.lerp(there, 0.15);
            d.tracks[0] = Track::still(who, at, face, Clip::Swing)
                .then(0.36, Clip::Swing, 1)
                .then(0.43, Clip::Swing, 2)
                .then(0.62, Clip::Swing, 3)
                .to(0.36, at)
                .to(0.43, near);
            d.other = Some(there);
            d.fx.push(Fx::Burst {
                at: 0.43,
                middle: hatch(door) + (at - there) * 0.3,
                size: 0.75,
            });
            d.turn = 0.5;
            d.key = 0.95;
            d.kick = true;
            d
        }
        Act::Use(job) => {
            let desk = job.machine(g, who).map(|x| works(x, tile));
            let face = desk.map_or(0.0, |x| facing(at, x));
            let mut d = Draft::of(who, at, face, Clip::Use, WAIST);
            d.tracks[0] = d.tracks[0].clone().run(Clip::Use, 6.0);
            d.turn = 0.6;
            d.key = 0.85;
            if let Some(by) = g.people[who].held {
                let there = ground(g.people[by].at);
                d.other = Some(there);
                d.style = BOTH;
            }
            d
        }
        Act::Mend(mend) => mending(m, who, mend, outcome),
        Act::Order(p, demand) => {
            let there = ground(g.people[p].at);
            let (face, back) = (facing(at, there), facing(there, at));
            let clip = if ROLES[who].armed {
                Clip::Shoot
            } else {
                Clip::Point
            };
            let mut d = Draft::of(p, there, back, Clip::Idle, BOTH);
            d.other = Some(at);
            let yes = matches!(outcome, Outcome::Obeyed(_));
            let theirs = Track::still(p, there, back, Clip::Idle);
            d.tracks = vec![
                if yes {
                    let hands = matches!(demand, Demand::StepAway | Demand::GoTo(_));
                    let end = usize::from(hands);
                    theirs
                        .then(0.5, Clip::HandsUp, 0)
                        .then(0.65, Clip::HandsUp, end)
                } else {
                    theirs.then(0.55, Clip::Point, 0)
                },
                Track::still(who, at, face, clip),
            ];
            d.turn = 0.55;
            d.key = 0.95;
            d
        }
        Act::Walk(_) | Act::Focus | Act::Busy => Draft::of(who, at, -60.0, Clip::Brace, CLOSE),
    }
}

fn mending(m: &Moment, who: Id, mend: Mend, outcome: Outcome) -> Draft {
    let g = &m.before;
    let tile = g.people[who].at;
    let at = ground(tile);
    match mend {
        Mend::Leak(r) => {
            let there = hole(r);
            let face = facing(at, there);
            let mut d = Draft::of(who, at, face, Clip::Brace, WAIST);
            d.tracks[0] = Track::still(who, at, face, Clip::Brace)
                .then(0.3, Clip::Grab, 1)
                .then(0.5, Clip::Brace, 0);
            let held = matches!(outcome, Outcome::Patched(_));
            let strength = f32::from(g.places[r].breach) * 0.5;
            d.fx.push(Fx::Spray {
                from: -1.0,
                until: if held { 0.7 } else { 99.0 },
                hole: there,
                strength: strength.clamp(0.6, 1.5),
            });
            // Whoever else is at it is in it.
            let mate = (0..g.people.len())
                .find(|&o| o != who && g.up(o) && g.people[o].at.touches(ROOMS[r].leak));
            if let Some(o) = mate {
                let p = ground(g.people[o].at);
                d.other = Some(p);
                d.style = BOTH;
                d.tracks
                    .push(Track::still(o, p, facing(p, there), Clip::Brace));
            }
            d.turn = 0.7;
            d
        }
        Mend::Machine(x) => {
            let face = facing(at, works(x, tile));
            let mut d = Draft::of(who, at, face, Clip::Use, WAIST);
            d.tracks[0] = d.tracks[0].clone().run(Clip::Use, 6.0);
            d
        }
        Mend::Person(p) => {
            let there = ground(g.people[p].at);
            if p == who {
                return Draft::of(who, at, -60.0, Clip::Kneel, WAIST);
            }
            let mut d = Draft::of(who, at, facing(at, there), Clip::Kneel, BOTH);
            d.other = Some(there);
            let up = m.after.people[p].health > Health::Down;
            let first = if g.people[p].health == Health::Down {
                Clip::Down
            } else {
                Clip::Stagger
            };
            d.tracks
                .push(Track::still(p, there, facing(there, at), first).then(
                    0.65,
                    if up { Clip::Idle } else { Clip::Down },
                    0,
                ));
            d
        }
    }
}

/// It has gone wrong for somebody.
fn caught(g: &Game, who: Id, trouble: Trouble) -> Draft {
    let at = ground(g.people[who].at);
    let other = match trouble {
        Trouble::Grabbed(by) => Some(by),
        Trouble::Gone(p) => p.filter(|&p| g.people[p].at.deck == g.people[who].at.deck),
        _ => None,
    };
    let there = other
        .map(|o| ground(g.people[o].at))
        .map(|t| match trouble {
            Trouble::Grabbed(_) => beside(at, t),
            _ => t,
        });
    let face = match trouble {
        Trouble::Shut(d) => facing(at, hatch(d)),
        _ => there.map_or(-60.0, |t| facing(at, t)),
    };
    let mut d = Draft::of(who, at, face, Clip::Stagger, WAIST);
    d.tracks[0] = Track::still(who, at, face, Clip::Idle)
        .then(0.3, Clip::Stagger, 0)
        .then(0.42, Clip::Stagger, 1)
        .then(0.7, Clip::Stagger, 2);
    if let (Trouble::Grabbed(by), Some(t)) = (trouble, there) {
        let back = facing(t, at);
        d.tracks.push(
            Track::still(by, t, back, Clip::Grab)
                .then(0.22, Clip::Grab, 1)
                .then(0.3, Clip::Grab, 2)
                .to(0.2, t)
                .to(0.3, t.lerp(at, 0.2)),
        );
        d.other = Some(t);
        d.style = Style {
            roll: -11.0,
            ..BOTH
        };
        d.kick = true;
        d.fx.push(Fx::Burst {
            at: 0.3,
            middle: chest(at.lerp(t, 0.5)),
            size: 0.45,
        });
    }
    if let Trouble::Shut(door) = trouble {
        d.other = Some(ground(DOORS[door].at));
    }
    d.key = 0.75;
    d
}

/// What they did about it.
fn chose(m: &Moment, who: Id, choice: Choice, won: bool) -> Draft {
    let (g, after) = (&m.before, &m.after);
    let at = ground(g.people[who].at);
    let holder = g.people[who].held;
    match (choice, holder) {
        (Choice::BreakFree, Some(by)) => {
            let t = beside(at, ground(g.people[by].at));
            let (face, back) = (facing(at, t), facing(t, at));
            let mut d = Draft::of(who, at, face, Clip::Stagger, BOTH);
            d.other = Some(t);
            d.kick = won;
            d.tracks = if won {
                vec![
                    Track::still(who, at, face, Clip::Stagger)
                        .then(0.3, Clip::Crouch, 0)
                        .then(0.55, Clip::Idle, 0)
                        .to(0.3, at)
                        .to(0.5, at + (at - t) * 0.25),
                    Track::still(by, t, back, Clip::Grab)
                        .then(0.35, Clip::Stagger, 0)
                        .then(0.5, Clip::Stagger, 1)
                        .then(0.7, Clip::Stagger, 2),
                ]
            } else {
                vec![
                    Track::still(who, at, face, Clip::Stagger)
                        .then(0.25, Clip::Stagger, 1)
                        .then(0.4, Clip::Stagger, 0)
                        .then(0.6, Clip::Stagger, 2),
                    Track::still(by, t, back, Clip::Grab).then(0.1, Clip::Grab, 2),
                ]
            };
            d
        }
        (Choice::CallFriend(f), Some(by)) => {
            let t = ground(g.people[by].at);
            let (from, to) = (ground(g.people[f].at), ground(after.people[f].at));
            let mut d = Draft::of(f, to, facing(to, t), Clip::Run, BOTH);
            d.other = Some(t);
            d.kick = true;
            // Up the ladder, if that is the way they came.
            let start = if (from.z - to.z).abs() > 1.0 {
                to - vec3(0.0, 0.0, 1.2)
            } else {
                to + (from - to).clamp_length_max(2.0)
            };
            d.tracks = vec![
                Track::still(f, start, facing(start, to), Clip::Run)
                    .then(0.1, Clip::Run, 1)
                    .then(0.2, Clip::Run, 2)
                    .then(0.3, Clip::Run, 3)
                    .to(0.4, to)
                    .turn(0.4, facing(to, t))
                    .then(0.4, Clip::Grab, 1)
                    .then(0.5, Clip::Grab, 2),
                Track::still(by, t, facing(t, at), Clip::Grab)
                    .turn(0.45, facing(t, to))
                    .then(0.5, Clip::Stagger, 0)
                    .then(0.6, Clip::Stagger, 1),
                Track::still(who, at, facing(at, t), Clip::Stagger).then(0.6, Clip::Idle, 0),
            ];
            d.fx.push(Fx::Burst {
                at: 0.5,
                middle: chest(to.lerp(t, 0.5)),
                size: 0.45,
            });
            d
        }
        (Choice::PushThrough, _) => {
            let to = ground(after.people[who].at);
            let face = facing(at, to);
            let mut d = Draft::of(who, to, face, Clip::Run, LOW);
            let from = to + (at - to).clamp_length_max(2.2);
            d.tracks[0] = Track::still(who, from, face, Clip::Run)
                .then(0.15, Clip::Run, 1)
                .then(0.3, Clip::Run, 2)
                .then(0.45, Clip::Run, 3)
                .then(0.6, Clip::Stagger, 1)
                .to(0.6, to);
            d
        }
        (Choice::Listen(door), _) => {
            let at = ground(after.people[who].at);
            let face = facing(at, hatch(door));
            let mut d = Draft::of(who, at, face, Clip::Crouch, WAIST);
            d.other = Some(ground(DOORS[door].at));
            d
        }
        (Choice::Drop, _) => Draft::of(who, at, -60.0, Clip::Crouch, WAIST),
        _ => Draft::of(who, at, -60.0, Clip::Brace, CLOSE),
    }
}

/// Something that happens to one person.
fn somebody(m: &Moment, p: Id) -> Draft {
    let g = &m.before;
    let at = ground(g.people[p].at);
    let mut d = Draft::of(p, at, -60.0, Clip::Stagger, WAIST);
    match m.kind {
        Kind::Died(_) => {
            d.style = ROOM;
            d.tracks[0] = Track::still(p, at, -60.0, Clip::Down);
            d.turn = 9.0;
            d.key = 1.6;
        }
        Kind::Mourned(_) => {
            d.style = CLOSE;
            d.tracks[0] = Track::still(p, at, -60.0, Clip::Idle).then(0.8, Clip::Kneel, 0);
            d.key = 1.6;
        }
        Kind::Defected(_) => {
            // Across the room from whoever they came with.
            d.style = Style { roll: 0.0, ..BOTH };
            let friend = (0..g.people.len())
                .filter(|&o| o != p && g.up(o) && m.after.people[o].side != m.after.people[p].side)
                .min_by_key(|&o| g.people[o].at.apart(g.people[p].at));
            let there = friend.map(|o| ground(g.people[o].at));
            let face = there.map_or(-60.0, |t| facing(at, t));
            d.face = face;
            d.tracks[0] = Track::still(p, at, face + 180.0, Clip::Idle).turn(0.8, face);
            d.turn = 0.8;
            d.key = 2.2;
        }
        _ => {
            d.tracks[0] = Track::still(p, at, -60.0, Clip::Idle)
                .then(0.3, Clip::Stagger, 0)
                .then(0.45, Clip::Stagger, 1)
                .then(0.7, Clip::Stagger, 2);
        }
    }
    d
}

/// Something that happens to a room.
fn room(m: &Moment) -> Draft {
    let r = m.room;
    let middle = ground(ROOMS[r].middle());
    let mut d = Draft::of(0, middle, 90.0, Clip::Idle, ROOM);
    d.tracks.clear();
    d.other = Some(ground(ROOMS[r].leak));
    if let Kind::Struck { .. } = m.kind {
        d.kick = true;
        d.turn = 0.45;
        d.key = 1.0;
        d.style = Style {
            tall: 3.2,
            height: 1.2,
            look: 0.9,
            roll: 10.0,
            ..ROOM
        };
        d.fx.push(Fx::Burst {
            at: 0.45,
            middle: hole(r),
            size: 1.0,
        });
        d.fx.push(Fx::Spray {
            from: 0.5,
            until: 99.0,
            hole: hole(r),
            strength: 1.4,
        });
        for (who, p) in m.before.people.iter().enumerate() {
            if !p.dead && p.health > Health::Down && m.before.room_of(who) == r {
                let at = ground(p.at);
                d.tracks.push(
                    Track::still(who, at, facing(at, hole(r)), Clip::Idle)
                        .then(0.45, Clip::Stagger, 0)
                        .then(0.55, Clip::Stagger, 1)
                        .then(0.9, Clip::Stagger, 2),
                );
            }
        }
    }
    d
}

/// The whole ship, for the cover.
#[must_use]
pub fn outward(g: &Game, aspect: f32) -> Shot {
    let mut s = portrait(g, 0, 1.0, 0.0, 1.0);
    s.camera = outside(wnrpg_heist::deck::COMMS);
    // All of it, however narrow the window is. Where there is room, the title
    // has the other side.
    let wide = (2.5 / aspect).max(1.0);
    let over = if aspect > 1.2 { 0.2 } else { 0.0 };
    s.camera.shift = vec2(over, -0.42);
    s.camera.fov = (15.0f32.to_radians().tan() * wide).atan().to_degrees() * 2.0;
    s.tracks.clear();
    s.before.lure = 1;
    s.after.lure = 1;
    s
}

/// Somebody on the cover: who, where their feet are in half-pictures from
/// the middle and up, and how much of its height a metre of them is.
type Star = (Id, Vec2, f32);

/// The cover: the three of them, in front of what they are after. It is the
/// same whatever state the ship inside is in.
#[must_use]
pub fn cover(aspect: f32) -> Shot {
    let mut s = outward(&Game::new(0), aspect);
    let c = &mut s.camera;
    let wide = aspect > 1.2;
    let cast: [Star; 3] = if wide {
        c.shift = vec2(0.14, -0.46);
        [
            (2, vec2(-0.1, -1.62), 0.49),
            (0, vec2(-0.42, -1.92), 0.6),
            (1, vec2(-0.74, -1.66), 0.6),
        ]
    } else {
        c.shift = vec2(0.0, 0.0);
        [
            (2, vec2(0.52, -1.0), 0.29),
            (0, vec2(0.04, -1.2), 0.37),
            (1, vec2(-0.5, -1.13), 0.34),
        ]
    };
    let lens = c.lens(1.0);
    // In front of the ship, and past where the picture starts.
    let far = 9.0;
    let half = (c.fov * 0.5).to_radians().tan();
    for (n, (who, feet, metre)) in cast.into_iter().enumerate() {
        let near = 0.4f32.mul_add(-(n as f32), far);
        let size = half * near;
        let feet = (feet - c.shift) * vec2(aspect, 1.0) * size;
        let at = lens.eye - lens.back * near + lens.right * feet.x + lens.up * feet.y;
        let mut track = Track::still(who, at, 0.0, Clip::Cover);
        // Not mirrored.
        let to_eye = (lens.eye.y - at.y).atan2(lens.eye.x - at.x).to_degrees();
        track = track.turn(0.0, to_eye - 24.0);
        track.grow = metre * 2.0 * size;
        s.tracks.push(track);
    }
    s
}

/// Wide, from out in the water, with the ship small.
fn outside(r: RoomId) -> Camera {
    let at = ground(ROOMS[r].middle()) + vec3(0.0, 0.0, 1.0);
    let side = if ROOMS[r].y < 4 { 1.0 } else { -1.0 };
    let look = vec3(at.x.lerp(10.0, 0.5), 4.5, 2.6);
    Camera {
        eye: look + vec3(4.0, side * 26.0, 3.0),
        look,
        fov: 34.0,
        roll: 3.0 * side,
        inside: false,
        // The peel follows whoever the camera is with, and it is with
        // nobody, so it is too small to see and the hull stays shut.
        with: look,
        pulled: -0.62,
        shift: macroquad::math::Vec2::ZERO,
    }
}

/// It goes for the lure, and the lure is all it gets.
fn bitten(m: &Moment, aspect: f32) -> Shot {
    let mut s = outward(&m.before, aspect);
    s.before = m.before.clone();
    s.after = m.after.clone();
    s.camera = Camera {
        eye: LURE + vec3(5.5, -9.5, -1.2),
        look: LURE + vec3(-1.6, 0.0, 0.3),
        fov: 44.0,
        roll: -8.0,
        inside: false,
        with: LURE,
        pulled: -0.62,
        shift: Vec2::ZERO,
    };
    s.eye = false;
    s.jaws = true;
    s.turn = deep::BITE;
    s.key = deep::BITE + 0.5;
    s.kick = true;
    s
}

/// How it ended, from out in the water. Pulls back from the ship until there
/// is no missing where it is.
#[must_use]
pub fn ending(g: &Game, end: End, aspect: f32) -> Shot {
    let mut s = outward(g, aspect);
    s.key = 4.5;
    match end {
        End::Arrived => s.sea = Sea::Bottle,
        End::Overrun => {}
        End::Sunk => {
            s.eye = true;
            s.sea = Sea::Floor;
            for p in &mut s.before.places {
                p.lamp = Lamp::Off;
            }
            s.after = s.before.clone();
            s.camera.roll = 17.0;
        }
    }
    s.camera = backing(&s.camera, end, aspect, 0.0);
    s
}

/// The camera for an ending, some way through pulling back.
#[must_use]
pub fn backing(from: &Camera, end: End, aspect: f32, t: f32) -> Camera {
    let t = t.clamp(0.0, 1.0);
    let t = t * t * 2.0f32.mul_add(-t, 3.0);
    let (near, far) = match end {
        End::Arrived => ((19.0, 14.0), (20.5, 92.0)),
        End::Overrun => ((12.0, 26.0), (6.0, 50.0)),
        End::Sunk => ((12.0, 34.0), (9.0, 62.0)),
    };
    let dist = 50.0;
    let x = near.0.lerp(far.0, t);
    let wide = near.1.lerp(far.1, t);
    // Wide enough across, and on a tall screen no taller than there is
    // anything to see. A bottle stands on end there, or it would not fit.
    let on_end = end == End::Arrived && aspect < 0.8;
    let most = if on_end { 64.0 } else { 50.0 };
    let half = (wide * 0.5 / aspect).min(most) / dist;
    let roll = if on_end { -60.0 * t } else { from.roll };
    let look = vec3(x, 4.5, 4.2);
    Camera {
        eye: look + vec3(0.0, -dist, 2.5),
        look,
        fov: half.atan().to_degrees() * 2.0,
        with: look,
        roll,
        // Clear of the faces along the bottom.
        shift: if on_end {
            vec2(0.1, 0.14) * t
        } else {
            Vec2::ZERO
        },
        ..from.clone()
    }
}

trait Lerp {
    fn lerp(self, to: Self, t: f32) -> Self;
}
impl Lerp for f32 {
    fn lerp(self, to: Self, t: f32) -> Self {
        (to - self).mul_add(t, self)
    }
}

/// A picture of something that has not happened yet, for a planned panel.
#[must_use]
pub fn planned(g: &Game, who: Id, act: &Act, tall: &Heights, aspect: f32, n: usize) -> Shot {
    let mut after = g.clone();
    let kind = if let Act::Walk(to) = *act {
        let path = g.reach(who).path(to);
        after.people[who].at = to;
        Kind::Walked {
            run: path.len() > 2,
            path,
            stopped: None,
        }
    } else {
        let outcome = wnrpg_heist::act::perform(&mut after, who, act, true);
        Kind::Did { act: *act, outcome }
    };
    let m = Moment {
        beat: 0,
        who: Some(who),
        room: g.room_of(who),
        kind,
        roll: None,
        before: g.clone(),
        after,
    };
    shot(&m, tall, aspect, n)
}

/// Somebody where they are, from head to foot, before anything has happened.
#[must_use]
pub fn standing(g: &Game, who: Id, tall: &Heights, aspect: f32, n: usize) -> Shot {
    let at = ground(g.people[who].at);
    // Facing into the room, which is where there is room for a camera.
    let into = ground(ROOMS[g.room_of(who)].middle());
    let face = if into.distance(at) > 0.8 {
        facing(at, into)
    } else {
        -90.0
    };
    let lean = if n % 2 == 0 { 1.0 } else { -1.0 };
    // Hats and all, and the floor they are standing on.
    let style = Style {
        tall: tall[who] + 0.75,
        look: tall[who] * 0.5,
        ..HERO
    };
    let camera = place(g, at, face, None, style, aspect, lean);
    let eye = facing(at, vec3(camera.eye.x, camera.eye.y, at.z));
    // The drawing from the cover, the right way round.
    let track = Track::still(who, at, eye - 24.0, Clip::Cover);
    Shot {
        camera,
        before: g.clone(),
        after: g.clone(),
        turn: 0.0,
        key: 0.5,
        kick: false,
        tracks: vec![track],
        fx: Vec::new(),
        alone: true,
        eye: false,
        jaws: false,
        sea: Sea::Open,
        flat: false,
        bang: None,
    }
}

/// Somebody's face, for a tab or for talking. The camera stands just to one
/// side of where they are looking, and the top of their head, `head` metres
/// up, is just inside the picture.
#[must_use]
pub fn portrait(g: &Game, who: Id, head: f32, turn: f32, tall: f32) -> Shot {
    let at = ground(g.people[who].at);
    let angle = (-60.0 + turn).to_radians();
    let look = at + vec3(0.0, 0.0, tall.mul_add(-0.43, head));
    let fov: f32 = 30.0;
    let dist = tall / (2.0 * (fov * 0.5).to_radians().tan());
    Shot {
        camera: Camera {
            eye: look + vec3(angle.cos(), angle.sin(), 0.02) * dist,
            look,
            fov,
            roll: 0.0,
            inside: true,
            with: look,
            pulled: 0.0,
            shift: macroquad::math::Vec2::ZERO,
        },
        before: g.clone(),
        after: g.clone(),
        turn: 0.0,
        key: 0.0,
        kick: false,
        tracks: vec![Track::still(
            who,
            at,
            -60.0,
            Clip::Bust(scene::look(g, who)),
        )],
        fx: Vec::new(),
        alone: true,
        eye: false,
        jaws: false,
        sea: Sea::Open,
        flat: false,
        bang: None,
    }
}

impl Shot {
    /// For a portrait: another face.
    pub fn look(&mut self, look: Look) {
        for t in &mut self.tracks {
            t.cells = vec![(0.0, Clip::Bust(look), 0)];
        }
    }

    /// Who has a part in it, in the order [`Shot::people`] has them.
    #[must_use]
    pub fn cast(&self) -> Vec<Id> {
        self.poses(self.key).iter().map(|p| p.who).collect()
    }

    /// Where in the picture everybody is at its key pose, 0 to 1: the box
    /// round their head, and the box round the rest of them.
    #[must_use]
    pub fn people(&self, tall: &Heights, aspect: f32) -> Vec<(Rect, Rect)> {
        let lens = self.camera.lens(aspect);
        let mut out = Vec::new();
        for p in self.poses(self.key) {
            let tall = top(p.clip, tall[p.who]);
            let span = |from: f32, to: f32, half: f32| {
                let a = lens.project(p.at + vec3(0.0, 0.0, from))?;
                let b = lens.project(p.at + vec3(0.0, 0.0, to))?;
                let metre = (a.y - b.y).abs() / (to - from).max(0.1) / aspect;
                let x = f32::midpoint(a.x, b.x) - half * metre;
                Some(Rect::new(x, b.y, half * metre * 2.0, (a.y - b.y).max(0.0)))
            };
            let chin = (tall - 0.6).max(0.1);
            out.extend(span(chin, tall, 0.28).zip(span(0.0, chin, 0.34)));
        }
        out
    }

    /// The ship at this point in it.
    #[must_use]
    pub const fn ship(&self, t: f32) -> &Game {
        if t < self.turn {
            &self.before
        } else {
            &self.after
        }
    }

    /// Everybody in it, at this point in it.
    #[must_use]
    pub fn poses(&self, t: f32) -> Vec<Pose> {
        let mut out: Vec<Pose> = self.tracks.iter().map(|k| k.pose(t)).collect();
        if self.alone || self.eye || self.jaws {
            return out;
        }
        let g = self.ship(t);
        let deck = g_deck(self.camera.look);
        let here = super::camera::tile_at(self.camera.look, deck);
        let room = room_near(here);
        for mut p in resting(g) {
            let at = g.people[p.who].at;
            let near = at.deck == deck
                && (g.room_of(p.who) == room || g.sees(here, at))
                && !in_front(
                    p.at,
                    self.camera.look * vec3(1.0, 1.0, 0.0) + vec3(0.0, 0.0, p.at.z),
                    self.camera.eye,
                );
            if near && !out.iter().any(|o| o.who == p.who) {
                p.frame = (t * 1.6) as usize;
                out.push(p);
            }
        }
        out
    }

    /// The marks in the air at this point in it.
    #[must_use]
    pub fn marks(&self, t: f32, ink: &Palette) -> Vec<Corner> {
        let mut out = Vec::new();
        let back = (self.camera.eye - self.camera.look).normalize_or_zero();
        let right = vec3(0.0, 0.0, 1.0).cross(back).normalize_or_zero();
        let up = back.cross(right);
        let beat = (t * DRAWINGS).floor() as u32;
        for f in &self.fx {
            match *f {
                Fx::Bolt { at, from, to } => {
                    let age = t - at;
                    if (0.0..0.16).contains(&age) {
                        let way = (to - from).normalize_or_zero();
                        let side = way.cross(back).normalize_or_zero();
                        let head = from.lerp(to, (age / 0.1).min(1.0));
                        let tail = head - way * 1.6;
                        blade(&mut out, tail, head, side * 0.06, ink.ink);
                        blade(&mut out, tail, head, side * 0.03, PAPER);
                    }
                }
                Fx::Burst { at, middle, size } => {
                    let age = t - at;
                    if (0.0..0.3).contains(&age) {
                        let grow = size * if age < 0.1 { 1.0 } else { 0.7 };
                        let at = middle + back * 0.35;
                        star(&mut out, at, right, up, grow * 1.18, beat, ink.ink);
                        star(&mut out, at + back * 0.01, right, up, grow, beat, ink.pick);
                        star(
                            &mut out,
                            at + back * 0.02,
                            right,
                            up,
                            grow * 0.6,
                            beat,
                            PAPER,
                        );
                    }
                }
                Fx::Spray {
                    from,
                    until,
                    hole,
                    strength,
                } => {
                    if t >= from && t < until {
                        spray(
                            &mut out,
                            hole,
                            (right, back, self.camera.eye),
                            strength,
                            beat,
                            ink,
                        );
                    }
                }
                Fx::Speed { until, at, way } => {
                    if t < until {
                        for i in 0..7u32 {
                            let k = noise(i, beat);
                            let off = up * (0.3 + 1.5 * noise(i, 91)) - way * (1.0 + 1.6 * k);
                            let start = at + off + back * 0.2;
                            blade(&mut out, start - way * 0.9, start, up * 0.016, ink.rim);
                        }
                    }
                }
                Fx::Rings { at, middle } => {
                    let age = t - at;
                    if age > 0.0 {
                        for i in 0..3 {
                            let r = (age * 1.4 + i as f32 * 0.45) % 1.35;
                            ring(&mut out, middle + back * 0.2, right, up, r, ink.screen);
                        }
                    }
                }
            }
        }
        self.surroundings(&mut out, (right, up, back), t, ink);
        out
    }
}

impl Shot {
    /// Whatever is out there, and the runes over it.
    fn surroundings(
        &self,
        out: &mut Vec<Corner>,
        (right, up, back): (Vec3, Vec3, Vec3),
        t: f32,
        ink: &Palette,
    ) {
        match self.sea {
            Sea::Open => {}
            Sea::Floor => deep::beyond(out, ink),
            Sea::Bottle => deep::bottle(out, t, ink),
        }
        if self.eye {
            let on = deep::Sheet {
                at: self.camera.look,
                right,
                up,
                back,
            };
            deep::watcher(out, on, t, ink);
        }
        if self.jaws {
            let on = deep::Sheet {
                at: LURE,
                right,
                up,
                back,
            };
            deep::bite(out, on, t, ink);
        }
        if let Some(b) = self.bang.as_ref().filter(|_| t >= self.turn) {
            self.shout(out, b, t - self.turn, ink);
        }
        if self.sea == Sea::Floor {
            deep::floor(out, ink);
        }
    }

    /// Runes on the inside of the lens. Marks go down before people do, so
    /// everybody stands in front of them, and nothing else can.
    fn shout(&self, out: &mut Vec<Corner>, b: &Bang, since: f32, ink: &Palette) {
        let c = &self.camera;
        let lens = c.lens(1.0);
        let near = if c.inside { 0.3 } else { 5.0 };
        let half = (c.fov * 0.5).to_radians().tan() * near;
        let put = |p: Vec2, over: f32| {
            let p = p - vec2(0.0, c.shift.y);
            lens.eye - lens.back * near.mul_add(1.0, -over * near)
                + (lens.right * p.x + lens.up * p.y) * half
        };
        // It lands big, and is all there two drawings later.
        let grow = match (since * DRAWINGS) as u32 {
            0 => 0.7,
            1 => 1.16,
            _ => 1.0,
        };
        let s = b.size * grow / letters::DEEP;
        let all = letters::wide(b.text);
        let along = Vec2::from_angle(b.turn);
        let over = along.perp();
        // It gets bigger as it goes, and bends up at the end.
        let point = |p: Vec2| {
            let t = p.x / all;
            let size = s * 0.42f32.mul_add(t, 1.0);
            b.at + along * (p.x * s * 0.42f32.mul_add(t * 0.5, 1.0))
                + over * ((t * t).mul_add(all * 0.09 * s, -p.y * size))
        };
        for (edge, near, colour) in [(1.9_f32, 0.0, ink.ink), (0.0, 0.01, ink.pick)] {
            for line in letters::strokes(b.text) {
                let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
                let mut so_far = 0.0;
                for w in line.windows(2) {
                    // A brush: it goes on heavy and comes off light.
                    let mut brush = |d: f32| {
                        so_far += d;
                        s * (1.35f32.mul_add(-(so_far / long), 2.5) + edge)
                    };
                    let (a, z) = (brush(0.0), brush(w[0].distance(w[1])));
                    let (from, to) = (point(w[0]), point(w[1]));
                    let way = (to - from).normalize_or_zero();
                    let side = way.perp();
                    let (from, to) = (from - way * a * 0.7, to + way * z * 0.7);
                    let quad = [
                        from - side * a,
                        to - side * z,
                        to + side * z,
                        from + side * a,
                    ];
                    square(out, quad.map(|p| put(p, near)), colour);
                }
            }
        }
    }
}

/// A number from 0 to 1 that looks like chance and is not.
fn noise(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    (h % 1000) as f32 / 1000.0
}

fn corner(at: Vec3, c: macroquad::color::Color) -> Corner {
    let byte = |v: f32| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    Corner {
        at: at.to_array(),
        colour: [byte(c.r), byte(c.g), byte(c.b), byte(c.a)],
    }
}

/// A triangle, for anybody who wants to draw in the ship.
pub fn triangle(out: &mut Vec<Corner>, points: [Vec3; 3], c: macroquad::color::Color) {
    out.extend(points.map(|p| corner(p, c)));
}

/// A flat four-sided piece.
pub fn square(out: &mut Vec<Corner>, p: [Vec3; 4], c: macroquad::color::Color) {
    triangle(out, [p[0], p[1], p[2]], c);
    triangle(out, [p[0], p[2], p[3]], c);
}

/// A stroke that comes to a point.
fn blade(out: &mut Vec<Corner>, tail: Vec3, head: Vec3, half: Vec3, c: macroquad::color::Color) {
    let neck = tail.lerp(head, 0.8);
    triangle(out, [tail - half * 0.4, neck - half, neck + half], c);
    triangle(out, [tail - half * 0.4, neck + half, tail + half * 0.4], c);
    triangle(out, [neck - half * 1.6, head, neck + half * 1.6], c);
}

fn star(
    out: &mut Vec<Corner>,
    at: Vec3,
    right: Vec3,
    up: Vec3,
    size: f32,
    beat: u32,
    c: macroquad::color::Color,
) {
    const POINTS: u32 = 11;
    let tip = |i: u32| {
        let a = i as f32 * std::f32::consts::PI / POINTS as f32 + beat as f32 * 0.4;
        let long = if i % 2 == 0 {
            0.7 + 0.5 * noise(i, beat)
        } else {
            0.36
        };
        at + (right * a.cos() + up * a.sin()) * (size * long)
    };
    for i in 0..POINTS * 2 {
        triangle(out, [at, tip(i), tip((i + 1) % (POINTS * 2))], c);
    }
}

/// Water through a hole in the hull, into the room and down.
fn spray(
    out: &mut Vec<Corner>,
    hole: Vec3,
    (right, back, eye): (Vec3, Vec3, Vec3),
    strength: f32,
    beat: u32,
    ink: &Palette,
) {
    let into = if hole.y > 4.5 {
        vec3(0.0, -1.0, 0.0)
    } else {
        vec3(0.0, 1.0, 0.0)
    };
    let low = floor(g_deck(hole)) + 0.03;
    for i in 0..26 {
        let t = (noise(i, 7) + beat as f32 * 0.23).fract();
        let spread = (noise(i, 13) - 0.5) * 1.1;
        let lift = (noise(i, 29) - 0.25) * 0.9;
        let along = into * (1.7 * t * strength) + vec3(spread * t * strength, 0.0, 0.0);
        let fall = vec3(0.0, 0.0, lift.mul_add(t, -1.5 * t * t));
        let p = hole + along + fall;
        if p.z < low {
            continue;
        }
        // Right in front of the camera a drop is still only a drop.
        let near = (p.distance(eye) / 2.2).clamp(0.08, 1.0);
        let size = (0.02 + 0.07 * noise(i, 3)) * strength.max(0.6) * near;
        let up = right.cross(-back);
        let c = if i % 3 == 0 { ink.water[3] } else { PAPER };
        let s = size * 1.3;
        square(
            out,
            [p - right * s, p + up * s, p + right * s, p - up * s],
            ink.water[1],
        );
        let p = p + back * 0.01;
        square(
            out,
            [
                p - right * size * 0.8,
                p + up * size * 0.8,
                p + right * size * 0.8,
                p - up * size * 0.8,
            ],
            c,
        );
    }
}

/// The lamps hanging near whoever the camera is with. The mesh has none, and
/// they are things to shoot.
pub fn lamps(out: &mut Vec<Corner>, g: &Game, camera: &Camera, ink: &Palette) {
    if camera.pulled < 0.0 {
        // From out in the water they are behind glass.
        return;
    }
    let back = (camera.eye - camera.look).normalize_or_zero();
    let right = vec3(0.0, 0.0, 1.0).cross(back).normalize_or_zero();
    let up = vec3(0.0, 0.0, 1.0);
    let low = camera.deck();
    for (r, at) in LAMPS.into_iter().enumerate() {
        let near = at.distance(camera.with) < 7.0 || camera.pulled > 0.0;
        let here = camera.pulled > 0.0 || (at.z - low - 1.2).abs() < 1.6;
        if r == deck::ENGINE_LOW || !near || !here {
            continue;
        }
        let lit = match g.places[r].lamp {
            Lamp::On => Some(ink.light),
            Lamp::Off => Some(ink.sea[2]),
            Lamp::Broken => None,
        };
        let mut shade = |grow: f32, near: f32, c| {
            let p = at + back * near;
            let (top, wide) = (0.09 + grow, 0.27 + grow);
            let shape = [
                p - right * wide - up * grow,
                p + right * wide - up * grow,
                p + right * top + up * (0.2 + grow),
                p - right * top + up * (0.2 + grow),
            ];
            square(out, shape, c);
            let cord = [
                p - right * (0.012 + grow * 0.5) + up * 0.2,
                p + right * (0.012 + grow * 0.5) + up * 0.2,
                p + right * (0.012 + grow * 0.5) + up * 0.42,
                p - right * (0.012 + grow * 0.5) + up * 0.42,
            ];
            square(out, cord, c);
        };
        shade(0.035, 0.0, ink.ink);
        shade(0.0, 0.02, ink.teal);
        if let Some(c) = lit {
            for (size, near, c) in [(0.165, 0.005, ink.ink), (0.13, 0.015, c)] {
                let p = at + back * near - up * 0.02;
                for i in 0..10 {
                    let tip = |i: i32| {
                        let a = i as f32 * std::f32::consts::PI / 10.0;
                        p + (right * a.cos() - up * a.sin()) * size
                    };
                    triangle(out, [p, tip(i), tip(i + 1)], c);
                }
            }
        }
    }
}

fn ring(
    out: &mut Vec<Corner>,
    at: Vec3,
    right: Vec3,
    up: Vec3,
    radius: f32,
    c: macroquad::color::Color,
) {
    const SIDES: usize = 28;
    let wide = 0.035;
    let p = |i: usize, r: f32| {
        let a = i as f32 * std::f32::consts::TAU / SIDES as f32;
        at + (right * a.cos() + up * a.sin()) * r
    };
    for i in 0..SIDES {
        square(
            out,
            [
                p(i, radius),
                p(i, radius + wide),
                p(i + 1, radius + wide),
                p(i + 1, radius),
            ],
            c,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::printer::MARKS;
    use super::*;

    #[test]
    fn every_ending_fits_in_the_printer() {
        // Marks past the end are dropped, and the last are the ones in front.
        let doc = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/submarine/palettes.json"
        ));
        let doc = json_lite::Json::parse(&doc.expect("the inks are in the repository"));
        let inks = super::super::palette::load(&doc.expect("they parse"), &[]);
        for end in [End::Arrived, End::Overrun, End::Sunk] {
            for t in [0.0, 2.0, 5.0, 9.0] {
                let n = ending(&Game::new(1), end, 1.8).marks(t, &inks[0]).len();
                assert!(n < MARKS, "{end:?} at {t}: {n}");
            }
        }
    }
}
