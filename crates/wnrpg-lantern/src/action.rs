//! What a token can do with its one action a turn — offered by context.
//!
//! Nobody has a menu of everything. A crew member standing by a dark
//! lantern is offered *light*; beside briar, *burn* or *clear*; beside a
//! crate, *lift*; with a crate in hand and a scrapper in reach, *give*.
//! [`offered`] is the one place that decides, and the client, the brains
//! and the resolver all ask it, so what the player is shown is exactly
//! what the rules allow.

use wnrpg_core::{Dir, Hex};

use crate::map::{Board, Feature, LANTERN_FULL};
use crate::token::{Kind, Token};

/// How far a Surveyor's signal lamp reaches a switch.
pub const SIGNAL_RANGE: i32 = 3;
/// How far a whistle carries to a moth.
pub const WHISTLE_RANGE: i32 = 2;

/// One action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Action {
    /// Push a neighbour one cell.
    Shove(Dir),
    /// The Hauler's shove: two cells.
    Heave(Dir),
    /// Fill a lantern with flame.
    Light(Dir),
    /// Set briar alight. It spreads.
    Burn(Dir),
    /// Pull briar out by hand.
    Clear(Dir),
    /// Pick up a crate.
    Lift(Dir),
    /// Set a crate down; on the depot, it is home.
    Drop(Dir),
    /// Hand a crate to a scrapper.
    Give(Dir),
    /// Wake a sleeper, or get a downed friend back up.
    Rally(Dir),
    /// Throw the switch underfoot.
    Throw,
    /// Throw a switch from afar, by lamp signal.
    Signal(Hex),
    /// Send nearby moths fluttering off.
    Whistle,
    /// Wait for someone to come close, and shove them back when they do.
    /// Only when nobody's intentions are shown.
    Watch,
    /// A moth eats a lantern's light.
    Nibble(Dir),
    /// A scrapper hacks through briar.
    Cut(Dir),
    /// A scrapper takes a crate, from the ground or from someone's hands.
    Grab(Dir),
    /// A scrapper puts salvage away at camp.
    Stash(Dir),
}

impl Action {
    /// The cell it is aimed at, from where the actor stands.
    #[must_use]
    pub const fn target(self, from: Hex) -> Hex {
        match self {
            Self::Shove(d)
            | Self::Heave(d)
            | Self::Light(d)
            | Self::Burn(d)
            | Self::Clear(d)
            | Self::Lift(d)
            | Self::Drop(d)
            | Self::Give(d)
            | Self::Rally(d)
            | Self::Nibble(d)
            | Self::Cut(d)
            | Self::Grab(d)
            | Self::Stash(d) => from.step(d),
            Self::Signal(h) => h,
            Self::Throw | Self::Whistle | Self::Watch => from,
        }
    }

    /// Its name, for labels and the log.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shove(_) => "Shove",
            Self::Heave(_) => "Heave",
            Self::Light(_) => "Light",
            Self::Burn(_) => "Burn",
            Self::Clear(_) => "Clear",
            Self::Lift(_) => "Lift",
            Self::Drop(_) => "Set down",
            Self::Give(_) => "Give",
            Self::Rally(_) => "Rally",
            Self::Throw => "Throw switch",
            Self::Signal(_) => "Signal switch",
            Self::Whistle => "Whistle",
            Self::Watch => "Watch",
            Self::Nibble(_) => "Nibble",
            Self::Cut(_) => "Cut",
            Self::Grab(_) => "Grab",
            Self::Stash(_) => "Stash",
        }
    }

    /// One line on what it will do, for the hover card.
    #[must_use]
    pub const fn blurb(self) -> &'static str {
        match self {
            Self::Shove(_) => "Push them one cell. Into something, it hurts.",
            Self::Heave(_) => "Push them two cells.",
            Self::Light(_) => "Light the lantern. Light keeps briar back, and draws moths.",
            Self::Burn(_) => "Set the briar alight. Fire runs along briar each round.",
            Self::Clear(_) => "Pull out one briar by hand. Quiet, slow, safe.",
            Self::Lift(_) => "Pick up the crate. Carrying slows you by one.",
            Self::Drop(_) => "Set the crate down. On the depot, it counts as hauled.",
            Self::Give(_) => "Hand the crate over. Scrappers remember kindness.",
            Self::Rally(_) => "Wake them, or get them back on their feet.",
            Self::Throw => "Flip the switch: the tram takes the other branch.",
            Self::Signal(_) => "Flip that switch from here.",
            Self::Whistle => "Moths nearby are pushed off, and flee next round.",
            Self::Watch => "Shove back the first stranger to come close.",
            Self::Nibble(_) => "Eats one light from a lantern.",
            Self::Cut(_) => "Hacks out one briar.",
            Self::Grab(_) => "Takes a crate.",
            Self::Stash(_) => "Puts salvage away at camp.",
        }
    }

    /// How far its noise carries.
    #[must_use]
    pub const fn noise(self) -> i32 {
        match self {
            Self::Heave(_) => 2,
            Self::Whistle => 3,
            Self::Shove(_) | Self::Burn(_) | Self::Clear(_) | Self::Cut(_) | Self::Drop(_) => 1,
            _ => 0,
        }
    }
}

