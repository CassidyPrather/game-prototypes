//! The nights, in order. Nothing is rolled.
//!
//! The last night came first: it is the one worth playing the others for.
//! Counting every way of keeping it ([`super::ideas`]) says what it takes.
//! Nobody keeps it with one crowd to each keeper left out, nor with a first
//! telling that ends well; hardly anybody without stepping back and forth on
//! the spot, or without walking on after a lantern goes out; and one shade
//! has to be left asleep. The nights before it teach those one at a time, and
//! each of them is lost at least once before it can be kept.
//!
//! `par` is not a guess: the tests below search every night exhaustively and
//! fail if a night can be kept with fewer keepers than it says, or cannot be
//! kept with that many. They fail too if a night can be kept without the idea
//! it is there for.
//!
//! The maps were found with `examples/small_hours_forge.rs`, which rolls
//! thousands and keeps those that need an idea, and chosen by eye.

use super::night::Level;

/// Every night of the game.
pub const NIGHTS: [Level; 8] = [
    // One from each side. A shade follows you, and the other puts the fire
    // out: you cannot be in two places, until you are.
    Level {
        rows: &[".......", "s.....s", "...3...", "..1F2..", "...4..."],
        hours: 6,
        embers: 1,
        par: 2,
    },
    // No room to run. A shade a step behind and a step aside lines up before
    // it closes in, so stepping back and forth holds it where it is.
    Level {
        rows: &["s...s", ".....", "..3..", ".1F2.", "..4.s"],
        hours: 6,
        embers: 1,
        par: 2,
    },
    // Three from one side and one from the other. Splitting them evenly
    // fails; one of you has to take the crowd.
    Level {
        rows: &[
            "s......", "..1....", ".4F3...", "..2....", "s......", ".....s.", "s......",
        ],
        hours: 8,
        embers: 1,
        par: 2,
    },
    // Two on the first keeper's side. It will be caught between them. Walk
    // it on as if somebody had taken one away, then be that somebody.
    Level {
        rows: &[".......", "s.3....", ".1F4...", "..2....", "s......"],
        hours: 8,
        embers: 1,
        par: 2,
    },
    // Three from three sides. No sharing-out holds all night: one shade has
    // to change hands.
    Level {
        rows: &[
            "...s...", ".......", ".....s.", "..1....", ".3F2...", "..4....", ".s.....",
        ],
        hours: 8,
        embers: 1,
        par: 2,
    },
    // A shade asleep behind a tree, in the second keeper's row. Leaving
    // toward the south wakes it, and a third is one too many.
    Level {
        rows: &[".......", "...4..#", "..3F2#s", "s..1..s", "......."],
        hours: 7,
        embers: 1,
        par: 2,
    },
    // Four corners and three of you: two tellings in a row are lost on
    // purpose.
    Level {
        rows: &[
            "..s.s..", ".......", "...3...", "..1F2..", "...4...", ".......", ".s...s.",
        ],
        hours: 8,
        embers: 1,
        par: 3,
    },
    // Six, from everywhere, and a long night.
    Level {
        rows: &[
            ".s.s...", ".......", "s#.....", "#.2F1..", "..34.#s", ".......", ".s..s..",
        ],
        hours: 9,
        embers: 1,
        par: 3,
    },
];

#[cfg(test)]
mod tests {
    use super::super::ideas::{self, Board, Idea, possible};
    use super::super::night::{Ground, MAX_KEEPERS, Step, kept};
    use super::super::solve;
    use super::*;

    /// One way of keeping each night with exactly its par and every
    /// lantern lit: all three marks.
    /// A slash separates the keepers; see [`Step::letter`].
    const WAYS: [&str; NIGHTS.len()] = [
        "...WES/...EES",
        "...WES/.EWEWE",
        "..EEEWEE/ESENEENN",
        ".WEWEWES/..ENENNE",
        "...EEEEW/S.EEEWEW",
        "SWWEWEE/NE.....",
        ".SEWEENN/...ENNNE/NWWSWSSS",
        ".NEEWEWEW/.WSWEWENE/E.EWEWEWE",
    ];

    fn tapes(way: &str) -> Vec<Vec<Step>> {
        way.split('/')
            .map(|tape| {
                tape.chars()
                    .map(|c| Step::from_letter(c).expect("a step letter"))
                    .collect()
            })
            .collect()
    }

    #[test]
    fn every_night_is_well_formed() {
        for (i, level) in NIGHTS.iter().enumerate() {
            let ground = Ground::parse(level.rows);
            assert_eq!(ground.beds.len(), MAX_KEEPERS, "night {}", i + 1);
            assert!(!ground.shades.is_empty(), "night {} is empty", i + 1);
            assert!(level.embers >= 1 && level.embers <= 3, "night {}", i + 1);
            assert!(
                (5..=9).contains(&level.hours),
                "night {} is {} hours; nights are short",
                i + 1,
                level.hours
            );
            assert!(
                usize::from(level.par) < MAX_KEEPERS,
                "night {} leaves no bedroll spare",
                i + 1
            );
            assert!(ground.width <= 9 && ground.height <= 7, "night {}", i + 1);
        }
    }

