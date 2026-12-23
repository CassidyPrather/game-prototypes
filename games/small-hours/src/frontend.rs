//! Small Hours' macroquad frontend: keys and pointer into steps, and the
//! night onto the screen.
//!
//! The rules are the library's `night` module; nothing here decides
//! anything. This file turns presses into [`Step`]s, plays the cues that
//! come back, and keeps the few timers the drawing needs: how far through
//! the last step's motion we are, how long dawn has been up, and the film a
//! cold dawn runs backward. `draw` paints it, `audio` sounds it.
//!
//! An animation never stands between a press and an hour: a step that
//! arrives while the last one is still moving simply starts from where the
//! rules already are.

mod audio;
mod draw;
mod words;

use crate::night::{Cell, Cue, Step, Target, Watch, World};
use crate::nights::NIGHTS;
use crate::sfx::Sfx;
use macroquad::color::Color;
use macroquad::input::{
    KeyCode, MouseButton, is_key_pressed, is_mouse_button_pressed, mouse_position,
};
use macroquad::math::{Vec2, vec2};
use macroquad::text::{Font, load_ttf_font_from_bytes};
use macroquad::window::{screen_height, screen_width};

use game_shell::ui::{Frame, MqVec2};

use self::audio::Audio;
use self::layout::View;
use self::words::Moment;

/// wirenook's body face, for the words. See `CREDITS.md`.
const FONT: &[u8] = include_bytes!("../../../assets/fonts/AtkinsonHyperlegible-Bold.ttf");

/// How long one hour takes to play out on screen: the keepers go first,
/// then the shades.
const STEP_SECS: f32 = 0.26;
/// The gap between hours while sleeping through to dawn.
const SLEEP_SECS: f32 = 0.2;
/// How long a cold dawn sits before the night runs backward by itself. The
/// first one a player sees waits for a press instead: it has something to
/// read.
const COLD_SECS: f32 = 1.8;
/// The least the night takes to run backward, and the first time.
const REWIND_SECS: (f32, f32) = (0.7, 2.0);
/// How long after a night has run backward by itself the last button does
/// nothing. It has just changed from "again" to "to dawn", and a thumb on its
/// way to the first must not spend the night on the second.
const SETTLE_SECS: f32 = 0.8;

/// Where things are, in frame units. Drawing and hit-testing both read
/// these, so they cannot disagree.
///
/// A window wider than it is tall gets the 800x600 frame, with the words in
/// the margin left of the board. A phone held upright gets a [`View`] that
/// runs over the letterbox: words above a board as wide as the screen, and
/// buttons a thumb can hit below it.
mod layout {
    use super::{Cell, Frame, Vec2, vec2};
    use crate::night::Ground;

    pub const LANTERNS: usize = crate::night::MAX_KEEPERS;
    /// How much taller than wide the window is before it counts as upright.
    const UPRIGHT: f32 = 1.4;

