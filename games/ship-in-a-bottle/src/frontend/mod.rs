//! The page: macroquad, and everything that is drawn or pressed.

// Screen geometry goes between small floats and whole pixels all the time,
// and none of it is ever far outside the window.
#![allow(clippy::cast_sign_loss)]
// Drawing code reads as the geometry it is; fused multiply-adds hide it.
#![allow(clippy::suboptimal_flops)]
// Drawing is x, y, w, h, a unit and a colour, over and over.
#![allow(clippy::many_single_char_names)]

mod assets;
mod board;
mod brief;
mod camera;
mod cast;
mod cry;
mod deep;
mod desk;
mod dial;
mod emblem;
mod eye;
mod front;
mod input;
mod kit;
mod last;
mod layout;
mod letters;
mod page;
mod palette;
mod plan;
mod prefs;
mod printer;
mod scene;
#[cfg(feature = "script")]
mod script;
mod seal;
mod shaders;
mod shots;
mod sound;
mod talk;

use std::cell::Cell;

use game_shell::ui::{Frame, MqVec2};
use macroquad::prelude::*;
#[cfg(feature = "script")]
use wnrpg_heist::opening::OPENINGS;
use wnrpg_heist::opening::Opening;
use wnrpg_heist::{Game as Ship, Round, bot};

use brief::Brief;
use front::{Front, Pick};
use last::Last;
use page::Page;
use palette::Palette;
use plan::{Done, Planning};
use prefs::Prefs;
use talk::Talk;

/// What is on the screen.
enum Screen {
    Brief(Box<Brief>),
    Plan(Box<Planning>),
    Page(Box<Page>),
    Talk(Box<Talk>),
    Last(Box<Last>),
}

/// What came of a frame.
#[derive(Default)]
struct Step {
    cues: Vec<sound::Cue>,
    /// A panel is about to hit something.
    hush: bool,
    /// A setting to change.
    set: Option<Pick>,
}

/// Everything there is once the assets have come.
struct Table {
    assets: assets::Assets,
    seal: Option<seal::Seal>,
    ink: Palette,
    /// The ship as the last round left it.
    ship: Ship,
    /// How this voyage starts, until somebody has seen it.
    how: Option<Opening>,
    screen: Screen,
    /// The cover, over whatever else there is.
    front: Option<Front>,
}

pub struct Game {
    loading: Option<assets::Loading>,
    /// What went wrong, if the assets never came.
    broken: Option<String>,
    table: Option<Table>,
    prefs: Prefs,
    sounds: sound::Sounds,
    /// Rounds play themselves.
    auto: bool,
    t: f32,
    pointer: input::Pointer,
    /// The menu is running this, and wants a corner for its way out.
    hosted: Cell<bool>,
    #[cfg(feature = "script")]
    script: script::Script,
}

impl Game {
    #[must_use]
    pub fn load() -> Self {
        Self {
            loading: Some(assets::Loading::default()),
            broken: None,
            table: None,
            prefs: Prefs::load(),
            sounds: sound::Sounds::load(),
            auto: false,
            t: 0.0,
            pointer: input::Pointer::default(),
            hosted: Cell::new(false),
            #[cfg(feature = "script")]
            script: script::Script::default(),
        }
    }
}

const fn desk<'a>(
    a: &'a assets::Assets,
    ink: &'a Palette,
    now: f32,
    still: bool,
) -> desk::Desk<'a> {
    desk::Desk {
        assets: a,
        ink,
        now,
        still,
        dpi: 1.0,
    }
}

/// Whatever comes before the first plan, or that.
fn begin(ship: &Ship, how: Option<Opening>) -> Screen {
    how.map_or_else(
        || Screen::Plan(Box::new(Planning::new(ship.clone()))),
        |how| Screen::Brief(Box::new(Brief::new(ship, Some(how)))),
    )
}

impl Table {
    fn new(assets: assets::Assets, prefs: &Prefs) -> Self {
        let ink = prefs.inks(&assets);
        let (ship, how) = voyage();
        let mut out = Self {
            how,
            screen: Screen::Plan(Box::new(Planning::new(ship.clone()))),
            front: None,
            assets,
            // Without it the letters only have pale edges in a browser.
            seal: seal::Seal::new().ok(),
            ink,
            ship,
        };
        out.assets.printer.ink(&out.ink);
        let front = Front::new(
            &out.ship,
            false,
            &desk(&out.assets, &out.ink, 0.0, prefs.still),
        );
        out.front = Some(front);
        #[cfg(feature = "script")]
        if let Some(end) = out.ship.end {
            let last = Last::new(&out.ship, end, &desk(&out.assets, &out.ink, 0.0, false));
            out.screen = Screen::Last(Box::new(last));
            out.front = None;
        }
        out
    }

    /// A setting has changed: ink everything again.
    fn ink(&mut self, prefs: &Prefs) {
        self.ink = prefs.inks(&self.assets);
        self.assets.printer.ink(&self.ink);
        if let Screen::Plan(p) = &mut self.screen {
            p.stale();
        }
        if let Screen::Brief(b) = &mut self.screen {
            b.stale();
        }
        if let Some(f) = &mut self.front {
            f.stale();
        }
    }

