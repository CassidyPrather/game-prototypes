//! Does playing well matter, and does every rule earn its place?
//!
//! A game implements one of two traits in
//! `games/<slug>/examples/<slug>_bots.rs`, and `./scripts/bots.sh` runs them
//! all. [`Trial`] is for a game played through to a score: an idle, a random
//! and a careful player are compared, then the careful one plays again with
//! each rule switched off. [`Puzzle`] is for a game of levels: a player who
//! never thinks tinkers with each one until it is won, and the number of
//! tries is the difficulty.
//!
//! A rule is only as good as the bot that uses it. "Inert" means it did
//! nothing for *this* careful player: first ask whether the bot ever had a
//! reason to use it. Read which way a line moved, too. A choice that goes
//! better when left to chance is not a choice.
//!
//! What it finds wrong is a **flag**. A flag in the game's `known` list is
//! printed and forgiven; any other makes the run fail. Clean output means
//! only that these mistakes were not made. It never means the game is fun,
//! or that anyone would start it.

use std::process::ExitCode;

pub use fastrand::Rng;

/// Something to put right, and one the game already owns up to: the start of
/// the flag's text, and why it is still there.
pub type Known = (&'static str, &'static str);

/// Who is playing a [`Trial`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Player {
    /// Does nothing, or the laziest thing that might work: waits, hides in a
    /// corner, presses the same key.
    Idle,
    /// Does anything legal, at random.
    Random,
    /// Plays the way the game means to be played.
    Careful,
}

/// How one play went.
#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    /// Whether the player got what the game tells them to get.
    pub goal: bool,
    /// How well. Which direction is better does not matter.
    pub score: f64,
}

/// A game played through to a score.
pub trait Trial {
    /// What a player is told to do, in the game's own words.
    const GOAL: &'static str;
    /// Every rule and every choice the player is taught, by name. Leaving
    /// one out hides it from the check.
    const RULES: &'static [&'static str];
    /// Flags already owned up to.
    const KNOWN: &'static [Known] = &[];
    /// Plays per line. More of them narrow what "unclear" covers.
    const SEEDS: u64 = 200;

    /// The game with one of its [`RULES`](Self::RULES) switched off: the
    /// rule removed, or, for a choice, the choice made at random.
    #[must_use]
    fn without(&self, rule: &str) -> Self;
    fn play(&self, who: Player, seed: u64) -> Outcome;
}

/// A game of levels, each won by some plan.
pub trait Puzzle {
    type Plan: Clone;
    /// Every rule the player is taught, by name, the one the game is about
    /// first. Leaving one out hides it from the check.
    const RULES: &'static [&'static str];
    const KNOWN: &'static [Known] = &[];
    /// How many opening levels only teach, and so may be easy.
    const LESSONS: usize;

    /// The game with one of its [`RULES`](Self::RULES) switched off.
    #[must_use]
    fn without(&self, rule: &str) -> Self;
    fn levels(&self) -> usize;
    /// What the player starts a level with.
    fn blank(&self, level: usize) -> Self::Plan;
    /// Change one small thing about a plan at random.
    fn nudge(&self, level: usize, plan: &mut Self::Plan, rng: &mut Rng);
    /// Whether a plan wins, and if not how near it came (more is nearer).
    fn judge(&self, level: usize, plan: &Self::Plan) -> (bool, u32);
    /// Whether a player who only ever presses "next" wins.
    fn idle(&self, level: usize) -> bool {
        self.judge(level, &self.blank(level)).0
    }
}

/// A rule that moves the result by less than this is flagged, and so is a
/// goal that playing at random reaches nearly as often as playing well.
const MATTERS: f64 = 0.10;
/// Past the lessons, a level won in fewer tries than this is flagged. Chosen
/// from two games (Small Hours, Windfall), so treat it as provisional.
const TOO_EASY: u32 = 1_000;
/// Tries before the tinkerer gives up. A level already here cannot show that
/// a rule makes it harder still.
const CAP: u32 = 5_000;
const TINKERERS: u64 = 100;
/// Random plans tried per level, and how many changes make one.
const THROWS: u64 = 1_000;
const NUDGES: u32 = 30;
/// More teaching levels than this and the word has stopped meaning anything.
const MOST_LESSONS: usize = 3;

