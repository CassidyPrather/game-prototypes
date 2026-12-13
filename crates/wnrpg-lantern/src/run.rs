//! One night on the line: the state, and how a round plays out.
//!
//! # A round
//!
//! Everyone plans at once — the player for the crew, the moths and
//! scrappers for themselves — and then the round plays out over
//! [`TICKS`] ticks. Within each tick, in the order of
//! [`PhaseOrder::SIMULTANEOUS`]:
//!
//! 1. **Acts.** Every action planned for this tick happens at once, against
//!    the board as it stood when the phase began. Two hands reaching for
//!    one crate both come away empty. Shoves are resolved together, a cell
//!    at a time ([`wnrpg_core::motion::resolve_pushes`]).
//! 2. **Moves.** Every step planned for this tick happens at once
//!    ([`wnrpg_core::motion::resolve_moves`]): clashes, swaps and blocks
//!    stop the step, and a stopped token **stops moving for the rest of the
//!    round** (its actions still happen, from where it stands). The tram
//!    moves here too, both cars of it, on its own schedule, and knocks
//!    aside whoever is on the rails. At the end of a line it leaves its
//!    crates: home at the depot, or to the scrappers at their camp.
//!
//! A round is worth one action each. Letting go of a crate is free
//! ([`Action::is_free`]), once: it takes its tick and nothing else.
//!
//! The rigid rules for interruptions:
//!
//! - **Stagger.** Anyone hurt or shoved loses every step it had left this
//!   round. So hitting first, on an earlier tick, cancels a planned
//!   action. The tram cannot be staggered.
//! - **Engage.** A crew member and a hostile scrapper who end a step next
//!   to each other stop moving (Cassidy's Lancer table's rule).
//! - **Watch** (telegraphs off only). A watching crew member shoves back
//!   the first stranger to step next to them, mid-move.
//!
//! When every tick has run, the night takes its turn: fire hurts whoever
//! stands in it, spreads along briar and burns out; briar grows into the
//! dark; noise wakes sleepers and spooks moths; the ledger counts; the
//! storm worsens; newcomers arrive; and the moths and scrappers plan the
//! next round.

use std::collections::{BTreeMap, BTreeSet};

use wnrpg_core::fov;
use wnrpg_core::grid::Hexagon;
use wnrpg_core::host::{Authority, SeatId};
use wnrpg_core::motion::{self, Blocked, Mover, Outcome, Push, PushEnd};
use wnrpg_core::plan::{Budget, PhaseKind, PhaseOrder, Plan, Step};
use wnrpg_core::rng::Rng;
use wnrpg_core::{Dir, Hex};

use crate::action::{Action, Context, LOOK_BONUS, WHISTLE_RANGE, offered};
use crate::brain::{self, TramStep};
use crate::event::{Beat, Bump, Event, Hurt};
use crate::map::{Board, Cell, Feature, Ground, LANTERN_FULL, Stop};
use crate::story::{Ledger, Line};
use crate::token::{CARGO_MAX, Kind, Mood, Token, TokenId};

/// Ticks in a round.
pub const TICKS: u8 = 4;
/// Rounds in a night.
pub const ROUNDS: u8 = 9;
/// The one seat in the pilot.
pub const PLAYER: SeatId = 0;

/// Where each piece starts.
pub const LAMPLIGHTER_START: Hex = Hex::new(-4, 6);
pub const HAULER_START: Hex = Hex::new(-5, 4);
pub const SURVEYOR_START: Hex = Hex::new(-1, 2);
pub const TRAM_START: (Hex, Dir) = (Hex::new(-4, 1), Dir::SE);
/// Where the tram's flatcar starts, behind it.
pub const FLATCAR_START: Hex = Hex::new(-4, 0);
/// Crates on it as the night begins: somebody's, depending on the switches.
pub const CARGO_START: u8 = 2;

/// How a night is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Show what the moths and scrappers mean to do this round. Off, they
    /// are hidden — and free to change their minds mid-round — while the
    /// crew gains Watch, and the Surveyor reads intentions up close.
    pub telegraphs: bool,
    pub seed: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            telegraphs: true,
            seed: 0x1A27_E2A1,
        }
    }
}

/// One seat's orders: a plan per crew member.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Orders {
    pub plans: Vec<(TokenId, Plan<Action>)>,
}

/// Running counts for the night's summary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub rams: u16,
    pub moths_burnt: u16,
    pub crates_burnt: u16,
    pub clashes: u16,
    pub staggers: u16,
    pub downs: u16,
    pub befriended: u16,
    pub angered: u16,
    /// Briar taken by fire.
    pub briar_burnt: u16,
    /// Crates put away at the scrappers' camp, by hand or by tram.
    pub stashed: u16,
    /// Crates the tram delivered, to anyone.
    pub delivered: u16,
    /// Crates dropped where nothing could hold them, and so lost.
    pub crates_lost: u16,
}

/// What one seat knows of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    Never,
    Remembered,
    Visible,
}

/// One seat's memory of the board.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memory {
    /// The board as last seen; cells never seen hold whatever was there at
    /// the start of the night. They never leave the authority:
    /// [`Run::view`] blanks them.
    pub board: Board,
    pub sight: Hexagon<Sight>,
}

/// The whole night.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub settings: Settings,
    /// The round being planned, from 1.
    pub round: u8,
    pub board: Board,
    pub tokens: Vec<Token>,
    /// What the moths and scrappers mean to do this round.
    pub intents: BTreeMap<TokenId, Plan<Action>>,
    pub ledger: Ledger,
    pub rng: Rng,
    pub memory: BTreeMap<SeatId, Memory>,
    /// Everything that happened last round.
    pub events: Vec<Event>,
    /// Noises made last round, and how far each carried.
    pub noises: Vec<(Hex, i32)>,
    pub first_light: Option<u8>,
    pub tally: Tally,
    pub finished: bool,
    next_id: TokenId,
    /// Who saw what of last round, per seat.
    witnessed: BTreeMap<SeatId, Vec<Event>>,
}

impl Run {
    /// A fresh night.
    #[must_use]
    pub fn new(settings: Settings) -> Self {
        let board = Board::new();
        let mut run = Self {
            settings,
            round: 1,
            memory: BTreeMap::from([(
                PLAYER,
                Memory {
                    board: board.clone(),
                    // Where the land ends is no secret, only what is on it.
                    sight: Hexagon::from_fn(crate::map::RADIUS, |h| {
                        if board.at(h).ground == Ground::Void {
                            Sight::Remembered
                        } else {
                            Sight::Never
                        }
                    }),
                },
            )]),
            board,
            tokens: Vec::new(),
            intents: BTreeMap::new(),
            ledger: Ledger::default(),
            rng: Rng::new(settings.seed),
            events: Vec::new(),
            noises: Vec::new(),
            first_light: None,
            tally: Tally::default(),
            finished: false,
            next_id: 1,
            witnessed: BTreeMap::new(),
        };
        for (kind, at, asleep) in [
            (Kind::Lamplighter, LAMPLIGHTER_START, false),
            (Kind::Hauler, HAULER_START, true),
            (Kind::Surveyor, SURVEYOR_START, true),
        ] {
            let id = run.spawn(kind, at);
            let t = run.token_mut(id).expect("just spawned");
            t.owner = Some(PLAYER);
            t.asleep = asleep;
        }
        let tram = run.spawn(Kind::Tram, TRAM_START.0);
        let t = run.token_mut(tram).expect("just spawned");
        t.heading = TRAM_START.1;
        t.tail = vec![FLATCAR_START];
        t.cargo = CARGO_START;
        run.remember();
        run
    }

