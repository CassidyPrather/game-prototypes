//! A round playing out, and the questions it stops to ask.
//!
//! [`Round::run`] plays until somebody has to decide something or the round
//! is over. What happened is a list of [`Moment`]s, each with the ship as it
//! was before and after, so that a page can be drawn from them and nothing
//! else.
//!
//! Two beats, everyone's first action and then everyone's second, and then
//! the ship's turn. Each beat goes: hatches turned on the way, engaging,
//! orders, everything aimed, and walking.

use std::collections::BTreeMap;

use wnrpg_core::Hex;
use wnrpg_core::motion::{Blocked, Mover, Outcome as Step1, resolve_moves};

use crate::act::{self, Act, Demand, Job, Mark, Mend, Outcome, Plan, Planned, step_of};
use crate::brain;
use crate::deck::{DOORS, DoorId, ROOMS, RoomId, Tile};
use crate::game::{End, Game, Hatch, Health, Id, Lamp, Machine, PEOPLE, Side, Wear, room_near};
use crate::odds::{Odds, Why};
use crate::tide;

/// Interruptions a player gets to decide, each round. After that hijackers
/// stagger like everybody else.
pub const ASKS: usize = 2;

/// How a roll came out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roll {
    pub odds: Odds,
    /// 1 to 100. At or under the odds wins.
    pub rolled: i32,
    pub won: bool,
}

/// Why somebody could not do what they meant to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// Somebody has hold of them.
    Grabbed(Id),
    /// Whoever or whatever it was is not in reach any more.
    Gone(Option<Id>),
    /// A hatch has shut in their face.
    Shut(DoorId),
    /// The lights went out.
    Dark(RoomId),
    /// The water is higher than it was.
    Water(RoomId),
    /// Still getting over the last thing.
    Dazed,
}

/// What somebody can do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    KeepGoing,
    BreakFree,
    CallFriend(Id),
    /// The same thing, to somebody else.
    Switch(Act),
    Follow(Tile),
    Hold,
    Force(DoorId),
    GoRound(Tile),
    Listen(DoorId),
    ShootAnyway,
    Drop,
    PushThrough,
    BackOut,
}

/// One way it can go, and the odds of it. No odds means it always works.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    pub choice: Choice,
    pub odds: Option<Odds>,
}

/// The page has stopped, and wants to know how it goes wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub who: Id,
    pub beat: usize,
    pub trouble: Trouble,
    /// What they were trying to do.
    pub act: Act,
    pub ways: Vec<Way>,
}

/// Why a walk ended early.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Somebody was in the way.
    Blocked(Option<Id>),
    /// Somebody was waiting for them.
    Ambushed(Id),
}

/// What happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Walked {
        path: Vec<Tile>,
        run: bool,
        stopped: Option<Stop>,
    },
    Did {
        act: Act,
        outcome: Outcome,
    },
    /// The panel where it went wrong. A [`Kind::Chose`] follows it.
    Interrupted {
        trouble: Trouble,
        act: Act,
    },
    Staggered(Trouble),
    Chose {
        choice: Choice,
        act: Act,
        won: bool,
    },
    Turned {
        door: DoorId,
        now: Hatch,
    },
    /// A room went up a whole level.
    Flooded {
        room: RoomId,
        level: u8,
    },
    /// It is going to strike here next.
    Loomed(RoomId),
    Struck {
        room: RoomId,
        lamp: bool,
    },
    /// It went for the lure instead.
    Bitten,
    /// Drowning hurt them.
    Swept(Id),
    BeaconSent,
    Died(Id),
    /// Cannot live with it.
    Mourned(Id),
    Defected(Id),
    Ended(End),
}

/// One thing that happened, with the ship on either side of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    pub beat: usize,
    pub who: Option<Id>,
    pub room: RoomId,
    pub kind: Kind,
    pub roll: Option<Roll>,
    pub before: Game,
    pub after: Game,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Turns,
    /// Engaging, ordering, aiming, then settling how a walk will go.
    Acts(u8, Id),
    Walk,
    Close,
    Ship,
    Over,
}

