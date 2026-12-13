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
//!
//! The rest of the crew are drawn where their plans take them, and that is
//! where a click finds them: the cell they are leaving is open ground. On
//! somebody is everything that could be done to them this round, whenever
//! they come within reach. The neighbours are drawn where they are now,
//! and what can be done to them later is offered where they will be then.

use std::collections::{BTreeMap, BTreeSet};

use wnrpg_core::Hex;
use wnrpg_lantern::action::Action;
use wnrpg_lantern::map::Feature;
use wnrpg_lantern::run::View;
use wnrpg_lantern::token::{Kind, TokenId};

use super::draft::{Draft, Offer, Walks};

/// One entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Act(Action),
    /// Wait for a tick to come round, and act on it.
    Later(Action, u8),
    /// Set the crate down, on a cell picked next.
    SetDown,
    /// Walk there.
    Walk,
    /// Stand still for a tick.
    Wait,
    /// Give somebody else their orders.
    Select(TokenId, Kind),
    /// Could be done, had this round's action not been spent.
    Spent(Action),
}

impl Choice {
    #[must_use]
    pub fn name(self) -> String {
        match self {
            Self::Act(a) | Self::Spent(a) => a.name().to_owned(),
            Self::Later(a, tick) => format!("{} on tick {}", a.name(), tick + 1),
            Self::SetDown => "Set down...".to_owned(),
            Self::Walk => "Walk here".to_owned(),
            Self::Wait => "Wait a tick".to_owned(),
            Self::Select(_, kind) => format!("Select {}", kind.name()),
        }
    }

    /// Whether picking it does anything.
    #[must_use]
    pub const fn live(self) -> bool {
        !matches!(self, Self::Spent(_))
    }

    /// The action it is, if it is one.
    #[must_use]
    pub const fn action(self) -> Option<Action> {
        match self {
            Self::Act(a) | Self::Later(a, _) | Self::Spent(a) => Some(a),
            _ => None,
        }
    }
}

/// Something worth an icon on the map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub at: Hex,
    pub choices: Vec<Choice>,
    /// Who will be there when it can be done, if they are not there yet.
    pub coming: Option<TokenId>,
}

/// Whether an action is a crate going onto open ground, rather than
/// anywhere in particular.
fn on_open_ground(view: &View, end: Hex, a: Action) -> bool {
    matches!(a, Action::Drop(_)) && view.board.at(a.target(end)).feature != Feature::Depot
}

/// Everything the selected crew member could be told to do next, worked out
/// once for a given set of plans and asked about cell by cell.
#[derive(Clone, Debug)]
pub struct Table {
    pub id: TokenId,
    /// Where their plan so far ends.
    pub end: Hex,
    pub walks: Walks,
    /// Every cell worth walking to.
    pub reach: BTreeSet<Hex>,
    /// The next tick of their plan.
    next: u8,
    offers: Vec<Offer>,
    spent: Vec<Action>,
    /// The rest of the crew, by the cell they are drawn on.
    crew: BTreeMap<Hex, (TokenId, Kind)>,
    /// The cells a crate could be set down on, and how.
    pub set_down: Vec<(Hex, Action)>,
    can_wait: bool,
    /// Unseen land is near enough for looking out to be worth a thought.
    dark: bool,
}

impl Table {
    #[must_use]
    pub fn new(draft: &Draft, view: &View, id: TokenId) -> Self {
        let end = draft.end(view, id);
        let next = wnrpg_lantern::run::TICKS - draft.ticks_left(id);
        let (onto_ground, offers): (Vec<Offer>, Vec<Offer>) = draft
            .offers(view, id)
            .into_iter()
            .partition(|o| on_open_ground(view, end, o.action));
        let walks = draft.walks(view, id);
        Self {
            id,
            end,
            reach: walks.cells(),
            walks,
            next,
            offers,
            spent: draft
                .spent(view, id)
                .into_iter()
                .filter(|a| !a.is_free())
                .collect(),
            crew: view
                .crew()
                .filter(|t| t.id != id)
                .map(|t| (draft.end(view, t.id), (t.id, t.kind)))
                .collect(),
            set_down: onto_ground
                .into_iter()
                .filter(|o| o.tick == next)
                .map(|o| (o.action.target(end), o.action))
                .collect(),
            can_wait: draft.ticks_left(id) > 0 && Draft::up(view, id),
            dark: end
                .spiral(2)
                .into_iter()
                .any(|h| view.board.get(h).is_some() && !view.knows(h)),
        }
    }

    const fn choice(&self, o: &Offer) -> Choice {
        if o.tick == self.next {
            Choice::Act(o.action)
        } else {
            Choice::Later(o.action, o.tick)
        }
    }

    /// Everything a click on `h` could mean, the likeliest first.
    #[must_use]
    pub fn at(&self, h: Hex) -> Vec<Choice> {
        let friend = self.crew.get(&h);
        let is_crew = |id: TokenId| self.crew.values().any(|(c, _)| *c == id);
        let mut out: Vec<Choice> = self
            .offers
            .iter()
            .filter(|o| {
                // What can be done to a friend is found on the friend.
                o.who.filter(|w| is_crew(*w)).map_or_else(
                    || o.action.target(self.end) == h,
                    |who| friend.is_some_and(|(f, _)| *f == who),
                )
            })
            .map(|o| self.choice(o))
            .collect();
        let spent = self
            .spent
            .iter()
            .filter(|a| a.target(self.end) == h)
            .map(|a| Choice::Spent(*a));
        if h == self.end {
            if !self.set_down.is_empty() {
                out.insert(0, Choice::SetDown);
            }
            if self.can_wait {
                out.push(Choice::Wait);
            }
            out.extend(spent);
            return out;
        }
        if self.reach.contains(&h) {
            out.push(Choice::Walk);
        }
        if let Some((id, kind)) = friend {
            // A friend who is up is most often clicked to be given orders;
            // one who is not, to be helped.
            let help = matches!(out.first(), Some(Choice::Act(Action::Rally(_))));
            if !help {
                out.insert(0, Choice::Select(*id, *kind));
            }
        }
        if out.is_empty() {
            out.extend(spent);
        }
        out
    }

