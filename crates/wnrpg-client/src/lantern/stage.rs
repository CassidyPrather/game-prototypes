//! A round, played back: the beats the rules emitted, staged in time.
//!
//! The round is cut into **slots** — one per phase of each tick, then a
//! few for what the night does after — and everything in a slot happens at
//! once, the way the rules say it did. A tick starts on a metronome click,
//! so a round has a pulse: four beats, then the night. Slots with an
//! impact in them (a clash, a shove into a wall, the tram) run slower and
//! freeze for a moment on the hit, so the collision reads; a stagger
//! shatters the rest of that token's planned trail, so the cost of being
//! interrupted is visible as the plan breaking. Quiet slots go quickly.

use std::collections::BTreeMap;

use macroquad::color::Color;
use wnrpg_core::grid::Hexagon;
use wnrpg_core::plan::{Plan, Step};
use wnrpg_core::{Dir, Hex};
use wnrpg_lantern::action::Action;
use wnrpg_lantern::event::{Beat, Bump, Event};
use wnrpg_lantern::map::{Board, Feature, LANTERN_FULL};
use wnrpg_lantern::run::{Sight, TICKS, View};
use wnrpg_lantern::token::{FRIENDLY, HOSTILE, Kind, Mood, TokenId};

use super::world::{Car, Puppet, puppets};

/// One slice of the round.
#[derive(Clone, Debug)]
pub struct Slot {
    pub tick: u8,
    pub phase: u8,
    pub beats: Vec<Beat>,
    /// Seconds at normal speed.
    pub dur: f32,
    /// Something hits something.
    pub hit: bool,
}

/// How a puppet moves during a slot.
#[derive(Clone, Debug)]
pub enum Anim {
    Hop {
        from: (f32, f32),
        to: (f32, f32),
        h0: f32,
        h1: f32,
    },
    Lunge {
        at: (f32, f32),
        toward: (f32, f32),
        h: f32,
    },
    Slide {
        path: Vec<((f32, f32), f32)>,
        bump: bool,
    },
    Fly {
        from: (f32, f32),
        to: (f32, f32),
        h0: f32,
        h1: f32,
    },
    Fade {
        out: bool,
    },
}

/// A passing effect, in world coordinates so it turns with the map.
#[derive(Clone, Debug)]
pub struct Fx {
    pub kind: FxKind,
    pub at: (f32, f32),
    pub height: f32,
    pub age: f32,
    pub life: f32,
}

#[derive(Clone, Debug)]
pub enum FxKind {
    /// A star of lines where things meet.
    Impact { big: bool },
    /// A number rising: damage.
    Damage,
    /// An action's icon popping up.
    Act(Action, bool),
    /// A puff where something did not happen.
    Puff,
    /// Rings spreading: a whistle, a horn, a sound in the dark.
    Rings(Color, bool),
    /// A planned step breaking up.
    Shatter(Color),
    /// A feeling.
    Emote(Mood),
    /// A burst of sparks.
    Burst(Color),
    /// Leaves flying.
    Leaves,
    /// A mark earned, rising to the ledger.
    Star,
}

/// The round being played back.
pub struct Stage {
    pub board: Board,
    pub sight: Hexagon<Sight>,
    pub puppets: Vec<Puppet>,
    pub slots: Vec<Slot>,
    pub index: usize,
    pub t: f32,
    pub fx: Vec<Fx>,
    anims: BTreeMap<TokenId, Anim>,
    /// Planned trails: where each token meant to be after each tick.
    pub ghosts: BTreeMap<TokenId, (Vec<Hex>, Color)>,
    /// The tick from which a token's ghost is gone (shattered).
    pub cut: BTreeMap<TokenId, u8>,
    pub after: View,
    /// Hit-stop left, seconds.
    pub freeze: f32,
    pub shake: f32,
    pub flash: f32,
    started: bool,
}

/// Is anything in this beat an impact?
const fn is_hit(b: &Beat) -> bool {
    matches!(
        b,
        Beat::Bumped {
            why: Bump::Clash | Bump::Swap,
            ..
        } | Beat::Pushed { end: Some(_), .. }
            | Beat::Rammed { .. }
            | Beat::Hurt { .. }
    )
}