    fn spawn(&mut self, kind: Kind, at: Hex) -> TokenId {
        let id = self.next_id;
        self.next_id += 1;
        self.tokens.push(Token::new(id, kind, at));
        id
    }

    #[must_use]
    pub fn token(&self, id: TokenId) -> Option<&Token> {
        self.tokens.iter().find(|t| t.id == id)
    }

    pub fn token_mut(&mut self, id: TokenId) -> Option<&mut Token> {
        self.tokens.iter_mut().find(|t| t.id == id)
    }

    /// The tram, if the night has one.
    #[must_use]
    pub fn tram(&self) -> Option<&Token> {
        self.tokens.iter().find(|t| t.kind == Kind::Tram && !t.gone)
    }

    fn at(&self, h: Hex) -> Option<&Token> {
        self.tokens.iter().find(|t| t.covers(h) && !t.gone)
    }

    /// Every cell with somebody or something standing in it.
    fn occupied(&self) -> BTreeSet<Hex> {
        self.tokens
            .iter()
            .filter(|t| !t.gone)
            .flat_map(Token::cells)
            .collect()
    }

    /// Whether a plan fits one token's round: its ticks, its steps, one
    /// action, and one letting go of a crate.
    #[must_use]
    pub fn allows(token: &Token, plan: &Plan<Action>) -> bool {
        let free = plan
            .steps
            .iter()
            .filter(|s| matches!(s, Step::Act(a) if a.is_free()))
            .count();
        let budget = Self::budget(token);
        free <= 1
            && plan.fits(Budget {
                acts: budget.acts + 1,
                ..budget
            })
            && plan.acts() - free <= usize::from(budget.acts)
    }

    /// The budget for one token's plan this round, besides letting go of a
    /// crate (see [`Run::allows`]).
    #[must_use]
    pub const fn budget(token: &Token) -> Budget {
        Budget {
            ticks: TICKS,
            moves: token.moves(),
            acts: 1,
        }
    }

    /// Whether the moths and scrappers' intents are shown to this crew,
    /// one by one: all of them with telegraphs on; with telegraphs off,
    /// only those right beside an awake Surveyor.
    #[must_use]
    pub fn intent_shown(&self, id: TokenId) -> bool {
        if self.settings.telegraphs {
            return true;
        }
        let Some(t) = self.token(id) else {
            return false;
        };
        self.tokens
            .iter()
            .any(|s| s.kind == Kind::Surveyor && s.active() && s.at.distance(t.at) <= 2)
    }

    // ---------------------------------------------------------------- sight

    /// Every cell a seat's crew can see right now.
    #[must_use]
    pub fn sight(&self, seat: SeatId) -> BTreeSet<Hex> {
        let mut seen = BTreeSet::new();
        for t in self
            .tokens
            .iter()
            .filter(|t| t.owner == Some(seat) && !t.gone)
        {
            seen.extend(
                t.at.spiral(1)
                    .into_iter()
                    .filter(|h| self.board.get(*h).is_some()),
            );
            if t.active() {
                seen.extend(fov::visible(&self.board, t.at, t.kind.sight()));
            }
        }
        for (h, _) in self.board.lit_lanterns() {
            let reach = self.board.at(h).light_reach();
            seen.extend(fov::visible(&self.board, h, reach));
        }
        for (h, _) in self.board.iter().filter(|(_, c)| c.fire) {
            seen.extend(
                h.spiral(1)
                    .into_iter()
                    .filter(|h| self.board.get(*h).is_some()),
            );
        }
        seen
    }

    fn remember(&mut self) {
        for seat in self.seats_list() {
            let seen = self.sight(seat);
            let board = self.board.clone();
            let mem = self.memory.get_mut(&seat).expect("every seat has a memory");
            // Collected first: the loop writes to the memory it reads.
            #[allow(clippy::needless_collect)]
            let cells: Vec<(Hex, Sight)> = mem.sight.iter().map(|(h, s)| (h, *s)).collect();
            for (h, s) in cells {
                let now = if seen.contains(&h) {
                    if let (Some(m), Some(c)) = (mem.board.get_mut(h), board.get(h)) {
                        *m = *c;
                    }
                    Sight::Visible
                } else if s == Sight::Never {
                    Sight::Never
                } else {
                    Sight::Remembered
                };
                if let Some(slot) = mem.sight.get_mut(h) {
                    *slot = now;
                }
            }
        }
    }

    /// Someone on the crew looks out from `at`: whatever they make out is
    /// known from now on, as it was when they saw it.
    fn look_out(&mut self, id: TokenId, at: Hex) {
        let Some((seat, sight)) = self
            .token(id)
            .and_then(|t| Some((t.owner?, t.kind.sight())))
        else {
            return;
        };
        let seen = fov::visible(&self.board, at, sight + LOOK_BONUS);
        let Some(mem) = self.memory.get_mut(&seat) else {
            return;
        };
        for h in seen {
            if let (Some(m), Some(c)) = (mem.board.get_mut(h), self.board.get(h)) {
                *m = *c;
            }
            if let Some(s) = mem.sight.get_mut(h).filter(|s| **s == Sight::Never) {
                *s = Sight::Remembered;
            }
        }
    }

    fn seats_list(&self) -> Vec<SeatId> {
        self.memory.keys().copied().collect()
    }

    // ------------------------------------------------------------- the round

    /// Play out one round with the player's orders.
    pub fn play(&mut self, orders: &BTreeMap<SeatId, Orders>) {
        if self.finished {
            return;
        }
        let before: BTreeMap<SeatId, BTreeSet<Hex>> = self
            .seats_list()
            .into_iter()
            .map(|s| (s, self.sight(s)))
            .collect();
        let mut turn = Turn::new(self, orders);
        for tick in 0..TICKS {
            turn.emit(tick, 0, Beat::Tick(tick));
            if !self.settings.telegraphs {
                turn.reconsider(self, tick);
            }
            for phase in PhaseOrder::SIMULTANEOUS.0 {
                match phase.kind {
                    PhaseKind::Acts => turn.acts(self, tick),
                    PhaseKind::Moves => turn.moves(self, tick),
                }
            }
        }
        turn.night(self);
        self.events = std::mem::take(&mut turn.events);
        self.noises = std::mem::take(&mut turn.noises);
        self.remember();
        self.witnessed = before
            .into_iter()
            .map(|(seat, before)| {
                let after = self.sight(seat);
                (seat, self.witness(seat, &before, &after))
            })
            .collect();
    }

    fn witness(&self, seat: SeatId, before: &BTreeSet<Hex>, after: &BTreeSet<Hex>) -> Vec<Event> {
        let ears: Vec<Hex> = self
            .tokens
            .iter()
            .filter(|t| t.owner == Some(seat) && !t.gone)
            .map(|t| t.at)
            .collect();
        let mut out = Vec::new();
        for e in &self.events {
            let cells = e.beat.cells();
            if cells.is_empty()
                || cells
                    .iter()
                    .any(|h| before.contains(h) || after.contains(h))
            {
                out.push(e.clone());
            } else if let Some(&h) = cells.first() {
                let loud = e.beat.loudness();
                if loud > 0 && ears.iter().any(|ear| ear.distance(h) <= loud) {
                    out.push(Event {
                        beat: Beat::Heard { at: h },
                        ..e.clone()
                    });
                }
            }
        }
        out
    }