    /// One of the buttons along the bottom.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Cap {
        Undo,
        Restart,
        Wait,
        Enter,
    }

    impl Cap {
        pub const ALL: [Self; 4] = [Self::Undo, Self::Restart, Self::Wait, Self::Enter];
    }

    #[derive(Clone, Copy, Debug)]
    pub struct View {
        pub upright: bool,
        /// The window's top and bottom edges.
        top: f32,
        bottom: f32,
    }

    impl View {
        pub fn of(frame: &Frame) -> Self {
            let (top_left, bottom_right) = frame.window_bounds();
            let size = bottom_right - top_left;
            Self {
                upright: size.y > size.x * UPRIGHT,
                top: top_left.y,
                bottom: bottom_right.y,
            }
        }

        /// The middle of the board, and the most room it can take.
        fn board(self) -> (Vec2, Vec2) {
            if self.upright {
                let (above, below) = (self.top + 545.0, self.bottom - 320.0);
                let centre = vec2(400.0, f32::midpoint(above, below));
                (centre, vec2(772.0, below - above))
            } else {
                (vec2(400.0, 298.0), vec2(434.0, 434.0))
            }
        }

        /// The side of one cell.
        pub fn cell(self, ground: &Ground) -> f32 {
            let (_, room) = self.board();
            let most = if self.upright { 120.0 } else { 62.0 };
            (room.y / f32::from(ground.height))
                .min(room.x / f32::from(ground.width))
                .min(most)
        }

        /// The middle of a cell, which need not be a whole one.
        pub fn spot(self, ground: &Ground, x: f32, y: f32) -> Vec2 {
            let side = self.cell(ground);
            let half = vec2(f32::from(ground.width), f32::from(ground.height)) * 0.5;
            self.board().0 + (vec2(x, y) + Vec2::splat(0.5) - half) * side
        }

        pub fn centre(self, ground: &Ground, at: Cell) -> Vec2 {
            self.spot(ground, f32::from(at.x), f32::from(at.y))
        }

        /// The cell under a frame position, if it is on the board.
        #[allow(clippy::cast_possible_truncation)]
        pub fn cell_at(self, ground: &Ground, p: Vec2) -> Option<Cell> {
            let side = self.cell(ground);
            let half = vec2(f32::from(ground.width), f32::from(ground.height)) * 0.5;
            let local = (p - self.board().0) / side + half;
            let at = Cell::new(local.x.floor() as i8, local.y.floor() as i8);
            ground.inside(at).then_some(at)
        }

        /// The line the hours, the moon and the sun sit on.
        pub fn ruler_y(self) -> f32 {
            if self.upright { self.top + 230.0 } else { 30.0 }
        }

        /// How big the ruler and what is on it are drawn.
        pub const fn ruler_scale(self) -> f32 {
            if self.upright { 1.9 } else { 1.0 }
        }

        /// The night's dot in the row of them.
        pub fn pip(self, night: usize) -> Vec2 {
            if self.upright {
                vec2((night as f32).mul_add(72.0, 148.0), self.top + 130.0)
            } else {
                vec2((night as f32).mul_add(21.0, 30.0), 30.0)
            }
        }

        /// How big a dot is drawn, and the square around it that takes a
        /// press.
        pub const fn pip_size(self) -> (f32, f32) {
            if self.upright {
                (2.2, 72.0)
            } else {
                (1.0, 20.0)
            }
        }

        /// The words: the title's middle or left end, how wide a line may
        /// run, the size of the title, and of the rest.
        pub fn words(self) -> Words {
            if self.upright {
                Words {
                    at: vec2(400.0, self.top + 338.0),
                    centred: true,
                    width: 740.0,
                    title: 46.0,
                    size: 38.0,
                }
            } else {
                Words {
                    at: vec2(20.0, 108.0),
                    centred: false,
                    width: 150.0,
                    title: 21.0,
                    size: 18.0,
                }
            }
        }

        /// The keepers, as lanterns in a row, and how big.
        pub fn lantern(self, i: usize) -> (Vec2, f32) {
            if self.upright {
                let x = ((LANTERNS - 1) as f32)
                    .mul_add(-0.5, i as f32)
                    .mul_add(80.0, 400.0);
                (vec2(x, self.bottom - 268.0), 2.0)
            } else {
                (vec2((i as f32).mul_add(28.0, 36.0), 566.0), 1.0)
            }
        }

        /// The mute toggle, top right, beside where the shell's back button
        /// goes, how big it is drawn, and the square that takes a press.
        pub fn speaker(self) -> (Vec2, f32, f32) {
            if self.upright {
                (vec2(730.0, self.top + 60.0), 2.0, 100.0)
            } else {
                (vec2(722.0, 30.0), 1.0, 36.0)
            }
        }

        /// A button's middle and size.
        pub fn cap(self, cap: Cap) -> (Vec2, Vec2) {
            if self.upright {
                let i = Cap::ALL.iter().position(|&c| c == cap).unwrap_or(0);
                let x = (i as f32).mul_add(194.0, 109.0);
                (vec2(x, self.bottom - 140.0), vec2(180.0, 130.0))
            } else {
                let (x, width) = match cap {
                    Cap::Undo => (536.0, 30.0),
                    Cap::Restart => (598.0, 30.0),
                    Cap::Wait => (670.0, 66.0),
                    Cap::Enter => (752.0, 46.0),
                };
                (vec2(x, 566.0), vec2(width, 30.0))
            }
        }

        /// The button whose strip `p` is in, if any. Each owns everything
        /// nearest it along the bottom, down through the letterbox, so a
        /// thumb need not land on the drawing.
        pub fn cap_at(self, p: Vec2) -> Option<Cap> {
            let (undo, size) = self.cap(Cap::Undo);
            let above = if self.upright { 20.0 } else { 27.0 };
            let left = if self.upright {
                f32::MIN
            } else {
                undo.x - 26.0
            };
            if p.y < size.y.mul_add(-0.5, undo.y - above) || p.x < left {
                return None;
            }
            Cap::ALL.into_iter().min_by(|&a, &b| {
                let off = |cap| (self.cap(cap).0.x - p.x).abs();
                off(a).total_cmp(&off(b))
            })
        }
    }

    pub struct Words {
        pub at: Vec2,
        pub centred: bool,
        pub width: f32,
        pub title: f32,
        pub size: f32,
    }

    /// The shell's back button, when it has to sit on the frame.
    pub const BACK: Vec2 = vec2(770.0, 30.0);

    pub fn within(p: Vec2, centre: Vec2, size: Vec2) -> bool {
        (p.x - centre.x).abs() <= size.x * 0.5 && (p.y - centre.y).abs() <= size.y * 0.5
    }
}