const fn night_group(b: &Beat) -> u8 {
    match b {
        Beat::Hurt { .. } | Beat::Down { .. } | Beat::Gone { .. } | Beat::Staggered { .. } => 0,
        Beat::BurntOut { .. } | Beat::Ignited { .. } | Beat::Lit { .. } => 1,
        Beat::Dimmed { .. } => 2,
        Beat::Grew { .. } => 3,
        Beat::Woke { .. } | Beat::Heard { .. } => 4,
        Beat::Mark { .. } => 5,
        Beat::RoundEnd { .. } | Beat::Storm { .. } => 6,
        _ => 7,
    }
}

impl Stage {
    /// Stage a round from the view before it, what was witnessed, the view
    /// after, and the plans that were sent (for the ghosts).
    #[must_use]
    pub fn new(
        before: &View,
        events: &[Event],
        after: View,
        plans: &BTreeMap<TokenId, Plan<Action>>,
    ) -> Self {
        let mut slots: Vec<Slot> = Vec::new();
        let mut push = |tick: u8, phase: u8, beat: Beat| {
            if let Some(s) = slots
                .last_mut()
                .filter(|s| s.tick == tick && s.phase == phase)
            {
                s.beats.push(beat);
            } else {
                slots.push(Slot {
                    tick,
                    phase,
                    beats: vec![beat],
                    dur: 0.0,
                    hit: false,
                });
            }
        };
        for e in events {
            if e.tick < TICKS {
                push(e.tick, e.phase, e.beat.clone());
            } else {
                push(e.tick, 10 + night_group(&e.beat), e.beat.clone());
            }
        }
        for s in &mut slots {
            s.hit = s.beats.iter().any(is_hit);
            let only_tick = s.beats.iter().all(|b| matches!(b, Beat::Tick(_)));
            s.dur = if only_tick {
                0.22
            } else if s.tick >= TICKS {
                0.45
            } else if s.phase == 1 {
                0.42
            } else {
                0.38
            };
            if s.hit {
                s.dur *= 1.45;
            }
        }
        // Union of what was seen before and after, so the round's events
        // happen where the player can see them.
        let sight = Hexagon::from_fn(wnrpg_lantern::map::RADIUS, |h| {
            match (before.sight.get(h), after.sight.get(h)) {
                (Some(Sight::Visible), _) | (_, Some(Sight::Visible)) => Sight::Visible,
                (Some(Sight::Remembered), _) | (_, Some(Sight::Remembered)) => Sight::Remembered,
                _ => Sight::Never,
            }
        });
        // Land first seen this round is blank in the view before it; fill it
        // in as it was found, or it would pop up only once the round is over.
        let mut board = before.board.clone();
        for (h, _) in before
            .sight
            .iter()
            .filter(|(h, s)| **s == Sight::Never && after.knows(*h))
        {
            if let Some(c) = board.get_mut(h) {
                *c = after.board.at(h);
            }
        }
        let mut ghosts = BTreeMap::new();
        for t in &before.tokens {
            if let Some(p) = plans.get(&t.id) {
                let mut trail = p.trail(t.at);
                let last = trail.last().copied().unwrap_or(t.at);
                trail.resize(usize::from(TICKS), last);
                let colour =
                    Puppet::new(t, &before.board, Some(super::world::crew_index(t.kind))).colour();
                ghosts.insert(t.id, (trail, colour));
            }
        }
        Self {
            puppets: puppets(&before.tokens, &board),
            board,
            sight,
            slots,
            index: 0,
            t: 0.0,
            fx: Vec::new(),
            anims: BTreeMap::new(),
            ghosts,
            cut: BTreeMap::new(),
            after,
            freeze: 0.0,
            shake: 0.0,
            flash: 0.0,
            started: false,
        }
    }

    /// Whether every slot has played.
    #[must_use]
    pub fn done(&self) -> bool {
        self.index >= self.slots.len()
    }

    /// The tick being played, with progress, for the timeline's playhead.
    #[must_use]
    pub fn playhead(&self) -> f32 {
        self.slots.get(self.index).map_or_else(
            || f32::from(TICKS),
            |s| {
                if s.tick >= TICKS {
                    f32::from(TICKS)
                } else {
                    // Phases share a tick: acts first, then moves, then the rest.
                    let span = 1.0 / 3.0;
                    f32::from(s.tick)
                        + f32::from(s.phase.min(2)) * span
                        + (self.t / s.dur).min(1.0) * span
                }
            },
        )
    }

    fn puppet_mut(&mut self, id: TokenId) -> Option<&mut Puppet> {
        self.puppets.iter_mut().find(|p| p.token.id == id)
    }