    /// What one seat may see now.
    #[must_use]
    pub fn view(&self, seat: SeatId) -> View {
        let mem = &self.memory[&seat];
        let seen = self.sight(seat);
        let tokens: Vec<Token> = self
            .tokens
            .iter()
            .filter(|t| !t.gone && (t.owner == Some(seat) || t.cells().any(|h| seen.contains(&h))))
            .cloned()
            .collect();
        let visible_ids: BTreeSet<TokenId> = tokens.iter().map(|t| t.id).collect();
        let intents = self
            .intents
            .iter()
            .filter(|(id, _)| visible_ids.contains(id) && self.intent_shown(**id))
            .map(|(id, p)| (*id, p.clone()))
            .collect();
        let known = |h: &Hex| mem.sight.get(*h).is_some_and(|s| *s != Sight::Never);
        let warden = self.ledger.focus == Some(Line::Warden);
        // Worked out over everything remembered, then cut down to what is
        // known, so that nothing about an unseen cell gets out.
        let tram_steps = self
            .tram()
            .map(|t| brain::tram_forecast(&mem.board, t, self.round, 2))
            .unwrap_or_default();
        let forecast = Forecast {
            track: self
                .tram()
                .map(|t| brain::tram_track(t, &tram_steps))
                .unwrap_or_default()
                .into_iter()
                .map(|cells| cells.into_iter().filter(known).collect())
                .collect(),
            tram: tram_steps
                .into_iter()
                .filter(|s| self.round >= 2 && known(&s.at))
                .map(|mut s| {
                    s.tail.retain(known);
                    s
                })
                .collect(),
            briar: brain::briar_forecast(&mem.board, self.round, warden)
                .into_iter()
                .filter(|(h, _)| known(h))
                .collect(),
            fire: brain::fire_forecast(&mem.board)
                .into_iter()
                .filter(|h| known(h))
                .collect(),
        };
        let mut board = mem.board.clone();
        for (h, _) in mem.sight.iter().filter(|(_, s)| **s == Sight::Never) {
            if let Some(c) = board.get_mut(h) {
                *c = Cell::VOID;
            }
        }
        View {
            seat,
            round: self.round,
            settings: self.settings,
            board,
            sight: mem.sight.clone(),
            tokens,
            intents,
            forecast,
            ledger: self.ledger.clone(),
            tally: self.tally.clone(),
            finished: self.finished,
            tram_ticks: brain::tram_ticks(self.round).to_vec(),
            growth: brain::growth(self.round, warden),
        }
    }

    /// Lanterns burning now.
    #[must_use]
    pub fn lit(&self) -> u16 {
        u16::try_from(self.board.lit_lanterns().count()).unwrap_or(0)
    }

    fn crew_standing(&self) -> bool {
        self.tokens
            .iter()
            .any(|t| t.kind.is_crew() && !t.gone && !t.down && !t.asleep)
    }
}

/// The work of one round, kept apart from the run it changes.
struct Turn {
    plans: BTreeMap<TokenId, Plan<Action>>,
    /// Staggered: nothing more this round.
    cut: BTreeSet<TokenId>,
    /// Stopped: no more steps this round, but actions still happen.
    halted: BTreeSet<TokenId>,
    watching: BTreeSet<TokenId>,
    events: Vec<Event>,
    noises: Vec<(Hex, i32)>,
    round: u8,
}

impl Turn {
    fn new(run: &Run, orders: &BTreeMap<SeatId, Orders>) -> Self {
        let mut plans = run.intents.clone();
        for (seat, o) in orders {
            for (id, plan) in &o.plans {
                if run
                    .token(*id)
                    .is_some_and(|t| t.owner == Some(*seat) && t.active() && Run::allows(t, plan))
                {
                    plans.insert(*id, plan.clone());
                }
            }
        }
        Self {
            plans,
            cut: BTreeSet::new(),
            halted: BTreeSet::new(),
            watching: BTreeSet::new(),
            events: Vec::new(),
            noises: Vec::new(),
            round: run.round,
        }
    }

    fn emit(&mut self, tick: u8, phase: u8, beat: Beat) {
        self.events.push(Event {
            round: self.round,
            tick,
            phase,
            beat,
        });
    }

    fn step(&self, id: TokenId, tick: u8) -> Option<&Step<Action>> {
        if self.cut.contains(&id) {
            return None;
        }
        self.plans.get(&id)?.at(tick)
    }

    fn left(&self, id: TokenId, tick: u8) -> u8 {
        self.plans.get(&id).map_or(0, |p| {
            let n = p
                .steps
                .iter()
                .skip(usize::from(tick) + 1)
                .filter(|s| !matches!(s, Step::Wait))
                .count();
            u8::try_from(n).unwrap_or(u8::MAX)
        })
    }

    fn stagger(&mut self, run: &mut Run, id: TokenId, tick: u8, phase: u8) {
        let Some((heavy, at)) = run.token(id).map(|t| (t.kind.heavy(), t.at)) else {
            return;
        };
        if heavy || self.cut.contains(&id) {
            return;
        }
        let lost = self.left(id, tick);
        self.cut.insert(id);
        self.watching.remove(&id);
        if lost > 0 {
            run.tally.staggers += 1;
            self.emit(tick, phase, Beat::Staggered { id, at, lost });
        }
    }

    fn hurt(&mut self, run: &mut Run, id: TokenId, tick: u8, phase: u8, cause: Hurt) {
        let Some(t) = run.token_mut(id) else { return };
        if t.kind.heavy() || t.gone || t.down {
            return;
        }
        t.hp = t.hp.saturating_sub(1);
        let (at, hp, kind, carrying) = (t.at, t.hp, t.kind, t.carrying);
        self.emit(tick, phase, Beat::Hurt { id, at, hp, cause });
        self.noises.push((at, 2));
        if hp == 0 {
            match kind {
                Kind::Lamplighter | Kind::Hauler | Kind::Surveyor => {
                    if let Some(t) = run.token_mut(id) {
                        t.down = true;
                    }
                    run.tally.downs += 1;
                    self.emit(tick, phase, Beat::Down { id, at });
                }
                _ => {
                    if let Some(t) = run.token_mut(id) {
                        t.gone = true;
                        t.carrying = false;
                    }
                    if kind == Kind::Moth && run.board.at(at).fire {
                        run.tally.moths_burnt += 1;
                    }
                    if carrying {
                        match run
                            .board
                            .get_mut(at)
                            .filter(|c| matches!(c.feature, Feature::None))
                        {
                            Some(c) => c.feature = Feature::Crate,
                            None => run.tally.crates_lost += 1,
                        }
                    }
                    self.emit(tick, phase, Beat::Gone { id, at, kind });
                }
            }
        }
        self.stagger(run, id, tick, phase);
    }