/// A round in progress.
#[derive(Clone, Debug)]
pub struct Round {
    pub game: Game,
    pub moments: Vec<Moment>,
    plans: Vec<Plan>,
    beat: usize,
    phase: Phase,
    /// Whose action this beat is gone.
    spent: [bool; PEOPLE],
    /// Where walkers are bound, once that is settled.
    bound: BTreeMap<Id, Tile>,
    asked: usize,
    ask: Option<Ask>,
    answer: Option<Choice>,
}

impl Round {
    /// Everybody has settled on a plan. One each, hijackers and crew alike,
    /// by [`Id`].
    #[must_use]
    pub fn new(game: Game, plans: Vec<Plan>) -> Self {
        let mut plans = plans;
        let mut game = game;
        // What was heard through a hatch was about this round.
        game.overheard = [false; PEOPLE];
        plans.resize(game.people.len(), Plan::default());
        // An empty panel is somebody catching their breath, which is worth
        // as much as doing it on purpose.
        for id in game.standing(Side::Hijackers) {
            for a in &mut plans[id].acts {
                a.get_or_insert(Planned {
                    act: Act::Focus,
                    odds: None,
                });
            }
        }
        Self {
            game,
            moments: Vec::new(),
            plans,
            beat: 0,
            phase: Phase::Turns,
            spent: [false; PEOPLE],
            bound: BTreeMap::new(),
            asked: 0,
            ask: None,
            answer: None,
        }
    }

    /// What the page is waiting to hear.
    #[must_use]
    pub const fn ask(&self) -> Option<&Ask> {
        self.ask.as_ref()
    }

    #[must_use]
    pub fn over(&self) -> bool {
        self.phase == Phase::Over
    }

    /// Answer the question, by its place in [`Ask::ways`].
    pub fn choose(&mut self, way: usize) {
        if let Some(choice) = self
            .ask
            .as_ref()
            .and_then(|a| a.ways.get(way))
            .map(|w| w.choice)
        {
            self.answer = Some(choice);
            self.ask = None;
        }
    }

    /// Play on until there is a question, or the round is over.
    pub fn run(&mut self) {
        while self.ask.is_none() && self.phase != Phase::Over {
            self.step();
        }
    }

    fn note(
        &mut self,
        before: Game,
        who: Option<Id>,
        room: RoomId,
        kind: Kind,
        roll: Option<Roll>,
    ) {
        self.moments.push(Moment {
            beat: self.beat,
            who,
            room,
            kind,
            roll,
            before,
            after: self.game.clone(),
        });
    }

    fn step(&mut self) {
        match self.phase {
            Phase::Turns => {
                self.open_beat();
                self.phase = Phase::Acts(0, 0);
            }
            Phase::Acts(step, id) if id < self.plans.len() => {
                if self.act(step, id) {
                    self.phase = Phase::Acts(step, id + 1);
                }
            }
            Phase::Acts(step, _) => {
                self.phase = if step < 3 {
                    Phase::Acts(step + 1, 0)
                } else {
                    Phase::Walk
                };
            }
            Phase::Walk => {
                self.walk();
                self.phase = Phase::Close;
            }
            Phase::Close => {
                self.turn_hatches(Side::Crew);
                self.game.look_around();
                self.phase = if self.finished() {
                    Phase::Over
                } else if self.beat == 0 {
                    self.beat = 1;
                    Phase::Turns
                } else {
                    Phase::Ship
                };
            }
            Phase::Ship => {
                for (kind, room, who, before, after) in tide::turn(&mut self.game) {
                    self.moments.push(Moment {
                        beat: 2,
                        who,
                        room,
                        kind,
                        roll: None,
                        before,
                        after,
                    });
                }
                self.phase = Phase::Over;
            }
            Phase::Over => {}
        }
    }

    /// Nobody left to carry on with the round.
    fn finished(&mut self) -> bool {
        if self.game.standing(Side::Hijackers).next().is_none() {
            let before = self.game.clone();
            self.game.end = Some(End::Overrun);
            self.note(before, None, 0, Kind::Ended(End::Overrun), None);
        }
        self.game.end.is_some()
    }

