//! What the game says, and when.
//!
//! One line at a time, chosen from what is on the board right now: each rule
//! is said when it is first needed, and stays up for as long as it is still
//! what the player is looking at. The first night is told step by step. Each
//! night after it has a name and one fact about the shades or the keepers;
//! the last has only its name.

use crate::night::{MAX_KEEPERS, Target, Watch};
use crate::nights::NIGHTS;

/// What the keepers are called, after the colours `draw` gives them.
const NAMES: [&str; MAX_KEEPERS] = ["Blue", "Pink", "Green", "Violet"];
const COUNTS: [&str; MAX_KEEPERS + 1] = ["None", "One", "Two", "Three", "Four"];

/// Each night's name, and the fact it needs that the nights before did not.
const NIGHT_WORDS: [(&str, &str); NIGHTS.len()] = [
    ("Again", ""),
    (
        "Side to side",
        "There is nowhere to run, but a shade at your corner steps sideways before it closes in.",
    ),
    (
        "One lantern, many",
        "A crowd follows one lantern as readily as one shade does.",
    ),
    (
        "Walk on",
        "Your steps are remembered even after your lantern goes out.",
    ),
    (
        "Take it from me",
        "A shade turns to whichever light is nearest now. If two are as near, it picks the newest of you.",
    ),
    (
        "Let it sleep",
        "A shade never walks around a tree. With its light straight past one, it stays put.",
    ),
    ("Three", "Two of you will not be enough tonight."),
    ("Small hours", ""),
];

/// The night's name, as it is shown above everything else.
pub fn title(night: usize) -> String {
    format!("{}. {}", night + 1, NIGHT_WORDS[night].0)
}

/// What the player is in the middle of, as far as the words care.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Playing,
    /// A cold dawn, and whether it is the first one the player has seen.
    Cold {
        first: bool,
    },
    Rewinding,
    Kept,
}

/// The one thing worth saying now. Empty when there is nothing.
pub fn line(night: usize, watch: &Watch, moment: Moment, stepped: bool, touch: bool) -> String {
    let world = watch.world();
    let me = watch.keepers() - 1;
    let par = usize::from(watch.level().par);
    let last = night + 1 == NIGHTS.len();
    match moment {
        Moment::Kept if last => {
            return "Dawn, and the fire is lit. That was the last night.".into();
        }
        Moment::Kept => return "Dawn, and the fire is still lit.".into(),
        Moment::Rewinding => return "Back to dusk.".into(),
        Moment::Cold { first: true } => {
            return "The fire went out, so the night starts again. This time, who you just were walks beside you."
                .into();
        }
        Moment::Cold { .. } if watch.keepers() == MAX_KEEPERS => {
            return "The fire went out. The last of you tries again.".into();
        }
        Moment::Cold { .. } => return "The fire went out. Again, with one more of you.".into(),
        Moment::Playing => {}
    }
    if !world.lit() && night > 0 {
        // Later nights are planned from what this one shows, so say why the
        // shades are leaving the board.
        return "The fire is out, and shades that reach it are gone. Walk on: your steps are remembered."
            .into();
    }
    if !world.lit() {
        return "The fire is out, but dawn is still to come. Walk on: your steps are remembered."
            .into();
    }
    if !world.keepers[me].lit {
        return "Your lantern is out, and no shade sees you. Your steps are still remembered."
            .into();
    }
    if world.hour == 0 && watch.keepers() > par && !last {
        return format!(
            "{} of you can keep this night. Undo goes back into your last try, or go on with {}.",
            COUNTS[par],
            COUNTS[watch.keepers()].to_lowercase()
        );
    }
    if night > 0 {
        return NIGHT_WORDS[night].1.into();
    }
    let hunted = |target: fn(Target) -> bool| {
        world
            .intents(watch.ground())
            .iter()
            .flatten()
            .any(|intent| target(intent.target))
    };
    let fire = hunted(|t| t == Target::Hearth);
    match (me, world.hour) {
        (0, 0) if !stepped && touch => {
            "Keep the fire lit until dawn. Tap a square to step toward it.".into()
        }
        (0, 0) if !stepped => {
            "Keep the fire lit until dawn. Walk with the arrow keys, or click a square.".into()
        }
        (0, hour) if hour >= 3 && fire && hunted(|t| t != Target::Hearth) => {
            "One shade follows you. The other wants the fire, and you can't lead them both.".into()
        }
        (0, _) => {
            "Shades walk to the nearest light and put it out. Your lantern is a light too.".into()
        }
        (_, 0) => format!(
            "{} is you, walking the same steps as before. Now you are {}.",
            NAMES[me - 1],
            NAMES[me].to_lowercase()
        ),
        _ if fire && hunted(|t| t == Target::Keeper(0)) => {
            format!(
                "{} leads one shade. Lead the other away from the fire.",
                NAMES[0]
            )
        }
        _ if fire => "A shade wants the fire. Be nearer to it than the fire is.".into(),
        _ => "Nothing is after the fire now. Keep it that way until dawn.".into(),
    }
}

/// The three marks of a kept night, in order.
pub fn marks(par: u8) -> [String; 3] {
    let few = COUNTS[usize::from(par)].to_lowercase();
    [
        "fire lit".into(),
        format!("only {few} of you"),
        "no lantern lost".into(),
    ]
}