/// What is on screen besides the night itself.
enum Mode {
    Night,
    /// Dawn on a dead hearth, for this long. Negative while the last hour
    /// is still playing out.
    Cold {
        age: f32,
    },
    /// Dawn on a lit one. `earned` is the three marks in order — the
    /// hearth, few keepers, whole lanterns — and `rung` counts how many of
    /// the three have had their moment.
    Kept {
        age: f32,
        earned: [bool; 3],
        rung: u8,
    },
    /// The night running backward through `film`, before living it again.
    Rewind {
        film: Vec<World>,
        age: f32,
        secs: f32,
    },
}

/// One press, whatever it came from.
#[derive(Default)]
struct Press {
    step: Option<Step>,
    undo: bool,
    restart: bool,
    enter: bool,
    night: Option<usize>,
}

impl Press {
    const fn any(&self) -> bool {
        self.step.is_some() || self.undo || self.restart || self.enter || self.night.is_some()
    }
}

// Four things that are simply true or not, and not together.
#[allow(clippy::struct_excessive_bools)]
pub struct Game {
    audio: Audio,
    font: Font,
    view: View,
    night: usize,
    watch: Watch,
    /// The most marks each night has been kept with; zero is not yet.
    best: [u8; NIGHTS.len()],
    clock: f32,
    /// Seconds since the last hour was spent.
    since: f32,
    /// Seconds since a night last finished running backward.
    woken: f32,
    /// Whether the last change was an hour spent (so it animates) rather
    /// than a jump.
    moved: bool,
    mode: Mode,
    /// Each cell's colour, eased toward whose light reaches it.
    tiles: Vec<Color>,
    motes: Vec<draw::Mote>,
    /// Whether the player has taken a step yet; the arrow caps go once
    /// they have.
    stepped: bool,
    /// Whether the night has ever run backward.
    rewound: bool,
    /// Waiting out the rest of the night, an hour at a time.
    sleeping: bool,
    hover: Option<Cell>,
}

impl Game {
    pub async fn load() -> Self {
        let watch = Watch::new(NIGHTS[0]);
        let mut game = Self {
            audio: Audio::load().await,
            font: load_ttf_font_from_bytes(FONT).expect("the vendored font parses"),
            view: View::of(&Frame::fit(screen_width(), screen_height())),
            night: 0,
            watch,
            best: [0; NIGHTS.len()],
            clock: 0.0,
            since: 9.0,
            woken: 9.0,
            moved: false,
            mode: Mode::Night,
            tiles: Vec::new(),
            motes: Vec::new(),
            stepped: false,
            rewound: false,
            sleeping: false,
            hover: None,
        };
        game.settle_tiles();
        game
    }

