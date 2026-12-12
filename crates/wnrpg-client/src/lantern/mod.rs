//! Lantern Line's frontend: plan a round, watch it play, read what the
//! night makes of it.
//!
//! Three modes, decided by state rather than stored: **planning** (no
//! round playing, the night not over), **playing** (a [`stage::Stage`]
//! is running), and **dawn** (the night is over). The rules run behind a
//! [`LocalLink`], exactly as they would behind a server: this frontend
//! only ever holds its seat's [`View`], sends [`Orders`], and plays back
//! the events it is told it witnessed.
//!
//! Controls, all of which also have a button or a click:
//!
//! | Key | Does |
//! | --- | --- |
//! | click a crew member, Tab, 1-3 | select |
//! | click a cell, arrows + Enter | walk there / pick an action shown there |
//! | Space | Go (or skip the playback) |
//! | Backspace, right click | take back a step |
//! | X / C | wait a tick / clear the plan |
//! | Q / E | turn the map |
//! | L / O | the log / settings |
//! | R (after a round) | watch it again |
//! | F8 | play the round unwatched (for development) |

pub mod art;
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
use macroquad::math::{Vec2, vec2};
use wnrpg_core::host::{FromHost, Host, Link, LocalLink, ToHost};
use wnrpg_core::plan::Plan;
use wnrpg_core::{Dir, Hex};
use wnrpg_lantern::action::Action;
use wnrpg_lantern::event::{Beat, Event};
use wnrpg_lantern::map::Feature;
use wnrpg_lantern::run::{PLAYER, Run, Settings, Sight, View};
use wnrpg_lantern::token::{Kind, TokenId};