    fn trust(&mut self, run: &mut Run, id: TokenId, by: i8, tick: u8) {
        let Some(t) = run.token_mut(id) else { return };
        if t.kind != Kind::Scrapper {
            return;
        }
        let before = t.mood();
        t.trust = (t.trust + by).clamp(-4, 4);
        let (after, at) = (t.mood(), t.at);
        if after != before {
            match after {
                Mood::Friendly => run.tally.befriended += 1,
                Mood::Hostile => run.tally.angered += 1,
                Mood::Wary => {}
            }
            self.emit(
                tick,
                2,
                Beat::Turned {
                    id,
                    at,
                    mood: after,
                },
            );
        }
    }

    /// With telegraphs off, NPCs look again at the start of every tick.
    fn reconsider(&mut self, run: &Run, tick: u8) {
        let ids: Vec<TokenId> = run
            .tokens
            .iter()
            .filter(|t| t.active() && matches!(t.kind, Kind::Moth | Kind::Scrapper))
            .map(|t| t.id)
            .collect();
        for id in ids {
            if self.cut.contains(&id) || self.halted.contains(&id) {
                continue;
            }
            let Some(plan) = self.plans.get(&id) else {
                continue;
            };
            let done = &plan.steps[..usize::from(tick).min(plan.steps.len())];
            let moved = done.iter().filter(|s| matches!(s, Step::Move(_))).count();
            let acted = done.iter().any(|s| matches!(s, Step::Act(_)));
            let me = run.token(id).expect("listed above");
            let moves_left = me.moves().saturating_sub(u8::try_from(moved).unwrap_or(0));
            let fresh = brain::replan(run, me, tick, moves_left, !acted);
            let mut steps: Vec<Step<Action>> = done.to_vec();
            steps.resize(usize::from(tick), Step::Wait);
            steps.extend(fresh);
            self.plans.insert(id, Plan { steps });
        }
    }

    // ------------------------------------------------------------- acts

    fn acts(&mut self, run: &mut Run, tick: u8) {
        let ctx = Context {
            telegraphs: run.settings.telegraphs,
        };
        let mut acts: Vec<(TokenId, Action)> = Vec::new();
        for t in run.tokens.iter().filter(|t| t.active()) {
            if let Some(Step::Act(a)) = self.step(t.id, tick) {
                acts.push((t.id, *a));
            }
        }
        // Anything no longer on offer from where the actor now stands fizzles.
        let mut valid: Vec<(TokenId, Action, Hex)> = Vec::new();
        for (id, a) in acts {
            let t = run.token(id).expect("acting token exists");
            if offered(&run.board, &run.tokens, t, t.at, ctx).contains(&a) {
                valid.push((id, a, t.at));
            } else {
                self.emit(
                    tick,
                    0,
                    Beat::Fizzled {
                        id,
                        at: t.at,
                        action: a,
                    },
                );
            }
        }
        // Two claims on the same crate, or the same room for one, cancel out.
        let claim = |a: Action, at: Hex, run: &Run| -> Option<Hex> {
            match a {
                Action::Lift(_) | Action::Grab(_) => {
                    let target = a.target(at);
                    Some(
                        run.at(target)
                            .filter(|t| t.carrying)
                            .map_or(target, |t| t.at),
                    )
                }
                Action::Drop(_) | Action::Load(_) | Action::Give(_) | Action::Stash(_) => Some(at),
                _ => None,
            }
        };
        let fills = |a: Action| matches!(a, Action::Drop(_) | Action::Load(_));
        let mut claims: BTreeMap<Hex, usize> = BTreeMap::new();
        for (_, a, at) in &valid {
            if let Some(c) = claim(*a, *at, run) {
                *claims.entry(c).or_default() += 1;
            }
            if fills(*a) {
                *claims.entry(a.target(*at)).or_default() += 1;
            }
        }
        let mut pushes: Vec<(TokenId, Push)> = Vec::new();
        for (id, a, at) in valid {
            let contested = claim(a, at, run).is_some_and(|c| claims[&c] > 1)
                || fills(a) && claims[&a.target(at)] > 1;
            if contested {
                self.emit(tick, 0, Beat::Fizzled { id, at, action: a });
                continue;
            }
            self.emit(tick, 0, Beat::Acted { id, at, action: a });
            let noise = a.noise();
            if noise > 0 {
                self.noises.push((at, noise));
            }
            self.apply(run, id, a, at, tick, &mut pushes);
        }
        self.resolve_pushes(run, &pushes, tick, 0);
    }

