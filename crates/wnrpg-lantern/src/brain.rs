//! How the neighbours decide, and what can be read of them in advance.
//!
//! Two kinds of foresight, kept apart on purpose:
//!
//! - **Forecasts** are physics. The tram follows rails and switches and the
//!   briar grows by a fixed rule, so both can be worked out two rounds ahead
//!   by anyone who knows the board. They are shown whatever the settings.
//! - **Intents** are minds. Moths and scrappers plan one round at a time,
//!   from what they want and a little noise, and can only be *shown* one
//!   round out. With telegraphs off they are not shown at all, and they may
//!   change their minds tick by tick (see [`replan`]).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use wnrpg_core::plan::{Plan, Step};
use wnrpg_core::rng::Rng;
use wnrpg_core::{Dir, Hex};

use crate::action::{Action, Context, offered};
use crate::map::{Board, Feature, Stop};
use crate::run::{Run, TICKS};
use crate::token::{Kind, Mood, Token, TokenId};

/// The ticks the tram moves on, by round: faster as the night goes on.
#[must_use]
pub const fn tram_ticks(round: u8) -> &'static [u8] {
    match round {
        0 | 1 => &[],
        2..=4 => &[1, 3],
        5..=7 => &[0, 1, 3],
        _ => &[0, 1, 2, 3],
    }
}

/// One step of the tram's future.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TramStep {
    /// Where its front will be.
    pub at: Hex,
    /// Where its other cars will be.
    pub tail: Vec<Hex>,
    pub heading: Dir,
    /// 0 for the round being planned, 1 for the next.
    pub round: u8,
    pub tick: u8,
    /// It will stop here, against something on the rails.
    pub halt: bool,
    /// It will leave its crates here, if it has any.
    pub stop: Option<Stop>,
}

impl TramStep {
    /// Every cell it will fill, front first.
    pub fn cells(&self) -> impl Iterator<Item = Hex> + '_ {
        std::iter::once(self.at).chain(self.tail.iter().copied())
    }
}

/// Where the tram will be for the next `rounds` rounds, if nothing but
/// the crates already on the rails gets in its way.
#[must_use]
pub fn tram_forecast(board: &Board, tram: &Token, round: u8, rounds: u8) -> Vec<TramStep> {
    let mut out = Vec::new();
    let mut cells: Vec<Hex> = tram.cells().collect();
    let mut heading = tram.heading;
    for ahead in 0..rounds {
        for &tick in tram_ticks(round + ahead) {
            let Some(next) = board.train_next(&cells, heading) else {
                break;
            };
            let halt = !matches!(board.at(next.cells[0]).feature, Feature::None);
            if !halt {
                (cells, heading) = (next.cells, next.heading);
            }
            out.push(TramStep {
                at: cells[0],
                tail: cells[1..].to_vec(),
                heading,
                round: ahead,
                tick,
                halt,
                stop: board.stop_at(cells[0]).filter(|_| !halt),
            });
        }
    }
    out
}

/// The cells the tram fills as the round begins, and then at the end of
/// each tick: what anyone planning a walk has to keep out of.
#[must_use]
pub fn tram_track(tram: &Token, steps: &[TramStep]) -> Vec<Vec<Hex>> {
    let mut now: Vec<Hex> = tram.cells().collect();
    let mut out = vec![now.clone()];
    for tick in 0..TICKS {
        if let Some(s) = steps.iter().find(|s| s.round == 0 && s.tick == tick) {
            now = s.cells().collect();
        }
        out.push(now.clone());
    }
    out
}

/// How many briar cells grow at the end of a round.
#[must_use]
pub const fn growth(round: u8, warden_focus: bool) -> usize {
    let base = match round {
        0 | 1 => 0,
        2 | 3 => 1,
        4 | 5 => 2,
        6 | 7 => 3,
        _ => 4,
    };
    if warden_focus && base > 0 {
        base + 1
    } else {
        base
    }
}

/// Lanterns hold briar back this far.
pub const LIGHT_HOLDS: i32 = 1;