/// One line of the table: the same player on every seed.
struct Line(Vec<Outcome>);

/// The mean and twice its standard error.
fn mean(values: &[f64]) -> (f64, f64) {
    let n = values.len().max(1) as f64;
    let mean = values.iter().sum::<f64>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    (mean, 2.0 * (spread / n).sqrt())
}

fn line<T: Trial>(game: &T, who: Player) -> Line {
    Line((0..T::SEEDS).map(|seed| game.play(who, seed)).collect())
}

impl Line {
    /// The share of plays that got there.
    fn goal(&self) -> f64 {
        let got: Vec<f64> = self.0.iter().map(|o| f64::from(u8::from(o.goal))).collect();
        mean(&got).0
    }

    /// The mean score of those that did; the rest have none worth averaging.
    fn score(&self) -> f64 {
        let got: Vec<f64> = self.0.iter().filter(|o| o.goal).map(|o| o.score).collect();
        mean(&got).0
    }

    /// How far this moved from `base`, as a share, and how unsure that is.
    /// Whichever moved further: how often the goal is reached, or the score
    /// on the seeds where both reached it.
    fn moved(&self, base: &Self) -> (f64, f64) {
        let pairs = || self.0.iter().zip(&base.0);
        let goals: Vec<f64> = pairs()
            .map(|(a, b)| f64::from(u8::from(a.goal)) - f64::from(u8::from(b.goal)))
            .collect();
        let scores: Vec<f64> = pairs()
            .filter(|(a, b)| a.goal && b.goal)
            .map(|(a, b)| a.score - b.score)
            .collect();
        let goal = mean(&goals);
        let score = mean(&scores);
        let size = base.score().abs();
        if size > 0.0 && score.0.abs() / size > goal.0.abs() {
            (score.0.abs() / size, score.1 / size)
        } else {
            (goal.0.abs(), goal.1)
        }
    }

    fn show(&self) -> String {
        let goal = self.goal();
        let score = if goal > 0.0 {
            format!("{:>9.1}", self.score())
        } else {
            format!("{:>9}", "-")
        };
        format!("goal {:>4.0}%  score {score}", 100.0 * goal)
    }
}

/// Compare the three players, then switch each rule off in turn.
#[must_use]
pub fn trial<T: Trial>(game: &T) -> ExitCode {
    let mut flags = Vec::new();
    println!("goal: {}", T::GOAL);
    let idle = line(game, Player::Idle);
    let random = line(game, Player::Random);
    let careful = line(game, Player::Careful);
    println!("  {:<34}{}", "idle", idle.show());
    println!("  {:<34}{}", "random", random.show());
    println!("  {:<34}{}", "careful", careful.show());
    if careful.goal() < 0.5 {
        flags.push("careful player misses the goal: fix the bot before believing the rest".into());
    }
    if idle.goal() >= MATTERS {
        let often = 100.0 * idle.goal();
        flags.push(format!("idle reaches the goal ({often:.0}%)"));
    }
    if random.goal() >= careful.goal() * (1.0 - MATTERS) {
        flags.push("random reaches the goal as often as careful".into());
    }
    for &rule in T::RULES {
        let off = line(&game.without(rule), Player::Careful);
        let (moved, unsure) = off.moved(&careful);
        let verdict = if moved + unsure < MATTERS {
            flags.push(format!("{rule}: going without changes nothing much"));
            "INERT"
        } else if moved - unsure < MATTERS {
            "unclear"
        } else {
            ""
        };
        println!(
            "  {:<34}{}  moved {:>4.0}% (+-{:.0})  {verdict}",
            format!("careful, no {rule}"),
            off.show(),
            100.0 * moved,
            100.0 * unsure,
        );
    }
    verdict(&flags, T::KNOWN)
}