    fn open_beat(&mut self) {
        self.spent = [false; PEOPLE];
        self.bound.clear();
        for id in 0..self.plans.len() {
            if self.game.people[id].dazed > 0 {
                self.game.people[id].dazed -= 1;
                self.spent[id] = true;
                if self.game.up(id) && self.plans[id].acts[self.beat].is_some() {
                    let before = self.game.clone();
                    let room = self.game.room_of(id);
                    self.note(
                        before,
                        Some(id),
                        room,
                        Kind::Staggered(Trouble::Dazed),
                        None,
                    );
                }
            }
        }
        self.turn_hatches(Side::Hijackers);
    }

    fn turn_hatches(&mut self, side: Side) {
        for id in 0..self.plans.len() {
            if self.game.people[id].side != side {
                continue;
            }
            for turn in self.plans[id].turns.clone() {
                if turn.beat == self.beat && self.game.can_turn(id, turn.door) {
                    // Crew only ever shut a hatch behind them.
                    if side == Side::Crew && self.game.hatches[turn.door] != Hatch::Open {
                        continue;
                    }
                    self.turn(id, turn.door);
                }
            }
        }
    }

    fn turn(&mut self, id: Id, door: DoorId) {
        let before = self.game.clone();
        act::flip(&mut self.game, door);
        let now = self.game.hatches[door];
        let room = room_near(DOORS[door].at);
        self.note(before, Some(id), room, Kind::Turned { door, now }, None);
    }

    /// One person's part in one step of the beat. False if it stopped to
    /// ask something.
    fn act(&mut self, step: u8, id: Id) -> bool {
        if self.spent[id] || !self.game.up(id) {
            return true;
        }
        let Some(planned) = self.plans[id].acts[self.beat].clone() else {
            return true;
        };
        if step_of(&planned.act) != step {
            return true;
        }
        if let Some(choice) = self.answer.take() {
            self.go_wrong(id, &planned, choice);
            return true;
        }
        if let Some(trouble) = self.trouble(id, &planned) {
            return self.stop(id, &planned, trouble);
        }
        match planned.act {
            Act::Walk(to) => {
                self.bound.insert(id, to);
            }
            _ if self.moot(id, &planned.act) => {
                // Somebody got there first. Catch a breath instead.
                self.resolve(id, Act::Focus, None);
            }
            _ => self.resolve(id, planned.act, planned.odds),
        }
        true
    }

    /// What stands between somebody and what they planned.
    fn trouble(&self, id: Id, planned: &Planned) -> Option<Trouble> {
        let g = &self.game;
        let me = &g.people[id];
        let act = &planned.act;
        if matches!(act, Act::Focus | Act::Busy) {
            return None;
        }
        if let Some(by) = me.held {
            let struggling = matches!(act, Act::Engage(Mark::Person(p)) if *p == by);
            // Crew carry on as best they can, unless it is their feet
            // they were going to use.
            let stuck = me.side == Side::Hijackers || matches!(act, Act::Walk(_));
            if stuck && !struggling {
                return Some(Trouble::Grabbed(by));
            }
        }
        if let Act::Walk(to) = *act {
            if act::valid(g, id, act) {
                return None;
            }
            return self.walk_trouble(id, to);
        }
        if self.moot(id, act) {
            return None;
        }
        if !act::valid(g, id, act) {
            let who = match *act {
                Act::Engage(Mark::Person(p))
                | Act::Shoot(Mark::Person(p))
                | Act::Order(p, _)
                | Act::Mend(Mend::Person(p)) => Some(p),
                _ => None,
            };
            return Some(Trouble::Gone(who));
        }
        if let Act::Shoot(mark) = act {
            let (_, room) = mark.place(g);
            let knew = planned
                .odds
                .as_ref()
                .is_some_and(|o| o.why.iter().any(|w| w.1 == Why::Dark));
            if g.dark(room) && !knew {
                return Some(Trouble::Dark(room));
            }
        }
        None
    }