use self::draft::{Draft, Hazard};
use self::hud::{Button, layout};
use self::lessons::Lessons;
use self::stage::Stage;
use self::world::{Puppet, Scene, puppets};
use crate::kit::Viewport;
use crate::kit::audio::Bank;
use crate::kit::canvas::{self, Canvas};
use crate::kit::chrome::{Chrome, sparkle};
use crate::kit::iso::IsoCamera;
use crate::kit::palette::{
    BANANA, DANGER, ICE, LAVENDER, NIGHT, NIGHT_HIGH, NIGHT_VIOLET, PINK, alpha, mix,
};
use crate::kit::pixel::{Sprites, rect};
use crate::kit::text::Text;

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
    popup: Option<(Hex, Vec<Action>)>,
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
            popup: None,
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
        self.popup = None;
        self.panel = Panel::None;
        self.log.clear();
        self.bank.play("go", 0.6);
    }

    /// Whether Escape is the game's own this frame.
    #[must_use]
    pub fn wants_escape(&self) -> bool {
        self.popup.is_some()
            || self.panel != Panel::None
            || self.selected.is_some() && self.stage.is_none()
    }

    /// Stop anything that would go on sounding.
    pub fn leave(&mut self) {
        self.bank.stop_loops();
    }

    const fn planning(&self) -> bool {
        self.stage.is_none() && !self.view.finished
    }

    // ------------------------------------------------------------ update

    /// One frame, `dt` seconds long.
    pub fn update(&mut self, dt: f32) {
        let vp = Viewport::current();
        self.clock += dt;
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
        self.hover = if self.hover_button.is_none() && Self::on_map(self.mouse) {
            self.pick(self.mouse)
        } else {
            None
        };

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
                c.ground != wnrpg_lantern::map::Ground::Void
                    && (self.prefs.omniscient || self.view.knows(*h))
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
            if self.popup.take().is_some()
                || self.lessons.current.is_some()
                    && self.panel == Panel::None
                    && self.selected.is_none()
            {
                self.lessons.dismiss();
            } else if self.panel != Panel::None {
                self.panel = Panel::None;
                self.bank.play("close", 0.5);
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
        if let Some((cell, actions)) = self.popup.clone() {
            for (i, key) in [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
            ]
            .into_iter()
            .enumerate()
            {
                if is_key_pressed(key) {
                    if let Some(a) = actions.get(i) {
                        self.choose(*a);
                    }
                    return;
                }
            }
            let _ = cell;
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
                if self.view.knows(next) || self.prefs.omniscient {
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
            self.popup = None;
            self.bank.play("select", 0.6);
        }
    }

    fn deny(&mut self, why: &str) {
        self.bank.play("deny", 0.6);
        self.message = Some((why.to_owned(), 0.0));
    }

    fn click(&mut self) {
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
        if let Some((cell, actions)) = self.popup.clone() {
            if let Some(i) = self.popup_index(self.mouse, cell, actions.len()) {
                self.choose(actions[i]);
                return;
            }
            self.popup = None;
        }
        if let Some(h) = self.hover {
            self.cell(h);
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

    /// The cell clicked or entered: select, act, or walk.
    fn cell(&mut self, h: Hex) {
        if !self.planning() {
            return;
        }
        if let Some(sel) = self.selected {
            let end = self.draft.end(&self.view, sel);
            let here: Vec<Action> = self
                .draft
                .offered(&self.view, sel)
                .into_iter()
                .filter(|a| a.target(end) == h)
                .collect();
            let on_self = h == end;
            let crew_here = self.crew_at(h);
            // Clicking another crew member selects them, unless there is
            // something to do there besides shoving them.
            let only_shoves = here
                .iter()
                .all(|a| matches!(a, Action::Shove(_) | Action::Heave(_)));
            let other_crew = crew_here.is_some_and(|c| c != sel);
            let self_ok = !on_self || crew_here.is_none_or(|c| c == sel);
            let act_here = !here.is_empty() && self_ok && (!other_crew || !only_shoves);
            if act_here {
                if here.len() == 1 {
                    self.choose(here[0]);
                } else {
                    self.popup = Some((h, here));
                    self.bank.play("open", 0.4);
                }
                return;
            }
        }
        if let Some(id) = self.crew_at(h) {
            self.select(id);
            return;
        }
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
        } else if self.draft.ticks_left(sel) == 0 || self.draft.moves_left(&self.view, sel) == 0 {
            self.deny("No steps left");
        } else {
            self.deny("Too far");
        }
    }

    /// The crew member standing at (or planning to end at) a cell.
    fn crew_at(&self, h: Hex) -> Option<TokenId> {
        self.view
            .crew()
            .find(|t| t.at == h)
            .or_else(|| {
                self.view
                    .crew()
                    .find(|t| self.draft.end(&self.view, t.id) == h && self.draft.any())
            })
            .map(|t| t.id)
    }

    fn choose(&mut self, a: Action) {
        self.popup = None;
        let Some(sel) = self.selected else { return };
        if self.draft.act(&self.view, sel, a) {
            self.bank.play("act", 0.7);
        } else {
            self.deny("Not now");
        }
    }

    fn undo(&mut self) {
        if self.popup.take().is_some() {
            return;
        }
        if let Some(sel) = self.selected {
            if self.draft.undo(sel) {
                self.bank.play("undo", 0.6);
            }
        }
    }

    fn wait(&mut self) {
        if let Some(sel) = self.selected {
            if self.draft.wait(sel) {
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
                    self.popup = None;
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
            if let Some((name, vol)) = sfx::for_beat(b, |id| kinds.get(&id).copied()) {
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
        if self.panel != Panel::None {
            return None;
        }
        if let Some((cell, actions)) = &self.popup {
            if let Some(i) = self.popup_index(self.mouse, *cell, actions.len()) {
                let a = actions[i];
                let mut c = hud::Card::text(format!("{} ({})", a.name(), i + 1));
                c.colour = overlay::action_colour(a);
                c.demo = Some(Demo::for_action(a));
                return Some(c);
            }
        }
        let h = self.hover?;
        // An action offered here comes first: it is what a click would do.
        if let Some(sel) = self.selected.filter(|_| self.planning()) {
            let end = self.draft.end(&self.view, sel);
            let acts: Vec<Action> = self
                .draft
                .offered(&self.view, sel)
                .into_iter()
                .filter(|a| a.target(end) == h)
                .collect();
            if let Some(&first) = acts.first() {
                let names: Vec<&str> = acts.iter().map(|a| a.name()).collect();
                let mut c = hud::Card::text(names.join(" / "));
                c.colour = overlay::action_colour(first);
                c.demo = Some(Demo::for_action(first));
                return Some(c);
            }
        }
        let puppets = self.scene_puppets();
        if let Some(p) = puppets.iter().find(|p| {
            p.token.at == h
                && (self.view.sees(h) || p.token.owner.is_some() || self.prefs.omniscient)
        }) {
            let t = &p.token;
            let mut c = hud::Card::text(t.kind.name());
            c.colour = p.colour();
            c.statuses = status::of(t);
            c.demo = Demo::for_kind(t.kind);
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
                Feature::Stone => Some("Stone"),
                Feature::None if cell.switch.is_some() => Some("Switch"),
                Feature::None => None,
            }
        }?;
        let mut c = hud::Card::text(name);
        c.demo = Demo::for_feature(cell.feature, cell.fire)
            .or_else(|| cell.switch.map(|_| Demo::Switch));
        if self.view.sight.get(h) == Some(&Sight::Remembered) && !self.prefs.omniscient {
            c.aside = Some("remembered");
        }
        Some(c)
    }

    fn popup_index(&self, p: Vec2, cell: Hex, n: usize) -> Option<usize> {
        (0..n).find(|i| self.popup_slot(cell, *i, n).distance(p) < 7.5)
    }

    fn popup_slot(&self, cell: Hex, i: usize, n: usize) -> Vec2 {
        let board = self.scene_board();
        let c = self.cam.cell(cell, f32::from(board.at(cell).height)) + vec2(0.0, -20.0);
        c + vec2((i as f32 - (n as f32 - 1.0) / 2.0) * 16.0, 0.0)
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
        };
        world::draw(&scene, &cam, &self.chrome, &self.sprites, self.clock);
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
                let chip =
                    macroquad::math::Rect::new(200.0 - side / 2.0, 6.0 - pop * 2.0, side, side);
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
        self.draw_popup(&cam, board);
        self.draw_cards();
        if let Some(s) = &self.stage {
            if s.flash > 0.0 {
                rect(0.0, 0.0, canvas::W, canvas::H, alpha(ICE, s.flash * 0.35));
            }
        }
        self.canvas.end(vp);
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
            .copied()
            .filter(|t| t.round == 0 || self.details)
            .collect();
        overlay::briar_forecast(cam, board, &self.sprites, &briar, self.clock);
        overlay::fire_forecast(cam, board, &f.fire, self.clock);
        overlay::tram_forecast(cam, board, &self.text, &tram, self.clock);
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
        if let Some(sel) = self.selected {
            let colour = self
                .view
                .token(sel)
                .map_or(ICE, |t| art::crew_colour(world::crew_index(t.kind)));
            overlay::reachable(
                cam,
                board,
                self.draft.reachable(&self.view, sel).into_iter(),
                alpha(colour, 0.7),
            );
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
        for (_, hz) in &self.hazards {
            let at = match hz {
                Hazard::Tram { at, .. } | Hazard::Fire { at } => *at,
            };
            let p = cam.cell(at, f32::from(board.at(at).height)) + vec2(7.0, -10.0);
            overlay::hazard(p, self.clock);
        }
        if let Some(sel) = self.selected {
            let end = self.draft.end(&self.view, sel);
            let mut by_cell: BTreeMap<Hex, Vec<Action>> = BTreeMap::new();
            for a in self.draft.offered(&self.view, sel) {
                by_cell.entry(a.target(end)).or_default().push(a);
            }
            for (h, acts) in by_cell {
                let p = cam.cell(h, f32::from(board.at(h).height)) + vec2(0.0, -11.0);
                let hot = self.hover == Some(h) || self.cursor == Some(h);
                let bob = if hot {
                    -2.0
                } else {
                    (self.clock * 2.5 + h.q as f32).sin()
                };
                overlay::badge(
                    &self.sprites,
                    overlay::action_icon(acts[0]),
                    p + vec2(0.0, bob),
                    overlay::action_colour(acts[0]),
                    true,
                );
                if acts.len() > 1 {
                    self.text.put(
                        &format!("+{}", acts.len() - 1),
                        p + vec2(7.0, bob - 1.0),
                        1,
                        BANANA,
                        crate::kit::text::Align::Left,
                    );
                }
            }
            let t = self.view.token(sel);
            if let Some(t) = t {
                let p = cam.cell(t.at, f32::from(board.at(t.at).height));
                overlay::cursor(
                    cam,
                    board,
                    t.at,
                    art::crew_colour(world::crew_index(t.kind)),
                    self.clock,
                );
                let _ = p;
            }
        }
        if let Some(h) = self.hover.or(self.cursor) {
            overlay::cursor(cam, board, h, ICE, self.clock);
        }
        let _ = DANGER;
    }

    /// Names and status chips over every token in sight: what Alt shows.
    fn draw_details(&self, cam: &IsoCamera, board: &wnrpg_lantern::map::Board, puppets: &[Puppet]) {
        // Labels are placed nearest the viewer first and nudged up past
        // any already placed, so a crowd stacks instead of overprinting.
        let mut order: Vec<&Puppet> = puppets.iter().collect();
        order.sort_by(|a, b| {
            cam.depth_xy(b.at.0, b.at.1)
                .total_cmp(&cam.depth_xy(a.at.0, a.at.1))
        });
        let mut placed: Vec<macroquad::math::Rect> = Vec::new();
        for p in order {
            let t = &p.token;
            let shown = self.prefs.omniscient || t.owner.is_some() || self.view.sees(t.at);
            if !shown || t.kind == Kind::Tram && !self.view.sees(t.at) {
                continue;
            }
            let mut head = cam.project(p.at.0, p.at.1, f32::from(board.at(t.at).height))
                + vec2(0.0, -24.0 - p.lift);
            let sts = status::of(t);
            let w = sts.len() as f32 * 11.0 - 2.0;
            let name_w = self.text.width(t.kind.name(), 1);
            let tall = if sts.is_empty() { 9.0 } else { 21.0 };
            let mut bounds = macroquad::math::Rect::new(
                head.x - name_w.max(w) / 2.0,
                head.y - tall,
                name_w.max(w),
                tall + 2.0,
            );
            while placed.iter().any(|r| r.overlaps(&bounds)) {
                bounds.y -= 10.0;
                head.y -= 10.0;
            }
            placed.push(bounds);
            for (i, st) in sts.iter().enumerate() {
                let r = macroquad::math::Rect::new(
                    (head.x - w / 2.0 + i as f32 * 11.0).round(),
                    head.y - 10.0,
                    9.0,
                    9.0,
                );
                self.chip(r, *st, false);
            }
            let y = if sts.is_empty() {
                head.y
            } else {
                head.y - 12.0
            };
            self.text.put(
                t.kind.name(),
                vec2(head.x, y),
                1,
                alpha(p.colour(), 0.95),
                crate::kit::text::Align::Centre,
            );
        }
    }

    fn draw_popup(&self, cam: &IsoCamera, board: &wnrpg_lantern::map::Board) {
        let Some((cell, actions)) = &self.popup else {
            return;
        };
        let _ = (cam, board);
        for (i, a) in actions.iter().enumerate() {
            let p = self.popup_slot(*cell, i, actions.len());
            let hot = self.popup_index(self.mouse, *cell, actions.len()) == Some(i);
            overlay::badge(
                &self.sprites,
                overlay::action_icon(*a),
                p + vec2(0.0, if hot { -2.0 } else { 0.0 }),
                overlay::action_colour(*a),
                true,
            );
            self.text.put(
                &format!("{}", i + 1),
                p + vec2(0.0, 16.0),
                1,
                BANANA,
                crate::kit::text::Align::Centre,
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
