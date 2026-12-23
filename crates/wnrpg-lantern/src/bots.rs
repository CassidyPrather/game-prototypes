//! Players for the tests and for `./scripts/bots.sh`: one who does anything at
//! random, and one with modest aims. Both see only what a player is shown.

use std::collections::{BTreeMap, BTreeSet};

use wnrpg_core::plan::{Plan, Step};
use wnrpg_core::rng::Rng;
use wnrpg_core::{Dir, Hex};

use crate::action::{Action, offered};
use crate::map::Feature;
use crate::run::{Orders, View};
use crate::token::{Kind, Token};

/// A careless player: random steps, and any action on offer at the end.
#[must_use]
pub fn careless(view: &View, rng: &mut Rng) -> Orders {
    let mut plans = Vec::new();
    for t in view.crew().filter(|t| t.active()) {
        let mut steps = Vec::new();
        let mut at = t.at;
        for _ in 0..rng.below(u32::from(t.moves()) + 1) {
            let options: Vec<Dir> = Dir::ALL
                .into_iter()
                .filter(|d| view.board.can_step(at, at.step(*d)))
                .collect();
            if let Some(&d) = rng.pick(&options) {
                steps.push(Step::Move(d));
                at = at.step(d);
            }
        }
        let mut probe = t.clone();
        probe.at = at;
        let acts = offered(&view.board, &view.tokens, &probe, at, view.context());
        if let Some(&a) = rng.pick(&acts) {
            if steps.len() < 4 {
                let tick = rng.below(4 - steps.len() as u32 + 1) as usize;
                steps.insert(tick.min(steps.len()), Step::Act(a));
            }
        }
        steps.truncate(4);
        plans.push((t.id, Plan { steps }));
    }
    Orders { plans }
}

/// A purposeful crew: wake whoever sleeps, light the nearest dark
/// lantern, haul the nearest crate home, and keep off the tram's path.
/// Not clever; just someone who means it.
#[must_use]
pub fn purposeful(view: &View) -> Orders {
    use std::collections::VecDeque;
    let mut plans = Vec::new();
    let tram: BTreeSet<(Hex, u8)> = view
        .forecast
        .tram
        .iter()
        .filter(|s| s.round == 0)
        .flat_map(|s| s.cells().map(|h| (h, s.tick)).collect::<Vec<_>>())
        .collect();
    let blocked: BTreeSet<Hex> = view
        .tokens
        .iter()
        .filter(|t| t.owner.is_none() && !t.gone)
        .flat_map(Token::cells)
        .collect();
    let mut claimed: BTreeSet<Hex> = BTreeSet::new();
    for t in view.crew().filter(|t| t.active()) {
        let budget = usize::from(t.moves());
        // Breadth-first over cells, remembering the path.
        let mut prev: BTreeMap<Hex, (Hex, Dir)> = BTreeMap::new();
        let mut dist: BTreeMap<Hex, usize> = BTreeMap::from([(t.at, 0)]);
        let mut queue = VecDeque::from([t.at]);
        while let Some(at) = queue.pop_front() {
            let n = dist[&at];
            if n >= budget {
                continue;
            }
            for d in Dir::ALL {
                let next = at.step(d);
                if dist.contains_key(&next)
                    || blocked.contains(&next)
                    || !view.knows(next)
                    || !view.board.can_step(at, next)
                    || tram
                        .iter()
                        .any(|(h, tick)| *h == next && usize::from(*tick) >= n)
                {
                    continue;
                }
                dist.insert(next, n + 1);
                prev.insert(next, (at, d));
                queue.push_back(next);
            }
        }
        let path_to = |goal: Hex| {
            let mut path = Vec::new();
            let mut cur = goal;
            while cur != t.at {
                let (p, d) = prev[&cur];
                path.push(d);
                cur = p;
            }
            path.reverse();
            path
        };
        // Score every reachable standing place by the best thing to do there.
        let mut best: Option<(i32, Hex, Option<Action>)> = None;
        for (&stand, &n) in &dist {
            let mut probe = t.clone();
            probe.at = stand;
            for a in offered(&view.board, &view.tokens, &probe, stand, view.context()) {
                let target = a.target(stand);
                if claimed.contains(&target) {
                    continue;
                }
                let score = match a {
                    Action::Rally(_) => 50,
                    Action::Light(_) if view.board.at(target).light() == 0 => 40,
                    Action::Drop(_) if matches!(view.board.at(target).feature, Feature::Depot) => {
                        45
                    }
                    Action::Lift(_) => 25,
                    Action::Burn(_) | Action::Clear(_) => 12,
                    Action::Whistle => 15,
                    _ => 0,
                };
                if score > 0 {
                    let s = score - i32::try_from(n).unwrap_or(0);
                    if best.as_ref().is_none_or(|b| s > b.0) {
                        best = Some((s, stand, Some(a)));
                    }
                }
            }
        }
        // Nothing in reach: head for the nearest dark lantern or crate, or home.
        if best.is_none() {
            let goals: Vec<Hex> = view
                .board
                .iter()
                .filter(|(h, c)| {
                    view.knows(*h)
                        && match c.feature {
                            Feature::Lantern { fuel: 0 } => t.kind == Kind::Lamplighter,
                            Feature::Crate => !t.carrying,
                            Feature::Depot => t.carrying,
                            _ => false,
                        }
                })
                .map(|(h, _)| h)
                .chain(view.crew().filter(|c| c.asleep || c.down).map(|c| c.at))
                .collect();
            let near = dist
                .keys()
                .copied()
                .min_by_key(|h| goals.iter().map(|g| g.distance(*h)).min().unwrap_or(99));
            best = near.map(|h| (0, h, None));
        }
        let Some((_, stand, act)) = best else {
            continue;
        };
        let mut steps: Vec<Step<Action>> = path_to(stand).into_iter().map(Step::Move).collect();
        if let Some(a) = act {
            claimed.insert(a.target(stand));
            steps.push(Step::Act(a));
        }
        steps.truncate(4);
        plans.push((t.id, Plan { steps }));
    }
    Orders { plans }
}
