//! How hard each of Small Hours' nights is, and whether each rule is felt.
//! See `crates/bots`; `./scripts/bots.sh small-hours` runs it.

use std::process::ExitCode;

use bots::{Known, Puzzle, Rng, puzzle};
use small_hours::night::{Ground, MAX_KEEPERS, Step, World};
use small_hours::nights::NIGHTS;

struct Night {
    ground: Ground,
    hours: u8,
    embers: u8,
    /// How many keepers the player is given: the night's par.
    keepers: usize,
}

struct Nights {
    all: Vec<Night>,
    /// Whether shades go for a keeper who is nearer than the hearth.
    lure: bool,
    /// Whether a shade's touch puts a lantern out.
    touch: bool,
}

impl Nights {
    fn new(trees: bool) -> Self {
        let nights = NIGHTS.iter().map(|level| {
            let rows: Vec<String> = level
                .rows
                .iter()
                .map(|row| {
                    if trees {
                        (*row).to_string()
                    } else {
                        row.replace('#', ".")
                    }
                })
                .collect();
            let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
            Night {
                ground: Ground::parse(&rows),
                hours: level.hours,
                embers: level.embers,
                keepers: usize::from(level.par),
            }
        });
        Self {
            all: nights.collect(),
            lure: true,
            touch: true,
        }
    }

    /// The moment the night ends, at dawn or when the hearth goes out.
    fn play(&self, night: usize, tapes: &[Vec<Step>]) -> World {
        let night = &self.all[night];
        let mut world = World {
            hour: 0,
            embers: night.embers,
            ..World::dusk(&night.ground, &NIGHTS[0], tapes.len())
        };
        let mut cues = Vec::new();
        while world.hour < night.hours && world.lit() {
            for keeper in &mut world.keepers {
                keeper.lit = self.lure && (keeper.lit || !self.touch);
            }
            let hour = usize::from(world.hour);
            let steps: Vec<Step> = tapes.iter().map(|tape| tape[hour]).collect();
            world.advance(&night.ground, &steps, &mut cues);
        }
        world
    }

    fn waiting(&self, night: usize, keepers: usize) -> Vec<Vec<Step>> {
        vec![vec![Step::Wait; usize::from(self.all[night].hours)]; keepers]
    }
}

impl Puzzle for Nights {
    type Plan = Vec<Vec<Step>>;
    const RULES: &'static [&'static str] = &["again", "lure", "touch", "trees", "embers"];
    const LESSONS: usize = 2;
    const KNOWN: &'static [Known] = &[
        (
            "again: what the game is about",
            "Nights 3 to 6 need one keeper. Not fixed.",
        ),
        ("level 3 wins itself", "Enter, four times. Not fixed."),
        ("level 3 is easy", "Not fixed."),
        ("level 4 is easy", "Not fixed."),
        ("level 5 is easy", "Not fixed."),
        ("level 6 is easy", "Not fixed."),
    ];

    fn without(&self, rule: &str) -> Self {
        let mut off = Self::new(rule != "trees");
        off.lure = rule != "lure";
        off.touch = rule != "touch";
        for night in &mut off.all {
            match rule {
                "embers" => night.embers = 1,
                "again" => night.keepers = 1,
                _ => {}
            }
        }
        off
    }

    fn levels(&self) -> usize {
        self.all.len()
    }

    fn blank(&self, night: usize) -> Self::Plan {
        self.waiting(night, self.all[night].keepers)
    }

    /// Change one hour of one keeper.
    fn nudge(&self, _: usize, tapes: &mut Self::Plan, rng: &mut Rng) {
        let keeper = rng.usize(..tapes.len());
        let hour = rng.usize(..tapes[keeper].len());
        tapes[keeper][hour] = Step::ALL[rng.usize(..Step::ALL.len())];
    }

    /// Nearer is a hearth that lasts longer, then one with more embers.
    fn judge(&self, night: usize, tapes: &Self::Plan) -> (bool, u32) {
        let end = self.play(night, tapes);
        (end.lit(), u32::from(end.hour) * 10 + u32::from(end.embers))
    }

    /// Losing wakes another keeper, so a player who only sleeps through to
    /// dawn ends up with all four.
    fn idle(&self, night: usize) -> bool {
        (1..=MAX_KEEPERS).any(|k| self.judge(night, &self.waiting(night, k)).0)
    }
}

fn main() -> ExitCode {
    puzzle(&Nights::new(true))
}