    /// Every cell with something to do on it, with what to show there.
    ///
    /// Only what is worth being told about: the crew's own cell when there
    /// is more to do there than wait, nothing about shoving friends, and
    /// for anyone else only the first chance at them. The later ones are
    /// there for a click on the cell.
    #[must_use]
    pub fn marks(&self) -> Vec<Mark> {
        // The offers come in the order of their ticks.
        let first = |o: &Offer| {
            let chance = self.offers.iter().find(|p| p.who == o.who);
            o.who.is_none() || chance.is_some_and(|p| p.tick == o.tick)
        };
        let mut cells: Vec<Hex> = self
            .offers
            .iter()
            .filter(|o| first(o))
            .map(|o| o.action.target(self.end))
            .chain([self.end])
            .collect();
        cells.sort_unstable();
        cells.dedup();
        cells
            .into_iter()
            .filter_map(|at| {
                let friend = self.crew.contains_key(&at);
                let mut choices = self.at(at);
                choices.retain(|c| match c {
                    Choice::Act(Action::Look) => self.dark,
                    Choice::Act(Action::Shove(_) | Action::Heave(_)) => !friend,
                    Choice::Act(_) | Choice::SetDown => true,
                    Choice::Later(a, tick) => {
                        !friend
                            && self
                                .offers
                                .iter()
                                .any(|o| o.action == *a && o.tick == *tick && first(o))
                    }
                    _ => false,
                });
                let first = *choices.first()?;
                let coming = match first {
                    Choice::Later(a, tick) => self
                        .offers
                        .iter()
                        .find(|o| o.action == a && o.tick == tick)
                        .and_then(|o| o.who),
                    _ => None,
                };
                Some(Mark {
                    at,
                    choices,
                    coming,
                })
            })
            .collect()
    }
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
        let t = Table::new(&Draft::default(), &view, id);
        assert!(t.set_down.len() >= 4);
        for n in here.neighbours() {
            assert!(
                t.at(n)
                    .iter()
                    .all(|c| !matches!(c, Choice::Act(Action::Drop(_)))),
                "a click on {n:?} should walk there"
            );
        }
        // One mark for all of them, on the one carrying it.
        assert_eq!(t.at(here)[0], Choice::SetDown);
        let downs = t
            .marks()
            .into_iter()
            .filter(|m| m.choices.contains(&Choice::SetDown))
            .map(|m| m.at)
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
            Table::new(&Draft::default(), &view, id).at(hauler),
            vec![Choice::Act(Action::Rally(d))]
        );
    }

    #[test]
    fn a_spent_action_is_shown_as_spent() {
        // On the junction, with the round's action already planned.
        let (view, id) = night(Kind::Lamplighter, Hex::new(-4, 4), false);
        let mut draft = Draft::default();
        let own = |d: &Draft| Table::new(d, &view, id).at(d.end(&view, id));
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
            Table::new(&Draft::default(), &view, id).at(switch),
            vec![Choice::Act(Action::Signal(switch)), Choice::Walk]
        );
    }

    #[test]
    fn a_friend_is_where_their_plan_takes_them() {
        let here = Hex::new(0, 3);
        let (mut view, id) = night(Kind::Lamplighter, here, false);
        let beside = here.step(Dir::E);
        let hauler = view.tokens.iter_mut().find(|t| t.kind == Kind::Hauler);
        let hauler = hauler.unwrap();
        (hauler.at, hauler.asleep) = (beside, false);
        let friend = hauler.id;
        let select = Choice::Select(friend, Kind::Hauler);
        let mut d = Draft::default();
        assert_eq!(
            Table::new(&d, &view, id).at(beside),
            vec![select, Choice::Act(Action::Shove(Dir::E))]
        );
        // Off they go: their cell is open ground, and they are over there.
        let reach = d.reachable(&view, friend);
        let away = *reach.iter().find(|h| h.distance(here) == 2).unwrap();
        assert!(d.walk_to(&view, friend, away));
        let t = Table::new(&d, &view, id);
        assert!(t.at(beside).contains(&Choice::Walk));
        assert!(!t.at(beside).contains(&select));
        assert_eq!(t.at(away)[0], select);
    }

    #[test]
    fn someone_coming_is_marked_where_and_when_they_arrive() {
        use wnrpg_core::plan::{Plan, Step};
        let here = Hex::new(0, 3);
        let (mut view, id) = night(Kind::Lamplighter, here, false);
        let mut moth = view.token(id).unwrap().clone();
        (moth.id, moth.owner, moth.kind) = (99, None, Kind::Moth);
        moth.at = here.step(Dir::E).step(Dir::E);
        view.tokens.push(moth);
        let plan = Plan {
            steps: vec![Step::Move(Dir::W)],
        };
        view.intents.push((99, plan));
        let t = Table::new(&Draft::default(), &view, id);
        let there = here.step(Dir::E);
        let shove = Choice::Later(Action::Shove(Dir::E), 1);
        assert_eq!(shove.name(), "Shove on tick 2");
        assert!(t.at(there).contains(&shove));
        let mark = t.marks().into_iter().find(|m| m.at == there).unwrap();
        assert_eq!((mark.choices, mark.coming), (vec![shove], Some(99)));
    }
}