    fn height(&self, h: Hex) -> f32 {
        f32::from(self.board.at(h).height)
    }

    fn fx(&mut self, kind: FxKind, at: Hex, life: f32) {
        let height = self.height(at);
        self.fx.push(Fx {
            kind,
            at: at.to_plane(),
            height,
            age: 0.0,
            life,
        });
    }

    /// Advance by `dt` seconds of playback (already scaled for speed).
    /// Returns the beats whose slot just began, for sound and the log.
    pub fn update(&mut self, dt: f32, reduced_motion: bool) -> Vec<Beat> {
        let mut began = Vec::new();
        for f in &mut self.fx {
            f.age += dt;
        }
        self.fx.retain(|f| f.age < f.life);
        self.shake = (self.shake - dt * 3.0).max(0.0);
        self.flash = (self.flash - dt * 2.5).max(0.0);
        for p in &mut self.puppets {
            p.flash = (p.flash - dt * 3.0).max(0.0);
        }
        if self.done() {
            return began;
        }
        if !self.started {
            self.started = true;
            began = self.begin_slot(reduced_motion);
        }
        if self.freeze > 0.0 {
            self.freeze -= dt;
            self.pose();
            return began;
        }
        self.t += dt;
        let dur = self.slots[self.index].dur;
        if self.slots[self.index].hit && !reduced_motion {
            let mid = dur * 0.5;
            if self.t >= mid && self.t - dt < mid {
                self.freeze = 0.09;
                self.shake = 1.0;
            }
        }
        if self.t >= dur {
            self.finish_slot();
            self.index += 1;
            self.t = 0.0;
            if !self.done() {
                began = self.begin_slot(reduced_motion);
            }
        }
        self.pose();
        began
    }

    /// Jump to the end.
    pub fn skip(&mut self) {
        while !self.done() {
            if !self.started {
                self.started = true;
                self.begin_slot(true);
            }
            self.finish_slot();
            self.index += 1;
            if !self.done() {
                self.begin_slot(true);
            }
        }
        self.fx.clear();
    }

    fn begin_slot(&mut self, reduced_motion: bool) -> Vec<Beat> {
        let beats = self.slots[self.index].beats.clone();
        self.anims.clear();
        for b in &beats {
            self.begin(b, reduced_motion);
        }
        beats
    }

