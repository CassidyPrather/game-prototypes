//! Plans: what a token will do this turn, tick by tick.
//!
//! A turn is a short row of ticks. Each token's plan puts one [`Step`] in
//! each tick — a move, an action or a wait — within a [`Budget`]. Plans are
//! written down before anything happens and then played out together, and
//! within each tick the [`Phase`]s run in a fixed [`PhaseOrder`].

use crate::hex::{Dir, Hex};

/// One tick of a plan. `A` is whatever a game's actions are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step<A> {
    Wait,
    Move(Dir),
    Act(A),
}

/// How much fits in one turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    pub ticks: u8,
    pub moves: u8,
    pub acts: u8,
}

/// A token's steps for one turn, tick by tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan<A> {
    pub steps: Vec<Step<A>>,
}

impl<A> Default for Plan<A> {
    fn default() -> Self {
        Self { steps: Vec::new() }
    }
}

impl<A> Plan<A> {
    /// The step planned for tick `tick` (0-based); a short plan waits.
    #[must_use]
    pub fn at(&self, tick: u8) -> Option<&Step<A>> {
        self.steps.get(usize::from(tick))
    }

    /// How many moves it spends.
    #[must_use]
    pub fn moves(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| matches!(s, Step::Move(_)))
            .count()
    }

    /// How many actions it spends.
    #[must_use]
    pub fn acts(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| matches!(s, Step::Act(_)))
            .count()
    }

    /// Whether it fits the budget.
    #[must_use]
    pub fn fits(&self, budget: Budget) -> bool {
        self.steps.len() <= usize::from(budget.ticks)
            && self.moves() <= usize::from(budget.moves)
            && self.acts() <= usize::from(budget.acts)
    }

    /// Where the token would stand after each tick if nothing got in the
    /// way, starting from `from`: one entry per step.
    #[must_use]
    pub fn trail(&self, from: Hex) -> Vec<Hex> {
        let mut at = from;
        self.steps
            .iter()
            .map(|s| {
                if let Step::Move(d) = s {
                    at = at.step(*d);
                }
                at
            })
            .collect()
    }

    /// Where the token would end up if nothing got in the way.
    #[must_use]
    pub fn end(&self, from: Hex) -> Hex {
        self.trail(from).last().copied().unwrap_or(from)
    }
}

/// Which tokens a phase runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Everyone at once.
    All,
    /// Tokens owned by a seat.
    Players,
    /// Everything else: NPCs and the world.
    Others,
}

/// What a phase runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhaseKind {
    Acts,
    Moves,
}

/// One slice of a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phase {
    pub kind: PhaseKind,
    pub side: Side,
}

/// The order a tick's phases run in. Within a phase everything happens at
/// once, against the same snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseOrder(pub &'static [Phase]);

impl PhaseOrder {
    /// Everyone acts, then everyone moves. Actions are quicker than feet,
    /// so a shove lands before its target can step away, and anyone who
    /// moves into the same cell as anyone else clashes, side regardless.
    pub const SIMULTANEOUS: Self = Self(&[
        Phase {
            kind: PhaseKind::Acts,
            side: Side::All,
        },
        Phase {
            kind: PhaseKind::Moves,
            side: Side::All,
        },
    ]);

    /// The order Cassidy's Lancer table uses ("Утопия" house rules): player
    /// actions, then NPC actions, then player moves, then NPC moves. Players
    /// have the initiative, so an NPC can be interrupted before it acts.
    pub const UTOPIA: Self = Self(&[
        Phase {
            kind: PhaseKind::Acts,
            side: Side::Players,
        },
        Phase {
            kind: PhaseKind::Acts,
            side: Side::Others,
        },
        Phase {
            kind: PhaseKind::Moves,
            side: Side::Players,
        },
        Phase {
            kind: PhaseKind::Moves,
            side: Side::Others,
        },
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_knows_its_cost_and_its_trail() {
        let plan: Plan<()> = Plan {
            steps: vec![
                Step::Move(Dir::E),
                Step::Act(()),
                Step::Move(Dir::E),
                Step::Wait,
            ],
        };
        assert_eq!(plan.moves(), 2);
        assert_eq!(plan.acts(), 1);
        let budget = Budget {
            ticks: 4,
            moves: 3,
            acts: 1,
        };
        assert!(plan.fits(budget));
        assert!(!plan.fits(Budget { acts: 0, ..budget }));
        assert_eq!(plan.end(Hex::ORIGIN), Hex::new(2, 0));
        assert_eq!(plan.trail(Hex::ORIGIN).len(), 4);
    }
}
