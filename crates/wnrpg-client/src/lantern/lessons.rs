//! Onboarding: one short note at a time, at the moment it matters.
//!
//! There is no tutorial level. The night itself is staged so things
//! arrive one by one — a single crew member and a lantern, then a sleeper,
//! then the tram, then moths once there is light, then scrappers — and a
//! note appears beside each new thing the first time it is worth knowing
//! about, pointing at it. Notes never block play; they go away once the
//! player has done the thing they describe, or on a click.

use std::collections::BTreeSet;

use wnrpg_core::Hex;
use wnrpg_lantern::run::View;
use wnrpg_lantern::token::{Kind, TokenId};

use super::draft::Draft;

/// One note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lesson {
    Select,
    Walk,
    Act,
    Go,
    Sleeper,
    Tram,
    Ticks,
    Briar,
    Moths,
    Scrappers,
    Aspiration,
    Stagger,
    Hazard,
}

/// What a note points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Cell(Hex),
    Token(TokenId),
    Go,
    Aspiration,
    Timeline,
}

impl Lesson {
    /// The note.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Select => "This is your Lamplighter. Click her to plan her round.",
            Self::Walk => {
                "Click a cell to walk there. Every step takes one tick; a round has four."
            }
            Self::Act => {
                "Things you can do show up on the cells beside where you will stand. Pick one."
            }
            Self::Go => "When you are ready, press Go. Everyone moves at once, tick by tick.",
            Self::Sleeper => "Someone is asleep. Stand beside them and Rally to wake them.",
            Self::Tram => {
                "The night tram keeps its schedule. Its numbers show where it will be, this round and next. Throw a switch to send it another way."
            }
            Self::Ticks => {
                "Plans play out together. Two steps into one cell on the same tick both stop."
            }
            Self::Briar => {
                "Briar grows into the dark. Buds show where, two rounds ahead. Light holds it back; fire takes it."
            }
            Self::Moths => {
                "Moths want light, any light. They eat lanterns dry. Arrows show what they mean to do."
            }
            Self::Scrappers => {
                "Scrappers want salvage. They are not your enemy, unless you make them one."
            }
            Self::Aspiration => "The night notices what you keep doing, and asks for more of it.",
            Self::Stagger => {
                "Hit or shoved: the rest of that plan is lost. Strike first to interrupt."
            }
            Self::Hazard => "A red mark means a plan walks into harm. You can still go.",
        }
    }
}

/// Which notes have been shown, and the one showing now.
#[derive(Clone, Debug, Default)]
pub struct Lessons {
    pub seen: BTreeSet<Lesson>,
    pub current: Option<(Lesson, Anchor)>,
    pub enabled: bool,
}

impl Lessons {
    #[must_use]
    pub fn new() -> Self {
        Self {
            enabled: true,
            ..Self::default()
        }
    }

    /// Close the current note for good.
    pub fn dismiss(&mut self) {
        if let Some((l, _)) = self.current.take() {
            self.seen.insert(l);
        }
    }

    /// Look at the state of play and decide what (if anything) to say.
    /// Returns a newly shown note, for its chime.
    pub fn update(
        &mut self,
        view: &View,
        draft: &Draft,
        selected: Option<TokenId>,
        staggered: bool,
    ) -> Option<Lesson> {
        if !self.enabled {
            self.current = None;
            return None;
        }
        let lamp = view
            .crew()
            .find(|t| t.kind == Kind::Lamplighter)
            .map(|t| t.id);
        let planned = draft.any();
        // A current note goes away once its point has been taken.
        if let Some((l, _)) = self.current {
            let done = match l {
                Lesson::Select => selected.is_some(),
                Lesson::Walk => draft.plans.values().any(|p| p.moves() > 0),
                Lesson::Act => draft.plans.values().any(|p| p.acts() > 0),
                Lesson::Go | Lesson::Ticks | Lesson::Hazard => view.round > 1 && !planned,
                Lesson::Sleeper => view.crew().filter(|t| !t.asleep).count() > 1,
                _ => false,
            };
            if done {
                self.dismiss();
            }
        }
        if self.current.is_some() {
            return None;
        }
        let candidates: Vec<(Lesson, Option<Anchor>)> = vec![
            (
                Lesson::Select,
                (view.round == 1 && selected.is_none())
                    .then_some(())
                    .and_then(|()| lamp.map(Anchor::Token)),
            ),
            (
                Lesson::Walk,
                (selected.is_some() && !planned).then_some(Anchor::Timeline),
            ),
            (
                Lesson::Act,
                selected
                    .filter(|id| !draft.offered(view, *id).is_empty())
                    .map(|id| Anchor::Cell(draft.end(view, id))),
            ),
            (Lesson::Go, planned.then_some(Anchor::Go)),
            (
                Lesson::Sleeper,
                view.crew()
                    .find(|t| t.asleep && view.sees(t.at))
                    .map(|t| Anchor::Token(t.id)),
            ),
            (Lesson::Stagger, staggered.then_some(Anchor::Timeline)),
            (
                Lesson::Tram,
                view.tokens
                    .iter()
                    .find(|t| t.kind == Kind::Tram && view.sees(t.at) && view.round >= 2)
                    .map(|t| Anchor::Token(t.id)),
            ),
            (
                Lesson::Hazard,
                (!draft.hazards(view).is_empty()).then_some(Anchor::Go),
            ),
            (
                Lesson::Ticks,
                (view.crew().filter(|t| t.active()).count() > 1 && planned)
                    .then_some(Anchor::Timeline),
            ),
            (
                Lesson::Briar,
                view.forecast
                    .briar
                    .iter()
                    .find(|(h, n)| *n == 0 && view.sees(*h))
                    .map(|(h, _)| Anchor::Cell(*h)),
            ),
            (
                Lesson::Moths,
                view.tokens
                    .iter()
                    .find(|t| t.kind == Kind::Moth)
                    .map(|t| Anchor::Token(t.id)),
            ),
            (
                Lesson::Scrappers,
                view.tokens
                    .iter()
                    .find(|t| t.kind == Kind::Scrapper)
                    .map(|t| Anchor::Token(t.id)),
            ),
            (
                Lesson::Aspiration,
                view.ledger.focus.map(|_| Anchor::Aspiration),
            ),
        ];
        for (lesson, anchor) in candidates {
            if let Some(a) = anchor.filter(|_| !self.seen.contains(&lesson)) {
                self.current = Some((lesson, a));
                return Some(lesson);
            }
        }
        None
    }
}
