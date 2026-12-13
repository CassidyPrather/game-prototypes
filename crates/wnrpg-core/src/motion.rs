//! Simultaneous movement, with rigid rules for when it goes wrong.
//!
//! Everyone who moves in a tick moves at once. The resolver starts by
//! assuming every step succeeds and then cancels steps until what is left
//! is consistent. The rules, in the order they are checked:
//!
//! 1. **Wall.** A step into a cell the mover cannot enter is cancelled.
//! 2. **Heavy.** A heavy mover (a tram, a boulder) is never stopped by an
//!    ordinary token. Whoever is in the cell it enters is *rammed* and left
//!    for the caller to knock aside; an ordinary mover stepping into the
//!    cell a heavy one is entering is cancelled. Two heavies entering one
//!    cell both stop. A heavy may be several cells long: its cars follow
//!    its front ([`Mover::tail`]), and only the cell its last car leaves
//!    comes free.
//! 3. **Clash.** Two or more movers stepping into the same cell all stop.
//!    Nobody wins a tie; that is the point of the rule.
//! 4. **Swap.** Two movers stepping into each other's cells both stop:
//!    tokens never pass through one another.
//! 5. **Occupied.** A step into a cell whose occupant is not itself
//!    leaving (or whose step was cancelled) is cancelled.
//!
//! Rules 3 to 5 are repeated until nothing changes, because one
//! cancellation can block the mover queued behind it. A ring of three or
//! more movers each stepping into the next one's cell is consistent and
//! succeeds, and so does a line of movers following a leader who gets away.
//!
//! Pushes are resolved with the same rules, one cell at a time, so being
//! shoved into a wall, into a stationary token, or into another pushed
//! token are all the same three cases a step can end in.

use std::collections::{BTreeMap, BTreeSet};

use crate::hex::{Dir, Hex};

/// A token's identity, as far as the resolver cares.
pub type Id = u32;

/// One token's step this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mover {
    pub id: Id,
    pub from: Hex,
    pub to: Hex,
    /// Never stopped by ordinary tokens; rams them instead.
    pub heavy: bool,
    /// A heavy mover's other cells, from its front back. Each is filled by
    /// the one ahead of it, and `from` by the first of them. Empty for
    /// anything one cell long.
    pub tail: Vec<Hex>,
}

impl Mover {
    /// The cells it still fills after a step that goes through, besides
    /// the one it enters.
    fn followed(&self) -> impl Iterator<Item = Hex> + '_ {
        std::iter::once(self.from)
            .chain(self.tail.iter().copied())
            .take(self.tail.len())
    }

    /// The cell that comes free when its step goes through.
    fn leaves(&self) -> Hex {
        self.tail.last().copied().unwrap_or(self.from)
    }
}

/// Why a step was cancelled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// The cell cannot be entered by this mover.
    Wall,
    /// Everyone stepping into the cell, including this mover.
    Clash(Vec<Id>),
    /// The mover it tried to trade places with.
    Swap(Id),
    /// Whoever is standing in the way.
    Occupied(Id),
    /// A heavy mover took the cell.
    Heavy(Id),
}

/// What happened to one step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Moved,
    Blocked(Blocked),
}

/// A heavy mover entering a cell somebody was in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ram {
    pub heavy: Id,
    pub victim: Id,
    pub at: Hex,
    /// The way the heavy one was going.
    pub dir: Option<Dir>,
}

/// Everything one tick of movement did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub outcomes: BTreeMap<Id, Outcome>,
    pub rams: Vec<Ram>,
}

impl Report {
    /// Whether this mover got where it was going.
    #[must_use]
    pub fn moved(&self, id: Id) -> bool {
        matches!(self.outcomes.get(&id), Some(Outcome::Moved))
    }
}