    /// Why a walk that was possible is not any more.
    fn walk_trouble(&self, id: Id, to: Tile) -> Option<Trouble> {
        let g = &self.game;
        // The way they meant to go, as it was when they planned it: through
        // any hatch that only needs opening.
        let dry = crate::deck::Reach::from(g.people[id].at, |t, climb| {
            let door = crate::deck::door_at(t);
            let shut = door.is_some_and(|d| g.hatches[d] == Hatch::Sealed);
            (crate::deck::walkable(t) && !shut).then_some(if climb { 2 } else { 1 })
        });
        let path = dry.path(to);
        if let Some(d) = path
            .iter()
            .filter_map(|&t| crate::deck::door_at(t))
            .find(|&d| g.hatches[d] != Hatch::Open)
        {
            return Some(Trouble::Shut(d));
        }
        if let Some(&t) = path.iter().find(|&&t| g.depth(t) > 0) {
            return Some(Trouble::Water(room_near(t)));
        }
        // Only people in the way: walk as far as they let you.
        None
    }

    /// Whether there is nothing left to do, because it has been done.
    fn moot(&self, id: Id, act: &Act) -> bool {
        let g = &self.game;
        match *act {
            Act::Breach(d) => g.hatches[d] == Hatch::Open,
            Act::Mend(Mend::Leak(r)) => g.places[r].breach == 0,
            Act::Mend(Mend::Machine(m)) => g.machines[m.index()] == Wear::Working,
            Act::Mend(Mend::Person(p)) => g.people[p].health == Health::Fine,
            Act::Use(job) => job.machine(g, id).is_some() && !act::valid(g, id, act),
            Act::Shoot(Mark::Lamp(r)) => g.places[r].lamp == Lamp::Broken,
            _ => false,
        }
    }

    /// It has gone wrong. Crew stagger; hijackers are asked, twice a round.
    /// False if there is a question.
    fn stop(&mut self, id: Id, planned: &Planned, trouble: Trouble) -> bool {
        let hijacker = self.game.people[id].side == Side::Hijackers;
        if hijacker && self.asked < ASKS {
            let ways = self.ways(id, planned, trouble);
            if ways.len() >= 2 {
                self.asked += 1;
                let before = self.game.clone();
                let room = self.game.room_of(id);
                let act = planned.act;
                self.note(
                    before,
                    Some(id),
                    room,
                    Kind::Interrupted { trouble, act },
                    None,
                );
                self.ask = Some(Ask {
                    who: id,
                    beat: self.beat,
                    trouble,
                    act,
                    ways,
                });
                return false;
            }
        }
        self.stagger(id, trouble);
        true
    }

    /// Lose the action they were about to take.
    fn stagger(&mut self, id: Id, trouble: Trouble) {
        let before = self.game.clone();
        self.spent[id] = true;
        self.game.people[id].focus = 0;
        let room = self.game.room_of(id);
        self.note(before, Some(id), room, Kind::Staggered(trouble), None);
    }