    fn apply(
        &mut self,
        run: &mut Run,
        id: TokenId,
        a: Action,
        at: Hex,
        tick: u8,
        pushes: &mut Vec<(TokenId, Push)>,
    ) {
        let target = a.target(at);
        let crew = run.token(id).is_some_and(|t| t.kind.is_crew());
        match a {
            Action::Shove(d) | Action::Heave(d) => {
                if let Some(victim) = run.at(target).map(|t| t.id) {
                    let distance = if matches!(a, Action::Heave(_)) { 2 } else { 1 };
                    pushes.push((
                        id,
                        Push {
                            id: victim,
                            dir: d,
                            distance,
                        },
                    ));
                    if crew {
                        self.trust(run, victim, -i8::try_from(distance).unwrap_or(1), tick);
                    }
                }
            }
            Action::Light(_) => {
                if let Some(c) = run.board.get_mut(target) {
                    c.feature = lit_up(c.feature);
                }
                run.first_light.get_or_insert(run.round);
                run.ledger.lean(Line::Keeper, 2);
                self.emit(tick, 0, Beat::Lit { at: target });
            }
            Action::Burn(_) => {
                if let Some(c) = run.board.get_mut(target) {
                    c.fire = true;
                }
                run.ledger.lean(Line::Warden, 2);
                self.emit(tick, 0, Beat::Ignited { at: target });
            }
            Action::Clear(_) | Action::Cut(_) => {
                if let Some(c) = run.board.get_mut(target) {
                    let inside = matches!(c.feature, Feature::Briar { crate_inside: true });
                    c.feature = if inside {
                        Feature::Crate
                    } else {
                        Feature::None
                    };
                }
                if crew {
                    run.ledger.lean(Line::Warden, 2);
                    run.ledger.count(Line::Warden, 1);
                }
                self.emit(tick, 0, Beat::Cleared { at: target });
            }
            Action::Lift(_) | Action::Grab(_) => {
                let from_hands = run.at(target).filter(|t| t.carrying).map(|t| t.id);
                if let Some(v) = from_hands {
                    if let Some(t) = run.token_mut(v) {
                        t.carrying = false;
                    }
                } else if let Some(c) = run.board.get_mut(target) {
                    c.feature = Feature::None;
                }
                if let Some(t) = run.token_mut(id) {
                    t.carrying = true;
                }
                if crew {
                    run.ledger.lean(Line::Hauler, 1);
                    // Taking a crate from under a scrapper's nose rankles.
                    let near: Vec<TokenId> = run
                        .tokens
                        .iter()
                        .filter(|t| {
                            t.kind == Kind::Scrapper && t.active() && t.at.distance(target) <= 2
                        })
                        .map(|t| t.id)
                        .collect();
                    for s in near {
                        self.trust(run, s, -1, tick);
                    }
                }
                self.emit(tick, 0, Beat::Lifted { id, from: target });
                if !crew {
                    self.emit(
                        tick,
                        0,
                        Beat::Grabbed {
                            id,
                            from: target,
                            victim: from_hands,
                        },
                    );
                }
            }
            Action::Drop(_) => {
                let home = matches!(run.board.at(target).feature, Feature::Depot);
                if let Some(t) = run.token_mut(id) {
                    t.carrying = false;
                }
                if home {
                    run.ledger.lean(Line::Hauler, 3);
                    run.ledger.count(Line::Hauler, 1);
                } else if let Some(c) = run.board.get_mut(target) {
                    c.feature = Feature::Crate;
                }
                self.emit(
                    tick,
                    0,
                    Beat::Dropped {
                        id,
                        at: target,
                        home,
                    },
                );
            }
            Action::Load(_) => {
                if let Some(t) = run.token_mut(id) {
                    t.carrying = false;
                }
                if let Some(tram) = run.tokens.iter_mut().find(|t| t.tail.contains(&target)) {
                    tram.cargo = (tram.cargo + 1).min(CARGO_MAX);
                    let tram = tram.id;
                    run.ledger.lean(Line::Hauler, 1);
                    self.emit(
                        tick,
                        0,
                        Beat::Loaded {
                            id,
                            tram,
                            at: target,
                        },
                    );
                }
            }
            Action::Ring(_) => self.emit(tick, 0, Beat::Rang { at: target }),
            Action::Look => {
                run.look_out(id, at);
                self.emit(tick, 0, Beat::Looked { id, at });
            }
            Action::Give(_) => {
                if let Some(to) = run.at(target).map(|t| t.id) {
                    if let Some(t) = run.token_mut(id) {
                        t.carrying = false;
                    }
                    if let Some(t) = run.token_mut(to) {
                        t.carrying = true;
                    }
                    run.ledger.lean(Line::Friend, 3);
                    run.ledger.count(Line::Friend, 1);
                    self.trust(run, to, 2, tick);
                    self.emit(
                        tick,
                        0,
                        Beat::Given {
                            from: id,
                            to,
                            at: target,
                        },
                    );
                }
            }
            Action::Stash(_) => {
                if let Some(t) = run.token_mut(id) {
                    t.carrying = false;
                }
                run.tally.stashed += 1;
                self.emit(tick, 0, Beat::Stashed { id, at: target });
            }
            Action::Rally(_) => {
                if let Some(t) = run.tokens.iter_mut().find(|t| t.at == target && !t.gone) {
                    let woke = t.asleep;
                    t.asleep = false;
                    t.down = false;
                    t.hp = if woke { t.kind.max_hp() } else { t.hp.max(1) };
                    let who = t.id;
                    self.emit(
                        tick,
                        0,
                        if woke {
                            Beat::Woke {
                                id: who,
                                at: target,
                            }
                        } else {
                            Beat::Rallied {
                                id: who,
                                at: target,
                            }
                        },
                    );
                }
            }
            Action::Throw | Action::Signal(_) => {
                if let Some(sw) = run.board.get_mut(target).and_then(|c| c.switch.as_mut()) {
                    sw.state ^= 1;
                    let state = sw.state;
                    self.emit(tick, 0, Beat::Switched { at: target, state });
                }
            }
            Action::Whistle => {
                self.emit(tick, 0, Beat::Whistled { at });
                let moths: Vec<(TokenId, Hex)> = run
                    .tokens
                    .iter()
                    .filter(|t| {
                        t.kind == Kind::Moth && t.active() && t.at.distance(at) <= WHISTLE_RANGE
                    })
                    .map(|t| (t.id, t.at))
                    .collect();
                for (m, mat) in moths {
                    if let Some(t) = run.token_mut(m) {
                        t.spooked = true;
                    }
                    let dir = away(at, mat);
                    pushes.push((
                        id,
                        Push {
                            id: m,
                            dir,
                            distance: 1,
                        },
                    ));
                }
            }
            Action::Watch => {
                self.watching.insert(id);
            }
            Action::Nibble(_) => {
                if let Some(c) = run.board.get_mut(target) {
                    if let Feature::Lantern { fuel } = &mut c.feature {
                        *fuel = fuel.saturating_sub(1);
                        let fuel = *fuel;
                        self.emit(tick, 0, Beat::Dimmed { at: target, fuel });
                    }
                }
            }
        }
    }

    /// Shove everyone at once and hurt whoever hits something.
    fn resolve_pushes(&mut self, run: &mut Run, pushes: &[(TokenId, Push)], tick: u8, phase: u8) {
        if pushes.is_empty() {
            return;
        }
        let positions: BTreeMap<TokenId, Hex> = run
            .tokens
            .iter()
            .filter(|t| !t.gone)
            .map(|t| (t.id, t.at))
            .collect();
        let kinds: BTreeMap<TokenId, Kind> = run.tokens.iter().map(|t| (t.id, t.kind)).collect();
        let list: Vec<Push> = pushes.iter().map(|(_, p)| *p).collect();
        let board = run.board.clone();
        // The tram's cars are as good as a wall to be shoved into.
        let cars: BTreeSet<Hex> = run
            .tokens
            .iter()
            .filter(|t| !t.gone)
            .flat_map(|t| t.tail.iter().copied())
            .collect();
        let outcomes = motion::resolve_pushes(&list, &positions, |id, h| {
            if cars.contains(&h) {
                return false;
            }
            let from = positions.get(&id).copied().unwrap_or(h);
            match kinds.get(&id) {
                Some(Kind::Moth) => board.at(h).flyable(),
                Some(Kind::Tram) | None => false,
                Some(_) => {
                    board.at(h).walkable() && board.at(h).height <= board.at(from).height + 2
                }
            }
        });
        let mut hurt: Vec<(TokenId, Hurt)> = Vec::new();
        for o in &outcomes {
            let from = positions[&o.id];
            let end_at = o.path.last().copied().unwrap_or(from);
            if let Some(t) = run.token_mut(o.id) {
                t.at = end_at;
            }
            let bump = match &o.end {
                PushEnd::Free => None,
                PushEnd::Wall(_) => Some(Bump::Wall),
                PushEnd::Token(other) => {
                    if !kinds.get(other).is_some_and(|k| k.heavy()) {
                        hurt.push((*other, Hurt::Bump));
                    }
                    Some(Bump::Occupied)
                }
                PushEnd::Collided(_) => Some(Bump::Clash),
                PushEnd::Pinched => {
                    hurt.push((o.id, Hurt::Pinched));
                    None
                }
            };
            if bump.is_some() {
                hurt.push((o.id, Hurt::Bump));
            }
            let drop = i32::from(board.at(from).height) - i32::from(board.at(end_at).height);
            if drop >= 2 {
                hurt.push((o.id, Hurt::Fall));
            }
            if kinds.get(&o.id) == Some(&Kind::Moth) && board.at(end_at).fire {
                hurt.push((o.id, Hurt::Fire));
            }
            self.emit(
                tick,
                phase,
                Beat::Pushed {
                    id: o.id,
                    from,
                    dir: o.dir,
                    path: o.path.clone(),
                    end: bump,
                },
            );
            self.stagger(run, o.id, tick, phase);
        }
        for (id, cause) in hurt {
            self.hurt(run, id, tick, phase, cause);
            // Crew hurting a scrapper is remembered.
            if pushes
                .iter()
                .any(|(by, p)| p.id == id && run.token(*by).is_some_and(|t| t.kind.is_crew()))
            {
                self.trust(run, id, -1, tick);
            }
        }
    }