/// Resolve one tick of simultaneous steps.
///
/// `occupants` is every token on the map, movers included, by the cells it
/// fills at the start of the tick. `passable(id, cell)` says whether
/// that mover could enter that cell if it were empty.
#[must_use]
pub fn resolve_moves(
    movers: &[Mover],
    occupants: &BTreeMap<Hex, Id>,
    passable: impl Fn(Id, Hex) -> bool,
) -> Report {
    let mut report = Report::default();
    let mut active: BTreeMap<Id, Mover> = BTreeMap::new();

    for m in movers {
        if passable(m.id, m.to) {
            active.insert(m.id, m.clone());
        } else {
            report
                .outcomes
                .insert(m.id, Outcome::Blocked(Blocked::Wall));
        }
    }

    // Heavies first: they only answer to each other.
    let heavies: Vec<Mover> = active.values().filter(|m| m.heavy).cloned().collect();
    let mut heavy_cells: BTreeMap<Hex, Id> = BTreeMap::new();
    for h in &heavies {
        let rivals: Vec<Id> = heavies
            .iter()
            .filter(|o| o.to == h.to)
            .map(|o| o.id)
            .collect();
        if rivals.len() > 1 {
            active.remove(&h.id);
            report
                .outcomes
                .insert(h.id, Outcome::Blocked(Blocked::Clash(rivals)));
        } else {
            heavy_cells.insert(h.to, h.id);
        }
    }
    for (&cell, &heavy) in &heavy_cells {
        let from = active[&heavy].from;
        active.remove(&heavy);
        report.outcomes.insert(heavy, Outcome::Moved);
        if let Some(&victim) = occupants.get(&cell).filter(|&&v| v != heavy) {
            report.rams.push(Ram {
                heavy,
                victim,
                at: cell,
                dir: Dir::between(from, cell),
            });
            if active.remove(&victim).is_some() {
                report
                    .outcomes
                    .insert(victim, Outcome::Blocked(Blocked::Heavy(heavy)));
            }
        }
    }
    let rammed: BTreeSet<Id> = report.rams.iter().map(|r| r.victim).collect();
    let vacated: BTreeSet<Hex> = heavies
        .iter()
        .filter(|h| report.moved(h.id))
        .map(Mover::leaves)
        .collect();
    for h in heavies.iter().filter(|h| report.moved(h.id)) {
        heavy_cells.extend(h.followed().map(|cell| (cell, h.id)));
    }
    let stopped_heavies: BTreeMap<Hex, Id> = heavies
        .iter()
        .filter(|h| !report.moved(h.id))
        .flat_map(|h| {
            std::iter::once(h.from)
                .chain(h.tail.iter().copied())
                .map(|cell| (cell, h.id))
        })
        .collect();
    let ids: Vec<Id> = active.keys().copied().collect();
    for id in ids {
        let to = active[&id].to;
        if let Some(&heavy) = heavy_cells.get(&to) {
            active.remove(&id);
            report
                .outcomes
                .insert(id, Outcome::Blocked(Blocked::Heavy(heavy)));
        } else if let Some(&heavy) = stopped_heavies.get(&to) {
            active.remove(&id);
            report
                .outcomes
                .insert(id, Outcome::Blocked(Blocked::Occupied(heavy)));
        }
    }

    // Ordinary movers: cancel until consistent.
    loop {
        let mut cancel: BTreeMap<Id, Blocked> = BTreeMap::new();
        let mut by_target: BTreeMap<Hex, Vec<Id>> = BTreeMap::new();
        for m in active.values() {
            by_target.entry(m.to).or_default().push(m.id);
        }
        for ids in by_target.values().filter(|ids| ids.len() > 1) {
            for &id in ids {
                cancel.insert(id, Blocked::Clash(ids.clone()));
            }
        }
        for m in active.values() {
            if cancel.contains_key(&m.id) {
                continue;
            }
            match occupants.get(&m.to).copied() {
                Some(other) if other == m.id => {}
                Some(other) if rammed.contains(&other) => {
                    cancel.insert(m.id, Blocked::Occupied(other));
                }
                Some(other) => match active.get(&other) {
                    Some(o) if o.to == m.from => {
                        cancel.insert(m.id, Blocked::Swap(other));
                    }
                    Some(_) => {}
                    None if vacated.contains(&m.to) => {}
                    None => {
                        cancel.insert(m.id, Blocked::Occupied(other));
                    }
                },
                None => {}
            }
        }
        if cancel.is_empty() {
            break;
        }
        for (id, why) in cancel {
            active.remove(&id);
            report.outcomes.insert(id, Outcome::Blocked(why));
        }
    }
    for id in active.keys() {
        report.outcomes.insert(*id, Outcome::Moved);
    }
    report
}

/// A shove: move `id` up to `distance` cells along `dir`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Push {
    pub id: Id,
    pub dir: Dir,
    pub distance: u8,
}

/// Why a push ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushEnd {
    /// It went the whole distance.
    Free,
    /// Into something that cannot be entered.
    Wall(Hex),
    /// Into a token that did not give way.
    Token(Id),
    /// Into another pushed token, head on or into the same cell.
    Collided(Vec<Id>),
    /// Pushed two different ways at once, so it went nowhere.
    Pinched,
}

/// What one push did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushOutcome {
    pub id: Id,
    pub dir: Dir,
    /// The cells it entered, in order. Empty if it never moved.
    pub path: Vec<Hex>,
    pub end: PushEnd,
}