    /// The ways it can go, from what is true now.
    fn ways(&self, id: Id, planned: &Planned, trouble: Trouble) -> Vec<Way> {
        let g = &self.game;
        let act = planned.act;
        let sure = |choice| Way { choice, odds: None };
        let mut out = Vec::new();
        match trouble {
            Trouble::Grabbed(by) => {
                // Judged as though nobody had hold of them, since that is
                // what the thirty points are for.
                let mut free = g.clone();
                free.people[id].held = None;
                if let Some(odds) = planned.odds.clone()
                    && act::valid(&free, id, &act)
                    && !matches!(act, Act::Engage(_))
                {
                    out.push(Way {
                        choice: Choice::KeepGoing,
                        odds: Some(odds.and(true, -30, Why::Grabbed)),
                    });
                }
                out.push(Way {
                    choice: Choice::BreakFree,
                    odds: Some(Odds::new(70)),
                });
                if let Some(f) = self.friend(id, by) {
                    out.push(sure(Choice::CallFriend(f)));
                }
                if out.len() < 2 {
                    out.push(sure(Choice::Hold));
                }
            }
            Trouble::Gone(target) => {
                if let Some(other) = act::offers(g, id)
                    .into_iter()
                    .find(|o| same_kind(&act, o) && *o != act)
                {
                    let odds = act::plan(g, id, other).odds.unwrap_or(Odds::new(50));
                    out.push(Way {
                        choice: Choice::Switch(other),
                        odds: Some(odds.and(true, -15, Why::Rushed)),
                    });
                }
                let goal = target.map_or_else(|| place_of(g, &act), |t| Some(g.people[t].at));
                if let Some(t) =
                    goal.and_then(|at| brain::toward(g, id, |t| t.apart(at) <= 1 || t == at))
                {
                    out.push(sure(Choice::Follow(t)));
                }
                out.push(sure(Choice::Hold));
            }
            Trouble::Shut(d) => {
                let sealed = g.hatches[d] == Hatch::Sealed;
                let near = brain::toward(g, id, |t| t.beside().contains(&DOORS[d].at));
                if g.role(id).engineer {
                    out.push(Way {
                        choice: Choice::Force(d),
                        odds: Some(
                            Odds::new(if sealed { 50 } else { 60 })
                                .and(true, 25, Why::Engineer)
                                .and(true, -20, Why::Rushed),
                        ),
                    });
                }
                if let Act::Walk(to) = act
                    && let Some(t) =
                        brain::toward(g, id, |t| t == to).or_else(|| brain::nearest(g, id, to))
                {
                    out.push(sure(Choice::GoRound(t)));
                }
                if near.is_some() || g.people[id].at.beside().contains(&DOORS[d].at) {
                    out.push(sure(Choice::Listen(d)));
                }
            }
            Trouble::Dark(_) => {
                if let Some(odds) = planned.odds.clone() {
                    out.push(Way {
                        choice: Choice::ShootAnyway,
                        odds: Some(odds.and(true, -25, Why::Dark)),
                    });
                }
                out.push(sure(Choice::Hold));
                out.push(sure(Choice::Drop));
            }
            Trouble::Water(_) => {
                out.push(sure(Choice::PushThrough));
                out.push(sure(Choice::BackOut));
            }
            Trouble::Dazed => {}
        }
        out
    }

    /// Somebody who could get to them in time to help.
    fn friend(&self, id: Id, by: Id) -> Option<Id> {
        let g = &self.game;
        g.standing(Side::Hijackers)
            .filter(|&f| f != id && g.people[f].held.is_none())
            .filter_map(|f| {
                let reach = g.reach(f);
                let at = g.people[by].at;
                at.beside()
                    .into_iter()
                    .chain(Some(g.people[f].at).filter(|t| t.touches(at)))
                    .filter_map(|t| reach.cost(t))
                    .min()
                    .filter(|&c| c <= g.role(f).walk * 2)
                    .map(|c| (c, f))
            })
            .min()
            .map(|(_, f)| f)
    }