/// What the offer needs to know besides the board and the tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    /// Whether intentions are shown this game. Watching only makes sense
    /// when they are not.
    pub telegraphs: bool,
}

/// Every action `actor` could take standing at `at`, given what is
/// known of the board and the tokens on it. Ordered by target, then by how
/// likely it is to be what the player wants.
#[must_use]
pub fn offered(
    board: &Board,
    tokens: &[Token],
    actor: &Token,
    at: Hex,
    ctx: Context,
) -> Vec<Action> {
    let mut out = Vec::new();
    let other = |h: Hex| {
        tokens
            .iter()
            .find(|t| t.at == h && !t.gone && t.id != actor.id)
    };
    let kind = actor.kind;
    for d in Dir::ALL {
        let n = at.step(d);
        let cell = board.at(n);
        let there = other(n);
        match kind {
            Kind::Moth => {
                if cell.light() > 0 {
                    out.push(Action::Nibble(d));
                }
                continue;
            }
            Kind::Tram => continue,
            Kind::Scrapper => {
                if cell.is_briar() {
                    out.push(Action::Cut(d));
                }
                if !actor.carrying
                    && (matches!(cell.feature, Feature::Crate)
                        || there.is_some_and(|t| t.carrying && t.kind.is_crew()))
                {
                    out.push(Action::Grab(d));
                }
                if actor.carrying && matches!(cell.feature, Feature::Camp) && there.is_none() {
                    out.push(Action::Stash(d));
                }
                if there.is_some_and(|t| t.kind.is_crew() && !t.down) {
                    out.push(Action::Shove(d));
                }
                continue;
            }
            _ => {}
        }
        if let Some(t) = there {
            if t.kind.is_crew() && (t.asleep || t.down) {
                out.push(Action::Rally(d));
            }
            if t.kind == Kind::Scrapper && actor.carrying && !t.carrying {
                out.push(Action::Give(d));
            }
            if !t.kind.heavy() {
                out.push(if kind == Kind::Hauler {
                    Action::Heave(d)
                } else {
                    Action::Shove(d)
                });
            }
        }
        if kind == Kind::Lamplighter
            && matches!(cell.feature, Feature::Lantern { fuel } if fuel < LANTERN_FULL)
        {
            out.push(Action::Light(d));
        }
        if cell.is_briar() && !cell.fire {
            if kind == Kind::Lamplighter {
                out.push(Action::Burn(d));
            }
            if kind == Kind::Hauler {
                out.push(Action::Clear(d));
            }
        }
        if there.is_none() {
            if !actor.carrying && matches!(cell.feature, Feature::Crate) {
                out.push(Action::Lift(d));
            }
            if actor.carrying
                && matches!(cell.feature, Feature::None | Feature::Depot)
                && cell.walkable()
            {
                out.push(Action::Drop(d));
            }
        }
    }
    if matches!(kind, Kind::Moth | Kind::Scrapper | Kind::Tram) {
        return out;
    }
    if board.at(at).switch.is_some() {
        out.push(Action::Throw);
    }
    if kind == Kind::Surveyor {
        for (h, c) in board.iter() {
            if c.switch.is_some() && h != at && h.distance(at) <= SIGNAL_RANGE {
                out.push(Action::Signal(h));
            }
        }
        if tokens
            .iter()
            .any(|t| t.kind == Kind::Moth && !t.gone && t.at.distance(at) <= WHISTLE_RANGE)
        {
            out.push(Action::Whistle);
        }
    }
    if !ctx.telegraphs {
        out.push(Action::Watch);
    }
    out
}
