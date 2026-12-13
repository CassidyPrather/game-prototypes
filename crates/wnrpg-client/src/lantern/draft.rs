//! The plans being drawn up this round, before they are sent.
//!
//! Pure and macroquad-free, so it is tested: plotting a walk, adding an
//! action from what is offered at the walk's end, waiting, undoing, and
//! spotting hazards: a step that will be on the tram's track when the
//! tram gets there, or a place that will be on fire when the round ends.
//!
//! Everything here is worked out for the tick it will happen on, against
//! [`Draft::cast`]: where everyone will be by then, as far as their plans
//! are known. A walk goes round where the others *will* be, not where they
//! are, and waits for a cell to empty if that is what it takes; someone who
//! is only in reach from tick 2 can be shoved on tick 2, with the waiting
//! put in; a crate picked up earlier in the plan can be set down later in
//! it. Steps into the dark are allowed, and flagged: the
//! rules stop whoever walks into something, so finding out costs a step,
//! never a lie about what is there.

use std::collections::{BTreeMap, BTreeSet};

use wnrpg_core::plan::{Plan, Step};
use wnrpg_core::{Dir, Hex};
use wnrpg_lantern::action::{Action, offered};
use wnrpg_lantern::map::{Board, Feature};
use wnrpg_lantern::run::{Orders, Run, TICKS, View};
use wnrpg_lantern::token::{Token, TokenId};

/// Everyone's plans in progress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub plans: BTreeMap<TokenId, Plan<Action>>,
    /// Which steps are waits put in to make what comes after them work,
    /// and not asked for, so that taking that back takes them too.
    padding: BTreeSet<(TokenId, usize)>,
}

/// An action on offer, and when it would be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub action: Action,
    /// The tick it would land on. Later than the plan's next one when it
    /// takes some waiting for.
    pub tick: u8,
    /// Who it would be done to.
    pub who: Option<TokenId>,
}

/// How a walk got somewhere: what is wrong with the way there (people in
/// it, then steps into the dark), and the last step, if it was not a wait.
#[derive(Clone, Copy, Debug)]
struct Footing {
    cost: (u8, u8),
    by: Option<Dir>,
}

/// Every way of walking on from the end of a plan this round: for each
/// tick, each cell that could be stood on by then, by steps taken.
#[derive(Clone, Debug, Default)]
pub struct Walks {
    from: Hex,
    layers: Vec<BTreeMap<(Hex, u8), Footing>>,
    /// Cells with one of the crew on them whose round is still to be
    /// planned: ones to walk through at a pinch, never to.
    taken: BTreeSet<Hex>,
}

impl Walks {
    fn ends(&self, h: Hex) -> bool {
        h != self.from && !self.taken.contains(&h)
    }

    /// Every cell worth walking to. Ones nobody has seen are only worth
    /// trying: see [`Draft::dark_steps`].
    #[must_use]
    pub fn cells(&self) -> BTreeSet<Hex> {
        self.layers
            .iter()
            .flat_map(|l| l.iter())
            .filter(|((h, _), f)| f.by.is_some() && self.ends(*h))
            .map(|((h, _), _)| *h)
            .collect()
    }

    /// The way to a cell: past nobody and over known ground if it can be,
    /// and then the quickest.
    #[must_use]
    pub fn to(&self, to: Hex) -> Option<Vec<Step<Action>>> {
        if !self.ends(to) {
            return None;
        }
        let (_, n, mut walked) = self
            .layers
            .iter()
            .enumerate()
            .flat_map(|(n, l)| l.iter().map(move |(k, f)| (n, k, f)))
            .filter(|(_, (h, _), f)| *h == to && f.by.is_some())
            .map(|(n, (_, walked), f)| (f.cost, n, *walked))
            .min()?;
        let mut path = Vec::new();
        let mut at = to;
        for layer in self.layers[..=n].iter().rev() {
            if let Some(d) = layer.get(&(at, walked))?.by {
                path.push(Step::Move(d));
                at = at.step(d.opposite());
                walked -= 1;
            } else {
                path.push(Step::Wait);
            }
        }
        path.reverse();
        Some(path)
    }
}

/// Something in a plan that will probably hurt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hazard {
    /// The tram will come through here while they stand in it.
    Tram { at: Hex, tick: u8 },
    /// It will be burning when the round ends.
    Fire { at: Hex },
    /// Someone else will be there too, so neither gets in.
    Bump { at: Hex, tick: u8 },
}

