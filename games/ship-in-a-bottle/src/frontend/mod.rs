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
            plan: plan::Planning::new(wnrpg_heist::Game::new(3)),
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
        let l = layout::Layout::new(screen_width(), screen_height(), false);
        if let plan::Done::Play(plans) = self.plan.update(&desk, &input, l, dt) {
            let mut r = wnrpg_heist::Round::new(self.plan.game.clone(), plans);
            loop {
                r.run();
                let Some(q) = r.ask().cloned() else { break };
                let n = wnrpg_heist::bot::answer(&r, &q);
                r.choose(n);
            }
            self.plan = plan::Planning::new(r.game);
        }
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
        self.plan.draw(&desk);
        #[cfg(feature = "script")]
        self.script.drawn();
    }
}

/// The card in the menu.
pub fn emblem(_frame: &Frame, _at: Vec2, _size: f32, _clock: f32) {}