/// The cells briar would grow into this round, best first, given who is
/// standing where. Darkness first: briar grows away from light, and
/// thickest where it is already thick.
#[must_use]
pub fn growth_candidates(board: &Board, occupied: &BTreeSet<Hex>) -> Vec<Hex> {
    let lit: Vec<Hex> = board.lit_lanterns().map(|(h, _)| h).collect();
    let mut cands: Vec<(i32, i32, Hex)> = board
        .iter()
        .filter(|(h, c)| {
            matches!(c.ground, crate::map::Ground::Grass)
                && !c.scorched
                && !c.fire
                && !c.rail
                && matches!(c.feature, Feature::None | Feature::Crate)
                && !occupied.contains(h)
                && lit.iter().all(|l| l.distance(*h) > LIGHT_HOLDS)
        })
        .filter_map(|(h, _)| {
            let thick = h
                .neighbours()
                .iter()
                .filter(|n| board.at(**n).is_briar())
                .count();
            (thick > 0).then(|| {
                let dark = lit.iter().map(|l| l.distance(h)).min().unwrap_or(99);
                (-(i32::try_from(thick).unwrap_or(0)), -dark, h)
            })
        })
        .collect();
    cands.sort();
    cands.into_iter().map(|(_, _, h)| h).collect()
}

/// Grow `n` cells of briar. Returns where.
pub fn grow(board: &mut Board, occupied: &BTreeSet<Hex>, n: usize) -> Vec<Hex> {
    let picked: Vec<Hex> = growth_candidates(board, occupied)
        .into_iter()
        .take(n)
        .collect();
    for &h in &picked {
        if let Some(c) = board.get_mut(h) {
            c.feature = Feature::Briar {
                crate_inside: matches!(c.feature, Feature::Crate),
            };
        }
    }
    picked
}

/// Where briar will grow over the next two rounds, and in which (0 or 1),
/// ignoring tokens: a forecast, not a promise.
#[must_use]
pub fn briar_forecast(board: &Board, round: u8, warden_focus: bool) -> Vec<(Hex, u8)> {
    let mut b = board.clone();
    let mut out = Vec::new();
    for ahead in 0..2u8 {
        for h in grow(
            &mut b,
            &BTreeSet::new(),
            growth(round + ahead, warden_focus),
        ) {
            out.push((h, ahead));
        }
    }
    out
}

/// Where fire will spread at the end of this round.
#[must_use]
pub fn fire_forecast(board: &Board) -> Vec<Hex> {
    let mut out: BTreeSet<Hex> = BTreeSet::new();
    for (h, c) in board.iter().filter(|(_, c)| c.fire) {
        let _ = c;
        for n in h.neighbours() {
            let nc = board.at(n);
            if nc.is_briar() && !nc.fire {
                out.insert(n);
            }
        }
    }
    out.into_iter().collect()
}

/// Something a moth wants, and how much.
fn light_sources(run: &Run) -> Vec<(Hex, i32)> {
    let mut out: Vec<(Hex, i32)> = run
        .board
        .lit_lanterns()
        .map(|(h, fuel)| (h, 2 + i32::from(fuel)))
        .collect();
    out.extend(
        run.board
            .iter()
            .filter(|(_, c)| c.fire)
            .map(|(h, _)| (h, 6)),
    );
    out.extend(
        run.tokens
            .iter()
            .filter(|t| t.kind == Kind::Lamplighter && t.active())
            .map(|t| (t.at, 2)),
    );
    out
}

/// The cells other tokens stand in, as the planner sees them.
fn occupied_by_others(run: &Run, me: TokenId) -> BTreeSet<Hex> {
    run.tokens
        .iter()
        .filter(|t| !t.gone && t.id != me)
        .flat_map(Token::cells)
        .collect()
}