    fn open_night(&mut self, night: usize) {
        self.night = night % NIGHTS.len();
        self.watch = Watch::new(NIGHTS[self.night]);
        self.mode = Mode::Night;
        self.moved = false;
        self.sleeping = false;
        self.motes.clear();
        self.settle_tiles();
        self.wake_mote(0);
        self.audio.play(Sfx::Wake(0));
    }

    /// Put every tile straight at its colour, for a change of night.
    fn settle_tiles(&mut self) {
        self.tiles = draw::tile_targets(&self.watch, self.watch.world());
    }

    /// The keeper being played.
    fn me(&self) -> usize {
        self.watch.keepers() - 1
    }

    /// What the words are about.
    const fn moment(&self) -> Moment {
        match self.mode {
            // The last hour is still playing out.
            Mode::Cold { age } | Mode::Kept { age, .. } if age < 0.0 => Moment::Playing,
            Mode::Night => Moment::Playing,
            Mode::Cold { .. } => Moment::Cold {
                first: !self.rewound,
            },
            Mode::Kept { .. } => Moment::Kept,
            Mode::Rewind { .. } => Moment::Rewinding,
        }
    }

    fn wake_mote(&mut self, keeper: usize) {
        let ground = self.watch.ground();
        let at = self.view.centre(ground, ground.beds[keeper]);
        draw::burst(&mut self.motes, at, draw::keeper_colour(keeper), 10, 0.0);
    }

    /// Spend an hour and play what came of it.
    fn spend(&mut self, step: Step) {
        if !self.watch.step(step) {
            return;
        }
        self.stepped = true;
        self.since = 0.0;
        self.moved = true;
        let ground = self.watch.ground().clone();
        let me = self.me();
        let (mut crept, mut noticed, mut drifted) = (false, false, false);
        for cue in self.watch.cues().to_vec() {
            match cue {
                Cue::Walked { keeper, lit, .. } => {
                    if lit || keeper == me {
                        self.audio.play(Sfx::Step(sound_index(keeper)));
                    }
                }
                Cue::Balked { keeper, .. } => {
                    if keeper == me {
                        self.audio.play(Sfx::Balk);
                    }
                }
                Cue::Crept { .. } => crept = true,
                Cue::Snuffed { from, at, .. } => {
                    let delay = if from == at { 0.4 } else { 0.85 } * STEP_SECS;
                    self.audio.later(delay, Sfx::Snuff);
                    let p = self.view.centre(&ground, at);
                    draw::smoke(&mut self.motes, p, 9, delay);
                }
                Cue::Fed { embers, .. } => {
                    let delay = 0.85 * STEP_SECS;
                    let out = embers == 0;
                    self.audio
                        .later(delay, if out { Sfx::Out } else { Sfx::Fed });
                    let p = self.view.centre(&ground, ground.hearth);
                    draw::smoke(&mut self.motes, p, if out { 16 } else { 7 }, delay);
                    draw::burst(&mut self.motes, p, draw::EMBER, 8, delay);
                }
                Cue::Turned { target, .. } => match target {
                    Target::Keeper(_) => noticed = true,
                    Target::Hearth => drifted = true,
                },
                Cue::Dawn { lit } => {
                    self.sleeping = false;
                    self.mode = if lit {
                        let marks = self.watch.marks();
                        self.best[self.night] = self.best[self.night].max(marks);
                        self.audio.later(STEP_SECS, Sfx::Dawn);
                        Mode::Kept {
                            age: -STEP_SECS,
                            earned: [true, self.watch.few(), self.watch.whole()],
                            rung: 0,
                        }
                    } else {
                        self.audio.later(STEP_SECS, Sfx::Cold);
                        Mode::Cold { age: -STEP_SECS }
                    };
                }
            }
        }
        if crept {
            self.audio.later(STEP_SECS * 0.4, Sfx::Creep);
        }
        if noticed {
            self.audio.later(STEP_SECS * 0.9, Sfx::Notice);
        } else if drifted {
            self.audio.later(STEP_SECS * 0.9, Sfx::Drift);
        }
    }

    fn undo(&mut self) {
        if self.watch.undo() {
            self.audio.play(Sfx::Undo);
            self.mode = Mode::Night;
            self.moved = false;
            self.sleeping = false;
        } else {
            self.audio.play(Sfx::Balk);
        }
    }