/// Resolve every push of one moment at once, a cell at a time.
///
/// `positions` is where every token on the map stands; `passable` as for
/// [`resolve_moves`]. Pushes on the same token in the same direction merge
/// (the longest wins); in different directions they cancel out and the
/// token is [`PushEnd::Pinched`].
#[must_use]
pub fn resolve_pushes(
    pushes: &[Push],
    positions: &BTreeMap<Id, Hex>,
    passable: impl Fn(Id, Hex) -> bool,
) -> Vec<PushOutcome> {
    let mut merged: BTreeMap<Id, Option<Push>> = BTreeMap::new();
    for p in pushes {
        if !positions.contains_key(&p.id) {
            continue;
        }
        let slot = merged.entry(p.id).or_insert(Some(*p));
        if let Some(prev) = slot {
            if prev.dir == p.dir {
                prev.distance = prev.distance.max(p.distance);
            } else {
                *slot = None;
            }
        }
    }

    let mut at = positions.clone();
    let mut out: BTreeMap<Id, PushOutcome> = BTreeMap::new();
    let mut moving: BTreeMap<Id, (Dir, u8)> = BTreeMap::new();
    for (&id, p) in &merged {
        match p {
            Some(p) if p.distance > 0 => {
                moving.insert(id, (p.dir, p.distance));
                out.insert(
                    id,
                    PushOutcome {
                        id,
                        dir: p.dir,
                        path: vec![],
                        end: PushEnd::Free,
                    },
                );
            }
            _ => {
                let dir = pushes.iter().find(|q| q.id == id).map_or(Dir::E, |q| q.dir);
                out.insert(
                    id,
                    PushOutcome {
                        id,
                        dir,
                        path: vec![],
                        end: if p.is_none() {
                            PushEnd::Pinched
                        } else {
                            PushEnd::Free
                        },
                    },
                );
            }
        }
    }

    while !moving.is_empty() {
        let occupants: BTreeMap<Hex, Id> = at.iter().map(|(&id, &h)| (h, id)).collect();
        let movers: Vec<Mover> = moving
            .iter()
            .map(|(&id, &(dir, _))| Mover {
                id,
                from: at[&id],
                to: at[&id].step(dir),
                heavy: false,
                tail: vec![],
            })
            .collect();
        let report = resolve_moves(&movers, &occupants, &passable);
        for m in &movers {
            let o = out.get_mut(&m.id).expect("every mover has an outcome");
            match &report.outcomes[&m.id] {
                Outcome::Moved => {
                    o.path.push(m.to);
                    at.insert(m.id, m.to);
                    let left = moving.get_mut(&m.id).expect("still moving");
                    left.1 -= 1;
                    if left.1 == 0 {
                        moving.remove(&m.id);
                    }
                }
                Outcome::Blocked(why) => {
                    o.end = match why {
                        Blocked::Wall => PushEnd::Wall(m.to),
                        Blocked::Clash(ids) => PushEnd::Collided(ids.clone()),
                        Blocked::Swap(other) => PushEnd::Collided(vec![m.id, *other]),
                        Blocked::Occupied(other) | Blocked::Heavy(other) => {
                            if moving.contains_key(other) {
                                PushEnd::Collided(vec![m.id, *other])
                            } else {
                                PushEnd::Token(*other)
                            }
                        }
                    };
                    moving.remove(&m.id);
                }
            }
        }
    }
    out.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn occ(list: &[(Id, Hex)]) -> BTreeMap<Hex, Id> {
        list.iter().map(|&(id, h)| (h, id)).collect()
    }

    fn mv(id: Id, from: Hex, dir: Dir) -> Mover {
        Mover {
            id,
            from,
            to: from.step(dir),
            heavy: false,
            tail: vec![],
        }
    }

    const A: Hex = Hex::new(0, 0);
    const B: Hex = Hex::new(1, 0);
    const C: Hex = Hex::new(2, 0);

    #[test]
    fn two_into_one_cell_both_stop() {
        let movers = [mv(1, A, Dir::E), mv(2, C, Dir::W)];
        let r = resolve_moves(&movers, &occ(&[(1, A), (2, C)]), |_, _| true);
        assert_eq!(r.outcomes[&1], Outcome::Blocked(Blocked::Clash(vec![1, 2])));
        assert_eq!(r.outcomes[&2], Outcome::Blocked(Blocked::Clash(vec![1, 2])));
    }

    #[test]
    fn trading_places_is_not_allowed() {
        let movers = [mv(1, A, Dir::E), mv(2, B, Dir::W)];
        let r = resolve_moves(&movers, &occ(&[(1, A), (2, B)]), |_, _| true);
        assert_eq!(r.outcomes[&1], Outcome::Blocked(Blocked::Swap(2)));
        assert_eq!(r.outcomes[&2], Outcome::Blocked(Blocked::Swap(1)));
    }

    #[test]
    fn a_line_follows_its_leader_and_a_blocked_leader_blocks_the_line() {
        let movers = [mv(1, A, Dir::E), mv(2, B, Dir::E)];
        let r = resolve_moves(&movers, &occ(&[(1, A), (2, B)]), |_, _| true);
        assert!(r.moved(1) && r.moved(2));

        let wall = C.step(Dir::E);
        let movers = [mv(1, A, Dir::E), mv(2, B, Dir::E), mv(3, C, Dir::E)];
        let r = resolve_moves(&movers, &occ(&[(1, A), (2, B), (3, C)]), |_, h| h != wall);
        assert_eq!(r.outcomes[&3], Outcome::Blocked(Blocked::Wall));
        assert_eq!(r.outcomes[&2], Outcome::Blocked(Blocked::Occupied(3)));
        assert_eq!(r.outcomes[&1], Outcome::Blocked(Blocked::Occupied(2)));
    }

    #[test]
    fn a_ring_of_three_turns() {
        // A, B and the cell south-east of A are mutual neighbours.
        let d = A.step(Dir::SE);
        let movers = [
            mv(1, A, Dir::E),
            mv(2, B, Dir::between(B, d).unwrap()),
            mv(3, d, Dir::between(d, A).unwrap()),
        ];
        let r = resolve_moves(&movers, &occ(&[(1, A), (2, B), (3, d)]), |_, _| true);
        assert!(r.moved(1) && r.moved(2) && r.moved(3));
    }

    #[test]
    fn heavies_ram_and_crowd_out_ordinary_movers() {
        let movers = [
            Mover {
                id: 9,
                from: A,
                to: B,
                heavy: true,
                tail: vec![],
            },
            mv(2, C, Dir::W),
        ];
        let r = resolve_moves(&movers, &occ(&[(9, A), (1, B), (2, C)]), |_, _| true);
        assert!(r.moved(9));
        assert_eq!(
            r.rams,
            vec![Ram {
                heavy: 9,
                victim: 1,
                at: B,
                dir: Some(Dir::E)
            }]
        );
        assert_eq!(r.outcomes[&2], Outcome::Blocked(Blocked::Heavy(9)));
    }

    #[test]
    fn a_long_heavy_frees_only_the_cell_its_last_car_leaves() {
        // Front on B with a car on A, rolling east.
        let train = Mover {
            id: 9,
            from: B,
            to: C,
            heavy: true,
            tail: vec![A],
        };
        let behind = A.step(Dir::W);
        let beside = A.step(Dir::SE);
        let occupied = occ(&[(9, B), (9, A), (1, behind), (2, beside)]);
        let r = resolve_moves(
            &[
                train,
                mv(1, behind, Dir::E),
                mv(2, beside, Dir::between(beside, B).unwrap()),
            ],
            &occupied,
            |_, _| true,
        );
        assert!(r.moved(9));
        assert!(r.moved(1), "one may follow the last car");
        assert_eq!(
            r.outcomes[&2],
            Outcome::Blocked(Blocked::Heavy(9)),
            "the car rolls into the cell the front left"
        );
        assert_eq!(r.rams, vec![]);
    }

    #[test]
    fn pushes_stop_at_walls_tokens_and_each_other() {
        let positions: BTreeMap<Id, Hex> = [(1, A), (2, C)].into_iter().collect();
        let wall = Hex::new(0, 3);
        let out = resolve_pushes(
            &[
                Push {
                    id: 1,
                    dir: Dir::E,
                    distance: 2,
                },
                Push {
                    id: 2,
                    dir: Dir::SE,
                    distance: 3,
                },
            ],
            &positions,
            |_, h| h != wall && h != C.step(Dir::SE).step(Dir::SE),
        );
        // Pushes move a cell at a time, together: 2 has left C by the time 1
        // reaches it, so 1 slides the whole way.
        let one = out.iter().find(|o| o.id == 1).unwrap();
        assert_eq!(one.path, vec![B, C]);
        assert_eq!(one.end, PushEnd::Free);
        let two = out.iter().find(|o| o.id == 2).unwrap();
        assert_eq!(two.path, vec![C.step(Dir::SE)]);
        assert!(matches!(two.end, PushEnd::Wall(_)));

        let head_on = resolve_pushes(
            &[
                Push {
                    id: 1,
                    dir: Dir::E,
                    distance: 1,
                },
                Push {
                    id: 2,
                    dir: Dir::W,
                    distance: 1,
                },
            ],
            &positions,
            |_, _| true,
        );
        assert!(
            head_on
                .iter()
                .all(|o| matches!(o.end, PushEnd::Collided(_)) && o.path.is_empty())
        );
    }

    #[test]
    fn opposed_pushes_pinch() {
        let positions: BTreeMap<Id, Hex> = BTreeMap::from([(1, B)]);
        let out = resolve_pushes(
            &[
                Push {
                    id: 1,
                    dir: Dir::E,
                    distance: 1,
                },
                Push {
                    id: 1,
                    dir: Dir::W,
                    distance: 1,
                },
            ],
            &positions,
            |_, _| true,
        );
        assert_eq!(out[0].end, PushEnd::Pinched);
    }
}
