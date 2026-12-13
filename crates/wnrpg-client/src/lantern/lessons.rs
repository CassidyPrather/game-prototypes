//! Onboarding: a few words at a time, at the moment they matter.
//!
//! There is no tutorial level. The night is staged so things arrive one by
//! one: a single crew member and a lantern, then a sleeper, then the tram,
//! then moths once there is light, then scrappers. A note appears *beside*
//! each new thing the first time it is worth knowing about, says one thing,
//! and has a hand point at what it means, which lights up. Anything that can be shown is shown rather than said: the note
//! about ticks comes only after the first step has been plotted, and
//! lights up that step in the timeline and on the map together; the first
//! round plays back slowed, with each tick called out.
//!
//! Nothing gets a note for being there. The tram had one that said it keeps
//! time, which anyone can see it doing; what a switch is *for* cannot be
//! seen, so that has one instead.
//!
//! Notes never block play. Each goes away once its point has been taken,
//! or on a click, wherever it lands (see [`Lesson::instructs`]).

use std::collections::BTreeSet;

use wnrpg_core::Hex;
use wnrpg_core::plan::Step;
use wnrpg_lantern::action::SIGNAL_RANGE;
use wnrpg_lantern::map::Feature;
use wnrpg_lantern::run::View;
use wnrpg_lantern::token::{Kind, TokenId};

use super::draft::{Draft, Hazard};

/// One note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lesson {
    Select,
    Walk,
    Tick,
    Act,
    Go,
    Playback,
    Sleeper,
    /// What the Surveyor is for.
    Surveyor,
    /// What the tram's crates and the switches are for.
    Cargo,
    /// Land nobody has seen, within reach.
    Dark,
    Clash,
    /// Something that waits for someone to come within reach.
    Later,
    Briar,
    Moths,
    Scrappers,
    Aspiration,
    Stagger,
    Hazard,
}

impl Lesson {
    /// A looping demonstration to show with the note, where acting it out
    /// says more than words.
    #[must_use]
    pub const fn demo(self) -> Option<super::demo::Demo> {
        use super::demo::Demo;
        match self {
            Self::Sleeper => Some(Demo::Rally),
            Self::Surveyor => Some(Demo::Signal),
            Self::Cargo => Some(Demo::Cargo),
            Self::Dark => Some(Demo::Look),
            Self::Briar => Some(Demo::Briar),
            Self::Moths => Some(Demo::Moth),
            Self::Scrappers => Some(Demo::Scrapper),
            Self::Stagger | Self::Later => Some(Demo::Shove),
            _ => None,
        }
    }
}

/// What a note points at, and lights up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    Cell(Hex),
    Token(TokenId),
    Go,
    Aspiration,
    /// One step of a crew member's plan: its tick in the timeline and its
    /// cell on the map, lit together.
    Step(TokenId, u8),
    /// The timeline's playhead, during playback.
    Playhead,
}

impl Lesson {
    /// The note: as few words as will do.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Select => "Your Lamplighter.",
            Self::Walk => "Click to walk.",
            Self::Tick => "One step, one tick.",
            Self::Act => "Click to act.",
            Self::Go => "Go: all at once.",
            Self::Playback => "Tick by tick.",
            Self::Sleeper => "Asleep. Rally!",
            Self::Surveyor => "Surveyor. Throws switches from afar.",
            Self::Cargo => "Switches pick who gets the crates.",
            Self::Dark => "Unseen. Step in, or look out.",
            Self::Clash => "Same cell, same tick: bump.",
            Self::Later => "Not here yet. Waits, then acts.",
            Self::Briar => "Briar. Creeps in the dark.",
            Self::Moths => "Moths. Eat light.",
            Self::Scrappers => "Scrappers. Want crates.",
            Self::Aspiration => "Objectives updated",
            Self::Stagger => "Hit: plan lost.",
            Self::Hazard => "Danger.",
        }
    }
}

impl Lesson {
    /// Whether the note asks for something to be done. Those wait until it
    /// has been; the rest fade on their own, and go at any click.
    #[must_use]
    pub const fn instructs(self) -> bool {
        matches!(self, Self::Select | Self::Walk | Self::Act | Self::Go)
    }
}

/// Which notes have been shown, and the one showing now.
#[derive(Clone, Debug, Default)]
pub struct Lessons {
    pub seen: BTreeSet<Lesson>,
    pub current: Option<(Lesson, Anchor)>,
    pub enabled: bool,
    /// Seconds the current note has been up.
    pub age: f32,
}

