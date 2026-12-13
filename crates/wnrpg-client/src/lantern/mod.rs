//! Lantern Line's frontend: plan a round, watch it play, read what the
//! night makes of it.
//!
//! Four modes, decided by state rather than stored: the **opening** (the
//! first night's title, over the island rising out of the dark),
//! **planning** (no round playing, the night not over), **playing** (a
//! [`stage::Stage`] is running), and **dawn** (the night is over). The rules run behind a
//! [`LocalLink`], exactly as they would behind a server: this frontend
//! only ever holds its seat's [`View`], sends [`Orders`], and plays back
//! the events it is told it witnessed.
//!
//! Controls, all of which also have a button or a click:
//!
//! | Key | Does |
//! | --- | --- |
//! | click a crew member, Tab, 1-3 | select |
//! | click a cell or the icon over it, arrows + Enter | walk there, or do what is shown there |
//! | click the selected one's own cell | what can be done from here: look out, wait, set down |
//! | Space | Go (or skip the playback) |
//! | Backspace, right click | take back a step |
//! | X / C | wait a tick / clear the plan |
//! | Q / E | turn the map |
//! | L / O | the log / settings |
//! | R (after a round) | watch it again |
//! | F8 | play the round unwatched (for development) |

pub mod art;
pub mod choices;
pub mod demo;
pub mod draft;
pub mod hud;
pub mod lessons;
pub mod log;
pub mod overlay;
pub mod sfx;
pub mod stage;
pub mod status;
pub mod world;

use std::collections::BTreeMap;

use macroquad::color::Color;
use macroquad::input::{
    KeyCode, MouseButton, get_char_pressed, is_key_pressed, is_mouse_button_pressed, mouse_position,
};
use macroquad::math::{Rect, Vec2, vec2};
use wnrpg_core::host::{FromHost, Host, Link, LocalLink, ToHost};
use wnrpg_core::plan::{Plan, Step};
use wnrpg_core::{Dir, Hex};
use wnrpg_lantern::action::Action;
use wnrpg_lantern::event::{Beat, Event};
use wnrpg_lantern::map::{Feature, Stop};
use wnrpg_lantern::run::{PLAYER, Run, Settings, View};
use wnrpg_lantern::story::Line;
use wnrpg_lantern::token::{Kind, TokenId};

use self::choices::Choice;
use self::draft::{Draft, Hazard};
use self::hud::{Button, layout};
use self::lessons::Lessons;
use self::stage::Stage;
use self::world::{Puppet, Scene, puppets};
use crate::kit::Viewport;
use crate::kit::audio::Bank;
use crate::kit::canvas::{self, Canvas};
use crate::kit::chrome::{Chrome, ruler, sparkle};
use crate::kit::iso::IsoCamera;
use crate::kit::palette::{
    BANANA, ICE, LAVENDER, NIGHT, NIGHT_HIGH, NIGHT_VIOLET, PINK, alpha, mix,
};
use crate::kit::pixel::{Sprites, rect};
use crate::kit::text::Text;

/// Why a second action in a round is refused.
const SPENT: &str = "One action a round";
/// How tall a row of the menu over a cell is.
const MENU_ROW: f32 = 13.0;

/// A card open over the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    Settings,
    Log,
}

/// The player's own settings, kept across nights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    /// For the next night.
    pub telegraphs: bool,
    pub speed: f32,
    pub reduced_motion: bool,
    pub large_text: bool,
    pub volume: f32,
    /// See everything, as a GM would.
    pub omniscient: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            telegraphs: true,
            speed: 1.0,
            reduced_motion: false,
            large_text: false,
            volume: 0.8,
            omniscient: false,
        }
    }
}

/// The last round, kept to watch again.
struct Replay {
    before: View,
    events: Vec<Event>,
    after: View,
    plans: BTreeMap<TokenId, Plan<Action>>,
}

/// The choices open over a cell.
#[derive(Clone, Debug)]
struct Menu {
    cell: Hex,
    choices: Vec<Choice>,
}

/// The pilot, as the shell and the standalone binary run it.
pub struct LanternLine {
    link: LocalLink<Run>,
    view: View,
    draft: Draft,
    stage: Option<Stage>,
    replay: Option<Replay>,
    selected: Option<TokenId>,
    hover: Option<Hex>,
    hover_button: Option<Button>,
    mouse: Vec2,
    cursor: Option<Hex>,
    menu: Option<Menu>,
    /// Picking where to set a crate down.
    aiming: bool,
    /// How long the opening title has been up, while it is.
    opening: Option<f32>,
    /// Seconds since the night began, for the island to rise by.
    risen: f32,
    panel: Panel,
    prefs: Prefs,
    cam: IsoCamera,
    canvas: Canvas,
    chrome: Chrome,
    sprites: Sprites,
    text: Text,
    bank: Bank,
    lessons: Lessons,
    log: Vec<String>,
    clock: f32,
    hazards: Vec<(TokenId, Hazard)>,
    message: Option<(String, f32)>,
    staggered_seen: bool,
    nights: u64,
    /// Seconds the finished round holds before handing back to planning.
    hold: f32,
    /// Every detail shown: names and statuses over tokens, next round's
    /// forecasts. Toggled with Alt or the eye.
    details: bool,
}

impl LanternLine {
    /// Start a night. The sounds arrive in the background once it is under
    /// way.
    #[must_use]
    pub fn load() -> Self {
        let bank = Bank::load(sfx::NAMES);
        let prefs = Prefs::default();
        let (link, view) = Self::new_night(prefs.telegraphs, 0);
        let mut game = Self {
            link,
            view,
            draft: Draft::default(),
            stage: None,
            replay: None,
            selected: None,
            hover: None,
            hover_button: None,
            mouse: Vec2::ZERO,
            cursor: None,
            menu: None,
            aiming: false,
            opening: Some(0.0),
            risen: 0.0,
            panel: Panel::None,
            prefs,
            cam: IsoCamera::new(layout::MAP_CENTRE, layout::HEX),
            canvas: Canvas::new(),
            chrome: Chrome::new(),
            sprites: Sprites::default(),
            text: Text::new(),
            bank,
            lessons: Lessons::new(),
            log: Vec::new(),
            clock: 0.0,
            hazards: Vec::new(),
            message: None,
            staggered_seen: false,
            nights: 0,
            hold: 0.0,
            details: false,
        };
        game.bank.volume = game.prefs.volume;
        game
    }

    fn new_night(telegraphs: bool, nights: u64) -> (LocalLink<Run>, View) {
        let settings = Settings {
            telegraphs,
            seed: Settings::default().seed ^ nights.wrapping_mul(0x9E37_79B9_7F4A_7C15),
        };
        let mut link = LocalLink::new(Host::new(Run::new(settings)), PLAYER);
        link.send(ToHost::Look);
        let view = match link.poll() {
            Some(FromHost::View(v)) => v,
            _ => link.host.authority().view(PLAYER),
        };
        (link, view)
    }