    /// Carry out what was chosen.
    fn go_wrong(&mut self, id: Id, planned: &Planned, choice: Choice) {
        let act = planned.act;
        let before = self.game.clone();
        let room = self.game.room_of(id);
        self.spent[id] = true;
        let mut roll = None;
        let mut won = true;
        match choice {
            Choice::KeepGoing => {
                let odds = planned.odds.clone().unwrap_or(Odds::new(50));
                self.resolve(id, act, Some(odds.and(true, -30, Why::Grabbed)));
                return;
            }
            Choice::ShootAnyway => {
                let odds = planned.odds.clone().unwrap_or(Odds::new(50));
                self.resolve(id, act, Some(odds.and(true, -25, Why::Dark)));
                return;
            }
            Choice::Switch(other) => {
                let odds = act::plan(&self.game, id, other).odds;
                let odds = odds.unwrap_or(Odds::new(50));
                self.resolve(id, other, Some(odds.and(true, -15, Why::Rushed)));
                return;
            }
            Choice::BreakFree => {
                let r = self.roll(id, Odds::new(70));
                won = r.won;
                roll = Some(r);
                if won && let Some(by) = self.game.people[id].held.take() {
                    self.game.people[by].dazed = 1;
                }
            }
            Choice::CallFriend(f) => {
                if let Some(by) = self.game.people[id].held.take() {
                    let at = self.game.people[by].at;
                    let reach = self.game.reach(f);
                    let spot = at
                        .beside()
                        .into_iter()
                        .filter(|t| crate::deck::can_stop(*t))
                        .filter_map(|t| reach.cost(t).map(|c| (c, t)))
                        .min()
                        .map(|(_, t)| t);
                    if let Some(t) = spot {
                        self.game.people[f].at = t;
                    }
                    self.game.people[by].held = Some(f);
                    self.game.people[by].dazed = 1;
                }
                // They drop what they were doing, or what they were going
                // to do next if they have already done it.
                if self.spent[f] {
                    self.game.people[f].dazed = 1;
                } else {
                    self.spent[f] = true;
                }
            }
            Choice::Follow(t) | Choice::GoRound(t) => {
                self.bound.insert(id, t);
            }
            Choice::Hold => self.game.people[id].focus = 20,
            Choice::Drop => {
                self.game.people[id].braced = true;
                self.game.people[id].focus = 10;
            }
            Choice::Force(d) => {
                if let Some(t) =
                    brain::toward(&self.game, id, |t| t.beside().contains(&DOORS[d].at))
                {
                    self.game.people[id].at = t;
                }
                let sealed = self.game.hatches[d] == Hatch::Sealed;
                let odds = Odds::new(if sealed { 50 } else { 60 })
                    .and(true, 25, Why::Engineer)
                    .and(true, -20, Why::Rushed);
                self.resolve(id, Act::Breach(d), Some(odds));
                return;
            }
            Choice::Listen(d) => {
                if let Some(t) =
                    brain::toward(&self.game, id, |t| t.beside().contains(&DOORS[d].at))
                {
                    self.game.people[id].at = t;
                }
                let behind = DOORS[d].beyond(self.game.room_of(id));
                let crew: Vec<Id> = self.game.standing(Side::Crew).collect();
                for c in crew {
                    let near = self.game.room_of(c) == behind;
                    self.game.overheard[c] |= near;
                }
            }
            Choice::PushThrough => {
                if let Act::Walk(to) = act {
                    // All the way, however long it takes, and no breath left
                    // at the end of it.
                    let reach = self.game.reach(id);
                    if reach.cost(to).is_some() {
                        self.game.people[id].at = to;
                    }
                }
                self.game.people[id].dazed = 1;
            }
            Choice::BackOut => {}
        }
        self.note(
            before,
            Some(id),
            room,
            Kind::Chose { choice, act, won },
            roll,
        );
    }

    /// Roll for somebody. One stream each a beat, so that what one person
    /// rolls never depends on what anybody else did.
    fn roll(&self, id: Id, odds: Odds) -> Roll {
        let label = (self.beat * 16 + id) as u64 + 32 * self.asked as u64;
        let rolled = self.game.dice(label).below(100) as i32 + 1;
        let won = rolled <= odds.total();
        Roll { odds, rolled, won }
    }