    /// From the start, with a different crew of numbers.
    fn again(&mut self) {
        (self.ship, self.how) = voyage();
        self.screen = begin(&self.ship, self.how.take());
    }
}

impl Game {
    /// Change a setting, from a key or from the cover.
    fn set(&mut self, pick: Pick) {
        let Some(t) = &mut self.table else { return };
        match pick {
            Pick::Palette => {
                self.prefs.palette = (self.prefs.palette + 1) % t.assets.palettes.len();
            }
            Pick::Paint => self.prefs.paint = !self.prefs.paint,
            Pick::Sound => self.prefs.quiet = !self.prefs.quiet,
            Pick::Motion => self.prefs.still = !self.prefs.still,
            Pick::Play | Pick::Again => return,
        }
        self.prefs.save();
        t.ink(&self.prefs);
    }

    fn fetch(&mut self) {
        let Some(l) = &mut self.loading else { return };
        if l.look() < 1.0 {
            return;
        }
        match l.finish() {
            Ok(a) => self.table = Some(Table::new(a, &self.prefs)),
            Err(e) => self.broken = Some(e),
        }
        self.loading = None;
    }

    /// One frame of whatever is on the screen.
    fn step(&mut self, input: &input::Input, dt: f32) -> Step {
        let mut out = Step::default();
        let Some(t) = &mut self.table else {
            return out;
        };
        let window = vec2(screen_width(), screen_height());
        let l = layout::Layout::new(window.x, window.y, self.hosted.get());
        let mut desk = desk(&t.assets, &t.ink, self.t, self.prefs.still);
        desk.dpi = screen_dpi_scale();
        if let Some(f) = &mut t.front {
            let pick = f.update(&desk, input, window, l.room);
            if let Some(pick) = pick {
                out.cues.push(sound::cue("tick"));
                match pick {
                    Pick::Play => {
                        t.front = None;
                        if !self.prefs.met {
                            self.prefs.met = true;
                            self.prefs.save();
                            t.screen = Screen::Brief(Box::new(Brief::new(&t.ship, None)));
                        } else if t.how.is_some() {
                            t.screen = begin(&t.ship, t.how.take());
                        }
                    }
                    Pick::Again => {
                        t.front = None;
                        t.again();
                    }
                    other => out.set = Some(other),
                }
            }
            return out;
        }
        let next = match &mut t.screen {
            Screen::Brief(b) => {
                let done = b.update(&desk, input, window, dt) || self.auto;
                out.cues.append(&mut b.cues);
                done.then(|| begin(&t.ship, t.how.take()))
            }
            Screen::Plan(p) => {
                let corner = p.corner_at();
                if input.tapped(corner) || (input.key(KeyCode::Escape) && !p.open()) {
                    t.front = Some(Front::new(&t.ship, true, &desk));
                    out.cues.push(sound::cue("panel"));
                    return out;
                }
                let done = p.update(&desk, input, &l, dt);
                out.cues.extend(p.noise.map(sound::cue));
                let plans = match done {
                    Done::Play(plans) => Some(plans),
                    Done::Not if self.auto => Some(bot::everybody(&t.ship, bot::plan(&t.ship))),
                    Done::Not => None,
                };
                let round = plans.map(|plans| Round::new(t.ship.clone(), plans));
                round.map(|r| Screen::Page(Box::new(Page::new(r, self.auto))))
            }
            Screen::Page(p) => {
                p.auto = self.auto;
                let done = p.update(&desk, input, window, dt);
                out.cues.extend(&p.cues);
                out.hush = p.hush();
                if done {
                    t.ship = p.after().clone();
                    if let Some(end) = t.ship.end {
                        Some(Screen::Last(Box::new(Last::new(&t.ship, end, &desk))))
                    } else {
                        let talk = Talk::new(p.moments(), &t.ship, &desk);
                        Some(talk.map_or_else(
                            || Screen::Plan(Box::new(Planning::new(t.ship.clone()))),
                            |t| Screen::Talk(Box::new(t)),
                        ))
                    }
                } else {
                    None
                }
            }
            Screen::Last(last) => {
                if last.update(&desk, input, window, dt, self.auto) {
                    (t.ship, t.how) = voyage();
                    if !self.auto {
                        t.front = Some(Front::new(&t.ship, false, &desk));
                    }
                    Some(Screen::Plan(Box::new(Planning::new(t.ship.clone()))))
                } else {
                    None
                }
            }
            Screen::Talk(talk) => {
                let done = talk.update(&desk, input, window, dt);
                out.cues.extend(talk.cues.iter().map(|c| (*c, 0.5)));
                done.then(|| Screen::Plan(Box::new(Planning::new(t.ship.clone()))))
            }
        };
        if let Some(s) = next {
            t.screen = s;
            // Its pictures are taken before it is looked at.
            if let Screen::Plan(p) = &mut t.screen {
                p.update(&desk, &input::Input::default(), &l, 0.0);
            }
        }
        out
    }
}