    fn restart(&mut self, telegraphs: bool) {
        self.nights += 1;
        self.prefs.telegraphs = telegraphs;
        let (link, view) = Self::new_night(telegraphs, self.nights);
        self.link = link;
        self.view = view;
        self.draft = Draft::default();
        self.stage = None;
        self.replay = None;
        self.selected = None;
        self.close_menu();
        self.risen = 0.0;
        self.panel = Panel::None;
        self.log.clear();
        self.bank.play("go", 0.6);
    }

    /// Whether Escape is the game's own this frame.
    #[must_use]
    pub fn wants_escape(&self) -> bool {
        self.menu.is_some()
            || self.aiming
            || self.panel != Panel::None
            || self.lessons.current.is_some() && self.opening.is_none()
            || self.selected.is_some() && self.stage.is_none()
    }

    fn close_menu(&mut self) {
        self.menu = None;
        self.aiming = false;
    }

    /// Stop anything that would go on sounding.
    pub fn leave(&mut self) {
        self.bank.stop_loops();
    }

    const fn planning(&self) -> bool {
        self.stage.is_none() && !self.view.finished && self.opening.is_none()
    }

    // ------------------------------------------------------------ update

    /// One frame, `dt` seconds long.
    pub fn update(&mut self, dt: f32) {
        let vp = Viewport::current();
        self.clock += dt;
        // The first frame can be a long one; the island should not miss it.
        self.risen += dt.min(0.05);
        self.bank.frame();
        self.text.large = self.prefs.large_text;
        if let Some((_, age)) = &mut self.message {
            *age += dt;
            if *age > 1.6 {
                self.message = None;
            }
        }
        let (mx, my) = mouse_position();
        self.mouse = canvas::from_screen(vp, vec2(mx, my));
        let pressed = is_mouse_button_pressed(MouseButton::Left)
            || is_mouse_button_pressed(MouseButton::Right)
            || get_char_pressed().is_some()
            || [
                KeyCode::Space,
                KeyCode::Enter,
                KeyCode::Tab,
                KeyCode::Escape,
                KeyCode::Left,
                KeyCode::Right,
                KeyCode::Up,
                KeyCode::Down,
            ]
            .into_iter()
            .any(is_key_pressed);
        if pressed && !self.bank.unlocked() {
            self.bank.unlock();
        }
        if self.bank.unlocked() {
            self.bank.start_loop("night", 0.5);
        }
        self.cam.update(dt, self.prefs.reduced_motion);
        self.follow(dt);

        let before_button = self.hover_button;
        self.hover_button = self.button_at(self.mouse);
        if self.hover_button.is_some() && self.hover_button != before_button {
            self.bank.play("hover", 0.25);
        }
        // The icon over a cell stands for the cell, wherever it is drawn.
        self.hover = if self.hover_button.is_none() && Self::on_map(self.mouse) {
            self.mark_at(self.mouse).or_else(|| self.pick(self.mouse))
        } else {
            None
        };
        if let Some(age) = &mut self.opening {
            *age += dt;
            if pressed && !is_key_pressed(KeyCode::Escape) && *age > 0.4 {
                self.opening = None;
                self.risen = self.risen.max(world::RISEN);
                self.bank.play("go", 0.6);
            }
            return;
        }

        self.keys();
        if is_mouse_button_pressed(MouseButton::Left) {
            self.click();
        }
        if is_mouse_button_pressed(MouseButton::Right) && self.planning() {
            self.undo();
        }

        self.play(dt);
        if self.planning() {
            self.hazards = self.draft.hazards(&self.view);
        }
        if !self.view.finished {
            let cx = lessons::Context {
                view: &self.view,
                draft: &self.draft,
                selected: self.selected,
                staggered: self.stage.as_ref().is_some_and(|s| !s.cut.is_empty()),
                playing: self.stage.is_some(),
            };
            if self.lessons.update(&cx, dt).is_some() {
                self.bank.play("lesson", 0.5);
            }
        }
    }

    /// Keep the awake crew in the middle of the map's window, easing.
    fn follow(&mut self, dt: f32) {
        if self.stage.is_some() {
            return;
        }
        let crew: Vec<(f32, f32)> = self
            .view
            .crew()
            .filter(|t| !t.asleep)
            .map(|t| t.at.to_plane())
            .collect();
        if crew.is_empty() {
            return;
        }
        let n = crew.len() as f32;
        let (x, y) = crew
            .iter()
            .fold((0.0, 0.0), |a, b| (a.0 + b.0 / n, a.1 + b.1 / n));
        // Pull halfway toward the map's own centre so the edges stay in view.
        let (x, y) = (x * 0.6, y * 0.6);
        let now = self.cam.project(x, y, 1.0);
        let want = layout::MAP_CENTRE + vec2(0.0, 6.0);
        let target = self.cam.centre + (want - now);
        let k = if self.prefs.reduced_motion {
            1.0
        } else {
            1.0 - (-dt * 3.0).exp()
        };
        self.cam.centre += (target - self.cam.centre) * k;
        self.cam.centre = self.cam.centre.round();
    }

    fn on_map(p: Vec2) -> bool {
        p.y > 26.0 && p.y < layout::TIMELINE.y - 2.0
    }

    fn pick(&self, p: Vec2) -> Option<Hex> {
        let board = self.scene_board();
        let known: Vec<(Hex, f32)> = board
            .iter()
            .filter(|(h, c)| {
                // Unseen land can be pointed at too: there is something
                // under the cloud, if not yet anything to say about it.
                c.ground != wnrpg_lantern::map::Ground::Void
                    || !self.prefs.omniscient && !self.view.knows(*h)
            })
            .map(|(h, c)| (h, f32::from(c.height)))
            .collect();
        self.cam.pick(p, known.into_iter())
    }

    fn scene_board(&self) -> &wnrpg_lantern::map::Board {
        if self.prefs.omniscient {
            &self.link.host.authority().board
        } else {
            self.stage.as_ref().map_or(&self.view.board, |s| &s.board)
        }
    }