    fn resolve(&mut self, id: Id, act: Act, odds: Option<Odds>) {
        let before = self.game.clone();
        self.spent[id] = true;
        // Crew have a hold on them to deal with as well.
        let held = self.game.people[id].side == Side::Crew
            && self.game.people[id].held.is_some()
            && matches!(act, Act::Use(_));
        let knew = odds
            .as_ref()
            .is_some_and(|o| o.why.iter().any(|w| w.1 == Why::Grabbed));
        let roll = odds
            .map(|o| o.and(held && !knew, -30, Why::Grabbed))
            .map(|o| self.roll(id, o));
        let won = roll.as_ref().is_none_or(|r| r.won);
        let was_sent = self.game.sent();
        let outcome = act::perform(&mut self.game, id, &act, won);
        if let Outcome::Pinned(t) | Outcome::Beaten(t) = outcome {
            // Whatever they were about to do, they are not doing it. A
            // hijacker is asked when their turn comes; crew just lose it.
            if self.game.people[t].side == Side::Crew {
                self.spent[t] = true;
            }
        }
        if let (Outcome::Obeyed(t), Act::Order(_, demand)) = (outcome, act) {
            self.obey(t, demand);
        }
        let room = match act {
            Act::Shoot(mark) => mark.place(&before).1,
            _ => self.game.room_of(id),
        };
        self.note(before, Some(id), room, Kind::Did { act, outcome }, roll);
        if !was_sent && self.game.sent() {
            let now = self.game.clone();
            self.note(now, Some(id), room, Kind::BeaconSent, None);
        }
        if let Outcome::Killed(t) | Outcome::StrayKilled(t) = outcome {
            let now = self.game.clone();
            let at = self.game.room_of(t);
            self.game.let_go(t);
            tide::mourn(&mut self.game, t);
            self.note(now, Some(t), at, Kind::Died(t), None);
        }
    }

    /// Do as you are told: the order takes the place of their plan for the
    /// rest of the round.
    fn obey(&mut self, who: Id, demand: Demand) {
        self.game.people[who].held = None;
        self.spent[who] = false;
        let rest = self.beat;
        self.plans[who].turns.clear();
        self.plans[who].acts[rest..].fill(None);
        match demand {
            Demand::Open(d) => self.game.hatches[d] = Hatch::Open,
            Demand::Lock(d) => self.game.hatches[d] = Hatch::Locked,
            _ => {
                let acts = brain::obeying(&self.game, who, demand, 2 - rest);
                for (b, a) in (rest..2).zip(acts) {
                    self.plans[who].acts[b] = Some(a);
                }
            }
        }
    }

    /// Everybody who is walking walks, a tile at a time, under the same
    /// rigid rules Lantern Line uses.
    fn walk(&mut self) {
        let before = self.game.clone();
        let start: Vec<Tile> = before.people.iter().map(|p| p.at).collect();
        let mut routes: BTreeMap<Id, Vec<Tile>> = BTreeMap::new();
        for (&id, &to) in &self.bound {
            if self.game.up(id) && self.game.people[id].held.is_none() {
                routes.insert(id, self.route(id, to));
            }
        }
        self.bound.clear();
        let mut walked: BTreeMap<Id, Vec<Tile>> = BTreeMap::new();
        let mut stopped: BTreeMap<Id, Stop> = BTreeMap::new();
        let mut wait: BTreeMap<Id, u16> = BTreeMap::new();
        // Nobody's walk is worth more than a handful of tiles; the rest is
        // room to wait for somebody to get out of the way.
        for _ in 0..12 {
            let mut movers = Vec::new();
            for (&id, route) in &routes {
                let gone = walked.get(&id).map_or(0, Vec::len);
                let pause = wait.entry(id).or_insert(0);
                if *pause > 0 {
                    *pause -= 1;
                } else if let Some(&to) = route.get(gone)
                    && !stopped.contains_key(&id)
                {
                    movers.push(Mover {
                        id: id as u32,
                        from: self.game.people[id].at.cell(),
                        to: to.cell(),
                        heavy: false,
                        tail: Vec::new(),
                    });
                }
            }
            if movers.is_empty() && wait.values().all(|&w| w == 0) {
                break;
            }
            let standing: BTreeMap<Hex, u32> = (0..self.game.people.len())
                .filter(|&i| !self.game.people[i].dead)
                .map(|i| (self.game.people[i].at.cell(), i as u32))
                .collect();
            let report = resolve_moves(&movers, &standing, |_, _| true);
            for m in &movers {
                let id = m.id as usize;
                match &report.outcomes[&m.id] {
                    Step1::Moved => {
                        let done = walked.entry(id).or_default();
                        let to = routes[&id][done.len()];
                        done.push(to);
                        let cost = self.game.step_cost(id, to, false, false).unwrap_or(1);
                        wait.insert(id, cost.min(3) - 1);
                        self.game.people[id].at = to;
                        if let Some(by) = self.ambush(id, to) {
                            self.game.people[id].held = Some(by);
                            self.game.people[by].guards = None;
                            stopped.insert(id, Stop::Ambushed(by));
                        }
                    }
                    // Somebody who may yet move: wait for them.
                    Step1::Blocked(Blocked::Occupied(_)) => {}
                    Step1::Blocked(Blocked::Swap(o)) => {
                        stopped.insert(id, Stop::Blocked(Some(*o as usize)));
                    }
                    Step1::Blocked(Blocked::Clash(all)) => {
                        let other = all.iter().find(|&&o| o != m.id).map(|&o| o as usize);
                        stopped.insert(id, Stop::Blocked(other));
                    }
                    Step1::Blocked(_) => {
                        stopped.insert(id, Stop::Blocked(None));
                    }
                }
            }
        }
        for (id, route) in routes {
            let path = walked.remove(&id).unwrap_or_default();
            let short = path.len() < route.len();
            let stop = stopped.remove(&id).or_else(|| {
                short.then(|| {
                    let ahead = route.get(path.len()).and_then(|&t| self.game.on(t));
                    Stop::Blocked(ahead)
                })
            });
            let run = path.len() > 2;
            if run {
                self.game.heard(id);
            }
            let room = room_near(path.last().copied().unwrap_or(start[id]));
            self.note(
                before.clone(),
                Some(id),
                room,
                Kind::Walked {
                    path,
                    run,
                    stopped: stop,
                },
                None,
            );
        }
        // Everybody's panel shows everybody where they ended up.
        let after = self.game.clone();
        for m in self.moments.iter_mut().rev() {
            if !matches!(m.kind, Kind::Walked { .. }) || m.beat != self.beat {
                break;
            }
            m.after = after.clone();
        }
    }

