//! Whether a night on Lantern Line cares how it is played. See `crates/bots`;
//! `./scripts/bots.sh lantern-line` runs it.

use std::collections::BTreeMap;
use std::process::ExitCode;

use bots::{Known, Outcome, Player, Trial, trial};
use wnrpg_core::rng::Rng;
use wnrpg_lantern::bots::{careless, purposeful};
use wnrpg_lantern::map::Feature;
use wnrpg_lantern::run::{PLAYER, ROUNDS};
use wnrpg_lantern::token::Kind;
use wnrpg_lantern::{Orders, Run, Settings};

/// The night, with at most one rule switched off.
struct Night {
    off: Option<String>,
}

impl Night {
    /// Undo, before a round is planned, whatever the missing rule did in the
    /// last one.
    fn strip(&self, run: &mut Run) {
        let Some(off) = self.off.as_deref() else {
            return;
        };
        let banished = match off {
            "tram" => Some(Kind::Tram),
            "moths" => Some(Kind::Moth),
            "scrappers" => Some(Kind::Scrapper),
            _ => None,
        };
        for t in &mut run.tokens {
            if Some(t.kind) == banished {
                t.gone = true;
                run.intents.remove(&t.id);
            }
            if off == "getting hurt" && t.kind.is_crew() {
                t.hp = t.kind.max_hp();
                t.down = false;
            }
        }
        if off == "briar" {
            let cells: Vec<_> = run.board.iter().map(|(h, _)| h).collect();
            for h in cells {
                if let Some(cell) = run.board.get_mut(h)
                    && let Feature::Briar { crate_inside } = cell.feature
                {
                    cell.feature = if crate_inside {
                        Feature::Crate
                    } else {
                        Feature::None
                    };
                }
            }
        }
    }
}

impl Trial for Night {
    const GOAL: &'static str = "last until dawn (score: marks)";
    const RULES: &'static [&'static str] = &["tram", "moths", "scrappers", "briar", "getting hurt"];
    const KNOWN: &'static [Known] = &[
        ("idle reaches the goal", "Not fixed."),
        ("random reaches the goal", "Not fixed."),
        (
            "scrappers",
            "Perhaps the bot's fault: it never gives them anything.",
        ),
        ("getting hurt", "Not fixed."),
    ];

    fn without(&self, rule: &str) -> Self {
        Self {
            off: Some(rule.to_string()),
        }
    }

    fn play(&self, who: Player, seed: u64) -> Outcome {
        let mut run = Run::new(Settings {
            seed,
            ..Settings::default()
        });
        let mut rng = Rng::new(seed);
        while !run.finished {
            self.strip(&mut run);
            let view = run.view(PLAYER);
            let orders = match who {
                Player::Idle => Orders { plans: Vec::new() },
                Player::Random => careless(&view, &mut rng),
                Player::Careful => purposeful(&view),
            };
            run.play(&BTreeMap::from([(PLAYER, orders)]));
        }
        Outcome {
            goal: run.round > ROUNDS,
            score: run.ledger.marks.len() as f64,
        }
    }
}

fn main() -> ExitCode {
    trial(&Night { off: None })
}