/// What the notes look at.
pub struct Context<'a> {
    pub view: &'a View,
    pub draft: &'a Draft,
    pub selected: Option<TokenId>,
    /// Where an icon waits for someone to arrive, if one does.
    pub later: Option<Hex>,
    pub staggered: bool,
    pub playing: bool,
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

    /// Whether the note is already done with.
    fn done(lesson: Lesson, cx: &Context) -> bool {
        let planned = cx.draft.any();
        let steps = |id: Option<TokenId>| id.map_or(0, |id| cx.draft.plan(id).steps.len());
        match lesson {
            Lesson::Select => cx.selected.is_some(),
            Lesson::Walk => cx.draft.plans.values().any(|p| p.moves() > 0),
            Lesson::Tick => steps(cx.selected) >= 2 || cx.playing,
            Lesson::Act => cx.draft.plans.values().any(|p| p.acts() > 0) || cx.playing,
            Lesson::Go | Lesson::Clash | Lesson::Hazard => {
                cx.playing || cx.view.round > 1 && !planned
            }
            Lesson::Playback => !cx.playing,
            Lesson::Sleeper => cx.view.crew().filter(|t| !t.asleep).count() > 1,
            _ => false,
        }
    }

    /// Look at the state of play and decide what (if anything) to say.
    /// Returns a newly shown note, for its chime.
    pub fn update(&mut self, cx: &Context, dt: f32) -> Option<Lesson> {
        if !self.enabled {
            self.current = None;
            return None;
        }
        self.age += dt;
        if let Some((l, _)) = self.current {
            if Self::done(l, cx) || !l.instructs() && self.age > 8.0 {
                self.dismiss();
            }
        }
        if self.current.is_some() {
            return None;
        }
        let view = cx.view;
        let lamp = view
            .crew()
            .find(|t| t.kind == Kind::Lamplighter)
            .map(|t| t.id);
        let planned = cx.draft.any();
        let hazards = cx.draft.hazards(view);
        let first_move = cx.selected.and_then(|id| {
            let plan = cx.draft.plan(id);
            matches!(plan.steps.first(), Some(Step::Move(_))).then_some(id)
        });
        // Somewhere worth walking: a reachable cell next to a dark lantern,
        // or else any reachable cell.
        let walk_to = cx.selected.and_then(|id| {
            let reach = cx.draft.reachable(view, id);
            reach
                .iter()
                .find(|h| {
                    h.neighbours()
                        .iter()
                        .any(|n| matches!(view.board.at(*n).feature, Feature::Lantern { fuel: 0 }))
                })
                .or_else(|| reach.iter().next())
                .copied()
        });
        let candidates: Vec<(Lesson, Option<Anchor>)> = vec![
            (
                Lesson::Playback,
                (cx.playing && view.round == 1).then_some(Anchor::Playhead),
            ),
            (
                Lesson::Stagger,
                (cx.playing && cx.staggered).then_some(Anchor::Playhead),
            ),
            (
                Lesson::Select,
                (view.round == 1 && cx.selected.is_none())
                    .then_some(())
                    .and_then(|()| lamp.map(Anchor::Token)),
            ),
            (
                Lesson::Walk,
                (!planned).then_some(walk_to.map(Anchor::Cell)).flatten(),
            ),
            (Lesson::Tick, first_move.map(|id| Anchor::Step(id, 0))),
            (
                Lesson::Act,
                cx.selected
                    .filter(|id| {
                        !cx.draft.offered(view, *id).is_empty() && cx.draft.plan(*id).moves() > 0
                    })
                    .and_then(|id| {
                        let end = cx.draft.end(view, id);
                        cx.draft
                            .offered(view, id)
                            .first()
                            .map(|a| Anchor::Cell(a.target(end)))
                    }),
            ),
            (Lesson::Go, planned.then_some(Anchor::Go)),
            (
                Lesson::Sleeper,
                view.crew()
                    .find(|t| t.asleep && view.sees(t.at))
                    .map(|t| Anchor::Token(t.id))
                    .filter(|_| view.round > 1),
            ),
            (
                Lesson::Surveyor,
                view.crew()
                    .find(|t| t.kind == Kind::Surveyor && t.active())
                    .map(|t| {
                        // At a switch they could throw from here, if there is
                        // one, and otherwise at them.
                        view.board
                            .iter()
                            .find(|(h, c)| c.switch.is_some() && h.distance(t.at) <= SIGNAL_RANGE)
                            .map_or(Anchor::Token(t.id), |(h, _)| Anchor::Cell(h))
                    }),
            ),
            (
                Lesson::Cargo,
                view.tokens
                    .iter()
                    .any(|t| t.kind == Kind::Tram && t.cargo > 0)
                    .then(|| view.board.iter().find(|(_, c)| c.switch.is_some()))
                    .flatten()
                    .filter(|_| view.round >= 2)
                    .map(|(h, _)| Anchor::Cell(h)),
            ),
            (
                Lesson::Hazard,
                hazards
                    .iter()
                    .any(|(_, h)| !matches!(h, Hazard::Bump { .. }))
                    .then_some(Anchor::Go),
            ),
            (
                Lesson::Clash,
                hazards
                    .iter()
                    .find(|(_, h)| matches!(h, Hazard::Bump { .. }))
                    .map(|(_, h)| Anchor::Cell(h.at())),
            ),
            (Lesson::Later, cx.later.map(Anchor::Cell)),
            (
                Lesson::Dark,
                cx.selected
                    .filter(|_| view.round >= 2)
                    .and_then(|id| {
                        let reach = cx.draft.reachable(view, id);
                        reach.into_iter().find(|h| !view.knows(*h))
                    })
                    .map(Anchor::Cell),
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
            if cx.playing != matches!(lesson, Lesson::Playback | Lesson::Stagger) {
                continue;
            }
            if let Some(a) = anchor.filter(|_| !self.seen.contains(&lesson)) {
                self.current = Some((lesson, a));
                self.age = 0.0;
                return Some(lesson);
            }
        }
        None
    }
}