/// Change one thing at random, keep it if the result is no worse, until it
/// wins. Returns the tries it took, or [`CAP`].
fn tinker<P: Puzzle>(game: &P, level: usize, seed: u64) -> u32 {
    let mut rng = Rng::with_seed(seed);
    let mut plan = game.blank(level);
    let mut best = game.judge(level, &plan);
    let mut tries = 0;
    while !best.0 && tries < CAP {
        tries += 1;
        let mut next = plan.clone();
        game.nudge(level, &mut next, &mut rng);
        let judged = game.judge(level, &next);
        if judged.0 || judged.1 >= best.1 {
            plan = next;
            best = judged;
        }
    }
    tries
}

/// The median tries a level takes, and the share that never win.
fn difficulty<P: Puzzle>(game: &P, level: usize) -> (u32, f64) {
    let mut tries: Vec<u32> = (0..TINKERERS).map(|s| tinker(game, level, s)).collect();
    tries.sort_unstable();
    let never = tries.iter().filter(|&&t| t >= CAP).count();
    (tries[tries.len() / 2], never as f64 / tries.len() as f64)
}

/// Whether two difficulties differ by more than chance would explain.
fn differ(a: (u32, f64), b: (u32, f64)) -> bool {
    // A few tries either way is nothing on a level that takes five.
    let (x, y) = (f64::from(a.0) + 20.0, f64::from(b.0) + 20.0);
    x.max(y) / x.min(y) >= 1.5 || (a.1 - b.1).abs() >= 0.2
}

/// The share of plans thrown together at random that win.
fn thrown<P: Puzzle>(game: &P, level: usize) -> f64 {
    let wins = (0..THROWS)
        .filter(|&seed| {
            let mut rng = Rng::with_seed(seed);
            let mut plan = game.blank(level);
            for _ in 0..NUDGES {
                game.nudge(level, &mut plan, &mut rng);
            }
            game.judge(level, &plan).0
        })
        .count();
    wins as f64 / THROWS as f64
}

fn row(name: &str, cells: impl Iterator<Item = String>) {
    let cells: Vec<String> = cells.map(|c| format!("{c:>7}")).collect();
    println!("  {name:<20}{}", cells.concat());
}

/// Print a game's difficulty table, then again with each rule switched off.
#[must_use]
pub fn puzzle<P: Puzzle>(game: &P) -> ExitCode {
    let mut flags = Vec::new();
    let levels = game.levels();
    let base: Vec<_> = (0..levels).map(|l| difficulty(game, l)).collect();
    let tries = |d: &[(u32, f64)]| -> Vec<String> {
        d.iter()
            .map(|&(m, _)| {
                if m >= CAP {
                    format!("{CAP}+")
                } else {
                    m.to_string()
                }
            })
            .collect()
    };
    println!("median tries to win, of {TINKERERS} tinkerers; L marks a lesson");
    row(
        "level",
        (0..levels).map(|l| format!("{}{}", if l < P::LESSONS { "L" } else { "" }, l + 1)),
    );
    row(
        "idle",
        (0..levels).map(|l| if game.idle(l) { "wins" } else { "-" }.to_string()),
    );
    row(
        "random plan wins",
        (0..levels).map(|l| format!("{:.0}%", 100.0 * thrown(game, l))),
    );
    row("tinkerer's tries", tries(&base).into_iter());
    row(
        "tinkerer never wins",
        base.iter().map(|d| format!("{:.0}%", 100.0 * d.1)),
    );
    if P::LESSONS > MOST_LESSONS {
        flags.push(format!(
            "{} lessons: more than {MOST_LESSONS} is a slow start",
            P::LESSONS
        ));
    }
    for (l, d) in base.iter().enumerate().skip(P::LESSONS) {
        if game.idle(l) {
            flags.push(format!("level {} wins itself", l + 1));
        }
        if d.0 < TOO_EASY {
            flags.push(format!("level {} is easy ({} tries)", l + 1, d.0));
        }
    }
    for &rule in P::RULES {
        let without = game.without(rule);
        let off: Vec<_> = (0..levels).map(|l| difficulty(&without, l)).collect();
        row(&format!("  no {rule}"), tries(&off).into_iter());
        let felt = base.iter().zip(&off).filter(|(a, b)| differ(**a, **b));
        let felt = felt.count();
        println!("  {:<20}  felt on {felt} of {levels}", "");
        if felt == 0 {
            flags.push(format!("{rule}: no level is any different without it"));
        }
        // The game is about its first rule, so most levels should need it.
        let past = base.iter().zip(&off).skip(P::LESSONS);
        let past = past.filter(|(a, b)| differ(**a, **b)).count();
        let levels = levels.saturating_sub(P::LESSONS);
        if P::RULES.first() == Some(&rule) && past * 2 < levels {
            flags.push(format!(
                "{rule}: what the game is about, and felt on {past} of {levels} levels"
            ));
        }
    }
    verdict(&flags, P::KNOWN)
}