    // ------------------------------------------------------------- moves

    fn moves(&mut self, run: &mut Run, tick: u8) {
        let mut movers: Vec<Mover> = Vec::new();
        for t in run.tokens.iter().filter(|t| t.active() && !t.kind.heavy()) {
            if self.halted.contains(&t.id) {
                continue;
            }
            if let Some(Step::Move(d)) = self.step(t.id, tick) {
                movers.push(Mover {
                    id: t.id,
                    from: t.at,
                    to: t.at.step(*d),
                    heavy: false,
                    tail: vec![],
                });
            }
        }
        // The tram, on its schedule.
        let mut tram_halt = None;
        if let Some(tram) = run.tram().cloned() {
            let cells: Vec<Hex> = tram.cells().collect();
            let next = run.board.train_next(&cells, tram.heading);
            if let Some(next) = next.filter(|_| brain::tram_ticks(run.round).contains(&tick)) {
                let (to, dir) = (next.cells[0], next.heading);
                let cell = run.board.at(to);
                let victim = run.at(to).cloned();
                let aside = victim
                    .as_ref()
                    .and_then(|v| knock_aside(run, v, to, dir, &[]));
                if !matches!(cell.feature, Feature::None) || victim.is_some() && aside.is_none() {
                    tram_halt = Some((tram.at, victim.map(|v| v.id)));
                } else {
                    let mut cells = cells;
                    if next.reversed {
                        cells.reverse();
                        self.emit(
                            tick,
                            1,
                            Beat::Reversed {
                                id: tram.id,
                                at: cells[0],
                            },
                        );
                    }
                    if let Some(t) = run.token_mut(tram.id) {
                        t.at = cells[0];
                        t.tail = cells[1..].to_vec();
                        t.heading = dir;
                    }
                    movers.push(Mover {
                        id: tram.id,
                        from: cells[0],
                        to,
                        heavy: true,
                        tail: cells[1..].to_vec(),
                    });
                }
            }
        }
        if let Some((at, victim)) = tram_halt {
            self.emit(tick, 1, Beat::Halted { at });
            self.emit(tick, 1, Beat::Honk { at });
            self.noises.push((at, 4));
            if let Some(v) = victim {
                self.hurt(run, v, tick, 1, Hurt::Tram);
            }
        }
        if movers.is_empty() {
            return;
        }
        let occupants: BTreeMap<Hex, TokenId> = run
            .tokens
            .iter()
            .filter(|t| !t.gone)
            .flat_map(|t| t.cells().map(|h| (h, t.id)))
            .collect();
        let froms: BTreeMap<TokenId, (Hex, Kind)> =
            run.tokens.iter().map(|t| (t.id, (t.at, t.kind))).collect();
        let board = run.board.clone();
        let report = motion::resolve_moves(&movers, &occupants, |id, h| match froms.get(&id) {
            Some((_, Kind::Tram)) => true,
            Some((_, Kind::Moth)) => board.at(h).flyable(),
            Some((from, _)) => board.can_step(*from, h),
            None => false,
        });
        let mut moved: Vec<TokenId> = Vec::new();
        for m in &movers {
            match &report.outcomes[&m.id] {
                Outcome::Moved => {
                    if let Some(t) = run.token_mut(m.id) {
                        t.at = m.to;
                        if !t.tail.is_empty() {
                            t.tail.insert(0, m.from);
                            t.tail.pop();
                        }
                        if let Some(d) = Dir::between(m.from, m.to) {
                            t.heading = d;
                        }
                    }
                    self.emit(
                        tick,
                        1,
                        Beat::Moved {
                            id: m.id,
                            from: m.from,
                            to: m.to,
                        },
                    );
                    moved.push(m.id);
                }
                Outcome::Blocked(why) => {
                    let why = match why {
                        Blocked::Wall => Bump::Wall,
                        Blocked::Clash(_) => {
                            run.tally.clashes += 1;
                            Bump::Clash
                        }
                        Blocked::Swap(_) => Bump::Swap,
                        Blocked::Occupied(_) => Bump::Occupied,
                        Blocked::Heavy(_) => Bump::Tram,
                    };
                    self.emit(
                        tick,
                        1,
                        Beat::Bumped {
                            id: m.id,
                            at: m.from,
                            toward: m.to,
                            why,
                        },
                    );
                    self.noises.push((m.from, 1));
                    self.halted.insert(m.id);
                }
            }
        }
        // Rams: knock the victim aside.
        for ram in &report.rams {
            let Some(victim) = run.token(ram.victim).cloned() else {
                continue;
            };
            let dir = ram.dir.unwrap_or(Dir::E);
            let to = knock_aside(run, &victim, ram.at, dir, &[])
                .or_else(|| nearest_free(run, &victim, ram.at))
                .unwrap_or(ram.at);
            if let Some(t) = run.token_mut(ram.victim) {
                t.at = to;
            }
            run.tally.rams += 1;
            self.emit(
                tick,
                1,
                Beat::Rammed {
                    victim: ram.victim,
                    at: ram.at,
                    to,
                },
            );
            self.emit(tick, 1, Beat::Honk { at: ram.at });
            self.noises.push((ram.at, 4));
            self.hurt(run, ram.victim, tick, 1, Hurt::Tram);
            self.stagger(run, ram.victim, tick, 1);
        }
        // Moths that fly into fire.
        for &id in &moved {
            if let Some(t) = run.token(id) {
                if t.kind == Kind::Moth && run.board.at(t.at).fire {
                    run.tally.moths_burnt += 1;
                    self.hurt(run, id, tick, 1, Hurt::Fire);
                }
            }
        }
        for &id in &moved {
            self.deliver(run, id, tick);
        }
        self.after_moves(run, tick, &moved);
    }

    /// A tram at the end of a line leaves its crates with whoever is there.
    fn deliver(&mut self, run: &mut Run, id: TokenId, tick: u8) {
        let Some((at, crates)) = run
            .token(id)
            .filter(|t| t.kind == Kind::Tram && t.cargo > 0)
            .map(|t| (t.at, t.cargo))
        else {
            return;
        };
        let Some(stop) = run.board.stop_at(at) else {
            return;
        };
        if let Some(t) = run.token_mut(id) {
            t.cargo = 0;
        }
        let n = u16::from(crates);
        run.tally.delivered += n;
        self.emit(
            tick,
            2,
            Beat::Delivered {
                tram: id,
                at,
                crates,
                stop,
            },
        );
        match stop {
            Stop::Depot => {
                run.ledger.lean(Line::Hauler, 3);
                run.ledger.count(Line::Hauler, n);
            }
            Stop::Camp => {
                run.ledger.lean(Line::Friend, 3);
                run.ledger.count(Line::Friend, n);
                run.tally.stashed += n;
                // The whole camp hears who sent it.
                let scrappers: Vec<TokenId> = run
                    .tokens
                    .iter()
                    .filter(|t| t.kind == Kind::Scrapper && !t.gone)
                    .map(|t| t.id)
                    .collect();
                for s in scrappers {
                    self.trust(run, s, 2, tick);
                }
            }
        }
    }