    /// Start running the night backward; it is lived again when the film
    /// reaches dusk.
    fn rewind(&mut self) {
        let film = self.watch.history().to_vec();
        let least = if self.rewound {
            REWIND_SECS.0
        } else {
            REWIND_SECS.1
        };
        let secs = (film.len() as f32 * 0.09).max(least);
        self.rewound = true;
        self.audio.play(Sfx::Rewind);
        self.mode = Mode::Rewind {
            film,
            age: 0.0,
            secs,
        };
    }

    fn read_press(&mut self) -> Press {
        const DIGITS: [KeyCode; 9] = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ];
        let mut press = Press::default();
        let key = |codes: &[KeyCode]| codes.iter().any(|&code| is_key_pressed(code));
        if key(&[KeyCode::Up, KeyCode::W]) {
            press.step = Some(Step::North);
        } else if key(&[KeyCode::Right, KeyCode::D]) {
            press.step = Some(Step::East);
        } else if key(&[KeyCode::Down, KeyCode::S]) {
            press.step = Some(Step::South);
        } else if key(&[KeyCode::Left, KeyCode::A]) {
            press.step = Some(Step::West);
        } else if key(&[KeyCode::Space, KeyCode::Period]) {
            press.step = Some(Step::Wait);
        }
        press.undo = key(&[KeyCode::Z, KeyCode::Backspace, KeyCode::U]);
        press.restart = key(&[KeyCode::R]);
        let mut mute = key(&[KeyCode::M]);
        press.enter = key(&[KeyCode::Enter, KeyCode::KpEnter]);
        press.night = DIGITS
            .iter()
            .position(|&code| is_key_pressed(code))
            .filter(|&night| night < NIGHTS.len());

