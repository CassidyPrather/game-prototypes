//! The page: macroquad, and everything that is drawn or pressed.

mod assets;
mod board;
mod camera;
mod cast;
mod desk;
mod eye;
mod input;
mod kit;
mod layout;
mod page;
mod palette;
mod plan;
mod printer;
mod scene;
#[cfg(feature = "script")]
mod script;
mod shaders;
mod shots;

use game_shell::ui::Frame;
use macroquad::prelude::*;

pub struct Game {
    loading: Option<assets::Loading>,
    assets: Option<assets::Assets>,
    plan: plan::Planning,
    page: Option<page::Page>,
    auto: bool,
    ink: Option<palette::Palette>,
    t: f32,
    pointer: input::Pointer,
    pal: usize,
    #[cfg(feature = "script")]
    script: script::Script,
}

impl Game {
    #[must_use]
    pub fn load() -> Self {
        Self {
            loading: Some(assets::Loading::default()),
            assets: None,
            plan: plan::Planning::new(wnrpg_heist::Game::new(seed())),
            page: None,
            auto: false,
            ink: None,
            t: 0.0,
            pointer: input::Pointer::default(),
            pal: 0,
            #[cfg(feature = "script")]
            script: script::Script::default(),
        }
    }
}

impl game_shell::Game for Game {
    fn update(&mut self, dt: f32) {
        self.t += dt;
        if let Some(l) = &mut self.loading {
            if l.look() >= 1.0 {
                match l.finish() {
                    Ok(mut a) => {
                        a.printer.ink(&a.palettes[0]);
                        self.ink = Some(a.palettes[0].clone());
                        self.assets = Some(a);
                    }
                    Err(e) => eprintln!("{e}"),
                }
                self.loading = None;
            }
            return;
        }
        #[allow(unused_mut)]
        let mut input = self.pointer.read(dt);
        #[cfg(feature = "script")]
        self.script.play(&mut input, dt);
        let Some(a) = &mut self.assets else { return };
        if input.key(KeyCode::P) {
            self.pal = (self.pal + 1) % a.palettes.len();
            a.printer.ink(&a.palettes[self.pal]);
            self.ink = Some(a.palettes[self.pal].clone());
            self.plan.stale();
        }
        let desk = desk::Desk {
            assets: a,
            ink: self.ink.as_ref().expect("set with the assets"),
            now: self.t,
            still: false,
            dpi: screen_dpi_scale(),
        };
        if input.key(KeyCode::F8) {
            self.auto = !self.auto;
        }
        if let Some(page) = &mut self.page {
            page.auto = self.auto;
            if page.update(&desk, &input, vec2(screen_width(), screen_height()), dt) {
                self.plan = plan::Planning::new(page.after().clone());
                self.page = None;
            }
            return;
        }
        let l = layout::Layout::new(screen_width(), screen_height(), false);
        let done = self.plan.update(&desk, &input, l, dt);
        let plans = match done {
            plan::Done::Play(plans) => plans,
            plan::Done::Not if self.auto && self.plan.game.end.is_none() => {
                let g = &self.plan.game;
                wnrpg_heist::bot::everybody(g, wnrpg_heist::bot::plan(g))
            }
            plan::Done::Not => return,
        };
        let round = wnrpg_heist::Round::new(self.plan.game.clone(), plans);
        self.page = Some(page::Page::new(round, self.auto));
    }

    fn draw(&self, _frame: &Frame) {
        let Some(a) = &self.assets else { return };
        let desk = desk::Desk {
            assets: a,
            ink: self.ink.as_ref().expect("set with the assets"),
            now: self.t,
            still: false,
            dpi: screen_dpi_scale(),
        };
        match &self.page {
            Some(p) => p.draw(&desk),
            None => self.plan.draw(&desk),
        }
        #[cfg(feature = "script")]
        self.script.drawn();
    }
}

/// Which voyage this is.
fn seed() -> u64 {
    #[cfg(feature = "script")]
    if let Some(s) = std::env::var("SHIP_SEED").ok().and_then(|s| s.parse().ok()) {
        return s;
    }
    macroquad::miniquad::date::now().to_bits()
}

/// The card in the menu.
pub fn emblem(_frame: &Frame, _at: Vec2, _size: f32, _clock: f32) {}