impl Hazard {
    /// Where it is.
    #[must_use]
    pub const fn at(self) -> Hex {
        match self {
            Self::Tram { at, .. } | Self::Fire { at } | Self::Bump { at, .. } => at,
        }
    }

    /// What it is, in a few words.
    #[must_use]
    pub fn name(self) -> String {
        match self {
            Self::Tram { tick, .. } => format!("Tram, tick {}", tick + 1),
            Self::Fire { .. } => "On fire".to_owned(),
            Self::Bump { tick, .. } => format!("Taken on tick {}", tick + 1),
        }
    }
}

impl Draft {
    #[must_use]
    pub fn plan(&self, id: TokenId) -> Plan<Action> {
        self.plans.get(&id).cloned().unwrap_or_default()
    }

    /// Where the token would end up.
    #[must_use]
    pub fn end(&self, view: &View, id: TokenId) -> Hex {
        view.token(id)
            .map_or(Hex::ORIGIN, |t| self.plan(id).end(t.at))
    }

    #[must_use]
    pub fn moves_left(&self, view: &View, id: TokenId) -> u8 {
        let Some(t) = view.token(id) else { return 0 };
        t.moves().saturating_sub(self.plan(id).moves() as u8)
    }

    #[must_use]
    pub fn ticks_left(&self, id: TokenId) -> u8 {
        TICKS.saturating_sub(self.plan(id).steps.len() as u8)
    }

    /// Whether the round's one action is still to be spent. Letting go of a
    /// crate does not spend it.
    #[must_use]
    pub fn can_act(&self, id: TokenId) -> bool {
        !self.acts(id).any(|a| !a.is_free()) && self.ticks_left(id) > 0
    }

