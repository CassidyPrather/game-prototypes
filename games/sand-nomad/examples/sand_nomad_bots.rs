//! Whether Sand Nomad's choices change how a voyage ends. See `crates/bots`;
//! `./scripts/bots.sh sand-nomad` runs it.
//!
//! The basin is hand-made, so the only luck is the bot's own: a careful
//! voyage is the same every time. It doubles back badly, so it makes a bad
//! route look worse than it is: a better bot got home 4 times in 10.

use std::process::ExitCode;

use bots::{Known, Outcome, Player, Rng, Trial, trial};
use sand_nomad::journey::Phase;
use sand_nomad::journey::bots::{Bot, GOOD_ROUTE, Style};

/// Long enough for a careless player to double back for what they missed.
const GIVE_UP: u32 = 150;

#[derive(Default)]
struct Circuit {
    style: Style,
    any_route: bool,
}

impl Trial for Circuit {
    const GOAL: &'static str =
        "give to all ten waystones and come home (score: burden, low is good)";
    const RULES: &'static [&'static str] = &[
        "choice of route",
        "choice of packing",
        "choice of payment",
        "appraising",
        "growing heavier",
    ];
    const KNOWN: &'static [Known] = &[("choice of packing", "Not fixed.")];

    fn without(&self, rule: &str) -> Self {
        Self {
            any_route: rule == "choice of route",
            style: Style {
                packs_at_random: rule == "choice of packing",
                pays_at_random: rule == "choice of payment",
                buys_unseen: rule == "appraising",
                nothing_grows: rule == "growing heavier",
            },
        }
    }

    fn play(&self, who: Player, seed: u64) -> Outcome {
        if who == Player::Idle {
            // A ship that never casts off never comes home.
            return Outcome {
                goal: false,
                score: 0.0,
            };
        }
        let random = who == Player::Random;
        let style = if random {
            Style {
                packs_at_random: true,
                pays_at_random: true,
                buys_unseen: true,
                nothing_grows: false,
            }
        } else {
            self.style
        };
        let mut route = GOOD_ROUTE;
        if random || self.any_route {
            // Home stays last.
            let last = route.len() - 1;
            Rng::with_seed(seed).shuffle(&mut route[..last]);
        }
        let bot = Bot::with(style, seed).walk(&route).finish(GIVE_UP);
        Outcome {
            goal: bot.j.phase() == Phase::Home,
            score: f64::from(bot.j.burden()),
        }
    }
}

fn main() -> ExitCode {
    trial(&Circuit::default())
}