/// Lay `moves` along a path into a plan of `ticks` ticks, at the ticks
/// `pattern` allows, then an action on the first tick after, if any.
fn lay(path: &[Dir], act: Option<Action>, pattern: &[u8], ticks: u8) -> Plan<Action> {
    let mut steps = vec![Step::Wait; usize::from(ticks)];
    let mut last = None;
    for (dir, &tick) in path.iter().zip(pattern.iter().filter(|t| **t < ticks)) {
        steps[usize::from(tick)] = Step::Move(*dir);
        last = Some(tick);
    }
    if let Some(a) = act {
        let at = last.map_or(0, |t| t + 1);
        if at < ticks {
            steps[usize::from(at)] = Step::Act(a);
        }
    }
    while matches!(steps.last(), Some(Step::Wait)) {
        steps.pop();
    }
    Plan { steps }
}

/// When a moth's two flutters fall, chosen afresh each round.
const PATTERNS: [[u8; 2]; 4] = [[0, 1], [1, 2], [0, 2], [1, 3]];

/// A moth's round: toward the brightest thing it can find, in two
/// flutters at uneven moments, and a bite of light if it gets there.
/// A spooked moth flies away from whatever spooked it instead.
#[must_use]
pub fn plan_moth(run: &Run, me: &Token, rng: &mut Rng, ticks: u8, moves: u8) -> Plan<Action> {
    let busy = occupied_by_others(run, me.id);
    let can = |h: Hex| run.board.at(h).flyable() && !busy.contains(&h);
    let target = if me.spooked {
        None
    } else {
        light_sources(run)
            .into_iter()
            .filter(|(h, _)| h.distance(me.at) <= 7)
            .map(|(h, s)| {
                (
                    s * 3 - 2 * h.distance(me.at) + i32::try_from(rng.below(3)).unwrap_or(0),
                    h,
                )
            })
            .max()
            .map(|(_, h)| h)
    };
    let mut path = Vec::new();
    let mut at = me.at;
    for _ in 0..moves {
        let options: Vec<Dir> = Dir::ALL.into_iter().filter(|d| can(at.step(*d))).collect();
        let pick = match target {
            Some(t) if at.distance(t) <= 1 && run.board.at(t).light() > 0 => None,
            Some(t) => {
                let into_fire = |d: &Dir| at.step(*d) == t && run.board.at(t).fire;
                let best = options
                    .iter()
                    .filter(|d| at.step(**d) != t || into_fire(d))
                    .map(|d| at.step(*d).distance(t))
                    .min();
                let ties: Vec<Dir> = options
                    .iter()
                    .copied()
                    .filter(|d| {
                        Some(at.step(*d).distance(t)) == best && (at.step(*d) != t || into_fire(d))
                    })
                    .collect();
                rng.pick(&ties).copied()
            }
            None if me.spooked => {
                let far = |h: Hex| {
                    run.noises
                        .iter()
                        .map(|(n, _)| n.distance(h))
                        .min()
                        .unwrap_or(0)
                };
                let best = options.iter().map(|d| far(at.step(*d))).max();
                let ties: Vec<Dir> = options
                    .iter()
                    .copied()
                    .filter(|d| Some(far(at.step(*d))) == best)
                    .collect();
                rng.pick(&ties).copied()
            }
            None => rng.pick(&options).copied(),
        };
        let Some(d) = pick else { break };
        path.push(d);
        at = at.step(d);
    }
    let nibble = Dir::ALL
        .into_iter()
        .find(|d| run.board.at(at.step(*d)).light() > 0 && !me.spooked)
        .map(Action::Nibble);
    let pattern = PATTERNS[rng.below(4) as usize];
    if ticks < TICKS {
        // Re-planning mid-round: no time to dawdle.
        let rest: Vec<u8> = (0..ticks).collect();
        return lay(&path, nibble, &rest, ticks);
    }
    lay(&path, nibble, &pattern, ticks)
}

