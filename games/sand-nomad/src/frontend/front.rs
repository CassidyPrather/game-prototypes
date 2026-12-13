//! What stands in front of the game: the title, and how to play.
//!
//! The game itself has no words in it. These two screens do, few of them.
//! Each page of how to play says one idea in a line or three, over a
//! picture from [`pictures`] that acts it out. It comes up by itself before
//! a first voyage, and the `?` on the deck brings it back.

// Pixel drawing is x, y, w, h and a colour, over and over.
#![allow(clippy::many_single_char_names)]

mod pictures;

use std::f32::consts::{PI, TAU};

use crate::art;
use crate::motive::Motive;
use crate::sfx::Sfx;
use macroquad::input::{KeyCode, MouseButton, is_key_pressed, is_mouse_button_pressed};
use macroquad::math::{Rect, vec2};

use super::paint::{self, Align, card, disc, dotted, fade, ink, outline, px, rect, sprite};
use super::{Game, Screen, WHITE, layout, storage};

/// What is up in front of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Title,
    /// A page of how to play, and where leaving it goes.
    HowTo(usize, Then),
}

/// Where how to play goes when it is done with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Then {
    /// Back to the title.
    Title,
    /// Off on a new voyage.
    SetOut,
    /// Back to the voyage it was opened over.
    Resume,
}

/// Something on these screens to press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    Continue,
    NewGame,
    HowToPlay,
    Back,
    Next,
    Leave,
}

pub struct Front {
    pub view: View,
    /// The button the keyboard or the pointer is on.
    on: Option<Press>,
    /// Whether New game has been pressed over a voyage still under way, and
    /// is asking once more.
    sure: bool,
    /// Seconds the page has been up, for its picture.
    age: f32,
}

impl Front {
    pub const fn new(view: View) -> Self {
        Self {
            view,
            on: None,
            sure: false,
            age: 0.0,
        }
    }

    const fn label(&self, press: Press) -> &'static str {
        match press {
            Press::Continue => "Continue",
            Press::NewGame if self.sure => "Really start over?",
            Press::NewGame => "New game",
            Press::HowToPlay => "How to play",
            Press::Back => "Back",
            Press::Next => "Next",
            Press::Leave => match self.view {
                View::HowTo(p, _) if p + 1 < PAGES.len() => "Skip",
                View::HowTo(_, Then::SetOut) => "Set out",
                _ => "Done",
            },
        }
    }
}

/// The card how to play is written on.
const CARD: Rect = Rect::new(38.0, 20.0, 324.0, 262.0);
/// The picture on it.
const PICTURE: Rect = Rect::new(50.0, 46.0, 300.0, 136.0);

/// Every page: its name, and what it says.
const PAGES: [(&str, &[&str]); 5] = [
    (
        "The circuit",
        &[
            "Ten places have a standing stone.",
            "Each wants a thing painted with its mark.",
            "Give to all ten, then sail home.",
        ],
    ),
    (
        "Weight",
        &[
            "What you carry grows heavier, dot by dot.",
            "A stone wants 1 to 5 dots.",
            "At 6 it wakes up, and no stone will take it.",
        ],
    ),
    (
        "Burden",
        &[
            "Four times a day, every dot you carry",
            "drops a grain in the jar. Less is better.",
            "So carry little, sail short, and pack water.",
        ],
    ),
    (
        "Trading",
        &[
            "Yours on the left, theirs on the right.",
            "When the hands light up, press them.",
            "Nobody will tell you if a thing is heavy!",
        ],
    ),
    (
        "What is what",
        &[
            "Drag things about. Right-click turns a long one.",
            "Press ? on the deck to read this again.",
        ],
    ),
];

