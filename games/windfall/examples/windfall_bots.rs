//! How hard each of Windfall's gardens is, and whether each rule is felt.
//! See `crates/bots`; `./scripts/bots.sh windfall` runs it.

use std::process::ExitCode;

use bots::{Known, Puzzle, Rng, puzzle};
use windfall::garden::{Cell, Fate, Kit, Level, Loss, Plan, Run};
use windfall::levels::LEVELS;

struct Gardens {
    levels: Vec<Level>,
    /// Whether a leaf has to land in a basket of its own colour.
    colours: bool,
}

impl Puzzle for Gardens {
    type Plan = Plan;
    const RULES: &'static [&'static str] = &["colours", "flip vanes", "stones", "standing vanes"];
    const LESSONS: usize = 3;
    const KNOWN: &'static [Known] = &[
        ("level 4 is easy", "Teaches stones."),
        ("level 5 is easy", "Not fixed."),
        ("level 6 is easy", "Teaches the flip vane."),
        (
            "standing vanes",
            "Only garden 10 has them, and they make it a little easier.",
        ),
    ];

    fn without(&self, rule: &str) -> Self {
        let mut levels = self.levels.clone();
        for level in &mut levels {
            match rule {
                "flip vanes" => level.kit = Kit::Vanes,
                "stones" => level.stones = &[],
                "standing vanes" => level.fixed = &[],
                _ => {}
            }
        }
        Self {
            levels,
            colours: rule != "colours",
        }
    }

    fn levels(&self) -> usize {
        self.levels.len()
    }

    fn blank(&self, level: usize) -> Plan {
        Plan::empty(&self.levels[level])
    }

    /// Put any piece, or none, in any open cell.
    fn nudge(&self, level: usize, plan: &mut Plan, rng: &mut Rng) {
        let level = &self.levels[level];
        let open: Vec<Cell> = (0..level.height)
            .flat_map(|y| (0..level.width).map(move |x| Cell::new(x, y)))
            .filter(|&at| level.open(at))
            .collect();
        let at = open[rng.usize(..open.len())];
        let kit: Vec<_> = level.kit.pieces().collect();
        let piece = rng.usize(..=kit.len());
        plan.set(level, at, kit.get(piece).copied());
    }

    /// Nearer is more leaves home.
    fn judge(&self, level: usize, plan: &Plan) -> (bool, u32) {
        let mut run = Run::new(&self.levels[level], plan);
        run.finish();
        let home = |fate| match fate {
            Fate::Home(_) => true,
            Fate::Lost(Loss::WrongBasket, _) => !self.colours,
            _ => false,
        };
        let count = run.leaves().iter().filter(|l| home(l.fate)).count();
        (
            count == run.leaves().len(),
            u32::try_from(count).unwrap_or(u32::MAX),
        )
    }
}

fn main() -> ExitCode {
    puzzle(&Gardens {
        levels: LEVELS.to_vec(),
        colours: true,
    })
}