    fn acts(&self, id: TokenId) -> impl Iterator<Item = Action> + '_ {
        self.plans
            .get(&id)
            .into_iter()
            .flat_map(|p| p.steps.iter())
            .filter_map(|s| match s {
                Step::Act(a) => Some(*a),
                _ => None,
            })
    }

    /// The token, and the ground, as the plan will have left them: standing
    /// at its end, holding what it will be holding.
    fn projected(&self, view: &View, t: &Token) -> (Token, Board) {
        let mut token = t.clone();
        let mut board = view.board.clone();
        for step in &self.plan(t.id).steps {
            match step {
                Step::Move(d) => token.at = token.at.step(*d),
                Step::Act(a) => {
                    let target = a.target(token.at);
                    match a {
                        Action::Lift(_) => {
                            token.carrying = true;
                            if let Some(c) = board.get_mut(target) {
                                c.feature = Feature::None;
                            }
                        }
                        Action::Drop(_) => {
                            token.carrying = false;
                            if let Some(c) =
                                board.get_mut(target).filter(|c| c.feature == Feature::None)
                            {
                                c.feature = Feature::Crate;
                            }
                        }
                        Action::Load(_) | Action::Give(_) => token.carrying = false,
                        _ => {}
                    }
                }
                Step::Wait => {}
            }
        }
        (token, board)
    }

    /// Everyone, where they will be as the round begins and then at the end
    /// of each tick: the crew as planned so far, the neighbours where their
    /// plans say if those are known and staying put if not, and the tram
    /// along its rails.
    #[must_use]
    pub fn cast(&self, view: &View) -> Vec<Vec<Token>> {
        let trails: Vec<(&Token, Vec<Hex>)> = view
            .tokens
            .iter()
            .filter(|t| !t.gone)
            .map(|t| {
                let trail = if t.owner.is_some() {
                    self.plan(t.id).trail(t.at)
                } else {
                    let plan = view.intents.iter().find(|(who, _)| *who == t.id);
                    plan.map_or_else(Vec::new, |(_, p)| p.trail(t.at))
                };
                (t, trail)
            })
            .collect();
        (0..=usize::from(TICKS))
            .map(|k| {
                trails
                    .iter()
                    .map(|(t, trail)| {
                        let mut then = (*t).clone();
                        if t.kind.heavy() {
                            Self::roll(view, &mut then, k);
                        } else if let Some(at) = trail[..k.min(trail.len())].last() {
                            then.at = *at;
                        }
                        then
                    })
                    .collect()
            })
            .collect()
    }

    /// Move the tram to where it will be after `k` ticks.
    fn roll(view: &View, tram: &mut Token, k: usize) {
        let steps = &view.forecast.tram;
        if let Some(s) = steps
            .iter()
            .rfind(|s| s.round == 0 && usize::from(s.tick) < k)
        {
            (tram.at, tram.heading) = (s.at, s.heading);
            tram.tail.clone_from(&s.tail);
        }
        // Off into the dark: what can be told of it is what is in sight.
        if let Some(cells) = view.forecast.track.get(k) {
            tram.tail.retain(|h| cells.contains(h));
            if !cells.contains(&tram.at) && view.knows(tram.at) {
                tram.tail.clone_from(cells);
                tram.at = Hex::new(99, 99);
            }
        }
    }

    /// Whether the token can be given anything to do: not asleep, not down.
    #[must_use]
    pub fn up(view: &View, id: TokenId) -> bool {
        view.token(id)
            .is_some_and(wnrpg_lantern::token::Token::active)
    }

    /// Every way of walking on from the plan's end this round.
    ///
    /// Whoever has a walk of their own planned is in the way exactly where
    /// and when that takes them. One of the crew who has none yet is only
    /// somewhere to avoid: they may still be told to move.
    #[must_use]
    pub fn walks(&self, view: &View, id: TokenId) -> Walks {
        let from = self.end(view, id);
        if !Self::up(view, id) {
            return Walks {
                from,
                ..Walks::default()
            };
        }
        let idle = |t: &Token| t.owner.is_some() && t.active() && self.plan(t.id).moves() == 0;
        let cast = self.cast(view);
        let there: Vec<BTreeSet<Hex>> = cast
            .iter()
            .map(|all| {
                let solid = all.iter().filter(|t| t.id != id && !idle(t));
                solid.flat_map(Token::cells).collect()
            })
            .collect();
        let taken: BTreeSet<Hex> = view
            .tokens
            .iter()
            .filter(|t| t.id != id && idle(t))
            .map(|t| t.at)
            .collect();
        let began = usize::from(TICKS - self.ticks_left(id));
        let budget = self.moves_left(view, id);
        let mut layers: Vec<BTreeMap<(Hex, u8), Footing>> = Vec::new();
        let mut front: BTreeMap<(Hex, u8), (u8, u8)> = BTreeMap::from([((from, 0), (0, 0))]);
        for n in began..usize::from(TICKS) {
            // Where everyone is as this step starts, and as it ends.
            let (now, then) = (&there[n], &there[n + 1]);
            let mut layer: BTreeMap<(Hex, u8), Footing> = BTreeMap::new();
            for (&(at, walked), &cost) in &front {
                let mut stand = |h: Hex, walked: u8, cost: (u8, u8), by: Option<Dir>| {
                    let best = layer.entry((h, walked)).or_insert(Footing { cost, by });
                    if cost < best.cost {
                        *best = Footing { cost, by };
                    }
                };
                if !then.contains(&at) {
                    stand(at, walked, cost, None);
                }
                if walked == budget {
                    continue;
                }
                for d in Dir::ALL {
                    let next = at.step(d);
                    // Trading places is not allowed either.
                    let met = then.contains(&next) || now.contains(&next) && then.contains(&at);
                    let open = if !view.knows(next) {
                        view.board.get(next).is_some()
                    } else if view.knows(at) {
                        view.board.can_step(at, next)
                    } else {
                        view.board.at(next).walkable()
                    };
                    if !met && open {
                        let after = (
                            cost.0 + u8::from(taken.contains(&next)),
                            cost.1 + u8::from(!view.knows(next)),
                        );
                        stand(next, walked + 1, after, Some(d));
                    }
                }
            }
            front = layer.iter().map(|(k, f)| (*k, f.cost)).collect();
            layers.push(layer);
        }
        Walks {
            from,
            layers,
            taken,
        }
    }

    /// Every cell the token could still walk to this round.
    #[must_use]
    pub fn reachable(&self, view: &View, id: TokenId) -> BTreeSet<Hex> {
        self.walks(view, id).cells()
    }

    /// The steps of a plan that go into the dark.
    #[must_use]
    pub fn dark_steps(&self, view: &View, id: TokenId) -> Vec<Hex> {
        let Some(t) = view.token(id) else {
            return vec![];
        };
        let mut out = self.plan(id).trail(t.at);
        out.retain(|h| !view.knows(*h));
        out.dedup();
        out
    }

    /// Walk to `to`, waiting for it to empty if need be. Returns whether
    /// anything was added.
    pub fn walk_to(&mut self, view: &View, id: TokenId, to: Hex) -> bool {
        let Some(path) = self.walks(view, id).to(to) else {
            return false;
        };
        for step in path {
            if step == Step::Wait {
                self.pad(id);
            } else {
                self.plans.entry(id).or_default().steps.push(step);
            }
        }
        true
    }

    /// Put in a wait nobody asked for.
    fn pad(&mut self, id: TokenId) {
        let steps = &mut self.plans.entry(id).or_default().steps;
        self.padding.insert((id, steps.len()));
        steps.push(Step::Wait);
    }

    /// What the token could do from the end of its plan, with what is left
    /// of its round: now, or by standing there until it can be done.
    #[must_use]
    pub fn offers(&self, view: &View, id: TokenId) -> Vec<Offer> {
        let spent = !self.can_act(id);
        let let_go = self.acts(id).any(Action::is_free);
        let cast = self.cast(view);
        let mut out: Vec<Offer> = Vec::new();
        for tick in TICKS - self.ticks_left(id)..TICKS {
            let all = &cast[usize::from(tick)];
            let at = self.end(view, id);
            for action in self.imagined(view, id, all) {
                if if action.is_free() { let_go } else { spent } {
                    continue;
                }
                let target = action.target(at);
                let who = all
                    .iter()
                    .find(|t| t.id != id && t.covers(target))
                    .map(|t| t.id);
                if !out.iter().any(|o| o.action == action && o.who == who) {
                    out.push(Offer { action, tick, who });
                }
            }
        }
        out
    }

    /// What the token could do on the very next tick of its plan.
    #[must_use]
    pub fn offered(&self, view: &View, id: TokenId) -> Vec<Action> {
        let next = TICKS - self.ticks_left(id);
        self.offers(view, id)
            .into_iter()
            .filter(|o| o.tick == next)
            .map(|o| o.action)
            .collect()
    }

    /// What the token could do from the end of its plan if it had not
    /// already spent its action, for saying why it cannot.
    #[must_use]
    pub fn spent(&self, view: &View, id: TokenId) -> Vec<Action> {
        let on = self.offered(view, id);
        let cast = self.cast(view);
        let mut out = self.imagined(view, id, &cast[usize::from(TICKS - self.ticks_left(id))]);
        out.retain(|a| !on.contains(a));
        out
    }

    /// What could be done from the plan's end, with everyone else standing
    /// where `all` has them and no regard for what is left of the round.
    fn imagined(&self, view: &View, id: TokenId, all: &[Token]) -> Vec<Action> {
        let Some(t) = view.token(id).filter(|t| t.active()) else {
            return vec![];
        };
        let (probe, board) = self.projected(view, t);
        let mut out = offered(&board, all, &probe, probe.at, view.context());
        // Nothing can be planned on a cell nobody has seen: the offer alone
        // would say what is there.
        out.retain(|a| view.knows(a.target(probe.at)));
        out
    }

    /// Add an action on the plan's next tick, if it is on offer.
    pub fn act(&mut self, view: &View, id: TokenId, a: Action) -> bool {
        self.act_on(view, id, a, TICKS - self.ticks_left(id))
    }

    /// Add an action on a tick, waiting until then, if it is on offer.
    pub fn act_on(&mut self, view: &View, id: TokenId, a: Action, tick: u8) -> bool {
        let on = self.offers(view, id);
        if !on.iter().any(|o| o.action == a && o.tick == tick) {
            return false;
        }
        while self.plan(id).steps.len() < usize::from(tick) {
            self.pad(id);
        }
        self.plans.entry(id).or_default().steps.push(Step::Act(a));
        true
    }

    /// The planned actions that will come to nothing as things stand, by
    /// where they are aimed: whoever they were meant for will not be there.
    #[must_use]
    pub fn misses(&self, view: &View) -> Vec<Hex> {
        let cast = self.cast(view);
        let mut out = Vec::new();
        for t in view.crew().filter(|t| t.active()) {
            let steps = self.plan(t.id).steps;
            for (k, step) in steps.iter().enumerate() {
                let Step::Act(a) = step else { continue };
                let mut until = Self::default();
                let sofar = Plan {
                    steps: steps[..k].to_vec(),
                };
                let at = sofar.end(t.at);
                until.plans.insert(t.id, sofar);
                if !until.imagined(view, t.id, &cast[k]).contains(a) {
                    out.push(a.target(at));
                }
            }
        }
        out
    }

    /// Spend a tick standing still.
    pub fn wait(&mut self, id: TokenId) -> bool {
        if self.ticks_left(id) == 0 {
            return false;
        }
        self.plans.entry(id).or_default().steps.push(Step::Wait);
        true
    }

    /// Take back the last step, and any waiting that was only for it.
    pub fn undo(&mut self, id: TokenId) -> bool {
        let Some(plan) = self.plans.get_mut(&id) else {
            return false;
        };
        let took = plan.steps.pop().is_some();
        self.padding.remove(&(id, plan.steps.len()));
        while let Some(last) = plan.steps.len().checked_sub(1) {
            if !self.padding.remove(&(id, last)) {
                break;
            }
            plan.steps.pop();
        }
        took
    }

    pub fn clear(&mut self, id: TokenId) {
        self.plans.remove(&id);
        self.padding.retain(|(who, _)| *who != id);
    }

    /// The orders to send: every awake crew member's plan.
    #[must_use]
    pub fn orders(&self, view: &View) -> Orders {
        Orders {
            plans: view
                .crew()
                .filter(|t| t.active())
                .map(|t| (t.id, self.plan(t.id)))
                .filter(|(id, p)| view.token(*id).is_some_and(|t| Run::allows(t, p)))
                .collect(),
        }
    }

    /// Where the token stands at the end of each tick.
    #[must_use]
    pub fn positions(&self, view: &View, id: TokenId) -> Vec<Hex> {
        let Some(t) = view.token(id) else {
            return vec![];
        };
        let mut trail = self.plan(id).trail(t.at);
        let last = trail.last().copied().unwrap_or(t.at);
        trail.resize(usize::from(TICKS), last);
        trail
    }

    /// What in the plans is likely to hurt.
    #[must_use]
    pub fn hazards(&self, view: &View) -> Vec<(TokenId, Hazard)> {
        let mut out = Vec::new();
        let cast = self.cast(view);
        for t in view.crew().filter(|t| t.active()) {
            let pos = self.positions(view, t.id);
            let mut at = t.at;
            for (k, step) in self.plan(t.id).steps.iter().enumerate() {
                let Step::Move(d) = step else { continue };
                let next = at.step(*d);
                let others = || {
                    cast[k]
                        .iter()
                        .zip(&cast[k + 1])
                        .filter(|(o, _)| o.id != t.id && !o.kind.heavy())
                };
                // Into someone, or past them into each other's places.
                if others().any(|(now, then)| then.at == next || now.at == next && then.at == at) {
                    out.push((
                        t.id,
                        Hazard::Bump {
                            at: next,
                            tick: k as u8,
                        },
                    ));
                }
                at = next;
            }
            for step in view
                .forecast
                .tram
                .iter()
                .filter(|s| s.round == 0 && !s.halt)
            {
                if pos.get(usize::from(step.tick)) == Some(&step.at) {
                    out.push((
                        t.id,
                        Hazard::Tram {
                            at: step.at,
                            tick: step.tick,
                        },
                    ));
                }
            }
            let end = pos.last().copied().unwrap_or(t.at);
            if view.forecast.fire.contains(&end) || view.board.at(end).fire {
                out.push((t.id, Hazard::Fire { at: end }));
            }
        }
        out
    }

    /// Whether anyone has planned anything.
    #[must_use]
    pub fn any(&self) -> bool {
        self.plans.values().any(|p| !p.steps.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wnrpg_lantern::run::{PLAYER, Settings};
    use wnrpg_lantern::token::Kind;

    fn start() -> (Run, View, TokenId) {
        let run = Run::new(Settings::default());
        let view = run.view(PLAYER);
        let lamp = view
            .crew()
            .find(|t| t.kind == Kind::Lamplighter)
            .unwrap()
            .id;
        (run, view, lamp)
    }

    #[test]
    fn a_walk_then_an_action_is_a_legal_order() {
        let (mut run, view, lamp) = start();
        let mut d = Draft::default();
        let target = Hex::new(-3, 6);
        assert!(d.walk_to(&view, lamp, target));
        assert_eq!(d.end(&view, lamp), target);
        assert!(d.offered(&view, lamp).contains(&Action::Light(Dir::NE)));
        assert!(d.act(&view, lamp, Action::Light(Dir::NE)));
        assert!(!d.can_act(lamp), "one action a round");
        let orders = d.orders(&view);
        wnrpg_core::host::Authority::check(&run, PLAYER, &orders).unwrap();
        run.play(&BTreeMap::from([(PLAYER, orders)]));
        assert_eq!(run.lit(), 1);
    }

    #[test]
    fn walks_stop_at_the_budget_and_undo_takes_steps_back() {
        let (_, view, lamp) = start();
        let mut d = Draft::default();
        let far = Hex::new(2, 6);
        assert!(
            d.walks(&view, lamp).to(far).is_none(),
            "too far for one round"
        );
        assert!(d.walk_to(&view, lamp, Hex::new(-2, 6)));
        assert_eq!(d.moves_left(&view, lamp), 1);
        assert!(d.wait(lamp));
        assert!(d.undo(lamp) && d.undo(lamp));
        assert_eq!(d.plan(lamp).steps.len(), 1);
        assert!(d.reachable(&view, lamp).len() > 3);
    }

    #[test]
    fn nothing_can_be_planned_for_a_sleeper() {
        let (_, view, _) = start();
        let hauler = view
            .crew()
            .find(|t| t.kind == Kind::Hauler && t.asleep)
            .unwrap();
        let mut d = Draft::default();
        assert!(!Draft::up(&view, hauler.id));
        assert!(d.reachable(&view, hauler.id).is_empty());
        assert_eq!(d.offered(&view, hauler.id), []);
        assert_eq!(d.spent(&view, hauler.id), []);
        assert!(!d.walk_to(&view, hauler.id, hauler.at.step(Dir::E)));
    }

    #[test]
    fn standing_on_the_tracks_when_the_tram_comes_is_a_hazard() {
        let mut run = Run::new(Settings::default());
        run.round = 2;
        let lamp = run
            .tokens
            .iter()
            .find(|t| t.kind == Kind::Lamplighter)
            .unwrap()
            .id;
        run.token_mut(lamp).unwrap().at = Hex::new(-3, 4);
        // Reveal the tracks near her.
        let view = {
            let mut v = lit(&run);
            v.forecast.tram =
                wnrpg_lantern::brain::tram_forecast(&v.board, run.tram().unwrap(), 2, 2);
            v
        };
        let mut d = Draft::default();
        let path = d.walks(&view, lamp).to(Hex::new(-4, 3));
        assert!(path.is_some());
        d.walk_to(&view, lamp, Hex::new(-4, 3));
        let hz = d.hazards(&view);
        assert!(
            hz.iter().any(|(_, h)| matches!(h, Hazard::Tram { .. })),
            "{hz:?} {:?}",
            view.forecast.tram
        );
    }

    /// A view with everything in it seen, to plan against.
    fn lit(run: &Run) -> View {
        let mut v = run.view(PLAYER);
        v.board = run.board.clone();
        v.sight = wnrpg_core::grid::Hexagon::from_fn(wnrpg_lantern::map::RADIUS, |_| {
            wnrpg_lantern::run::Sight::Visible
        });
        v
    }

    #[test]
    fn a_crate_lifted_in_the_plan_can_be_set_down_in_it() {
        let (mut run, _, lamp) = start();
        run.token_mut(lamp).unwrap().at = Hex::new(-5, 2);
        let view = lit(&run);
        let mut d = Draft::default();
        let drops = |d: &Draft| {
            d.offered(&view, lamp)
                .into_iter()
                .filter(|a| matches!(a, Action::Drop(_)))
                .count()
        };
        assert_eq!(drops(&d), 0);
        assert!(d.act(&view, lamp, Action::Lift(Dir::W)));
        assert!(!d.can_act(lamp));
        assert!(drops(&d) > 0);
        assert!(d.walk_to(&view, lamp, Hex::new(-6, 3)));
        let drop = d
            .offered(&view, lamp)
            .into_iter()
            .find(|a| matches!(a, Action::Drop(_)))
            .unwrap();
        assert!(d.act(&view, lamp, drop));
        assert_eq!(drops(&d), 0, "once a round");
        let orders = d.orders(&view);
        assert_eq!(orders.plans.len(), 1, "and the rules agree");
        wnrpg_core::host::Authority::check(&run, PLAYER, &orders).unwrap();
    }

    #[test]
    fn walks_go_where_the_neighbours_will_not_be() {
        let (mut run, _, lamp) = start();
        let at = Hex::new(0, 3);
        run.token_mut(lamp).unwrap().at = at;
        let mut view = lit(&run);
        let mut other = view.token(lamp).unwrap().clone();
        other.id = 99;
        other.owner = None;
        other.kind = Kind::Scrapper;
        other.at = at.step(Dir::E);
        view.tokens.push(other.clone());
        let d = Draft::default();
        assert!(
            d.walks(&view, lamp).to(other.at).is_none(),
            "it stays there"
        );
        // It walks off at once, so its cell is free to walk into...
        let away = Plan {
            steps: vec![Step::Move(Dir::E), Step::Move(Dir::E)],
        };
        view.intents.push((99, away));
        assert_eq!(d.walks(&view, lamp).to(other.at).map(|p| p.len()), Some(1));
        // ...and where it is going is not, once it is there.
        let goal = at.step(Dir::E).step(Dir::E).step(Dir::E);
        assert!(d.walks(&view, lamp).to(goal).is_none());
        // Two who would only trade places do not.
        let swap = Plan {
            steps: vec![Step::Move(Dir::W)],
        };
        view.intents = vec![(99, swap)];
        assert_ne!(d.walks(&view, lamp).to(other.at).map(|p| p.len()), Some(1));
    }

    #[test]
    fn a_walk_can_come_back_to_where_it_started() {
        let (_, view, lamp) = start();
        let home = view.token(lamp).unwrap().at;
        let mut d = Draft::default();
        assert!(d.walk_to(&view, lamp, home.step(Dir::E)));
        assert!(d.reachable(&view, lamp).contains(&home));
        assert!(d.walk_to(&view, lamp, home));
        assert_eq!(d.end(&view, lamp), home);
        assert_eq!(d.plan(lamp).moves(), 2);
    }

    #[test]
    fn the_dark_can_be_walked_into_but_says_nothing_about_itself() {
        let (mut run, _, lamp) = start();
        let view = run.view(PLAYER);
        let d = Draft::default();
        // From the far side of what is known, every unseen cell in reach is
        // offered alike, whatever is really on it.
        let mut v = view;
        let edge = v
            .board
            .iter()
            .map(|(h, _)| h)
            .find(|h| {
                v.knows(*h)
                    && v.board.at(*h).walkable()
                    && h.neighbours()
                        .iter()
                        .any(|n| v.board.get(*n).is_some() && !v.knows(*n))
            })
            .unwrap();
        for t in &mut v.tokens {
            if t.id == lamp {
                t.at = edge;
            }
        }
        let reach = d.reachable(&v, lamp);
        for n in edge.neighbours() {
            if v.board.get(n).is_some() && !v.knows(n) {
                assert!(reach.contains(&n), "{n:?} should be worth a try");
            }
        }
        // And the rules take such an order.
        run.token_mut(lamp).unwrap().at = edge;
        let dark = edge
            .neighbours()
            .into_iter()
            .find(|n| v.board.get(*n).is_some() && !v.knows(*n))
            .unwrap();
        let mut d = Draft::default();
        assert!(d.walk_to(&v, lamp, dark));
        assert_eq!(d.dark_steps(&v, lamp), vec![dark]);
        wnrpg_core::host::Authority::check(&run, PLAYER, &d.orders(&v)).unwrap();
    }

    /// The Lamplighter and the Hauler, both up, side by side on open ground
    /// in plain sight.
    fn pair() -> (Run, View, TokenId, TokenId) {
        let (mut run, _, lamp) = start();
        let hauler = run
            .tokens
            .iter()
            .find(|t| t.kind == Kind::Hauler)
            .unwrap()
            .id;
        run.token_mut(lamp).unwrap().at = Hex::new(0, 3);
        let h = run.token_mut(hauler).unwrap();
        (h.at, h.asleep) = (Hex::new(1, 3), false);
        let view = lit(&run);
        (run, view, lamp, hauler)
    }

    #[test]
    fn a_friends_cell_can_be_walked_to_once_they_plan_to_leave_it() {
        let (mut run, view, lamp, hauler) = pair();
        let theirs = view.token(hauler).unwrap().at;
        let mut d = Draft::default();
        assert!(!d.reachable(&view, lamp).contains(&theirs), "still theirs");
        // They leave on tick 2, so the step in waits for that.
        d.wait(hauler);
        assert!(d.walk_to(&view, hauler, theirs.step(Dir::E)));
        assert!(d.reachable(&view, lamp).contains(&theirs));
        assert!(d.walk_to(&view, lamp, theirs));
        assert_eq!(
            d.plan(lamp).steps,
            vec![Step::Wait, Step::Move(Dir::E)],
            "wait a tick, then step"
        );
        assert_eq!(d.hazards(&view), []);
        // One undo takes back the step and the waiting for it.
        let mut back = d.clone();
        assert!(back.undo(lamp));
        assert_eq!(back.plan(lamp).steps, []);
        // And it works when played.
        let orders = d.orders(&view);
        wnrpg_core::host::Authority::check(&run, PLAYER, &orders).unwrap();
        run.play(&BTreeMap::from([(PLAYER, orders)]));
        assert_eq!(run.token(lamp).unwrap().at, theirs);
    }

    #[test]
    fn a_change_of_plan_that_leaves_two_in_one_cell_is_a_hazard() {
        let (_, view, lamp, hauler) = pair();
        let theirs = view.token(hauler).unwrap().at;
        let mut d = Draft::default();
        assert!(d.walk_to(&view, hauler, theirs.step(Dir::E)));
        assert!(d.walk_to(&view, lamp, theirs));
        assert_eq!(d.hazards(&view), []);
        d.clear(hauler);
        assert_eq!(
            d.hazards(&view),
            vec![(
                lamp,
                Hazard::Bump {
                    at: theirs,
                    tick: 0
                }
            )]
        );
    }

    #[test]
    fn someone_on_their_way_can_be_shoved_as_they_arrive() {
        let (mut run, mut view, lamp, hauler) = pair();
        // A scrapper three cells off, coming this way a step a tick.
        let home = view.token(lamp).unwrap().at;
        let far = home.step(Dir::W).step(Dir::W).step(Dir::W);
        let id = 99;
        let mut other = view.token(lamp).unwrap().clone();
        (other.id, other.owner, other.kind, other.at) = (id, None, Kind::Scrapper, far);
        let coming = Plan {
            steps: vec![Step::Move(Dir::E), Step::Move(Dir::E)],
        };
        view.tokens.push(other.clone());
        view.intents.push((id, coming.clone()));
        let mut d = Draft::default();
        let shove = Action::Shove(Dir::W);
        let on_them = |d: &Draft| {
            d.offers(&view, lamp)
                .into_iter()
                .filter(|o| o.who == Some(id))
                .collect::<Vec<_>>()
        };
        assert!(!d.offered(&view, lamp).contains(&shove), "not here yet");
        assert_eq!(
            on_them(&d),
            vec![Offer {
                action: shove,
                tick: 2,
                who: Some(id)
            }]
        );
        assert!(!d.act(&view, lamp, shove));
        assert!(d.act_on(&view, lamp, shove, 2));
        assert_eq!(
            d.plan(lamp).steps,
            vec![Step::Wait, Step::Wait, Step::Act(shove)]
        );
        assert_eq!(d.misses(&view), []);
        // Played, it lands: they end a cell back from where they got to.
        run.token_mut(hauler).unwrap().at = Hex::new(2, 4);
        run.tokens.push(other);
        run.intents.insert(id, coming);
        run.play(&BTreeMap::from([(PLAYER, d.orders(&view))]));
        assert_eq!(
            run.token(id).unwrap().at,
            home.step(Dir::W).step(Dir::W),
            "shoved back"
        );
    }

    #[test]
    fn a_shove_at_somebody_who_changed_their_plans_will_miss() {
        let (_, view, lamp, hauler) = pair();
        let mut d = Draft::default();
        assert!(d.act(&view, lamp, Action::Shove(Dir::E)));
        assert_eq!(d.misses(&view), []);
        // Acts land before moves, so walking off on the same tick is too
        // late to get away...
        let theirs = view.token(hauler).unwrap().at;
        assert!(d.walk_to(&view, hauler, theirs.step(Dir::E)));
        assert_eq!(d.misses(&view), []);
        // ...but a shove a tick later finds nobody.
        d.clear(lamp);
        d.wait(lamp);
        assert!(!d.act(&view, lamp, Action::Shove(Dir::E)), "nobody there");
        d.clear(hauler);
        assert!(d.act(&view, lamp, Action::Shove(Dir::E)));
        assert!(d.walk_to(&view, hauler, theirs.step(Dir::E)));
        assert_eq!(d.misses(&view), vec![theirs]);
    }
}