// What is pressed, and what that does.
impl Game {
    /// The buttons up now, and where each is.
    fn presses(&self, view: View) -> Vec<(Press, Rect)> {
        match view {
            View::Title => {
                let mut all = vec![Press::NewGame, Press::HowToPlay];
                if self.resumable {
                    all.insert(0, Press::Continue);
                }
                all.into_iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let y = (i as f32).mul_add(23.0, 206.0);
                        (p, Rect::new(140.0, y, 120.0, 19.0))
                    })
                    .collect()
            }
            View::HowTo(page, _) => {
                let (right, y) = (CARD.x + CARD.w, CARD.y + CARD.h - 27.0);
                let on = Rect::new(right - 72.0, y, 60.0, 19.0);
                let mut all = if page + 1 == PAGES.len() {
                    vec![(Press::Leave, on)]
                } else {
                    let skip = Rect::new(right - 52.0, CARD.y + 4.0, 40.0, 17.0);
                    vec![(Press::Next, on), (Press::Leave, skip)]
                };
                if page > 0 {
                    all.push((Press::Back, Rect::new(CARD.x + 12.0, y, 60.0, 19.0)));
                }
                all
            }
        }
    }

    /// Put a view up in front of the game.
    pub(super) const fn show(&mut self, view: View) {
        self.front = Some(Front::new(view));
        self.hand.press = None;
        self.hand.loupe = false;
    }

    /// The pointer and the keys while something is in front of the game.
    pub(super) fn front_input(&mut self, dt: f32) {
        let Some(view) = self.front.as_ref().map(|f| f.view) else {
            return;
        };
        let presses = self.presses(view);
        let pointed = presses
            .iter()
            .find(|(_, r)| r.contains(self.hand.pos))
            .map(|(p, _)| *p);
        // The pointer only takes over from the keys when it moves.
        let moved = self.hand.pos.distance(self.hand.was) > 0.5;
        let mut on = self.front.as_ref().and_then(|f| f.on);
        if moved && on != pointed {
            on = pointed;
            if on.is_some() {
                self.audio.play(Sfx::Tick);
            }
        }
        let has = |p: Press| presses.iter().any(|(q, _)| *q == p).then_some(p);
        let mut chosen = if is_mouse_button_pressed(MouseButton::Left) {
            self.audio.wake();
            pointed
        } else {
            None
        };
        if view == View::Title {
            let at = presses.iter().position(|(p, _)| Some(*p) == on);
            let last = presses.len() - 1;
            let to = if is_key_pressed(KeyCode::Down) {
                Some(at.map_or(0, |i| if i == last { 0 } else { i + 1 }))
            } else if is_key_pressed(KeyCode::Up) {
                Some(at.map_or(last, |i| if i == 0 { last } else { i - 1 }))
            } else {
                None
            };
            if let Some(i) = to {
                on = Some(presses[i].0);
                self.audio.wake();
                self.audio.play(Sfx::Tick);
            }
        } else if is_key_pressed(KeyCode::Left) {
            chosen = has(Press::Back);
        } else if is_key_pressed(KeyCode::Right) {
            chosen = has(Press::Next);
        } else if is_key_pressed(KeyCode::Escape) {
            chosen = Some(Press::Leave);
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            self.audio.wake();
            // With nothing picked, the first button: the way on.
            chosen = on.or(Some(presses[0].0));
        }
        if let Some(front) = self.front.as_mut() {
            front.age += dt;
            front.on = on;
        }
        if let Some(press) = chosen {
            self.press(press);
        }
    }

    fn press(&mut self, press: Press) {
        let Some(front) = self.front.as_mut() else {
            return;
        };
        match (press, front.view) {
            (Press::Continue, _) => {
                self.front = None;
                self.resume();
                return;
            }
            (Press::NewGame, _) if self.resumable && !front.sure => front.sure = true,
            (Press::NewGame, _) => {
                if storage::get(storage::READ).is_some() {
                    self.front = None;
                    self.restart();
                    return;
                }
                self.show(View::HowTo(0, Then::SetOut));
            }
            (Press::HowToPlay, _) => self.show(View::HowTo(0, Then::Title)),
            (Press::Back, View::HowTo(page, then)) => {
                self.show(View::HowTo(page.saturating_sub(1), then));
            }
            (Press::Next, View::HowTo(page, then)) => {
                self.show(View::HowTo((page + 1).min(PAGES.len() - 1), then));
            }
            (Press::Leave, View::HowTo(_, then)) => {
                storage::set(storage::READ, "1");
                match then {
                    Then::Title => self.show(View::Title),
                    Then::Resume => self.front = None,
                    Then::SetOut => {
                        self.front = None;
                        self.restart();
                        return;
                    }
                }
            }
            _ => return,
        }
        self.audio.play(Sfx::Turn);
    }

    /// Carry on with the voyage that was saved.
    fn resume(&mut self) {
        self.screen = if self.journey.voyage().is_some() {
            Screen::Map
        } else {
            Screen::Camp
        };
        self.audio.play(Sfx::Moor);
    }
}

