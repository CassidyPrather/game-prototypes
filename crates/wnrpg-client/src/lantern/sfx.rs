//! What each beat sounds like, and how loud. The sounds themselves are
//! baked by `wnrpg-sfx`; this only chooses between them.

use wnrpg_lantern::action::Action;
use wnrpg_lantern::event::{Beat, Bump};
use wnrpg_lantern::token::{Kind, Mood, TokenId};

/// Every sound the pilot plays, by file name.
pub const NAMES: &[&str] = &[
    "hover",
    "select",
    "act",
    "undo",
    "deny",
    "go",
    "rotate",
    "open",
    "close",
    "lesson",
    "tick",
    "downbeat",
    "step",
    "flutter",
    "tram",
    "tram-bell",
    "bump",
    "clash",
    "push",
    "hurt",
    "down",
    "moth-gone",
    "scrapper-gone",
    "stagger",
    "fizzle",
    "lit",
    "dimmed",
    "ignite",
    "burnout",
    "grew",
    "cleared",
    "lift",
    "drop",
    "home",
    "give",
    "stash",
    "grab",
    "woke",
    "rallied",
    "switch",
    "whistle",
    "watch",
    "moth-arrive",
    "scrapper-arrive",
    "friendly",
    "hostile",
    "heard",
    "mark",
    "storm",
    "round-end",
    "dawn",
    "night",
    "plot-1",
    "plot-2",
    "plot-3",
    "plot-4",
];

/// The sound for a beat, if it has one.
#[must_use]
pub fn for_beat(b: &Beat, kind: impl Fn(TokenId) -> Option<Kind>) -> Option<(&'static str, f32)> {
    Some(match b {
        Beat::Tick(0) => ("downbeat", 0.6),
        Beat::Tick(_) => ("tick", 0.5),
        Beat::Moved { id, .. } => match kind(*id) {
            Some(Kind::Tram) => ("tram", 0.55),
            Some(Kind::Moth) => ("flutter", 0.35),
            _ => ("step", 0.45),
        },
        Beat::Bumped { why, .. } => match why {
            Bump::Clash | Bump::Swap => ("clash", 0.8),
            _ => ("bump", 0.6),
        },
        Beat::Rammed { .. } => ("hurt", 0.8),
        Beat::Halted { .. } => ("bump", 0.6),
        Beat::Honk { .. } => ("tram-bell", 0.7),
        Beat::Pushed { .. } => ("push", 0.7),
        Beat::Hurt { .. } => ("hurt", 0.7),
        Beat::Down { .. } => ("down", 0.8),
        Beat::Gone { kind, .. } => match kind {
            Kind::Moth => ("moth-gone", 0.6),
            _ => ("scrapper-gone", 0.6),
        },
        Beat::Staggered { .. } => ("stagger", 0.7),
        Beat::Engaged { .. } => ("hostile", 0.4),
        Beat::Fizzled { .. } => ("fizzle", 0.6),
        Beat::Acted {
            action: Action::Watch,
            ..
        } => ("watch", 0.5),
        Beat::Acted { .. }
        | Beat::Turned {
            mood: Mood::Wary, ..
        } => return None,
        Beat::Lit { .. } => ("lit", 0.75),
        Beat::Dimmed { .. } => ("dimmed", 0.5),
        Beat::Ignited { .. } => ("ignite", 0.6),
        Beat::BurntOut { .. } => ("burnout", 0.45),
        Beat::Grew { .. } => ("grew", 0.5),
        Beat::Cleared { .. } => ("cleared", 0.6),
        Beat::Lifted { .. } => ("lift", 0.6),
        Beat::Dropped { home: true, .. } => ("home", 0.75),
        Beat::Dropped { .. } => ("drop", 0.6),
        Beat::Given { .. } => ("give", 0.7),
        Beat::Stashed { .. } => ("stash", 0.5),
        Beat::Grabbed { .. } => ("grab", 0.6),
        Beat::Woke { .. } => ("woke", 0.7),
        Beat::Rallied { .. } => ("rallied", 0.7),
        Beat::Switched { .. } => ("switch", 0.7),
        Beat::Whistled { .. } => ("whistle", 0.6),
        Beat::WatchSprung { .. } => ("watch", 0.7),
        Beat::Arrived {
            kind: Kind::Moth, ..
        } => ("moth-arrive", 0.5),
        Beat::Arrived { .. } => ("scrapper-arrive", 0.6),
        Beat::Turned {
            mood: Mood::Friendly,
            ..
        } => ("friendly", 0.7),
        Beat::Turned {
            mood: Mood::Hostile,
            ..
        } => ("hostile", 0.7),
        Beat::Heard { .. } => ("heard", 0.6),
        Beat::Mark { .. } => ("mark", 0.8),
        Beat::Storm { .. } => ("storm", 0.45),
        Beat::RoundEnd { .. } => ("round-end", 0.5),
    })
}