        let frame = Frame::fit(screen_width(), screen_height());
        let (mx, my) = mouse_position();
        let pointer = frame.frame_pos(vec2(mx, my));
        self.view = View::of(&frame);
        let view = self.view;
        let ground = self.watch.ground();
        self.hover = view.cell_at(ground, pointer);
        if is_mouse_button_pressed(MouseButton::Left) {
            let (speaker, _, hit) = view.speaker();
            if let Some(cap) = view.cap_at(pointer) {
                match cap {
                    layout::Cap::Undo => press.undo = true,
                    layout::Cap::Restart => press.restart = true,
                    layout::Cap::Wait => press.step = Some(Step::Wait),
                    layout::Cap::Enter => press.enter = true,
                }
            } else if layout::within(pointer, speaker, Vec2::splat(hit)) {
                mute = true;
            } else if let Some(night) = (0..NIGHTS.len()).find(|&night| {
                layout::within(pointer, view.pip(night), Vec2::splat(view.pip_size().1))
            }) {
                press.night = Some(night);
            } else if let Some(at) = self.hover {
                // A click on the board is one step toward it, along the
                // longer side, or along the other if a tree or the fire is
                // in the way; a click on yourself is a wait. A click that
                // leads nowhere spends nothing.
                let me = self.watch.world().keepers[self.me()].at;
                let (dx, dy) = (at.x - me.x, at.y - me.y);
                let across = if dx > 0 { Step::East } else { Step::West };
                let along = if dy > 0 { Step::South } else { Step::North };
                let sides = if dx.abs() >= dy.abs() {
                    [(dx, across), (dy, along)]
                } else {
                    [(dy, along), (dx, across)]
                };
                press.step = if dx == 0 && dy == 0 {
                    Some(Step::Wait)
                } else {
                    sides
                        .into_iter()
                        .find(|&(off, step)| off != 0 && ground.open(me.stepped(step)))
                        .map(|(_, step)| step)
                };
                if press.step.is_none() && matches!(self.mode, Mode::Night) {
                    self.audio.play(Sfx::Balk);
                }
                if !matches!(self.mode, Mode::Night) {
                    // Off the night, a click anywhere on the board is the
                    // same as the return key.
                    press.step = None;
                    press.enter = true;
                }
            }
        }
        if mute {
            // Mute is a press like any other, so it is also the gesture
            // that lets the browser play sound at all.
            self.audio.wake();
            self.audio.toggle_mute();
        }
        press
    }

    fn act(&mut self, press: &Press) {
        if let Some(night) = press.night {
            self.open_night(night);
            return;
        }
        if press.restart {
            self.watch.restart();
            self.mode = Mode::Night;
            self.moved = false;
            self.sleeping = false;
            self.audio.play(Sfx::Wake(0));
            self.wake_mote(0);
            return;
        }
        match self.mode {
            Mode::Night => {
                if press.undo {
                    self.undo();
                } else if let Some(step) = press.step {
                    self.sleeping = false;
                    self.spend(step);
                } else if press.enter && self.woken > SETTLE_SECS {
                    self.sleeping = !self.sleeping;
                }
            }
            Mode::Cold { age } => {
                if press.undo {
                    self.undo();
                } else if (press.enter || press.step.is_some()) && (self.rewound || age > 0.4) {
                    self.rewind();
                }
            }
            Mode::Kept { age, .. } => {
                if press.undo {
                    self.undo();
                } else if press.enter && age > 0.3 {
                    self.open_night(self.night + 1);
                }
            }
            Mode::Rewind { .. } => {}
        }
    }

    fn tick_mode(&mut self, dt: f32) {
        match &mut self.mode {
            Mode::Night => {
                if self.sleeping && self.since >= SLEEP_SECS {
                    self.spend(Step::Wait);
                }
            }
            Mode::Cold { age } => {
                *age += dt;
                if self.rewound && *age > COLD_SECS {
                    self.rewind();
                }
            }
            Mode::Kept { age, earned, rung } => {
                *age += dt;
                if *rung < 3 && *age > draw::mark_born(*rung) {
                    if earned[usize::from(*rung)] {
                        self.audio.play(Sfx::Mark(*rung));
                    }
                    *rung += 1;
                }
            }
            Mode::Rewind { age, secs, .. } => {
                *age += dt;
                if *age >= *secs {
                    self.watch.again();
                    self.mode = Mode::Night;
                    self.woken = 0.0;
                    self.moved = false;
                    let me = self.me();
                    self.audio.play(Sfx::Wake(sound_index(me)));
                    self.wake_mote(me);
                }
            }
        }
    }

    /// How much the hearth and the dark should be heard, each `0..=1`.
    fn loop_levels(&self) -> (f32, f32) {
        let world = self.watch.world();
        let fire = f32::from(world.embers) / f32::from(self.watch.level().embers.max(1));
        let fire = if world.lit() {
            fire.mul_add(0.6, 0.4)
        } else {
            0.0
        };
        let dark = match self.mode {
            Mode::Kept { age, .. } => (1.0 - age).clamp(0.15, 1.0),
            _ => 1.0,
        };
        (fire, dark)
    }
}

/// A keeper's index as the sounds count them.
#[allow(clippy::cast_possible_truncation)]
const fn sound_index(keeper: usize) -> u8 {
    keeper as u8
}

impl game_shell::Game for Game {
    fn update(&mut self, dt: f32) {
        self.clock += dt;
        self.since += dt;
        self.woken += dt;
        let press = self.read_press();
        if press.any() {
            self.audio.wake();
            self.act(&press);
        }
        self.tick_mode(dt);

        let shown = draw::shown(self);
        let targets = draw::tile_targets(&self.watch, shown.tint);
        let ease = (dt * 9.0).min(1.0);
        if self.tiles.len() == targets.len() {
            for (tile, target) in self.tiles.iter_mut().zip(targets) {
                *tile = draw::mix(*tile, target, ease);
            }
        } else {
            self.tiles = targets;
        }
        draw::drift(&mut self.motes, dt);

        let (fire, dark) = self.loop_levels();
        self.audio.update(dt, fire, dark);
    }

    fn draw(&self, frame: &Frame) {
        draw::scene(frame, self);
    }

    fn leave(&mut self) {
        self.audio.hush();
        self.sleeping = false;
    }

    /// The night pips hold the top-left corner.
    fn back_spot(&self) -> MqVec2 {
        layout::BACK
    }
}

