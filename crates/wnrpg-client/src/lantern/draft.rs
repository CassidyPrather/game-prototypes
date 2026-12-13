//! The plans being drawn up this round, before they are sent.
//!
//! Pure and macroquad-free, so it is tested: plotting a walk, adding an
//! action from what is offered at the walk's end, waiting, undoing, and
//! spotting hazards: a step that will be on the tram's track when the
//! tram gets there, or a place that will be on fire when the round ends.
//!
//! Everything here is worked out for the tick it will happen on. A walk
//! goes round where the neighbours *will* be, not where they are, as far
//! as their plans are known; a crate picked up earlier in the plan can be
//! set down later in it. Steps into the dark are allowed, and flagged: the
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
}

/// Something in a plan that will probably hurt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hazard {
    /// The tram will come through here while they stand in it.
    Tram { at: Hex, tick: u8 },
    /// It will be burning when the round ends.
    Fire { at: Hex },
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

    /// The cells other tokens are expected to fill as the round begins, and
    /// then at the end of each tick. The neighbours go where their plans
    /// say, if those are known, and stay put if not; the tram keeps to its
    /// rails. The awake crew are left out: their plans are still being made.
    fn traffic(view: &View, id: TokenId) -> Vec<BTreeSet<Hex>> {
        let mut out = vec![BTreeSet::new(); usize::from(TICKS) + 1];
        for t in &view.tokens {
            let awake_crew = t.owner.is_some() && t.active();
            if t.id == id || t.gone || t.kind.heavy() || awake_crew {
                continue;
            }
            let plan = view.intents.iter().find(|(who, _)| *who == t.id);
            let trail = plan.map_or_else(Vec::new, |(_, p)| p.trail(t.at));
            for (k, cells) in out.iter_mut().enumerate() {
                let at = k.checked_sub(1).map_or(t.at, |i| {
                    trail
                        .get(i)
                        .or_else(|| trail.last())
                        .copied()
                        .unwrap_or(t.at)
                });
                cells.insert(at);
            }
        }
        for (cells, tram) in out.iter_mut().zip(&view.forecast.track) {
            cells.extend(tram);
        }
        out
    }

    /// Whether the token can be given anything to do: not asleep, not down.
    #[must_use]
    pub fn up(view: &View, id: TokenId) -> bool {
        view.token(id)
            .is_some_and(wnrpg_lantern::token::Token::active)
    }

    /// Every way of walking on from the plan's end this round, by steps
    /// taken: each cell that could be reached in that many, with the fewest
    /// steps into the dark it takes and the way there.
    fn walks(&self, view: &View, id: TokenId) -> Vec<BTreeMap<Hex, (usize, Dir)>> {
        if !Self::up(view, id) {
            return vec![];
        }
        let from = self.end(view, id);
        let began = usize::from(TICKS - self.ticks_left(id));
        let budget = usize::from(self.moves_left(view, id).min(self.ticks_left(id)));
        let traffic = Self::traffic(view, id);
        let mut out: Vec<BTreeMap<Hex, (usize, Dir)>> = Vec::new();
        let mut front: BTreeMap<Hex, usize> = BTreeMap::from([(from, 0)]);
        for n in 0..budget {
            // Where everyone is as this step starts, and as it ends.
            let (now, then) = (&traffic[began + n], &traffic[began + n + 1]);
            let mut layer: BTreeMap<Hex, (usize, Dir)> = BTreeMap::new();
            for (&at, &dark) in &front {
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
                    if met || !open {
                        continue;
                    }
                    let dark = dark + usize::from(!view.knows(next));
                    if layer.get(&next).is_none_or(|(best, _)| dark < *best) {
                        layer.insert(next, (dark, d));
                    }
                }
            }
            front = layer.iter().map(|(h, (dark, _))| (*h, *dark)).collect();
            out.push(layer);
        }
        out
    }

    /// A walk from the plan's end to `to`, if one fits what is left of the
    /// round: over known ground if it can, and then the shortest.
    #[must_use]
    pub fn route(&self, view: &View, id: TokenId, to: Hex) -> Option<Vec<Dir>> {
        if to == self.end(view, id) {
            return None;
        }
        let walks = self.walks(view, id);
        let (_, steps) = walks
            .iter()
            .enumerate()
            .filter_map(|(n, layer)| layer.get(&to).map(|(dark, _)| (*dark, n)))
            .min()?;
        let mut path = Vec::new();
        let mut at = to;
        for layer in walks[..=steps].iter().rev() {
            let (_, d) = layer.get(&at)?;
            path.push(*d);
            at = at.step(d.opposite());
        }
        path.reverse();
        Some(path)
    }

    /// Every cell the token could still walk to this round. Ones nobody has
    /// seen are only worth trying: see [`Draft::dark_steps`].
    #[must_use]
    pub fn reachable(&self, view: &View, id: TokenId) -> BTreeSet<Hex> {
        let mut out: BTreeSet<Hex> = self
            .walks(view, id)
            .iter()
            .flat_map(|layer| layer.keys().copied())
            .collect();
        out.remove(&self.end(view, id));
        out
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

    /// Walk to `to`. Returns whether anything was added.
    pub fn walk_to(&mut self, view: &View, id: TokenId, to: Hex) -> bool {
        let Some(path) = self.route(view, id, to) else {
            return false;
        };
        let plan = self.plans.entry(id).or_default();
        plan.steps.extend(path.into_iter().map(Step::Move));
        true
    }

    /// What the token could do from the end of its plan, with what is left
    /// of its round.
    #[must_use]
    pub fn offered(&self, view: &View, id: TokenId) -> Vec<Action> {
        if self.ticks_left(id) == 0 {
            return vec![];
        }
        let spent = !self.can_act(id);
        let let_go = self.acts(id).any(Action::is_free);
        let mut out = self.imagined(view, id);
        out.retain(|a| if a.is_free() { !let_go } else { !spent });
        out
    }

    /// What the token could do from the end of its plan if it had not
    /// already spent its action, for saying why it cannot.
    #[must_use]
    pub fn spent(&self, view: &View, id: TokenId) -> Vec<Action> {
        let on = self.offered(view, id);
        let mut out = self.imagined(view, id);
        out.retain(|a| !on.contains(a));
        out
    }

    fn imagined(&self, view: &View, id: TokenId) -> Vec<Action> {
        let Some(t) = view.token(id).filter(|t| t.active()) else {
            return vec![];
        };
        let (probe, board) = self.projected(view, t);
        let mut out = offered(&board, &view.tokens, &probe, probe.at, view.context());
        // Nothing can be planned on a cell nobody has seen: the offer alone
        // would say what is there.
        out.retain(|a| view.knows(a.target(probe.at)));
        out
    }

    /// Add an action, if it is on offer.
    pub fn act(&mut self, view: &View, id: TokenId, a: Action) -> bool {
        if !self.offered(view, id).contains(&a) {
            return false;
        }
        self.plans.entry(id).or_default().steps.push(Step::Act(a));
        true
    }

    /// Spend a tick standing still.
    pub fn wait(&mut self, id: TokenId) -> bool {
        if self.ticks_left(id) == 0 {
            return false;
        }
        self.plans.entry(id).or_default().steps.push(Step::Wait);
        true
    }

    /// Take back the last step.
    pub fn undo(&mut self, id: TokenId) -> bool {
        self.plans
            .get_mut(&id)
            .and_then(|p| p.steps.pop())
            .is_some()
    }

    pub fn clear(&mut self, id: TokenId) {
        self.plans.remove(&id);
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
        for t in view.crew().filter(|t| t.active()) {
            let pos = self.positions(view, t.id);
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
        assert!(d.route(&view, lamp, far).is_none(), "too far for one round");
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
        let path = d.route(&view, lamp, Hex::new(-4, 3));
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
        assert!(d.route(&view, lamp, other.at).is_none(), "it stays there");
        // It walks off at once, so its cell is free to walk into...
        let away = Plan {
            steps: vec![Step::Move(Dir::E), Step::Move(Dir::E)],
        };
        view.intents.push((99, away));
        assert_eq!(d.route(&view, lamp, other.at).map(|p| p.len()), Some(1));
        // ...and where it is going is not, once it is there.
        let goal = at.step(Dir::E).step(Dir::E).step(Dir::E);
        assert!(d.route(&view, lamp, goal).is_none());
        // Two who would only trade places do not.
        let swap = Plan {
            steps: vec![Step::Move(Dir::W)],
        };
        view.intents = vec![(99, swap)];
        assert_ne!(d.route(&view, lamp, other.at).map(|p| p.len()), Some(1));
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
}
