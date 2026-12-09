//! The plans being drawn up this round, before they are sent.
//!
//! Pure and macroquad-free, so it is tested: plotting a walk, adding an
//! action from what is offered at the walk's end, waiting, undoing, and
//! spotting hazards — a step that will be on the tram's track when the
//! tram gets there, or a place that will be on fire when the round ends.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use wnrpg_core::plan::{Plan, Step};
use wnrpg_core::{Dir, Hex};
use wnrpg_lantern::action::{Action, offered};
use wnrpg_lantern::run::{Orders, Run, TICKS, View};
use wnrpg_lantern::token::TokenId;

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

    #[must_use]
    pub fn can_act(&self, id: TokenId) -> bool {
        self.plan(id).acts() == 0 && self.ticks_left(id) > 0
    }

    fn blocked(view: &View, id: TokenId) -> BTreeSet<Hex> {
        view.tokens
            .iter()
            .filter(|t| t.id != id && !t.gone && t.owner.is_none())
            .map(|t| t.at)
            .collect()
    }

    /// The shortest walk from the plan's end to `to`, if it fits what is
    /// left of the round.
    #[must_use]
    pub fn route(&self, view: &View, id: TokenId, to: Hex) -> Option<Vec<Dir>> {
        let from = self.end(view, id);
        let budget = usize::from(self.moves_left(view, id).min(self.ticks_left(id)));
        if from == to || budget == 0 {
            return None;
        }
        let avoid = Self::blocked(view, id);
        let mut prev: BTreeMap<Hex, (Hex, Dir)> = BTreeMap::new();
        let mut queue = VecDeque::from([(from, 0usize)]);
        let mut seen = BTreeSet::from([from]);
        while let Some((at, n)) = queue.pop_front() {
            if n >= budget {
                continue;
            }
            for d in Dir::ALL {
                let next = at.step(d);
                if seen.contains(&next)
                    || avoid.contains(&next)
                    || !view.knows(next)
                    || !view.board.can_step(at, next)
                {
                    continue;
                }
                seen.insert(next);
                prev.insert(next, (at, d));
                if next == to {
                    let mut path = vec![d];
                    let mut cur = at;
                    while cur != from {
                        let (p, pd) = prev[&cur];
                        path.push(pd);
                        cur = p;
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back((next, n + 1));
            }
        }
        None
    }

    /// Every cell the token could still walk to this round.
    #[must_use]
    pub fn reachable(&self, view: &View, id: TokenId) -> BTreeSet<Hex> {
        let from = self.end(view, id);
        let budget = usize::from(self.moves_left(view, id).min(self.ticks_left(id)));
        let avoid = Self::blocked(view, id);
        let mut out = BTreeSet::new();
        let mut queue = VecDeque::from([(from, 0usize)]);
        let mut seen = BTreeSet::from([from]);
        while let Some((at, n)) = queue.pop_front() {
            if n >= budget {
                continue;
            }
            for d in Dir::ALL {
                let next = at.step(d);
                if seen.contains(&next)
                    || avoid.contains(&next)
                    || !view.knows(next)
                    || !view.board.can_step(at, next)
                {
                    continue;
                }
                seen.insert(next);
                out.insert(next);
                queue.push_back((next, n + 1));
            }
        }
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

    /// What the token could do from the end of its plan.
    #[must_use]
    pub fn offered(&self, view: &View, id: TokenId) -> Vec<Action> {
        let Some(t) = view.token(id) else {
            return vec![];
        };
        if !self.can_act(id) {
            return vec![];
        }
        let mut probe = t.clone();
        probe.at = self.end(view, id);
        offered(&view.board, &view.tokens, &probe, probe.at, view.context())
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
                .filter(|(id, p)| view.token(*id).is_some_and(|t| p.fits(Run::budget(t))))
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
            let mut v = run.view(PLAYER);
            v.sight = wnrpg_core::grid::Hexagon::from_fn(wnrpg_lantern::map::RADIUS, |_| {
                wnrpg_lantern::run::Sight::Visible
            });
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
}