fn verdict(flags: &[String], known: &[Known]) -> ExitCode {
    let mut new = 0;
    for flag in flags {
        let owned = known.iter().find(|(start, _)| flag.starts_with(start));
        if let Some((_, why)) = owned {
            println!("  known: {flag}. {why}");
        } else {
            new += 1;
            println!("  FLAG: {flag}");
        }
    }
    for (start, _) in known {
        if !flags.iter().any(|f| f.starts_with(start)) {
            println!("  fixed: \"{start}\" no longer happens; take it off the known list");
        }
    }
    if flags.is_empty() {
        println!("  nothing flagged. Only a person can say whether it is any good.");
    }
    if new == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Guess a coin: one rule decides it, one is decoration.
    #[derive(Clone)]
    struct Coin {
        fair: bool,
    }

    impl Trial for Coin {
        const GOAL: &'static str = "call it";
        const RULES: &'static [&'static str] = &["calling", "hat"];

        fn without(&self, rule: &str) -> Self {
            Self {
                fair: rule == "calling",
            }
        }

        fn play(&self, who: Player, seed: u64) -> Outcome {
            let goal = match who {
                Player::Idle => false,
                Player::Careful if !self.fair => true,
                _ => Rng::with_seed(seed).bool(),
            };
            Outcome { goal, score: 1.0 }
        }
    }

    #[test]
    fn a_rule_that_does_nothing_moves_nothing() {
        let game = Coin { fair: false };
        let base = line(&game, Player::Careful);
        let moved = |rule| line(&game.without(rule), Player::Careful).moved(&base).0;
        assert!(moved("hat") < MATTERS);
        assert!(moved("calling") > MATTERS);
    }

    /// Set every light in a row; `n` lights is harder than `n - 1`.
    struct Lights;

    impl Puzzle for Lights {
        type Plan = Vec<bool>;
        const RULES: &'static [&'static str] = &[];
        const LESSONS: usize = 1;

        fn without(&self, _: &str) -> Self {
            Self
        }
        fn levels(&self) -> usize {
            3
        }
        fn blank(&self, level: usize) -> Vec<bool> {
            vec![false; level * 8]
        }
        fn nudge(&self, _: usize, plan: &mut Vec<bool>, rng: &mut Rng) {
            let i = rng.usize(..plan.len());
            plan[i] = rng.bool();
        }
        fn judge(&self, _: usize, plan: &Vec<bool>) -> (bool, u32) {
            let lit = plan.iter().filter(|&&on| on).count();
            (lit == plan.len(), u32::try_from(lit).unwrap_or(0))
        }
    }

    #[test]
    fn more_to_get_right_takes_more_tries() {
        let tries: Vec<u32> = (0..3).map(|l| difficulty(&Lights, l).0).collect();
        assert_eq!(tries[0], 0);
        assert!(Lights.idle(0) && !Lights.idle(1));
        assert!(tries[1] > 0 && tries[1] < tries[2], "{tries:?}");
    }

    #[test]
    fn only_a_flag_nobody_owned_up_to_fails() {
        let flags = ["level 4 is easy (3 tries)".to_string()];
        let known: [Known; 1] = [("level 4 is easy", "It teaches stones.")];
        assert_eq!(verdict(&flags, &known), ExitCode::SUCCESS);
        assert_eq!(verdict(&flags, &[]), ExitCode::FAILURE);
        assert_eq!(verdict(&[], &known), ExitCode::SUCCESS);
    }
}