    fn after_moves(&mut self, run: &mut Run, tick: u8, moved: &[TokenId]) {
        // Watchers spring on the first stranger to come close.
        let watchers: Vec<TokenId> = self.watching.iter().copied().collect();
        let mut pushes = Vec::new();
        for w in watchers {
            let Some(wt) = run.token(w).filter(|t| t.active()).cloned() else {
                continue;
            };
            let intruder = moved.iter().filter_map(|id| run.token(*id)).find(|t| {
                !t.kind.is_crew() && !t.kind.heavy() && t.active() && t.at.distance(wt.at) == 1
            });
            if let Some(t) = intruder {
                let dir = Dir::between(wt.at, t.at).unwrap_or(Dir::E);
                self.emit(
                    tick,
                    2,
                    Beat::WatchSprung {
                        watcher: w,
                        target: t.id,
                        at: t.at,
                    },
                );
                pushes.push((
                    w,
                    Push {
                        id: t.id,
                        dir,
                        distance: 1,
                    },
                ));
                self.watching.remove(&w);
            }
        }
        self.resolve_pushes(run, &pushes, tick, 2);
        // Engagement: enemies face to face stop moving.
        for &id in moved {
            let Some(t) = run.token(id).filter(|t| t.active()).cloned() else {
                continue;
            };
            let engaged = run
                .tokens
                .iter()
                .any(|o| o.active() && o.at.distance(t.at) == 1 && t.enemies(o));
            if engaged && !self.halted.contains(&id) {
                self.halted.insert(id);
                let left = self.plans.get(&id).map_or(0, |p| {
                    p.steps
                        .iter()
                        .skip(usize::from(tick) + 1)
                        .filter(|s| matches!(s, Step::Move(_)))
                        .count()
                });
                if left > 0 {
                    self.emit(tick, 2, Beat::Engaged { id, at: t.at });
                }
            }
        }
    }

    // ------------------------------------------------------------- the night

    fn night(&mut self, run: &mut Run) {
        let t = TICKS;
        // Fire hurts whoever stands in it.
        let burning: Vec<TokenId> = run
            .tokens
            .iter()
            .filter(|k| !k.gone && !k.kind.heavy() && run.board.at(k.at).fire)
            .map(|k| k.id)
            .collect();
        for id in burning {
            self.hurt(run, id, t, 2, Hurt::Fire);
        }
        // Fire spreads along briar, burns out, and lights lanterns it touches.
        let spread = brain::fire_forecast(&run.board);
        let out: Vec<Hex> = run
            .board
            .iter()
            .filter(|(_, c)| c.fire)
            .map(|(h, _)| h)
            .collect();
        for h in &out {
            let c = run.board.get_mut(*h).expect("burning cell exists");
            let was_briar = c.is_briar();
            let crate_lost = matches!(c.feature, Feature::Briar { crate_inside: true });
            c.fire = false;
            if was_briar {
                c.feature = Feature::None;
                run.ledger.count(Line::Warden, 1);
                run.tally.briar_burnt += 1;
            }
            if matches!(c.ground, crate::map::Ground::Grass) {
                c.scorched = true;
            }
            if crate_lost {
                run.tally.crates_burnt += 1;
            }
            self.emit(t, 2, Beat::BurntOut { at: *h, crate_lost });
        }
        for h in &spread {
            if let Some(c) = run.board.get_mut(*h) {
                c.fire = true;
            }
            self.emit(t, 2, Beat::Ignited { at: *h });
        }
        let near_fire: Vec<Hex> = run
            .board
            .iter()
            .filter(|(h, c)| {
                matches!(
                    c.feature,
                    Feature::Lantern { fuel: 0 } | Feature::Beacon { lit: false }
                ) && h
                    .neighbours()
                    .iter()
                    .any(|n| out.contains(n) || spread.contains(n))
            })
            .map(|(h, _)| h)
            .collect();
        for h in near_fire {
            if let Some(c) = run.board.get_mut(h) {
                c.feature = lit_up(c.feature);
            }
            run.ledger.lean(Line::Keeper, 1);
            run.first_light.get_or_insert(run.round);
            self.emit(t, 2, Beat::Lit { at: h });
        }
        // The storm's wind thins the lanterns late in the night.
        if run.round >= 7 {
            let lit: Vec<Hex> = run.board.lit_lanterns().map(|(h, _)| h).collect();
            for h in lit {
                if let Some(Feature::Lantern { fuel }) =
                    run.board.get_mut(h).map(|c| &mut c.feature)
                {
                    *fuel -= 1;
                    let fuel = *fuel;
                    self.emit(t, 2, Beat::Dimmed { at: h, fuel });
                }
            }
        }
        // Briar grows into the dark.
        let occupied = run.occupied();
        let n = brain::growth(run.round, run.ledger.focus == Some(Line::Warden));
        for h in brain::grow(&mut run.board, &occupied, n) {
            self.emit(t, 2, Beat::Grew { at: h });
        }
        // Noise wakes sleepers and spooks moths.
        for k in &mut run.tokens {
            if k.kind == Kind::Moth {
                k.spooked = false;
            }
        }
        let noises = self.noises.clone();
        for (at, loud) in noises {
            let near: Vec<(TokenId, Kind, bool)> = run
                .tokens
                .iter()
                .filter(|k| !k.gone && k.at.distance(at) <= loud)
                .map(|k| (k.id, k.kind, k.asleep))
                .collect();
            for (id, kind, asleep) in near {
                if asleep && loud >= 3 {
                    if let Some(k) = run.token_mut(id) {
                        k.asleep = false;
                        let kat = k.at;
                        self.emit(t, 2, Beat::Woke { id, at: kat });
                    }
                }
                if kind == Kind::Moth {
                    if let Some(k) = run.token_mut(id) {
                        k.spooked = true;
                    }
                }
            }
        }
        // The ledger.
        let lit = run.lit();
        for mark in run.ledger.close_round(run.round, lit) {
            self.emit(
                t,
                2,
                Beat::Mark {
                    line: mark.line,
                    tier: mark.tier,
                },
            );
        }
        self.emit(t, 2, Beat::RoundEnd { round: run.round });
        run.round += 1;
        if run.round > ROUNDS || !run.crew_standing() {
            run.finished = true;
            run.intents.clear();
            return;
        }
        self.emit(t, 2, Beat::Storm { level: run.round });
        self.arrivals(run);
        run.intents = brain::plan_all(run);
    }