    fn keys(&mut self) {
        if is_key_pressed(KeyCode::Q) {
            self.turn(-1);
        }
        if is_key_pressed(KeyCode::E) {
            self.turn(1);
        }
        if is_key_pressed(KeyCode::LeftAlt) || is_key_pressed(KeyCode::RightAlt) {
            self.details = !self.details;
            self.bank.play("open", 0.4);
        }
        if is_key_pressed(KeyCode::L) {
            self.toggle_panel(Panel::Log);
        }
        if is_key_pressed(KeyCode::O) {
            self.toggle_panel(Panel::Settings);
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.menu.is_some() || self.aiming {
                self.close_menu();
            } else if self.panel != Panel::None {
                self.panel = Panel::None;
                self.bank.play("close", 0.5);
            } else if self.lessons.current.is_some() {
                self.lessons.dismiss();
            } else {
                self.selected = None;
            }
        }
        if self.stage.is_some() {
            if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                self.skip();
            }
            return;
        }
        if self.view.finished {
            if is_key_pressed(KeyCode::Enter) {
                self.restart(self.view.settings.telegraphs);
            }
            return;
        }
        if is_key_pressed(KeyCode::R) {
            self.watch_again();
        }
        // Developer's fast-forward: play the round as planned, unwatched.
        if is_key_pressed(KeyCode::F8) {
            self.go();
            self.skip();
        }
        if let Some(menu) = self.menu.clone() {
            for (i, key) in [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
                KeyCode::Key6,
            ]
            .into_iter()
            .enumerate()
            {
                if is_key_pressed(key) {
                    if let Some(c) = menu.choices.get(i) {
                        self.choose(menu.cell, *c);
                    }
                    return;
                }
            }
        } else {
            for (i, key) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
                .into_iter()
                .enumerate()
            {
                if is_key_pressed(key) {
                    self.select_row(i);
                }
            }
        }
        if is_key_pressed(KeyCode::Tab) {
            let ids = self.crew_ids();
            let next = self
                .selected
                .and_then(|s| ids.iter().position(|i| *i == s))
                .map_or(0, |p| (p + 1) % ids.len().max(1));
            self.select_row(next);
        }
        if is_key_pressed(KeyCode::Space) {
            self.go();
        }
        if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Z) {
            self.undo();
        }
        if is_key_pressed(KeyCode::X) {
            self.wait();
        }
        if is_key_pressed(KeyCode::C) {
            self.clear();
        }
        // The keyboard cursor: arrows walk it across the map as drawn.
        let arrows = [
            (KeyCode::Left, vec2(-1.0, 0.0)),
            (KeyCode::Right, vec2(1.0, 0.0)),
            (KeyCode::Up, vec2(0.0, -1.0)),
            (KeyCode::Down, vec2(0.0, 1.0)),
        ];
        for (key, dir) in arrows {
            if is_key_pressed(key) {
                let from = self
                    .cursor
                    .or_else(|| self.selected.map(|id| self.draft.end(&self.view, id)))
                    .unwrap_or(Hex::ORIGIN);
                // Up and down zig-zag between the two diagonals.
                let want = if dir.y == 0.0 {
                    dir
                } else {
                    let lean = if (from.r + i32::from(dir.y > 0.0)) % 2 == 0 {
                        0.6
                    } else {
                        -0.6
                    };
                    vec2(lean, dir.y)
                };
                let next = from.step(self.cam.nearest_dir(want));
                let land = self.scene_board().get(next).is_some_and(|c| {
                    c.ground != wnrpg_lantern::map::Ground::Void || !self.view.knows(next)
                });
                if land {
                    self.cursor = Some(next);
                    self.bank.play("hover", 0.3);
                }
            }
        }
        if is_key_pressed(KeyCode::Enter) {
            if let Some(c) = self.cursor {
                self.cell(c);
            }
        }
    }

    fn toggle_panel(&mut self, p: Panel) {
        self.panel = if self.panel == p { Panel::None } else { p };
        self.bank.play(
            if self.panel == Panel::None {
                "close"
            } else {
                "open"
            },
            0.5,
        );
    }

    fn turn(&mut self, by: i32) {
        self.cam.rotate(by);
        self.bank.play("rotate", 0.5);
    }

    fn select_row(&mut self, i: usize) {
        if let Some(&id) = self.crew_ids().get(i) {
            self.select(id);
        }
    }

    fn select(&mut self, id: TokenId) {
        if self.selected != Some(id) {
            self.selected = Some(id);
            self.cursor = None;
            self.close_menu();
            self.bank.play("select", 0.6);
        }
    }

    fn deny(&mut self, why: &str) {
        self.bank.play("deny", 0.6);
        self.message = Some((why.to_owned(), 0.0));
    }

    fn click(&mut self) {
        self.message = None;
        // A click anywhere puts a note away. If the note is a comment, the
        // click then goes on to do whatever it was for; if it is an
        // instruction, only a click on nothing dismisses it, since the rest
        // may be someone following it.
        let note = self.lessons.current.map(|(l, _)| l);
        if note.is_some_and(|l| !l.instructs()) && self.hover_button != Some(Button::Lesson) {
            self.lessons.dismiss();
            if self.stage.is_some() {
                // ...except here, where it would skip what the note is about.
                return;
            }
        }
        if let Some(menu) = self.menu.take() {
            if let Some(i) = self.menu_index(&menu, self.mouse) {
                self.choose(menu.cell, menu.choices[i]);
                return;
            }
            if self.hover_button.is_none() {
                return;
            }
        }
        if let Some(b) = self.hover_button {
            self.press(b);
            return;
        }
        if self.panel != Panel::None {
            self.panel = Panel::None;
            return;
        }
        if self.stage.is_some() {
            self.skip();
            return;
        }
        if let Some(h) = self.hover {
            self.cell(h);
        } else {
            self.aiming = false;
            self.lessons.dismiss();
        }
    }

    fn press(&mut self, b: Button) {
        match b {
            Button::TurnLeft => self.turn(-1),
            Button::TurnRight => self.turn(1),
            Button::Settings => self.toggle_panel(Panel::Settings),
            Button::Log => self.toggle_panel(Panel::Log),
            Button::Go => {
                if self.stage.is_some() {
                    self.skip();
                } else {
                    self.go();
                }
            }
            Button::Undo => self.undo(),
            Button::Wait => self.wait(),
            Button::Clear => self.clear(),
            Button::Row(i) => self.select_row(i),
            Button::Setting(i) => self.setting(i),
            Button::Again => self.restart(self.view.settings.telegraphs),
            Button::AgainFlipped => self.restart(!self.view.settings.telegraphs),
            Button::Close => {
                self.panel = Panel::None;
                self.bank.play("close", 0.5);
            }
            Button::Lesson => self.lessons.dismiss(),
            Button::Details => {
                self.details = !self.details;
                self.bank.play("open", 0.4);
            }
            Button::Status(..) | Button::Gauge | Button::Aspiration => {}
        }
    }

    fn setting(&mut self, i: usize) {
        match i {
            0 => self.prefs.telegraphs = !self.prefs.telegraphs,
            1 => {
                self.prefs.speed = match self.prefs.speed {
                    s if s < 0.9 => 1.0,
                    s if s < 1.9 => 2.0,
                    _ => 0.5,
                }
            }
            2 => self.prefs.reduced_motion = !self.prefs.reduced_motion,
            3 => self.prefs.large_text = !self.prefs.large_text,
            4 => self.lessons.enabled = !self.lessons.enabled,
            5 => {
                self.prefs.volume = match self.prefs.volume {
                    v if v <= 0.01 => 0.8,
                    v if v > 0.6 => 0.4,
                    _ => 0.0,
                };
                self.bank.volume = self.prefs.volume;
                self.bank.loop_volume("night", 0.5);
            }
            6 => self.prefs.omniscient = !self.prefs.omniscient,
            _ => {}
        }
        self.bank.play("act", 0.5);
        if i == 0 && self.view.round == 1 && !self.draft.any() {
            // Nothing played yet: switch now rather than next night.
            self.nights = self.nights.wrapping_sub(1);
            self.restart(self.prefs.telegraphs);
        }
    }

    /// The cell clicked or entered: select, act, or walk. What it can mean
    /// is worked out in [`choices`].
    fn cell(&mut self, h: Hex) {
        if !self.planning() {
            return;
        }
        let other = self.crew_at(h);
        let Some(sel) = self.selected else {
            if let Some(id) = other {
                self.select(id);
            }
            return;
        };
        if std::mem::take(&mut self.aiming) {
            let spots = choices::set_down(&self.draft, &self.view, sel);
            if let Some((_, a)) = spots.into_iter().find(|(at, _)| *at == h) {
                self.act(a);
            }
            return;
        }
        let on_offer = choices::at(&self.draft, &self.view, sel, h);
        // Clicking another crew member selects them, unless there is
        // something to do there besides shoving them.
        let only_shoves = on_offer.iter().all(|c| {
            matches!(
                c,
                Choice::Act(Action::Shove(_) | Action::Heave(_))
                    | Choice::Spent(Action::Shove(_) | Action::Heave(_))
            )
        });
        let live = on_offer.iter().filter(|c| c.live()).count();
        let own = h == self.draft.end(&self.view, sel);
        if live > 0 && !(other.is_some() && only_shoves) {
            if live == 1 && !own {
                self.choose(h, on_offer[0]);
            } else {
                self.menu = Some(Menu {
                    cell: h,
                    choices: on_offer,
                });
                self.bank.play("open", 0.4);
            }
            return;
        }
        if let Some(id) = other {
            self.select(id);
        } else if !on_offer.is_empty() {
            self.deny(SPENT);
        } else if own {
            self.deny("No ticks left");
        } else {
            self.walk(h);
        }
    }

    fn walk(&mut self, h: Hex) {
        let Some(sel) = self.selected else {
            return;
        };
        if self.view.token(sel).is_some_and(|t| !t.active()) {
            self.deny("Can't act");
            return;
        }
        if self.draft.walk_to(&self.view, sel, h) {
            let n = self.draft.plan(sel).steps.len().clamp(1, 4);
            self.bank
                .play(["plot-1", "plot-2", "plot-3", "plot-4"][n - 1], 0.6);
        } else if !Draft::up(&self.view, sel) {
            self.deny(self.out_of_it(sel));
        } else if self.draft.ticks_left(sel) == 0 || self.draft.moves_left(&self.view, sel) == 0 {
            self.deny("No steps left");
        } else {
            self.deny("Can't get there");
        }
    }

    /// The crew member, other than whoever is selected, standing at (or
    /// planning to end at) a cell. The cell the selected one started from is
    /// a cell like any other: somewhere to walk back to.
    fn crew_at(&self, h: Hex) -> Option<TokenId> {
        let others = || self.view.crew().filter(|t| Some(t.id) != self.selected);
        others()
            .find(|t| t.at == h)
            .or_else(|| others().find(|t| self.draft.end(&self.view, t.id) == h))
            .map(|t| t.id)
    }

    fn choose(&mut self, cell: Hex, c: Choice) {
        self.menu = None;
        match c {
            Choice::Act(a) => self.act(a),
            Choice::SetDown => {
                self.aiming = true;
                self.bank.play("open", 0.4);
            }
            Choice::Walk => self.walk(cell),
            Choice::Wait => self.wait(),
            Choice::Spent(_) => self.deny(SPENT),
        }
    }

    fn act(&mut self, a: Action) {
        self.close_menu();
        let Some(sel) = self.selected else { return };
        if self.draft.act(&self.view, sel, a) {
            self.bank.play("act", 0.7);
        } else {
            self.deny("Not now");
        }
    }

    fn undo(&mut self) {
        if self.menu.is_some() || self.aiming {
            self.close_menu();
            return;
        }
        if let Some(sel) = self.selected {
            if self.draft.undo(sel) {
                self.bank.play("undo", 0.6);
            }
        }
    }

    /// Why nobody can plan for this one, in the word for what wakes them.
    fn out_of_it(&self, id: TokenId) -> &'static str {
        if self.view.token(id).is_some_and(|t| t.down) {
            "Down. Rally!"
        } else {
            "Asleep. Rally!"
        }
    }

    fn wait(&mut self) {
        if let Some(sel) = self.selected {
            if !Draft::up(&self.view, sel) {
                self.deny(self.out_of_it(sel));
            } else if self.draft.wait(sel) {
                self.bank.play("plot-1", 0.5);
            } else {
                self.deny("No ticks left");
            }
        }
    }

    fn clear(&mut self) {
        if let Some(sel) = self.selected {
            self.draft.clear(sel);
            self.bank.play("undo", 0.6);
        }
    }

    // ------------------------------------------------------------ rounds

    fn go(&mut self) {
        if !self.planning() {
            return;
        }
        let orders = self.draft.orders(&self.view);
        let mut plans: BTreeMap<TokenId, Plan<Action>> = orders.plans.iter().cloned().collect();
        for (id, p) in &self.view.intents {
            plans.insert(*id, p.clone());
        }
        self.link.send(ToHost::Submit(orders));
        self.bank.play("go", 0.8);
        while let Some(msg) = self.link.poll() {
            match msg {
                FromHost::Resolved { events, view } => {
                    let before = self.view.clone();
                    for e in &events {
                        let kinds = |id: TokenId| {
                            view.token(id).or_else(|| before.token(id)).map(|t| t.kind)
                        };
                        if let Some(l) = log::line(&before, &e.beat, &kinds) {
                            if !matches!(e.beat, Beat::Tick(_)) {
                                self.log.push(format!("Round {}: {l}", e.round));
                            }
                        }
                    }
                    self.staggered_seen |= events
                        .iter()
                        .any(|e| matches!(e.beat, Beat::Staggered { .. }));
                    self.stage = Some(Stage::new(&before, &events, view.clone(), &plans));
                    self.replay = Some(Replay {
                        before,
                        events,
                        after: view,
                        plans: plans.clone(),
                    });
                    self.close_menu();
                    self.hold = 0.0;
                }
                FromHost::Rejected(why) => self.deny(&why),
                _ => {}
            }
        }
    }

    fn watch_again(&mut self) {
        if let Some(r) = &self.replay {
            self.stage = Some(Stage::new(&r.before, &r.events, r.after.clone(), &r.plans));
            self.hold = 0.0;
        }
    }

    fn skip(&mut self) {
        if let Some(s) = &mut self.stage {
            s.skip();
        }
    }

    fn play(&mut self, dt: f32) {
        let Some(stage) = &mut self.stage else { return };
        // The first round plays slower, so its ticks can be followed.
        let first = if self.view.round == 1 { 0.6 } else { 1.0 };
        let began = stage.update(dt * self.prefs.speed * first, self.prefs.reduced_motion);
        let kinds: BTreeMap<TokenId, Kind> = stage
            .puppets
            .iter()
            .map(|p| (p.token.id, p.token.kind))
            .chain(stage.after.tokens.iter().map(|t| (t.id, t.kind)))
            .collect();
        for b in &began {
            if let Some((name, vol)) = sfx::for_beat(
                b,
                |id| kinds.get(&id).copied(),
                |h| stage.board.at(h).ground,
            ) {
                self.bank.play(name, vol);
            }
        }
        if stage.done() {
            self.hold += dt;
            if self.hold > 0.35 || stage.fx.is_empty() {
                let after = stage.after.clone();
                self.stage = None;
                self.view = after;
                self.draft = Draft::default();
                self.cursor = None;
                if self.view.finished {
                    self.bank.play("dawn", 0.8);
                    self.selected = None;
                } else if self
                    .selected
                    .is_none_or(|s| self.view.token(s).is_none_or(|t| !t.active()))
                {
                    self.selected = self.view.crew().find(|t| t.active()).map(|t| t.id);
                }
            }
        }
    }

    // ------------------------------------------------------------ hover cards

    /// The hover card for whatever is under the pointer: a name, what is
    /// true of it, and a demo of what it does.
    fn hover_card(&self) -> Option<hud::Card> {
        use self::demo::Demo;
        if let Some(b) = self.hover_button {
            return self.button_card(b);
        }
        if self.panel != Panel::None || self.view.finished && self.stage.is_none() {
            return None;
        }
        if let Some(menu) = &self.menu {
            // The names are on the menu; this only acts out the one pointed at.
            let i = self.menu_index(menu, self.mouse)?;
            let (a, title) = match menu.choices[i] {
                Choice::Act(a) => (a, ""),
                Choice::Spent(a) => (a, SPENT),
                Choice::SetDown => (Action::Drop(Dir::E), ""),
                Choice::Walk | Choice::Wait => return None,
            };
            let mut c = hud::Card::text(title);
            c.colour = overlay::action_colour(a);
            c.demo = Some(Demo::for_action(a));
            return Some(c);
        }
        let h = self.hover?;
        if self.aiming {
            return None;
        }
        // An action offered here comes first: it is what a click would do.
        if let Some(sel) = self.selected.filter(|_| self.planning()) {
            let stands = self.view.token(sel).is_some_and(|t| t.at == h);
            let on_offer = choices::at(&self.draft, &self.view, sel, h);
            let first = on_offer.iter().find_map(|c| match c {
                Choice::Act(a) | Choice::Spent(a) => Some(*a),
                Choice::SetDown => Some(Action::Drop(Dir::E)),
                _ => None,
            });
            if let Some(first) = first.filter(|_| !stands) {
                let names: Vec<&str> = on_offer
                    .iter()
                    .filter(|c| c.live())
                    .map(|c| c.name())
                    .collect();
                let mut c = hud::Card::text(if names.is_empty() {
                    format!("{}: {SPENT}", first.name())
                } else {
                    names.join(" / ")
                });
                c.colour = overlay::action_colour(first);
                c.demo = Some(Demo::for_action(first));
                return Some(c);
            }
        }
        let puppets = self.scene_puppets();
        if let Some(p) = puppets.iter().find(|p| {
            p.token.covers(h)
                && (self.view.sees(h) || p.token.owner.is_some() || self.prefs.omniscient)
        }) {
            let t = &p.token;
            let mut c = hud::Card::text(t.kind.name());
            c.colour = p.colour();
            c.statuses = status::of(t);
            c.demo = Demo::for_kind(t.kind);
            c.rows = hud::trade(t.kind);
            if t.cargo > 0 {
                c.rows
                    .push((art::icon::LOAD, BANANA, format!("{} aboard", t.cargo)));
            }
            return Some(c);
        }
        let cell = self.scene_board().at(h);
        let name = if cell.fire {
            Some("Fire")
        } else {
            match cell.feature {
                Feature::Lantern { fuel: 0 } => Some("Lantern"),
                Feature::Lantern { .. } => Some("Lantern, lit"),
                Feature::Crate => Some("Crate"),
                Feature::Briar { crate_inside: true } => Some("Briar, crate inside"),
                Feature::Briar { .. } => Some("Briar"),
                Feature::Depot => Some("Depot"),
                Feature::Camp => Some("Camp"),
                Feature::Bell => Some("Night bell"),
                Feature::Beacon { lit: true } => Some("Beacon, lit"),
                Feature::Beacon { lit: false } => Some("Beacon"),
                Feature::Stone => Some("Stone"),
                Feature::None if cell.switch.is_some() => Some("Switch"),
                Feature::None => None,
            }
        }?;
        let mut c = hud::Card::text(name);
        c.demo = Demo::for_feature(cell.feature, cell.fire)
            .or_else(|| cell.switch.map(|_| Demo::Switch));
        Some(c)
    }

    /// Where the icon over a cell floats: clear of whatever is standing there.
    fn mark_point(&self, h: Hex) -> Vec2 {
        let cell = self.scene_board().at(h);
        let someone = self.view.tokens.iter().any(|t| t.at == h && !t.gone)
            || self
                .selected
                .is_some_and(|sel| self.draft.end(&self.view, sel) == h);
        let up = match cell.feature {
            _ if someone => 24.0,
            Feature::Lantern { .. } | Feature::Beacon { .. } | Feature::Bell => 22.0,
            Feature::Crate | Feature::Depot | Feature::Camp => 17.0,
            _ => 11.0,
        };
        self.cam.cell(h, f32::from(cell.height)) - vec2(0.0, up)
    }

    /// What is on offer for whoever is selected, cell by cell.
    fn marks(&self) -> Vec<(Hex, Vec<Choice>)> {
        match self.selected {
            Some(sel) if self.planning() && !self.aiming && self.menu.is_none() => {
                choices::marks(&self.draft, &self.view, sel)
            }
            _ => Vec::new(),
        }
    }

    /// The cell whose icon is under a canvas point.
    fn mark_at(&self, p: Vec2) -> Option<Hex> {
        self.marks()
            .into_iter()
            .map(|(h, _)| (self.mark_point(h).distance(p), h))
            .filter(|(d, _)| *d < 8.5)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, h)| h)
    }

    /// Where the menu opens: beside its cell, inside the map's window.
    fn menu_rect(&self, menu: &Menu) -> Rect {
        let names = menu.choices.iter().map(|c| self.text.width(c.name(), 1));
        let w = names.fold(0.0, f32::max) + 34.0;
        let h = menu.choices.len() as f32 * MENU_ROW + 6.0;
        let p = self.cam.cell(
            menu.cell,
            f32::from(self.scene_board().at(menu.cell).height),
        );
        let x = if p.x + 12.0 + w > canvas::W - 4.0 {
            p.x - 12.0 - w
        } else {
            p.x + 12.0
        };
        let y = (p.y - 10.0 - h / 2.0)
            .min(layout::TIMELINE.y - 4.0 - h)
            .max(28.0);
        Rect::new(x.round(), y.round(), w, h)
    }

    fn menu_index(&self, menu: &Menu, p: Vec2) -> Option<usize> {
        let r = self.menu_rect(menu);
        (0..menu.choices.len())
            .find(|i| Rect::new(r.x, r.y + 3.0 + *i as f32 * MENU_ROW, r.w, MENU_ROW).contains(p))
    }

    fn scene_puppets(&self) -> Vec<Puppet> {
        if let Some(s) = &self.stage {
            return s.puppets.clone();
        }
        if self.prefs.omniscient {
            let run = self.link.host.authority();
            return puppets(&run.tokens, &run.board);
        }
        puppets(&self.view.tokens, &self.view.board)
    }

    // ------------------------------------------------------------ draw

    /// Paint the frame.
    pub fn draw(&self) {
        let vp = Viewport::current();
        self.canvas.begin(NIGHT);
        self.draw_sky();
        let mut cam = self.cam;
        if let Some(s) = &self.stage {
            if s.shake > 0.0 && !self.prefs.reduced_motion {
                let k = s.shake * 2.0;
                cam.centre += vec2(
                    ((self.clock * 70.0).sin() * k).round(),
                    ((self.clock * 53.0).cos() * k * 0.5).round(),
                );
            }
        }
        let puppets = self.scene_puppets();
        let omni_run;
        let (board, sight) = if self.prefs.omniscient {
            omni_run = self.link.host.authority();
            (&omni_run.board, &self.view.sight)
        } else if let Some(s) = &self.stage {
            (&s.board, &s.sight)
        } else {
            (&self.view.board, &self.view.sight)
        };
        let scene = Scene {
            board,
            sight,
            puppets: &puppets,
            omniscient: self.prefs.omniscient,
            rise: if self.prefs.reduced_motion {
                f32::INFINITY
            } else {
                self.risen
            },
            wash: &self.washes(),
        };
        world::draw(&scene, &cam, &self.chrome, &self.sprites, self.clock);
        // The drawing board's rules, down the sides and nowhere else.
        let unit = cam.size * crate::kit::iso::SQUASH / 2.0;
        let bottom = layout::TIMELINE.y - 4.0;
        ruler(0.0, (40.0, bottom), cam.centre.y, unit, 1.0);
        ruler(canvas::W, (34.0, bottom), cam.centre.y, unit, -1.0);
        if let Some(age) = self.opening {
            self.draw_opening(age);
            self.draw_veil();
            self.canvas.end(vp);
            return;
        }
        if self.planning() {
            self.draw_plans(&cam, board);
        } else if let Some(s) = &self.stage {
            let tick = s.playhead().floor() as u8;
            for (id, (trail, colour)) in &s.ghosts {
                let from = s.cut.get(id).map_or(tick, |c| (*c + 1).max(tick));
                for (k, h) in trail.iter().enumerate().skip(usize::from(from)) {
                    let p = cam.cell(*h, f32::from(board.at(*h).height));
                    crate::kit::chrome::hex_pip(p, 2.0, false, alpha(*colour, 0.5));
                    let _ = k;
                }
            }
            overlay::effects(&cam, &self.sprites, &self.text, &s.fx, Self::ledger_point());
            // Call out each tick as it starts: big while the player is
            // still learning what a tick is, quieter after.
            let head = s.playhead();
            if head < f32::from(wnrpg_lantern::run::TICKS) {
                let pop = (1.0 - head.fract() * 4.0).max(0.0);
                let scale = if self.view.round <= 2 { 3 } else { 2 };
                let side = 10.0 + 8.0 * f32::from(scale);
                let chip = Rect::new(200.0 - side / 2.0, 6.0 - pop * 2.0, side, side);
                self.chrome.panel(chip, BANANA, self.clock);
                self.text.put(
                    &format!("{}", head.floor() as u8 + 1),
                    vec2(201.0, chip.y + (side + 7.0 * f32::from(scale)) / 2.0),
                    scale,
                    mix(BANANA, ICE, pop),
                    crate::kit::text::Align::Centre,
                );
            }
        }
        if self.details {
            self.draw_details(&cam, board, &puppets);
        }
        self.draw_hud();
        self.draw_menu();
        self.draw_cards();
        if let Some(s) = &self.stage {
            if s.flash > 0.0 {
                rect(0.0, 0.0, canvas::W, canvas::H, alpha(ICE, s.flash * 0.35));
            }
        }
        self.draw_veil();
        self.canvas.end(vp);
    }

    /// Fade in from the dark as a night begins.
    fn draw_veil(&self) {
        let a = 1.0 - self.risen / 0.9;
        if a > 0.0 {
            rect(0.0, 0.0, canvas::W, canvas::H, alpha(NIGHT, a));
        }
    }

    /// The title: what the game is called, how long a night is, and the four
    /// things there are to do with one. Waits for a click.
    fn draw_opening(&self, age: f32) {
        use crate::kit::text::Align;
        let shown = |from: f32| ((age - from) / 0.6).clamp(0.0, 1.0);
        let put = |s: &str, at: Vec2, scale: u8, c: Color, from: f32| {
            self.text
                .put(s, at, scale, alpha(c, c.a * shown(from)), Align::Centre);
        };
        put("LANTERN LINE", vec2(200.0, 30.0), 3, BANANA, 0.5);
        put("Nine rounds until dawn.", vec2(200.0, 44.0), 1, ICE, 1.0);
        if shown(1.5) <= 0.0 {
            return;
        }
        let r = Rect::new(34.0, 218.0, 332.0, 62.0);
        self.chrome.panel(r, BANANA, self.clock);
        for (i, line) in Line::ALL.into_iter().enumerate() {
            let (col, row) = ((i % 2) as f32, (i / 2) as f32);
            let at = vec2(r.x + 18.0 + col * 166.0, r.y + 14.0 + row * 16.0);
            overlay::badge(
                &self.sprites,
                hud::line_icon(line),
                at,
                hud::line_colour(line),
                true,
            );
            self.text
                .put(line.calling(), at + vec2(12.0, 4.0), 1, ICE, Align::Left);
        }
        put(
            "No orders. The night asks for more of what you do.",
            vec2(200.0, r.y + 54.0),
            1,
            LAVENDER,
            1.5,
        );
        let blink = 0.55 + 0.45 * (self.clock * 3.0).sin();
        put(
            "Click to begin",
            vec2(200.0, 293.0),
            1,
            alpha(BANANA, blink),
            1.5,
        );
    }

    fn draw_sky(&self) {
        // wirenook's sky, at night: violet high, deep blue low, and the
        // wave field of sparkles, gently twinkling.
        let storm = f32::from(self.view.round.saturating_sub(1)) / 8.0;
        for i in 0..30 {
            let t = i as f32 / 29.0;
            let c = mix(
                mix(NIGHT_VIOLET, Color::new(0.25, 0.05, 0.3, 1.0), storm * 0.5),
                NIGHT,
                t,
            );
            rect(0.0, t * canvas::H, canvas::W, canvas::H / 29.0 + 1.0, c);
        }
        for i in 0..70u32 {
            let h = world::cell_hash(Hex::new(i as i32, 7), 99);
            let x = (h % 400) as f32;
            let y = ((h >> 9) % 300) as f32;
            let tw =
                ((self.clock * (0.6 + (h % 7) as f32 * 0.2) + i as f32).sin() * 0.5 + 0.5).powi(3);
            let c = if i % 5 == 0 { PINK } else { LAVENDER };
            if i % 9 == 0 {
                sparkle(vec2(x, y), 1.0 + tw * 2.0, alpha(c, 0.3 + 0.6 * tw));
            } else {
                crate::kit::pixel::dot(vec2(x, y), alpha(c, 0.2 + 0.5 * tw));
            }
        }
        // A faint band of stripes across the sky, after the press kit.
        for k in 0..6 {
            let y = 200.0 + k as f32 * 3.0;
            rect(0.0, y, canvas::W, 1.0, alpha(NIGHT_HIGH, 0.5));
        }
    }

    fn draw_plans(&self, cam: &IsoCamera, board: &wnrpg_lantern::map::Board) {
        let f = &self.view.forecast;
        // Next round's forecasts are a detail; this round's are not.
        let briar: Vec<(Hex, u8)> = f
            .briar
            .iter()
            .copied()
            .filter(|(_, n)| *n == 0 || self.details)
            .collect();
        let tram: Vec<_> = f
            .tram
            .iter()
            .filter(|t| t.round == 0 || self.details)
            .cloned()
            .collect();
        // Where someone can walk goes under everything else.
        if let Some(sel) = self.selected.filter(|_| !self.aiming) {
            overlay::reachable(
                cam,
                board,
                &self.draft.reachable(&self.view, sel),
                self.crew_colour(sel),
            );
        }
        self.draw_switches(cam, board);
        overlay::briar_forecast(cam, board, &self.sprites, &briar, self.clock);
        overlay::fire_forecast(cam, board, &f.fire, self.clock);
        let front = self
            .view
            .tokens
            .iter()
            .find(|t| t.kind == Kind::Tram && self.view.sees(t.at))
            .map(|t| t.at);
        overlay::tram_forecast(cam, board, &self.text, front, &tram, self.clock);
        for (id, plan) in &self.view.intents {
            if let Some(t) = self.view.token(*id) {
                let c = Puppet::new(t, board, None).colour();
                overlay::trail(
                    cam,
                    board,
                    &self.sprites,
                    &self.text,
                    t.at,
                    plan,
                    c,
                    true,
                    0,
                    self.clock,
                );
            }
        }
        for t in self.view.crew() {
            let plan = self.draft.plan(t.id);
            let colour = art::crew_colour(world::crew_index(t.kind));
            overlay::trail(
                cam,
                board,
                &self.sprites,
                &self.text,
                t.at,
                &plan,
                colour,
                false,
                0,
                self.clock,
            );
        }
        for t in self.view.crew() {
            for h in self.draft.dark_steps(&self.view, t.id) {
                let p = cam.cell(h, f32::from(board.at(h).height)) + vec2(8.0, -11.0);
                overlay::guess(&self.text, p);
            }
        }
        for (_, hz) in &self.hazards {
            let at = match hz {
                Hazard::Tram { at, .. } | Hazard::Fire { at } => *at,
            };
            let p = cam.cell(at, f32::from(board.at(at).height)) + vec2(7.0, -10.0);
            overlay::hazard(p, self.clock);
        }
        self.draw_marks(cam, board);
        if let Some(h) = self.hover.or(self.cursor) {
            overlay::cursor(cam, board, h, ICE, self.clock);
        }
    }

    /// What is painted on the ground while planning: the tram's way ahead,
    /// and everywhere whoever is selected could walk, fainter where that is
    /// a guess.
    fn washes(&self) -> BTreeMap<Hex, Color> {
        let mut out = BTreeMap::new();
        if !self.planning() {
            return out;
        }
        if let Some(sel) = self.selected.filter(|_| !self.aiming) {
            let colour = self.crew_colour(sel);
            for h in self.draft.reachable(&self.view, sel) {
                let a = if self.view.knows(h) { 0.2 } else { 0.1 };
                out.insert(h, alpha(colour, a));
            }
        }
        for s in &self.view.forecast.tram {
            if s.round == 0 && !s.halt {
                out.insert(s.at, alpha(mix(crate::kit::palette::TRAM, ICE, 0.35), 0.3));
            }
        }
        out
    }

    fn crew_colour(&self, id: TokenId) -> Color {
        self.view
            .token(id)
            .map_or(ICE, |t| art::crew_colour(world::crew_index(t.kind)))
    }

    /// What can be done and where, for whoever is selected: an icon over
    /// each cell, or, while a crate is being set down, the cells it fits on.
    fn draw_marks(&self, cam: &IsoCamera, board: &wnrpg_lantern::map::Board) {
        let Some(sel) = self.selected else { return };
        if let Some(t) = self.view.token(sel) {
            overlay::cursor(cam, board, t.at, self.crew_colour(sel), self.clock);
        }
        if self.aiming {
            for (h, _) in choices::set_down(&self.draft, &self.view, sel) {
                let hot = self.hover == Some(h) || self.cursor == Some(h);
                let height = f32::from(board.at(h).height);
                let top = cam.corners(h, height, 0.06);
                crate::kit::pixel::fill(&top, alpha(BANANA, if hot { 0.45 } else { 0.2 }));
                crate::kit::pixel::outline(&top, alpha(BANANA, 0.9));
                if hot {
                    overlay::crate_ghost(&self.sprites, cam.cell(h, height));
                }
            }
            return;
        }
        for (h, on_offer) in self.marks() {
            let hot = self.hover == Some(h) || self.cursor == Some(h);
            let bob = if hot {
                -2.0
            } else {
                (self.clock * 2.5 + h.q as f32).sin()
            };
            let p = self.mark_point(h) + vec2(0.0, bob);
            if let Some(second) = on_offer.get(1) {
                // More than one thing to do: more than one badge to see.
                let (rows, colour) = overlay::choice_icon(*second);
                overlay::badge(&self.sprites, rows, p + vec2(7.0, 2.0), colour, true);
            }
            let (rows, colour) = overlay::choice_icon(on_offer[0]);
            overlay::badge(&self.sprites, rows, p, colour, true);
        }
    }

    /// Where the switches send the tram: the one pointed at, and any that a
    /// plan is going to throw.
    fn draw_switches(&self, cam: &IsoCamera, board: &wnrpg_lantern::map::Board) {
        let mut show: BTreeMap<Hex, u8> = BTreeMap::new();
        if let Some(h) = self.hover.or(self.cursor) {
            if let Some(sw) = self.view.board.at(h).switch {
                show.insert(h, sw.state);
            }
        }
        for t in self.view.crew() {
            let mut at = t.at;
            for step in self.draft.plan(t.id).steps {
                match step {
                    Step::Move(d) => at = at.step(d),
                    Step::Act(a @ (Action::Throw | Action::Signal(_))) => {
                        let h = a.target(at);
                        if let Some(sw) = self.view.board.at(h).switch {
                            show.insert(h, sw.state ^ 1);
                        }
                    }
                    _ => {}
                }
            }
        }
        for (h, state) in show {
            // Set to go on round the ring, it has no one line to show.
            let Some((cells, stop)) = self.view.board.spur(h, state) else {
                continue;
            };
            overlay::spur(cam, board, h, &cells, self.clock);
            if let Some(end) = cells.last() {
                let line = match stop {
                    Stop::Depot => Line::Hauler,
                    Stop::Camp => Line::Friend,
                };
                let p = cam.cell(*end, f32::from(board.at(*end).height));
                overlay::badge(
                    &self.sprites,
                    hud::line_icon(line),
                    p + vec2(0.0, -13.0),
                    hud::line_colour(line),
                    true,
                );
            }
        }
    }

    /// Status chips over every token in sight that has any: what Alt shows.
    /// No names; what they are is what they look like.
    fn draw_details(&self, cam: &IsoCamera, board: &wnrpg_lantern::map::Board, puppets: &[Puppet]) {
        // Labels are placed nearest the viewer first and nudged up past
        // any already placed, so a crowd stacks instead of overprinting.
        let mut order: Vec<&Puppet> = puppets.iter().collect();
        order.sort_by(|a, b| {
            cam.depth_xy(b.at.0, b.at.1)
                .total_cmp(&cam.depth_xy(a.at.0, a.at.1))
        });
        let mut placed: Vec<Rect> = Vec::new();
        for p in order {
            let t = &p.token;
            let shown = self.prefs.omniscient || t.owner.is_some() || self.view.sees(t.at);
            if !shown || t.kind == Kind::Tram && !self.view.sees(t.at) {
                continue;
            }
            let mut head = cam.project(p.at.0, p.at.1, f32::from(board.at(t.at).height))
                + vec2(0.0, -24.0 - p.lift);
            let sts = status::of(t);
            if sts.is_empty() {
                continue;
            }
            let w = sts.len() as f32 * 11.0 - 2.0;
            let mut bounds = Rect::new(head.x - w / 2.0, head.y - 10.0, w, 11.0);
            while placed.iter().any(|r| r.overlaps(&bounds)) {
                bounds.y -= 10.0;
                head.y -= 10.0;
            }
            placed.push(bounds);
            for (i, st) in sts.iter().enumerate() {
                let r = Rect::new(
                    (head.x - w / 2.0 + i as f32 * 11.0).round(),
                    head.y - 10.0,
                    9.0,
                    9.0,
                );
                self.chip(r, *st, false);
            }
        }
    }

    /// The choices over a cell, by name.
    fn draw_menu(&self) {
        let Some(menu) = &self.menu else {
            return;
        };
        let r = self.menu_rect(menu);
        self.chrome.panel(r, BANANA, self.clock);
        let hot = self.menu_index(menu, self.mouse);
        for (i, c) in menu.choices.iter().enumerate() {
            let row = Rect::new(r.x, r.y + 3.0 + i as f32 * MENU_ROW, r.w, MENU_ROW);
            let (rows, colour) = overlay::choice_icon(*c);
            let fade = if c.live() { 1.0 } else { 0.35 };
            if hot == Some(i) {
                rect(
                    row.x + 3.0,
                    row.y,
                    row.w - 6.0,
                    row.h,
                    alpha(colour, 0.25 * fade),
                );
            }
            let mid = row.y + row.h / 2.0;
            overlay::badge(
                &self.sprites,
                rows,
                vec2(row.x + 11.0, mid - 0.5),
                alpha(colour, fade),
                false,
            );
            self.text.put(
                c.name(),
                vec2(row.x + 19.0, mid + 3.0),
                1,
                alpha(ICE, fade),
                crate::kit::text::Align::Left,
            );
            self.text.put(
                &format!("{}", i + 1),
                vec2(row.x + row.w - 5.0, mid + 3.0),
                1,
                alpha(LAVENDER, 0.8 * fade),
                crate::kit::text::Align::Right,
            );
        }
    }
}

