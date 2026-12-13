//! What a click on a cell can mean for whoever is selected.
//!
//! One rule, so that nobody has to guess: **a click does the thing only if
//! there is just one thing it could be.** If there are more, it opens a
//! menu that names them. Walking is what a click on open ground always
//! means, so nothing else may claim open ground: setting a crate down,
//! which could be done on any free cell around, is one entry on the
//! carrier's own menu and asks for a direction afterwards.
//!
//! The selected crew member's own cell is the menu for staying put: what
//! can be done from here, looking out into the dark, or just waiting.

use wnrpg_core::Hex;
use wnrpg_lantern::action::Action;
use wnrpg_lantern::map::Feature;
use wnrpg_lantern::run::View;
use wnrpg_lantern::token::TokenId;

use super::draft::Draft;

/// One entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Act(Action),
    /// Set the crate down, on a cell picked next.
    SetDown,
    /// Walk there, where that is not the only thing a click could mean.
    Walk,
    /// Stand still for a tick.
    Wait,
    /// Could be done, had this round's action not been spent.
    Spent(Action),
}

impl Choice {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Act(a) | Self::Spent(a) => a.name(),
            Self::SetDown => "Set down...",
            Self::Walk => "Walk here",
            Self::Wait => "Wait a tick",
        }
    }

    /// Whether picking it does anything.
    #[must_use]
    pub const fn live(self) -> bool {
        !matches!(self, Self::Spent(_))
    }
}

/// Whether an action is a crate going onto open ground, rather than
/// anywhere in particular.
fn on_open_ground(view: &View, end: Hex, a: Action) -> bool {
    matches!(a, Action::Drop(_)) && view.board.at(a.target(end)).feature != Feature::Depot
}

/// The cells a crate could be set down on, and how.
#[must_use]
pub fn set_down(draft: &Draft, view: &View, id: TokenId) -> Vec<(Hex, Action)> {
    let end = draft.end(view, id);
    draft
        .offered(view, id)
        .into_iter()
        .filter(|a| on_open_ground(view, end, *a))
        .map(|a| (a.target(end), a))
        .collect()
}

/// Everything a click on `h` could mean, the likeliest first. Empty where
/// it can only mean walking there (or nothing).
#[must_use]
pub fn at(draft: &Draft, view: &View, id: TokenId, h: Hex) -> Vec<Choice> {
    let end = draft.end(view, id);
    let here = |a: &Action| a.target(end) == h;
    let mut out: Vec<Choice> = draft
        .offered(view, id)
        .into_iter()
        .filter(|a| here(a) && !on_open_ground(view, end, *a))
        .map(Choice::Act)
        .collect();
    let spent = draft
        .spent(view, id)
        .into_iter()
        .filter(|a| here(a) && !a.is_free())
        .map(Choice::Spent);
    if h == end {
        if !set_down(draft, view, id).is_empty() {
            out.insert(0, Choice::SetDown);
        }
        if draft.ticks_left(id) > 0 && Draft::up(view, id) {
            out.push(Choice::Wait);
        }
        out.extend(spent);
        return out;
    }
    let walkable = draft.reachable(view, id).contains(&h);
    if out.is_empty() && !walkable {
        out.extend(spent);
    } else if !out.is_empty() && walkable {
        out.push(Choice::Walk);
    }
    out
}