    fn arrivals(&mut self, run: &mut Run) {
        let t = TICKS;
        let focus = run.ledger.focus;
        // Moths come once there is light to come for.
        let moth_from = run.first_light.map_or(4, |r| (r + 1).max(2));
        if run.round >= moth_from {
            let cap = [0, 0, 2, 2, 3, 3, 4, 4, 5][usize::from(run.round.min(9) - 1)]
                + usize::from(focus == Some(Line::Keeper));
            let cap = cap.max(1);
            let alive = run
                .tokens
                .iter()
                .filter(|k| k.kind == Kind::Moth && !k.gone)
                .count();
            let crew: Vec<Hex> = run
                .tokens
                .iter()
                .filter(|k| k.kind.is_crew())
                .map(|k| k.at)
                .collect();
            let occupied = run.occupied();
            let edge: Vec<Hex> = Hex::ORIGIN
                .ring(crate::map::RADIUS)
                .into_iter()
                .chain(Hex::ORIGIN.ring(crate::map::RADIUS - 1))
                .filter(|h| {
                    run.board.at(*h).flyable()
                        && !occupied.contains(h)
                        && crew.iter().all(|c| c.distance(*h) >= 5)
                })
                .collect();
            let mut rng = run.rng.fork(0x0307_0000 | u64::from(run.round));
            for _ in 0..cap.saturating_sub(alive).min(2) {
                let Some(&at) = rng.pick(&edge) else { break };
                if run.at(at).is_some() {
                    continue;
                }
                let id = run.spawn(Kind::Moth, at);
                self.emit(
                    t,
                    2,
                    Beat::Arrived {
                        id,
                        at,
                        kind: Kind::Moth,
                    },
                );
            }
        }
        // Scrappers come for salvage.
        if run.round >= 3 {
            let want = if run.round >= 6 { 3 } else { 2 }
                + usize::from(run.round >= 5 && matches!(focus, Some(Line::Hauler | Line::Friend)));
            let alive = run
                .tokens
                .iter()
                .filter(|k| k.kind == Kind::Scrapper && !k.gone)
                .count();
            let camps: Vec<Hex> = run
                .board
                .iter()
                .filter(|(_, c)| matches!(c.feature, Feature::Camp))
                .flat_map(|(h, _)| h.spiral(1))
                .filter(|h| run.board.at(*h).walkable())
                .collect();
            for _ in alive..want {
                let Some(&at) = camps.iter().find(|h| run.at(**h).is_none()) else {
                    break;
                };
                let id = run.spawn(Kind::Scrapper, at);
                self.emit(
                    t,
                    2,
                    Beat::Arrived {
                        id,
                        at,
                        kind: Kind::Scrapper,
                    },
                );
            }
        }
    }
}

/// The direction from `from` most nearly pointing at `to`.
#[must_use]
pub fn away(from: Hex, to: Hex) -> Dir {
    let (fx, fy) = from.to_plane();
    let (tx, ty) = to.to_plane();
    let angle = (ty - fy).atan2(tx - fx);
    Dir::ALL
        .into_iter()
        .min_by(|a, b| {
            let da = (a.angle() - angle).sin().abs() + (1.0 - (a.angle() - angle).cos());
            let db = (b.angle() - angle).sin().abs() + (1.0 - (b.angle() - angle).cos());
            da.total_cmp(&db)
        })
        .unwrap_or(Dir::E)
}

/// Where the tram throws someone it hits at `at` going `dir`: to its
/// right, else its left. `None` if both are blocked.
fn knock_aside(run: &Run, victim: &Token, at: Hex, dir: Dir, taken: &[Hex]) -> Option<Hex> {
    [dir.turn(-1), dir.turn(1), dir.turn(-2), dir.turn(2)]
        .into_iter()
        .map(|d| at.step(d))
        .find(|h| {
            let c: Cell = run.board.at(*h);
            let open = if victim.kind.flies() {
                c.flyable()
            } else {
                c.walkable()
            };
            open && !c.rail && run.at(*h).is_none() && !taken.contains(h)
        })
}

/// The nearest cell anyone thrown clear could land in, when there is none
/// to either side.
fn nearest_free(run: &Run, victim: &Token, from: Hex) -> Option<Hex> {
    from.spiral(crate::map::RADIUS).into_iter().find(|h| {
        let c = run.board.at(*h);
        let open = if victim.kind.flies() {
            c.flyable()
        } else {
            c.walkable()
        };
        open && run.at(*h).is_none()
    })
}

/// A lantern or the beacon, burning.
const fn lit_up(feature: Feature) -> Feature {
    match feature {
        Feature::Beacon { .. } => Feature::Beacon { lit: true },
        _ => Feature::Lantern { fuel: LANTERN_FULL },
    }
}

/// What a seat is allowed to know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub seat: SeatId,
    pub round: u8,
    pub settings: Settings,
    /// The board as this seat remembers it. Cells it has never seen are
    /// blank ([`Cell::VOID`]); [`View::sight`] tells them from the edge of
    /// the land, which is known from the start.
    pub board: Board,
    pub sight: Hexagon<Sight>,
    /// Its own crew, and whatever else it can see.
    pub tokens: Vec<Token>,
    /// The intentions it is allowed to read.
    pub intents: Vec<(TokenId, Plan<Action>)>,
    pub forecast: Forecast,
    pub ledger: Ledger,
    pub tally: Tally,
    pub finished: bool,
    /// The ticks the tram moves on this round.
    pub tram_ticks: Vec<u8>,
    /// Briar cells that will grow this round.
    pub growth: usize,
}

impl View {
    #[must_use]
    pub fn sees(&self, h: Hex) -> bool {
        self.sight.get(h) == Some(&Sight::Visible)
    }

    #[must_use]
    pub fn knows(&self, h: Hex) -> bool {
        self.sight.get(h).is_some_and(|s| *s != Sight::Never)
    }

    #[must_use]
    pub fn token(&self, id: TokenId) -> Option<&Token> {
        self.tokens.iter().find(|t| t.id == id)
    }

    /// This seat's crew, in joining order.
    pub fn crew(&self) -> impl Iterator<Item = &Token> {
        self.tokens
            .iter()
            .filter(move |t| t.owner == Some(self.seat))
    }

    /// The context actions need.
    #[must_use]
    pub const fn context(&self) -> Context {
        Context {
            telegraphs: self.settings.telegraphs,
        }
    }
}

/// What can be worked out about the future.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Forecast {
    pub tram: Vec<TramStep>,
    /// The known cells the tram fills as the round begins, and then at the
    /// end of each tick of it.
    pub track: Vec<Vec<Hex>>,
    /// Briar to come, and in which round from now (0 or 1).
    pub briar: Vec<(Hex, u8)>,
    /// Briar that will catch fire when this round ends.
    pub fire: Vec<Hex>,
}

impl Authority for Run {
    type Orders = Orders;
    type View = View;
    type Event = Event;

    fn seats(&self) -> Vec<SeatId> {
        self.seats_list()
    }

    fn view(&self, seat: SeatId) -> View {
        Self::view(self, seat)
    }

    fn check(&self, seat: SeatId, orders: &Orders) -> Result<(), String> {
        let mut seen = BTreeSet::new();
        for (id, plan) in &orders.plans {
            let t = self.token(*id).ok_or_else(|| format!("no token {id}"))?;
            if t.owner != Some(seat) {
                return Err(format!("{} is not yours", t.kind.name()));
            }
            if !t.active() {
                return Err(format!("{} cannot act", t.kind.name()));
            }
            if !Self::allows(t, plan) {
                return Err(format!("{}'s plan is too long", t.kind.name()));
            }
            if !seen.insert(*id) {
                return Err(format!("two plans for {}", t.kind.name()));
            }
        }
        Ok(())
    }

    fn resolve(&mut self, orders: &BTreeMap<SeatId, Orders>) {
        self.play(orders);
    }

    fn witnessed(&self, seat: SeatId) -> Vec<Event> {
        self.witnessed.get(&seat).cloned().unwrap_or_default()
    }

    fn finished(&self) -> bool {
        self.finished
    }
}
