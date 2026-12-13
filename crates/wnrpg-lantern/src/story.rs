//! What the night is *for*: whatever you have been doing, done better.
//!
//! There is no objective handed out at the start. The crew can keep
//! lanterns lit, haul salvage home, make friends of the scrappers, or burn
//! back the briar, and the ledger watches which of those the player keeps
//! choosing. That **leaning** decides which aspiration is posted, and every
//! aspiration met is a mark and a higher post in the same line: the
//! goalposts move, toward the player and away from them.
//!
//! The night also pushes back on what the player cares about: the line
//! they lean toward makes its own opposition stronger (see
//! [`Ledger::focus`] and `Run`'s spawning). Progress in every line counts
//! all the time; leaning only decides what is shown and what resists.

/// One kind of good night.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Line {
    /// Lanterns lit at the end of a round.
    Keeper,
    /// Crates set down on the depot.
    Hauler,
    /// Crates given to scrappers.
    Friend,
    /// Briar burnt or cleared by the crew's doing.
    Warden,
}

impl Line {
    pub const ALL: [Self; 4] = [Self::Keeper, Self::Hauler, Self::Friend, Self::Warden];

    /// The targets of each tier, in order. Keeper's is a count at a round's
    /// end; the rest are running totals.
    #[must_use]
    pub const fn tiers(self) -> [u16; 4] {
        match self {
            Self::Keeper => [2, 3, 4, 5],
            Self::Hauler => [1, 3, 5, 7],
            Self::Friend => [1, 2, 4, 6],
            Self::Warden => [3, 6, 10, 15],
        }
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Keeper => "Keeper",
            Self::Hauler => "Hauler",
            Self::Friend => "Friend",
            Self::Warden => "Warden",
        }
    }

    /// The line in a word or two, for the posted card.
    #[must_use]
    pub const fn short(self) -> &'static str {
        match self {
            Self::Keeper => "Lanterns lit",
            Self::Hauler => "Crates home",
            Self::Friend => "Crates given",
            Self::Warden => "Briar cleared",
        }
    }

    /// What to do, for somebody who has not started doing it.
    #[must_use]
    pub const fn calling(self) -> &'static str {
        match self {
            Self::Keeper => "Keep lanterns lit",
            Self::Hauler => "Haul crates home",
            Self::Friend => "Give crates away",
            Self::Warden => "Beat back the briar",
        }
    }

    /// The aspiration for a target, as a sentence.
    #[must_use]
    pub fn aspiration(self, target: u16) -> String {
        match self {
            Self::Keeper => format!("Have {target} lanterns burning as a round ends"),
            Self::Hauler => format!("Bring {target} crates home to the depot"),
            Self::Friend => format!("Give {target} crates to the scrappers"),
            Self::Warden => format!("Rid the line of {target} briar"),
        }
    }
}

/// A mark: an aspiration met.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub line: Line,
    pub tier: u8,
    pub round: u8,
}

/// The night's accounts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    /// Recent effort per line, decaying by half each round.
    pub leaning: [u16; 4],
    /// Effort this round, folded into `leaning` when it ends.
    pub fresh: [u16; 4],
    /// Running totals (Keeper's is the latest end-of-round count).
    pub progress: [u16; 4],
    /// The next tier per line.
    pub tier: [u8; 4],
    pub marks: Vec<Mark>,
    /// The line shown, once the player has leaned at all.
    pub focus: Option<Line>,
}

impl Ledger {
    /// Credit effort toward a line.
    pub const fn lean(&mut self, line: Line, amount: u16) {
        self.fresh[line.index()] += amount;
    }

    /// Add to a running total.
    pub const fn count(&mut self, line: Line, amount: u16) {
        self.progress[line.index()] += amount;
    }

    /// The posted target in a line, or `None` past the last tier.
    #[must_use]
    pub fn target(&self, line: Line) -> Option<u16> {
        line.tiers()
            .get(usize::from(self.tier[line.index()]))
            .copied()
    }

    /// What is posted now: the focus line and its next target.
    #[must_use]
    pub fn posted(&self) -> Option<(Line, u16)> {
        let line = self.focus?;
        Some((line, self.target(line)?))
    }

    /// End a round: count lit lanterns, award marks, settle the leaning.
    /// Returns the marks earned.
    pub fn close_round(&mut self, round: u8, lit: u16) -> Vec<Mark> {
        self.progress[Line::Keeper.index()] = lit;
        let mut earned = Vec::new();
        for line in Line::ALL {
            while let Some(target) = self.target(line) {
                if self.progress[line.index()] < target {
                    break;
                }
                let mark = Mark {
                    line,
                    tier: self.tier[line.index()],
                    round,
                };
                self.tier[line.index()] += 1;
                self.marks.push(mark);
                earned.push(mark);
                // Meeting an aspiration is itself a lean.
                self.fresh[line.index()] += 2;
            }
        }
        for i in 0..4 {
            self.leaning[i] = self.leaning[i] / 2 + self.fresh[i];
            self.fresh[i] = 0;
        }
        let best = Line::ALL
            .into_iter()
            .max_by_key(|l| (self.leaning[l.index()], self.focus == Some(*l)))
            .filter(|l| self.leaning[l.index()] > 0);
        // Keep the current focus unless another line has clearly overtaken.
        if let (Some(now), Some(best)) = (self.focus, best) {
            if self.leaning[best.index()] > self.leaning[now.index()] + 1 {
                self.focus = Some(best);
            }
        } else if best.is_some() {
            self.focus = best;
        }
        earned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_posted_aspiration_follows_what_you_do_and_climbs() {
        let mut ledger = Ledger::default();
        assert_eq!(ledger.posted(), None);
        ledger.lean(Line::Hauler, 2);
        ledger.count(Line::Hauler, 1);
        let marks = ledger.close_round(1, 0);
        assert_eq!(marks.len(), 1);
        assert_eq!(ledger.posted(), Some((Line::Hauler, 3)));

        // Two rounds of lighting lanterns move the focus over.
        ledger.lean(Line::Keeper, 6);
        ledger.close_round(2, 1);
        assert_eq!(ledger.focus, Some(Line::Keeper));
        let marks = ledger.close_round(3, 3);
        assert_eq!(marks.iter().map(|m| m.tier).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!(ledger.posted(), Some((Line::Keeper, 4)));
    }
}