/// Every cell with something to do on it, with what to show there.
///
/// The selected crew member's own cell only counts when there is more to do
/// there than wait, or the dark is close enough that looking out is worth
/// a thought.
#[must_use]
pub fn marks(draft: &Draft, view: &View, id: TokenId) -> Vec<(Hex, Vec<Choice>)> {
    let end = draft.end(view, id);
    let mut cells: Vec<Hex> = draft
        .offered(view, id)
        .into_iter()
        .filter(|a| !on_open_ground(view, end, *a))
        .map(|a| a.target(end))
        .chain([end])
        .collect();
    cells.sort_unstable();
    cells.dedup();
    let dark = end
        .spiral(2)
        .into_iter()
        .any(|h| view.board.get(h).is_some() && !view.knows(h));
    cells
        .into_iter()
        .map(|h| (h, at(draft, view, id, h)))
        .map(|(h, mut c)| {
            c.retain(|c| c.live() && !matches!(c, Choice::Wait | Choice::Walk));
            if !dark {
                c.retain(|c| *c != Choice::Act(Action::Look));
            }
            (h, c)
        })
        .filter(|(_, c)| !c.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wnrpg_core::Dir;
    use wnrpg_lantern::run::{PLAYER, Run, Settings, Sight};
    use wnrpg_lantern::token::Kind;

    /// A night with everything seen, and one of the crew up and standing
    /// somewhere.
    fn night(kind: Kind, at: Hex, carrying: bool) -> (View, TokenId) {
        let mut run = Run::new(Settings::default());
        let id = run.tokens.iter().find(|t| t.kind == kind).unwrap().id;
        let t = run.token_mut(id).unwrap();
        (t.at, t.asleep, t.carrying) = (at, false, carrying);
        let mut view = run.view(PLAYER);
        view.board = run.board.clone();
        view.sight =
            wnrpg_core::grid::Hexagon::from_fn(wnrpg_lantern::map::RADIUS, |_| Sight::Visible);
        (view, id)
    }

    #[test]
    fn carrying_a_crate_leaves_the_ground_around_free_to_walk_on() {
        let here = Hex::new(0, 3);
        let (view, id) = night(Kind::Lamplighter, here, true);
        let d = Draft::default();
        assert!(set_down(&d, &view, id).len() >= 4);
        for n in here.neighbours() {
            assert!(
                at(&d, &view, id, n)
                    .iter()
                    .all(|c| !matches!(c, Choice::Act(Action::Drop(_)))),
                "a click on {n:?} should walk there"
            );
        }
        // One mark for all of them, on the one carrying it.
        assert_eq!(at(&d, &view, id, here)[0], Choice::SetDown);
        let downs = marks(&d, &view, id)
            .into_iter()
            .filter(|(_, c)| c.contains(&Choice::SetDown))
            .map(|(h, _)| h)
            .collect::<Vec<_>>();
        assert_eq!(downs, vec![here]);
    }

    #[test]
    fn a_sleeper_is_for_waking() {
        let beside = Hex::new(-5, 5);
        let (view, id) = night(Kind::Lamplighter, beside, false);
        let hauler = view.crew().find(|t| t.kind == Kind::Hauler).unwrap().at;
        let d = Dir::between(beside, hauler).expect("adjacent");
        assert_eq!(
            at(&Draft::default(), &view, id, hauler),
            vec![Choice::Act(Action::Rally(d))]
        );
    }

    #[test]
    fn a_spent_action_is_shown_as_spent() {
        // On the junction, with the round's action already planned.
        let (view, id) = night(Kind::Lamplighter, Hex::new(-4, 4), false);
        let mut draft = Draft::default();
        let own = |d: &Draft| at(d, &view, id, d.end(&view, id));
        assert!(own(&draft).contains(&Choice::Act(Action::Throw)));
        assert!(draft.act(&view, id, Action::Look));
        assert!(own(&draft).contains(&Choice::Spent(Action::Throw)));
        assert!(own(&draft).contains(&Choice::Wait), "biding is still free");
    }

    #[test]
    fn a_switch_in_signal_range_can_be_thrown_or_walked_to() {
        let switch = Hex::new(-4, 4);
        let from = switch.step(Dir::E).step(Dir::NE);
        let (view, id) = night(Kind::Surveyor, from, false);
        assert_eq!(
            at(&Draft::default(), &view, id, switch),
            vec![Choice::Act(Action::Signal(switch)), Choice::Walk]
        );
    }
}