impl game_shell::Game for Game {
    fn update(&mut self, dt: f32) {
        self.t += dt;
        self.fetch();
        if self.table.is_none() {
            return;
        }
        #[allow(unused_mut)]
        let mut input = self.pointer.read(dt);
        #[cfg(feature = "script")]
        self.script.play(&mut input, dt);
        if input.tap.is_some() || !input.keys.is_empty() {
            self.sounds.wake();
        }
        for (key, pick) in [
            (KeyCode::P, Pick::Palette),
            (KeyCode::O, Pick::Paint),
            (KeyCode::N, Pick::Sound),
            (KeyCode::J, Pick::Motion),
        ] {
            if input.key(key) {
                self.set(pick);
            }
        }
        if input.key(KeyCode::F8) {
            self.auto = !self.auto;
            if let Some(t) = &mut self.table {
                t.front = None;
            }
        }
        let step = self.step(&input, dt);
        if let Some(pick) = step.set {
            self.set(pick);
        }
        if let Some(t) = &self.table {
            // While a page plays, the ship is as its panels have it.
            let ship = match &t.screen {
                Screen::Page(p) => p.seen(),
                _ => &t.ship,
            };
            self.sounds
                .update(ship, &step.cues, self.prefs.quiet, step.hush, dt);
        }
    }

    fn draw(&self, _frame: &Frame) {
        let Some(t) = &self.table else {
            self.wait();
            return;
        };
        let mut desk = desk(&t.assets, &t.ink, self.t, self.prefs.still);
        desk.dpi = screen_dpi_scale();
        match (&t.front, &t.screen) {
            (Some(f), _) => f.draw(&desk, &self.prefs),
            (None, Screen::Brief(b)) => b.draw(&desk),
            (None, Screen::Plan(p)) => p.draw(&desk),
            (None, Screen::Page(p)) => p.draw(&desk),
            (None, Screen::Talk(p)) => p.draw(&desk),
            (None, Screen::Last(p)) => p.draw(&desk),
        }
        if let Some(s) = &t.seal {
            s.draw();
        }
        #[cfg(feature = "script")]
        self.script.drawn();
    }

    fn leave(&mut self) {
        self.sounds.leave();
    }

    fn wants_escape(&self) -> bool {
        self.table.as_ref().is_some_and(|t| match &t.screen {
            _ if t.front.is_some() => false,
            Screen::Plan(p) => p.open(),
            _ => false,
        })
    }

    fn back_spot(&self) -> MqVec2 {
        // Only the menu asks.
        self.hosted.set(true);
        MqVec2::from(game_shell::back::DEFAULT_SPOT)
    }
}

impl Game {
    /// Before there is anything to draw with: a porthole, filling up.
    fn wait(&self) {
        let (w, h) = (screen_width(), screen_height());
        clear_background(palette::hex("#f2e8cc"));
        let ink = palette::hex("#16302f");
        if let Some(e) = &self.broken {
            draw_text(e, 20.0, h * 0.5, 22.0, ink);
            return;
        }
        let part = self.loading.as_ref().map_or(1.0, assets::Loading::part);
        let at = vec2(w, h) * 0.5;
        let r = w.min(h) * 0.09;
        kit::disc(at, r, ink);
        kit::disc(at, r * 0.86, palette::hex("#f2e8cc"));
        kit::disc(at, r * 0.86 * part.sqrt(), palette::hex("#2d7a72"));
    }
}

/// A new voyage, unlike the last one.
#[cfg(not(feature = "script"))]
fn voyage() -> (Ship, Option<Opening>) {
    let (ship, how) = Ship::voyage(miniquad::date::now().to_bits());
    (ship, Some(how))
}

/// The voyage numbered `SHIP_SEED`, opened as `SHIP_OPENING` says, after the bot has played `SHIP_ROUNDS`
/// of it.
#[cfg(feature = "script")]
fn voyage() -> (Ship, Option<Opening>) {
    let read = |key| std::env::var(key).ok()?.parse::<u64>().ok();
    let seed = read("SHIP_SEED").unwrap_or(3);
    let how = read("SHIP_OPENING").and_then(|i| OPENINGS.get(i as usize).copied());
    let mut g = how.map_or_else(|| Ship::new(seed), |how| Ship::open(seed, how));
    for _ in 0..read("SHIP_ROUNDS").unwrap_or(0) {
        let plans = bot::everybody(&g, bot::plan(&g));
        let mut r = Round::new(g, plans);
        r.run();
        while let Some(ask) = r.ask().cloned() {
            let way = bot::answer(&r, &ask);
            r.choose(way);
            r.run();
        }
        g = r.game;
    }
    // Or straight to one of the ends of it.
    g.end = match std::env::var("SHIP_END").as_deref() {
        Ok("arrived") => Some(wnrpg_heist::game::End::Arrived),
        Ok("overrun") => Some(wnrpg_heist::game::End::Overrun),
        Ok("sunk") => Some(wnrpg_heist::game::End::Sunk),
        _ => g.end,
    };
    (g, how)
}

/// The card in the menu.
pub fn emblem(frame: &Frame, centre: MqVec2, width: f32, clock: f32) {
    emblem::draw(frame, centre, width, clock);
}