/// The shortest walk from `from` to any cell in `goals`, avoiding `avoid`,
/// as directions. Empty if already there; `None` if there is no way.
fn walk(
    board: &Board,
    from: Hex,
    goals: &BTreeSet<Hex>,
    avoid: &BTreeSet<Hex>,
) -> Option<Vec<Dir>> {
    if goals.contains(&from) {
        return Some(vec![]);
    }
    let mut prev: BTreeMap<Hex, (Hex, Dir)> = BTreeMap::new();
    let mut queue = VecDeque::from([from]);
    let mut seen = BTreeSet::from([from]);
    while let Some(at) = queue.pop_front() {
        for d in Dir::ALL {
            let n = at.step(d);
            if seen.contains(&n) || avoid.contains(&n) || !board.can_step(at, n) {
                continue;
            }
            seen.insert(n);
            prev.insert(n, (at, d));
            if goals.contains(&n) {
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
            queue.push_back(n);
        }
    }
    None
}

/// Something a scrapper might do this round.
struct Errand {
    score: i32,
    /// Cells to stand in.
    stand: BTreeSet<Hex>,
    /// Which action to take on arrival, aimed at `focus`.
    want: Option<fn(Action) -> bool>,
    /// What the errand is about.
    focus: Hex,
}

/// A scrapper's round: weigh every errand — stash what it carries, grab
/// a crate, cut briar off a buried one, settle a grudge, help a friend —
/// and walk toward the best, safe from fire and the tram's path.
#[must_use]
pub fn plan_scrapper(run: &Run, me: &Token, rng: &mut Rng, ticks: u8, moves: u8) -> Plan<Action> {
    let board = &run.board;
    let mut avoid = occupied_by_others(run, me.id);
    avoid.extend(board.iter().filter(|(_, c)| c.fire).map(|(h, _)| h));
    if let Some(tram) = run.tram() {
        avoid.extend(
            tram_forecast(board, tram, run.round, 1)
                .iter()
                .flat_map(TramStep::cells),
        );
        avoid.extend(tram.cells());
    }
    let around = |h: Hex| -> BTreeSet<Hex> { h.neighbours().into_iter().collect() };
    let noise = |rng: &mut Rng| i32::try_from(rng.below(3)).unwrap_or(0);
    let mut errands: Vec<Errand> = Vec::new();
    let claimed: BTreeSet<Hex> = run
        .intents
        .iter()
        .filter(|(id, _)| **id != me.id)
        .filter_map(|(id, plan)| {
            let t = run.token(*id)?;
            let end = plan.end(t.at);
            plan.steps.iter().find_map(|s| match s {
                Step::Act(a) => Some(a.target(end)),
                _ => None,
            })
        })
        .collect();

    if me.carrying {
        for (h, c) in board.iter() {
            if matches!(c.feature, Feature::Camp) {
                errands.push(Errand {
                    score: 20 - h.distance(me.at),
                    stand: around(h),
                    want: Some(|a| matches!(a, Action::Stash(_))),
                    focus: h,
                });
            }
        }
    } else {
        for (h, c) in board.iter() {
            match c.feature {
                Feature::Crate if !claimed.contains(&h) => errands.push(Errand {
                    score: 12 - h.distance(me.at) + noise(rng),
                    stand: around(h),
                    want: Some(|a| matches!(a, Action::Grab(_))),
                    focus: h,
                }),
                Feature::Briar { crate_inside: true } if !claimed.contains(&h) => {
                    errands.push(Errand {
                        score: 9 - h.distance(me.at) + noise(rng),
                        stand: around(h),
                        want: Some(|a| matches!(a, Action::Cut(_))),
                        focus: h,
                    });
                }
                _ => {}
            }
        }
    }
    let crew: Vec<&Token> = run
        .tokens
        .iter()
        .filter(|t| t.kind.is_crew() && t.active())
        .collect();
    match me.mood() {
        Mood::Hostile => {
            for c in &crew {
                let grab = c.carrying && !me.carrying;
                errands.push(Errand {
                    score: 13 - c.at.distance(me.at) + if grab { 3 } else { 0 },
                    stand: around(c.at),
                    want: Some(if grab {
                        |a| matches!(a, Action::Grab(_))
                    } else {
                        |a| matches!(a, Action::Shove(_))
                    }),
                    focus: c.at,
                });
            }
        }
        Mood::Friendly => {
            // Clear briar near the crew: a friend's errand.
            for (h, c) in board.iter() {
                if c.is_briar() && crew.iter().any(|k| k.at.distance(h) <= 3) {
                    errands.push(Errand {
                        score: 8 - h.distance(me.at) + noise(rng),
                        stand: around(h),
                        want: Some(|a| matches!(a, Action::Cut(_))),
                        focus: h,
                    });
                }
            }
        }
        Mood::Wary => {}
    }
    for (h, _) in &run.noises {
        errands.push(Errand {
            score: 3 - h.distance(me.at),
            stand: around(*h),
            want: None,
            focus: *h,
        });
    }
    errands.sort_by_key(|e| -e.score);

    for errand in &errands {
        let stand: BTreeSet<Hex> = errand
            .stand
            .iter()
            .copied()
            .filter(|h| !avoid.contains(h))
            .collect();
        let Some(path) = walk(board, me.at, &stand, &avoid) else {
            continue;
        };
        let steps: Vec<Dir> = path.iter().copied().take(usize::from(moves)).collect();
        let arrived = steps.len() == path.len();
        let end = steps.iter().fold(me.at, |h, d| h.step(*d));
        let act = if arrived {
            let mut probe = me.clone();
            probe.at = end;
            errand.want.and_then(|want| {
                offered(
                    board,
                    &run.tokens,
                    &probe,
                    end,
                    Context { telegraphs: true },
                )
                .into_iter()
                .find(|a| want(*a) && a.target(end) == errand.focus)
            })
        } else {
            None
        };
        let pattern: Vec<u8> = (0..ticks).collect();
        return lay(&steps, act, &pattern, ticks);
    }
    // Nothing worth doing: amble.
    let options: Vec<Dir> = Dir::ALL
        .into_iter()
        .filter(|d| board.can_step(me.at, me.at.step(*d)) && !avoid.contains(&me.at.step(*d)))
        .collect();
    let path: Vec<Dir> = rng.pick(&options).copied().into_iter().collect();
    lay(&path, None, &[0], ticks)
}

/// Every NPC's plan for the coming round.
#[must_use]
pub fn plan_all(run: &Run) -> BTreeMap<TokenId, Plan<Action>> {
    let mut run = run.clone();
    run.intents.clear();
    let ids: Vec<TokenId> = run
        .tokens
        .iter()
        .filter(|t| t.active() && matches!(t.kind, Kind::Moth | Kind::Scrapper))
        .map(|t| t.id)
        .collect();
    for id in ids {
        let me = run.token(id).cloned().expect("listed above");
        let mut rng = run.rng.fork(u64::from(run.round) << 32 | u64::from(id));
        let plan = match me.kind {
            Kind::Moth => plan_moth(&run, &me, &mut rng, TICKS, me.moves()),
            _ => plan_scrapper(&run, &me, &mut rng, TICKS, me.moves()),
        };
        run.intents.insert(id, plan);
    }
    run.intents
}

/// With telegraphs off, minds are not committed.
///
/// At the start of each tick an NPC looks again and plans the rest of its
/// round afresh, with whatever steps it has left. Returns the replacement
/// for ticks
/// `tick..TICKS`.
#[must_use]
pub fn replan(
    run: &Run,
    me: &Token,
    tick: u8,
    moves_left: u8,
    act_left: bool,
) -> Vec<Step<Action>> {
    let mut rng = run
        .rng
        .fork(u64::from(run.round) << 32 | u64::from(me.id) | u64::from(tick) << 24);
    let ticks = TICKS - tick;
    let plan = match me.kind {
        Kind::Moth => plan_moth(run, me, &mut rng, ticks, moves_left),
        Kind::Scrapper => plan_scrapper(run, me, &mut rng, ticks, moves_left),
        _ => return vec![],
    };
    let mut steps: Vec<Step<Action>> = plan.steps;
    if !act_left {
        for s in &mut steps {
            if matches!(s, Step::Act(_)) {
                *s = Step::Wait;
            }
        }
    }
    steps
}