    fn begin(&mut self, b: &Beat, reduced_motion: bool) {
        match b {
            Beat::Moved { id, from, to } => {
                let (h0, h1) = (self.height(*from), self.height(*to));
                let anim = if self.kind(*id) == Some(Kind::Tram) || reduced_motion {
                    Anim::Slide {
                        path: vec![(from.to_plane(), h0), (to.to_plane(), h1)],
                        bump: false,
                    }
                } else {
                    Anim::Hop {
                        from: from.to_plane(),
                        to: to.to_plane(),
                        h0,
                        h1,
                    }
                };
                self.anims.insert(*id, anim);
                if let Some(p) = self.puppet_mut(*id) {
                    if let Some(d) = Dir::between(*from, *to) {
                        p.token.heading = d;
                    }
                }
            }
            Beat::Bumped {
                id,
                at,
                toward,
                why,
            } => {
                let h = self.height(*at);
                self.anims.insert(
                    *id,
                    Anim::Lunge {
                        at: at.to_plane(),
                        toward: toward.to_plane(),
                        h,
                    },
                );
                let (ax, ay) = at.to_plane();
                let (tx, ty) = toward.to_plane();
                let big = matches!(why, Bump::Clash | Bump::Swap | Bump::Tram);
                self.fx.push(Fx {
                    kind: FxKind::Impact { big },
                    at: ((ax + tx) / 2.0, (ay + ty) / 2.0),
                    height: h,
                    age: -0.18,
                    life: 0.5,
                });
            }
            Beat::Rammed { victim, at, to } => {
                let (h0, h1) = (self.height(*at), self.height(*to));
                self.anims.insert(
                    *victim,
                    Anim::Fly {
                        from: at.to_plane(),
                        to: to.to_plane(),
                        h0,
                        h1,
                    },
                );
                self.fx(FxKind::Impact { big: true }, *at, 0.6);
                self.flash = if reduced_motion { 0.0 } else { 0.5 };
            }
            Beat::Pushed {
                id,
                from,
                path,
                end,
                ..
            } => {
                let mut cells = vec![(from.to_plane(), self.height(*from))];
                cells.extend(path.iter().map(|h| (h.to_plane(), self.height(*h))));
                self.anims.insert(
                    *id,
                    Anim::Slide {
                        path: cells,
                        bump: end.is_some(),
                    },
                );
                if end.is_some() {
                    let last = path.last().copied().unwrap_or(*from);
                    self.fx.push(Fx {
                        kind: FxKind::Impact { big: true },
                        at: last.to_plane(),
                        height: self.height(last),
                        age: -0.2,
                        life: 0.55,
                    });
                }
            }
            Beat::Hurt { id, at, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.flash = 1.0;
                }
                self.fx(FxKind::Damage, *at, 0.9);
            }
            Beat::Gone { id, at, kind } => {
                self.anims.insert(*id, Anim::Fade { out: true });
                let c = if *kind == Kind::Moth {
                    crate::kit::palette::FIRE
                } else {
                    crate::kit::palette::LAVENDER
                };
                self.fx(FxKind::Burst(c), *at, 0.6);
            }
            Beat::Staggered { id, at, .. } => {
                let tick = self.slots[self.index].tick;
                if let Some((trail, colour)) = self.ghosts.get(id).cloned() {
                    let mut last = *at;
                    for h in trail.iter().skip(usize::from(tick) + 1) {
                        if *h != last {
                            self.fx(FxKind::Shatter(colour), *h, 0.8);
                            last = *h;
                        }
                    }
                }
                self.cut.insert(*id, tick);
            }
            Beat::Engaged { at, .. } => self.fx(FxKind::Emote(Mood::Hostile), *at, 0.9),
            Beat::Fizzled { at, action, .. } => {
                self.fx(FxKind::Act(*action, false), *at, 0.8);
                self.fx(FxKind::Puff, *at, 0.6);
            }
            Beat::Acted { id, at, action } => {
                self.fx(FxKind::Act(*action, true), *at, 0.8);
                if let Action::Shove(d) | Action::Heave(d) = action {
                    let h = self.height(*at);
                    self.anims.insert(
                        *id,
                        Anim::Lunge {
                            at: at.to_plane(),
                            toward: at.step(*d).to_plane(),
                            h,
                        },
                    );
                }
            }
            Beat::Reversed { id, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    let mut cells: Vec<Hex> = p.token.cells().collect();
                    cells.reverse();
                    p.token.at = cells[0];
                    p.token.tail = cells[1..].to_vec();
                }
            }
            Beat::Looked { at, .. } => {
                self.fx(FxKind::Rings(crate::kit::palette::ICE, false), *at, 0.7);
            }
            Beat::Rang { at } => {
                for k in 0..3 {
                    self.fx(
                        FxKind::Rings(crate::kit::palette::BANANA, false),
                        *at,
                        0.8 + 0.4 * k as f32,
                    );
                }
            }
            Beat::Delivered { at, crates, .. } => {
                for k in 0..*crates {
                    self.fx(FxKind::Star, *at, 0.8 + 0.2 * f32::from(k));
                }
            }
            Beat::Lit { at } => self.fx(FxKind::Burst(crate::kit::palette::LAMPLIGHT), *at, 0.7),
            Beat::Ignited { at } => self.fx(FxKind::Burst(crate::kit::palette::FIRE), *at, 0.6),
            Beat::Cleared { at } | Beat::Grew { at } => self.fx(FxKind::Leaves, *at, 0.7),
            Beat::Dropped { at, home: true, .. } => self.fx(FxKind::Star, *at, 1.0),
            Beat::Given { at, .. } => self.fx(FxKind::Emote(Mood::Friendly), *at, 1.0),
            Beat::Woke { at, .. } | Beat::Rallied { at, .. } => {
                self.fx(FxKind::Burst(crate::kit::palette::ICE), *at, 0.7);
            }
            Beat::Whistled { at } => {
                self.fx(FxKind::Rings(crate::kit::palette::ICE, false), *at, 0.9);
            }
            Beat::Honk { at } => self.fx(FxKind::Rings(crate::kit::palette::TRAM, false), *at, 0.8),
            Beat::Heard { at } => {
                self.fx(FxKind::Rings(crate::kit::palette::LAVENDER, true), *at, 1.2);
            }
            Beat::Halted { at } => self.fx(FxKind::Impact { big: false }, *at, 0.5),
            Beat::WatchSprung { at, .. } => self.fx(FxKind::Act(Action::Watch, true), *at, 0.8),
            Beat::Turned { at, mood, .. } => self.fx(FxKind::Emote(*mood), *at, 1.2),
            Beat::Arrived { id, at, .. } => {
                if let Some(t) = self.after.token(*id).cloned() {
                    let mut t = t;
                    t.at = *at;
                    let mut p = Puppet::new(&t, &self.board, None);
                    p.alpha = 0.0;
                    self.puppets.push(p);
                    self.anims.insert(*id, Anim::Fade { out: false });
                }
                self.fx(FxKind::Burst(crate::kit::palette::PINK), *at, 0.6);
            }
            Beat::Storm { .. } => {
                if !reduced_motion {
                    self.flash = 0.8;
                }
            }
            Beat::Mark { .. } => {
                // Rises from the middle of the board to the ledger.
                self.fx.push(Fx {
                    kind: FxKind::Star,
                    at: (0.0, 0.0),
                    height: 3.0,
                    age: 0.0,
                    life: 1.2,
                });
            }
            _ => {}
        }
    }

    fn kind(&self, id: TokenId) -> Option<Kind> {
        self.puppets
            .iter()
            .find(|p| p.token.id == id)
            .map(|p| p.token.kind)
    }

    fn finish_slot(&mut self) {
        let beats = self.slots[self.index].beats.clone();
        for b in &beats {
            self.finish(b);
        }
        self.anims.clear();
        self.pose();
    }

    fn set_cell(&mut self, h: Hex, f: impl FnOnce(&mut wnrpg_lantern::map::Cell)) {
        if let Some(c) = self.board.get_mut(h) {
            f(c);
        }
    }

    fn finish(&mut self, b: &Beat) {
        match b {
            Beat::Moved { id, from, to } => {
                let g = self.height(*to);
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.at = *to;
                    p.ground = g;
                    if !p.token.tail.is_empty() {
                        p.token.tail.insert(0, *from);
                        p.token.tail.pop();
                    }
                }
            }
            Beat::Rammed { victim, to, .. } => {
                let g = self.height(*to);
                if let Some(p) = self.puppet_mut(*victim) {
                    p.token.at = *to;
                    p.ground = g;
                }
            }
            Beat::Pushed { id, from, path, .. } => {
                let end = path.last().copied().unwrap_or(*from);
                let g = self.height(end);
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.at = end;
                    p.ground = g;
                }
            }
            Beat::Hurt { id, hp, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.hp = *hp;
                }
            }
            Beat::Down { id, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.down = true;
                }
            }
            Beat::Gone { id, .. } => self.puppets.retain(|p| p.token.id != *id),
            Beat::Lit { at } => {
                self.set_cell(*at, |c| {
                    c.feature = match c.feature {
                        Feature::Beacon { .. } => Feature::Beacon { lit: true },
                        _ => Feature::Lantern { fuel: LANTERN_FULL },
                    };
                });
            }
            Beat::Dimmed { at, fuel } => {
                let fuel = *fuel;
                self.set_cell(*at, |c| c.feature = Feature::Lantern { fuel });
            }
            Beat::Ignited { at } => self.set_cell(*at, |c| c.fire = true),
            Beat::BurntOut { at, .. } => self.set_cell(*at, |c| {
                c.fire = false;
                if c.is_briar() {
                    c.feature = Feature::None;
                }
                if c.ground == wnrpg_lantern::map::Ground::Grass {
                    c.scorched = true;
                }
            }),
            Beat::Grew { at } => self.set_cell(*at, |c| {
                c.feature = Feature::Briar {
                    crate_inside: matches!(c.feature, Feature::Crate),
                };
            }),
            Beat::Cleared { at } => self.set_cell(*at, |c| {
                c.feature = if matches!(c.feature, Feature::Briar { crate_inside: true }) {
                    Feature::Crate
                } else {
                    Feature::None
                };
            }),
            Beat::Lifted { id, from } => {
                let from_hands = self
                    .puppets
                    .iter()
                    .any(|p| p.token.at == *from && p.token.carrying);
                if from_hands {
                    if let Some(p) = self.puppets.iter_mut().find(|p| p.token.at == *from) {
                        p.token.carrying = false;
                    }
                } else {
                    self.set_cell(*from, |c| c.feature = Feature::None);
                }
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.carrying = true;
                }
            }
            Beat::Dropped { id, at, home } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.carrying = false;
                }
                if !home {
                    self.set_cell(*at, |c| c.feature = Feature::Crate);
                }
            }
            Beat::Loaded { id, tram, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.carrying = false;
                }
                if let Some(p) = self.puppet_mut(*tram) {
                    p.token.cargo += 1;
                }
            }
            Beat::Delivered { tram, .. } => {
                if let Some(p) = self.puppet_mut(*tram) {
                    p.token.cargo = 0;
                }
            }
            Beat::Given { from, to, .. } => {
                if let Some(p) = self.puppet_mut(*from) {
                    p.token.carrying = false;
                }
                if let Some(p) = self.puppet_mut(*to) {
                    p.token.carrying = true;
                }
            }
            Beat::Stashed { id, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.carrying = false;
                }
            }
            Beat::Woke { id, .. } | Beat::Rallied { id, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.asleep = false;
                    p.token.down = false;
                    p.token.hp = p.token.hp.max(1);
                }
            }
            Beat::Switched { at, state } => {
                let state = *state;
                self.set_cell(*at, |c| {
                    if let Some(sw) = c.switch.as_mut() {
                        sw.state = state;
                    }
                });
            }
            Beat::Turned { id, mood, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.token.trust = match mood {
                        Mood::Friendly => FRIENDLY,
                        Mood::Hostile => HOSTILE,
                        Mood::Wary => 0,
                    };
                }
            }
            Beat::Arrived { id, .. } => {
                if let Some(p) = self.puppet_mut(*id) {
                    p.alpha = 1.0;
                }
            }
            _ => {}
        }
    }

    /// Set every puppet's pose for the current moment of its animation.
    fn pose(&mut self) {
        let p = self
            .slots
            .get(self.index)
            .map_or(1.0, |s| (self.t / s.dur).clamp(0.0, 1.0));
        let ease = p * p * (3.0 - 2.0 * p);
        let board = &self.board;
        for pup in &mut self.puppets {
            // Each car follows into the cell the one ahead of it leaves.
            let rolling = matches!(
                self.anims.get(&pup.token.id),
                Some(Anim::Slide { bump: false, .. })
            );
            let along = if rolling { ease } else { 0.0 };
            let height = |h: Hex| f32::from(board.at(h).height);
            pup.cars = pup
                .token
                .tail
                .iter()
                .zip(pup.token.cells())
                .map(|(&own, next)| Car {
                    at: lerp2(own.to_plane(), next.to_plane(), along),
                    ground: height(own) + (height(next) - height(own)) * along,
                })
                .collect();
            let Some(anim) = self.anims.get(&pup.token.id) else {
                pup.at = pup.token.at.to_plane();
                pup.ground = f32::from(board.at(pup.token.at).height);
                pup.lift = 0.0;
                continue;
            };
            match anim {
                Anim::Hop { from, to, h0, h1 } => {
                    pup.at = lerp2(*from, *to, ease);
                    pup.ground = h0 + (h1 - h0) * ease;
                    pup.lift = (p * std::f32::consts::PI).sin() * 4.0;
                }
                Anim::Lunge { at, toward, h } => {
                    let k = if p < 0.5 { p * 2.0 } else { (1.0 - p) * 2.0 };
                    pup.at = lerp2(*at, *toward, k * k * 0.38);
                    pup.ground = *h;
                    pup.lift = 0.0;
                }
                Anim::Slide { path, bump } => {
                    let n = path.len().saturating_sub(1).max(1) as f32;
                    let q = if *bump { (p * 1.15).min(1.0) } else { ease };
                    let x = q * n;
                    let i = (x.floor() as usize).min(path.len().saturating_sub(1));
                    let j = (i + 1).min(path.len() - 1);
                    let f = x - i as f32;
                    pup.at = lerp2(path[i].0, path[j].0, f);
                    pup.ground = path[i].1 + (path[j].1 - path[i].1) * f;
                    pup.lift = 0.0;
                }
                Anim::Fly { from, to, h0, h1 } => {
                    pup.at = lerp2(*from, *to, ease);
                    pup.ground = h0 + (h1 - h0) * ease;
                    pup.lift = (p * std::f32::consts::PI).sin() * 12.0;
                }
                Anim::Fade { out } => {
                    pup.alpha = if *out { 1.0 - p } else { p };
                }
            }
        }
    }
}

fn lerp2(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// Which step of a plan falls on a tick, for the timeline.
#[must_use]
pub fn step_at(plan: &Plan<Action>, tick: u8) -> Option<&Step<Action>> {
    plan.at(tick)
}