    /// The tiles to walk through to get somewhere, or as near as it goes.
    fn route(&self, id: Id, to: Tile) -> Vec<Tile> {
        let clear = self.game.reach(id).path(to);
        if !clear.is_empty() {
            return clear;
        }
        // Somebody is in the way, who may not be by the time it matters.
        let through = crate::deck::Reach::from(self.game.people[id].at, |t, climb| {
            self.game.step_cost(id, t, climb, false)
        });
        through.path(to)
    }

    /// Somebody lying in wait on this tile for whoever this is.
    fn ambush(&self, id: Id, at: Tile) -> Option<Id> {
        let side = self.game.people[id].side;
        (0..self.game.people.len()).find(|&o| {
            self.game.up(o)
                && self.game.people[o].side != side
                && self.game.people[o].guards == Some(at)
        })
    }
}

/// Whether one action is the same thing as another, done to somebody else.
const fn same_kind(a: &Act, b: &Act) -> bool {
    matches!(
        (a, b),
        (Act::Engage(_), Act::Engage(_))
            | (Act::Shoot(Mark::Person(_)), Act::Shoot(Mark::Person(_)))
            | (Act::Mend(_), Act::Mend(_))
    )
}

/// Where an action would have happened.
fn place_of(g: &Game, act: &Act) -> Option<Tile> {
    match *act {
        Act::Walk(t) => Some(t),
        Act::Engage(m) | Act::Shoot(m) => Some(m.place(g).0),
        Act::Breach(d) => Some(DOORS[d].at),
        Act::Mend(Mend::Leak(r)) => Some(ROOMS[r].leak),
        Act::Mend(Mend::Machine(m)) => Some(m.tiles()[0]),
        Act::Mend(Mend::Person(p)) | Act::Order(p, _) => Some(g.people[p].at),
        Act::Use(Job::Beacon | Job::Jam) => Some(Machine::Radio.tiles()[0]),
        Act::Use(_) => Some(Machine::Helm.tiles()[0]),
        Act::Focus | Act::Busy => None,
    }
}