/// The menu's picture of Lantern Line, drawn straight to the screen:
/// a little floating hexagon of night, a lantern lit at its heart, the
/// tram's lamp coming round. `centre` and `width` are screen pixels.
pub fn emblem(centre: Vec2, width: f32, clock: f32) {
    use macroquad::shapes::{draw_circle, draw_triangle};
    let k = width / 220.0;
    let cam = IsoCamera {
        turn: 0,
        angle: (clock * 0.15).sin() * 0.2,
        centre,
        size: 16.0 * k,
    };
    let level = 6.0 * k / crate::kit::iso::LEVEL;
    let mut cells: Vec<Hex> = Hex::ORIGIN.spiral(2);
    cells.sort_by(|a, b| cam.depth(*a).total_cmp(&cam.depth(*b)));
    for h in cells {
        let edge = h.distance(Hex::ORIGIN) == 2;
        let lit = 1.0 - h.distance(Hex::ORIGIN) as f32 / 3.0;
        let top = cam.corners(h, 0.0, 0.0);
        let drop = vec2(0.0, if edge { 18.0 * k } else { 6.0 * k * level });
        for i in 0..6 {
            let (a, b) = (top[i], top[(i + 1) % 6]);
            draw_triangle(a, b, b + drop, mix(crate::kit::palette::EARTH, NIGHT, 0.3));
            draw_triangle(
                a,
                b + drop,
                a + drop,
                mix(crate::kit::palette::EARTH, NIGHT, 0.3),
            );
        }
        let c = mix(
            crate::kit::palette::GRASS_DARK,
            crate::kit::palette::GRASS_LIT,
            lit * 0.8,
        );
        for i in 1..5 {
            draw_triangle(top[0], top[i], top[i + 1], c);
        }
    }
    let p = cam.cell(Hex::ORIGIN, 0.0);
    let flick = 1.0 + (clock * 7.0).sin() * 0.06;
    draw_circle(
        p.x,
        p.y - 16.0 * k,
        12.0 * k * flick,
        alpha(crate::kit::palette::LAMPLIGHT, 0.25),
    );
    macroquad::shapes::draw_rectangle(
        p.x - 1.0 * k,
        p.y - 16.0 * k,
        2.0 * k,
        16.0 * k,
        crate::kit::palette::INK,
    );
    macroquad::shapes::draw_rectangle(p.x - 4.0 * k, p.y - 22.0 * k, 8.0 * k, 8.0 * k, BANANA);
    // The tram's lamp, coming round the ring.
    let a = clock * 0.8;
    let (x, y) = (a.cos() * 3.4, a.sin() * 3.4);
    let t = cam.project(x, y, 0.3);
    draw_circle(t.x, t.y, 3.0 * k, crate::kit::palette::TRAM);
    draw_circle(
        t.x,
        t.y,
        6.0 * k,
        alpha(crate::kit::palette::LAMPLIGHT, 0.3),
    );
    // A moth, drawn to the light.
    let m = p + vec2(
        (clock * 2.0).sin() * 14.0 * k,
        -26.0 * k + (clock * 5.0).sin() * 3.0 * k,
    );
    draw_circle(m.x - 2.0 * k, m.y, 2.0 * k, PINK);
    draw_circle(m.x + 2.0 * k, m.y, 2.0 * k, PINK);
    let _ = (Dir::E, LAVENDER);
}