    #[test]
    fn every_night_can_be_kept_at_par() {
        for (i, (level, way)) in NIGHTS.iter().zip(WAYS).enumerate() {
            let tapes = tapes(way);
            assert_eq!(tapes.len(), usize::from(level.par), "night {}", i + 1);
            assert!(kept(level, &tapes), "night {}'s way does not work", i + 1);
            let mut watch = super::super::night::Watch::new(*level);
            for (keeper, tape) in tapes.iter().enumerate() {
                if keeper > 0 {
                    // Earlier tellings need not go well; pad them to dawn.
                    while watch.phase() == super::super::night::Phase::Night {
                        watch.step(Step::Wait);
                    }
                    if !watch.again() {
                        break;
                    }
                }
                for &step in tape {
                    watch.step(step);
                }
            }
            while watch.phase() == super::super::night::Phase::Night {
                watch.step(Step::Wait);
            }
            assert_eq!(
                watch.phase(),
                super::super::night::Phase::Kept { marks: 3 },
                "night {} played one keeper at a time",
                i + 1
            );
        }
    }

    #[test]
    fn no_night_can_be_kept_under_par() {
        for (i, level) in NIGHTS.iter().enumerate() {
            let under = usize::from(level.par) - 1;
            if under > 0 {
                assert!(
                    solve::solve(level, under).is_none(),
                    "night {} can be kept with {under}",
                    i + 1
                );
            }
            assert!(
                solve::solve_as(level, usize::from(level.par), true).is_some(),
                "night {} cannot be kept at par without losing a lantern",
                i + 1
            );
        }
    }

    #[test]
    fn no_night_keeps_itself() {
        // Standing still loses, with every keeper there is: a player who
        // only sleeps through to dawn never keeps a night.
        for (i, level) in NIGHTS.iter().enumerate() {
            for keepers in 1..=MAX_KEEPERS {
                assert!(
                    !kept(level, &vec![Vec::new(); keepers]),
                    "night {} is kept by {keepers} doing nothing",
                    i + 1
                );
            }
        }
    }

    #[test]
    fn every_night_is_lost_at_least_once() {
        // Living it again beside yourself is what the game is about.
        for (i, level) in NIGHTS.iter().enumerate() {
            assert!(level.par >= 2, "night {} never rewinds", i + 1);
        }
    }

    #[test]
    fn the_first_telling_matters() {
        // Sleeping through the first and playing only the last is no way out.
        for (i, level) in NIGHTS.iter().enumerate() {
            let board = Board::of(level);
            let par = usize::from(level.par);
            assert!(!possible(&board, par, Idea::FirstIdle), "night {}", i + 1);
        }
    }

    #[test]
    fn no_night_is_kept_without_its_idea() {
        let ideas: [&[Idea]; NIGHTS.len()] = [
            &[],
            &[Idea::NoDance],
            &[Idea::NoCrowd],
            &[Idea::NoRescue, Idea::NoGhostWalk],
            &[Idea::NoHandover],
            &[Idea::Wake],
            // Its idea is a third keeper, which its par already proves.
            &[],
            // And what the last night turns out to need of all that.
            &[Idea::NoRescue, Idea::NoCrowd],
        ];
        for (i, (level, ideas)) in NIGHTS.iter().zip(ideas).enumerate() {
            let board = Board::of(level);
            for &idea in ideas {
                let ways = possible(&board, usize::from(level.par), idea);
                assert!(!ways, "night {} can be kept with {idea:?}", i + 1);
            }
        }
    }

    #[test]
    fn the_sixth_nights_tree_is_what_makes_it_possible() {
        let rows: Vec<String> = NIGHTS[5].rows.iter().map(|r| r.replace('#', ".")).collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let bare = Board::new(&rows, NIGHTS[5].hours, NIGHTS[5].embers);
        assert!(!possible(&bare, 2, Idea::Free));
    }

    #[test]
    fn the_first_night_forgives_and_the_last_does_not() {
        // Whatever the first telling was, a second can nearly always save it.
        let forgiven = ideas::open(
            &Board::of(&NIGHTS[0]),
            400,
            &mut fastrand::Rng::with_seed(1),
        );
        assert!(forgiven >= 90, "{forgiven}% of first tellings leave a way");
        let last = &NIGHTS[NIGHTS.len() - 1];
        let stumbling = solve::luck(last, usize::from(last.par), 2000, 1);
        assert!(
            stumbling < 0.01,
            "stumbling keeps the last night {stumbling}"
        );
    }
}