/// Draw whatever is in front of the game, if anything is.
pub fn draw(g: &Game) {
    let Some(front) = &g.front else { return };
    rect(0.0, 0.0, paint::W, paint::H, fade(ink('r'), 0.86));
    match front.view {
        View::Title => title(g),
        View::HowTo(page, _) => how_to(g, front, page),
    }
    for (press, r) in g.presses(front.view) {
        let on = front.on == Some(press);
        rect(r.x + 1.0, r.y + 1.0, r.w, r.h, fade(ink('0'), 0.5));
        rect(r.x, r.y, r.w, r.h, ink(if on { 'F' } else { '8' }));
        outline(r.x, r.y, r.w, r.h, ink('0'));
        let at = vec2(r.x + r.w / 2.0, (r.y + r.h / 2.0).floor() + 4.0);
        let label = front.label(press);
        paint::text(&g.art, label, at, 1, ink('0'), Align::Centre);
    }
}

fn title(g: &Game) {
    let art = &g.art;
    let at = vec2(200.0, 42.0);
    let name = "SAND NOMAD";
    paint::text(art, name, at + vec2(2.0, 2.0), 3, ink('0'), Align::Centre);
    paint::text(art, name, at, 3, ink('F'), Align::Centre);
    let goal = "Sail the circuit. Carry little.";
    paint::text(art, goal, vec2(200.0, 60.0), 1, ink('7'), Align::Centre);
    let c = vec2(200.0, 130.0);
    // The six marks around the hexagon, turning slowly, the ship inside.
    for (i, &m) in Motive::ALL.iter().enumerate() {
        let a = g
            .clock
            .mul_add(0.1, (i as f32 / 6.0).mul_add(TAU, -PI * 2.0 / 3.0));
        let p = c + vec2(a.cos(), a.sin()) * 44.0;
        rect(p.x - 5.0, p.y - 5.0, 10.0, 10.0, ink('0'));
        sprite(art, art::mark(m), p.x - 4.0, p.y - 4.0);
        let q = c + vec2((a + TAU / 6.0).cos(), (a + TAU / 6.0).sin()) * 44.0;
        dotted(p, q, 1, 2, 0.0, fade(ink('7'), 0.5));
    }
    let bob = (g.clock * 3.0).sin().round();
    rect(c.x - 20.0, c.y + 14.0, 40.0, 2.0, ink('9'));
    for x in 0..60 {
        let xf = x as f32;
        let h = (xf.mul_add(0.2, g.clock).sin() * 1.5).round();
        px(c.x - 30.0 + xf, c.y + 12.0 + h, ink('8'));
    }
    paint::sprite_ex(art, art::SHIP, c.x - 8.0, c.y - 4.0 + bob, WHITE, false);
}

fn how_to(g: &Game, front: &Front, page: usize) {
    let art = &g.art;
    card(CARD.x, CARD.y, CARD.w, CARD.h);
    let (name, lines) = PAGES[page];
    let top = vec2(CARD.x + 12.0, CARD.y + 19.0);
    paint::text(art, name, top, 2, ink('0'), Align::Left);
    pictures::draw(art, page, PICTURE, front.age);
    outline(
        PICTURE.x - 1.0,
        PICTURE.y - 1.0,
        PICTURE.w + 2.0,
        PICTURE.h + 2.0,
        ink('3'),
    );
    for (i, words) in lines.iter().enumerate() {
        let y = (i as f32).mul_add(13.0, PICTURE.y + PICTURE.h + 18.0);
        paint::text(art, words, vec2(200.0, y), 1, ink('0'), Align::Centre);
    }
    for i in 0..PAGES.len() {
        let from_middle = i as f32 - (PAGES.len() as f32 - 1.0) / 2.0;
        let x = from_middle.mul_add(9.0, 200.0);
        let y = CARD.y + CARD.h - 17.0;
        disc(x, y, 2.5, ink(if i == page { '0' } else { 'l' }));
    }
}

/// The `?` on the deck.
pub fn help_button(g: &Game, hovered: bool) {
    let r = layout::HELP;
    rect(r.x, r.y, r.w, r.h, ink(if hovered { '5' } else { '2' }));
    outline(r.x, r.y, r.w, r.h, ink('0'));
    let at = vec2(r.x + r.w / 2.0 + 0.5, r.y + r.h - 4.0);
    paint::text(&g.art, "?", at, 1, ink('7'), Align::Centre);
}