/// The mark the menu shows for this prototype: the hearth, one keeper
/// beside it, and something with eyes at the edge of the light.
pub fn emblem(frame: &Frame, centre: MqVec2, width: f32, clock: f32) {
    draw::emblem(frame, centre, width, clock);
}

#[cfg(test)]
mod tests {
    use super::layout::{self, Cap, LANTERNS, View};
    use crate::night::Ground;
    use crate::nights::NIGHTS;
    use game_shell::ui::Frame;
    use macroquad::math::{Vec2, vec2};

    /// A desktop window, a phone held upright, a short one, and a phone on
    /// its side.
    const WINDOWS: [(f32, f32); 4] = [
        (800.0, 600.0),
        (412.0, 860.0),
        (375.0, 620.0),
        (860.0, 412.0),
    ];

    fn views() -> impl Iterator<Item = (Frame, View)> {
        WINDOWS.iter().map(|&(w, h)| {
            let frame = Frame::fit(w, h);
            (frame, View::of(&frame))
        })
    }

    #[test]
    fn every_cap_owns_the_strip_around_it() {
        for (frame, view) in views() {
            let (_, corner) = frame.window_bounds();
            for cap in Cap::ALL {
                let (at, size) = view.cap(cap);
                assert_eq!(view.cap_at(at), Some(cap), "{cap:?} on itself");
                let above = vec2(at.x, size.y.mul_add(-0.5, at.y) - 15.0);
                assert_eq!(view.cap_at(above), Some(cap));
                assert_eq!(view.cap_at(vec2(at.x, corner.y)), Some(cap));
            }
            // Past the right edge of the frame is still the last cap.
            let (last, _) = view.cap(Cap::Enter);
            assert_eq!(view.cap_at(vec2(900.0, last.y)), Some(Cap::Enter));
        }
    }

    #[test]
    fn a_thumb_can_hit_a_phones_buttons() {
        let frame = Frame::fit(412.0, 860.0);
        let view = View::of(&frame);
        assert!(view.upright);
        for cap in Cap::ALL {
            let (_, size) = view.cap(cap);
            assert!(size.x * frame.scale() >= 44.0 && size.y * frame.scale() >= 44.0);
        }
        for level in &NIGHTS {
            let side = view.cell(&Ground::parse(level.rows)) * frame.scale();
            assert!(side >= 44.0, "a square is {side} pixels");
        }
    }

    #[test]
    fn the_board_keeps_clear_of_everything_else() {
        for (frame, view) in views() {
            let (_, corner) = frame.window_bounds();
            for level in &NIGHTS {
                let ground = Ground::parse(level.rows);
                let half = Vec2::splat(view.cell(&ground) * 0.5);
                let first = view.spot(&ground, 0.0, 0.0) - half;
                let last = view.spot(
                    &ground,
                    f32::from(ground.width) - 1.0,
                    f32::from(ground.height) - 1.0,
                ) + half;
                assert!(first.x >= 0.0 && last.x <= 800.0);
                let words = view.words();
                if words.centred {
                    // Three lines under the title.
                    let end = words
                        .size
                        .mul_add(3.9, words.title.mul_add(0.5, words.at.y));
                    assert!(
                        end <= first.y,
                        "words end at {end}, board starts at {}",
                        first.y
                    );
                } else {
                    assert!(words.at.x + words.width <= first.x);
                }
                for i in 0..LANTERNS {
                    let (at, size) = view.lantern(i);
                    assert!(size.mul_add(-13.0, at.y) >= last.y);
                    assert_eq!(view.cap_at(at), None);
                }
                assert_eq!(view.cap_at(last - half), None);
                assert!(corner.y > last.y);
            }
        }
    }

    #[test]
    fn the_back_button_and_the_speaker_keep_apart() {
        let view = View::of(&Frame::fit(800.0, 600.0));
        let (speaker, _, hit) = view.speaker();
        let back = game_shell::back::ON_FRAME_SIDE.1 * 0.5;
        let gap = (layout::BACK.x - back) - hit.mul_add(0.5, speaker.x);
        assert!(gap >= 0.0, "they overlap by {}", -gap);
    }
}
