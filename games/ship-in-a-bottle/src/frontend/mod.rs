//! The page: macroquad, and everything that is drawn or pressed.

mod assets;
mod camera;
mod cast;
mod input;
mod kit;
mod palette;
mod printer;
mod scene;
#[cfg(feature = "script")]
mod script;
mod shaders;

use game_shell::ui::Frame;
use macroquad::math::{Rect, Vec2, vec3};
use macroquad::prelude::*;

pub struct Game {
    loading: Option<assets::Loading>,
    assets: Option<assets::Assets>,
    view: Option<printer::View>,
    game: wnrpg_heist::Game,
    t: f32,
    pointer: input::Pointer,
    yaw: f32, pitch: f32, dist: f32, who: usize, pal: usize,
    #[cfg(feature = "script")]
    script: script::Script,
}

impl Game {
    #[must_use]
    pub fn load() -> Self {
        Self { loading: Some(assets::Loading::default()), assets: None, view: None, game: wnrpg_heist::Game::new(3), t: 0.0,
            pointer: input::Pointer::default(), yaw: -1.02, pitch: 0.5, dist: 10.5, who: 0, pal: 0,
            #[cfg(feature = "script")]
            script: script::Script::default() }
    }
}

impl game_shell::Game for Game {
    fn update(&mut self, dt: f32) {
        self.t += dt;
        if let Some(l) = &mut self.loading {
            if l.look() >= 1.0 {
                match l.finish() {
                    Ok(mut a) => { a.printer.ink(&a.palettes[0]); self.assets = Some(a); }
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
        self.yaw -= input.drag.x * 0.006;
        self.pitch = (self.pitch + input.drag.y * 0.005).clamp(0.08, 1.35);
        self.dist = (self.dist * (-input.wheel * 0.1).exp()).clamp(4.0, 40.0);
        if input.key(KeyCode::Tab) { self.who = (self.who + 1) % 6; }
        if input.key(KeyCode::M) { self.dist = if self.dist > 16.0 { 10.5 } else { 30.0 }; }
        if input.key(KeyCode::N) { self.game = wnrpg_heist::bot::play(&self.game).game; }
        let Some(a) = &mut self.assets else { return };
        if input.key(KeyCode::P) { self.pal = (self.pal + 1) % a.palettes.len(); a.printer.ink(&a.palettes[self.pal]); }
        let dpi = screen_dpi_scale();
        let (w, h) = ((screen_width() * dpi) as u32, (screen_height() * dpi) as u32);
        if !self.view.as_ref().is_some_and(|v| v.fits(w, h)) { self.view = Some(printer::View::new(w, h)); }
        let p = &a.palettes[self.pal];
        let with = camera::ground(self.game.people[self.who].at) + vec3(0.0, 0.0, 0.95);
        let cam = camera::Camera::orbit(with, self.yaw, self.pitch, self.dist, w > h);
        let s = scene::scene(&self.game, 0.5);
        let mut poses = scene::resting(&self.game);
        for q in &mut poses { q.frame = (self.t * 2.0) as usize; }
        let figs = scene::figures(&self.game, &poses, &a.drawings, p, cam.eye);
        a.printer.print(self.view.as_mut().expect("made above"), &cam, &s, &figs, &a.sheets, &[], p, self.t, dpi);
    }

    fn draw(&self, _frame: &Frame) {
        let (w, h) = (screen_width(), screen_height());
        let Some(a) = &self.assets else { return };
        if let Some(v) = &self.view {
            kit::picture(&kit::corners(Rect::new(0.0, 0.0, w, h)), &v.picture, WHITE, |p: Vec2| Vec2::new(p.x / w, 1.0 - p.y / h));
        }
        let k = kit::Kit { fonts: &a.fonts, ink: &a.palettes[self.pal], u: 1.0 };
        k.paper(Rect::new(20.0, 20.0, 264.0, 240.0));
        k.text("Comms lamp", Vec2::new(40.0, 60.0), kit::Face::Shout, 24.0, k.ink.ink, kit::Align::Left);
        k.odds(Rect::new(40.0, 74.0, 224.0, 36.0), Some(75), 20.0);
        k.wrapped("Comms goes dark, and they’ll know who did it", Rect::new(40.0, 120.0, 224.0, 90.0), kit::Face::Bold, 15.0, k.ink.ink);
        k.icon(kit::icons::BEACON, Vec2::new(60.0, 230.0), 30.0, k.ink.ink, 2.2);
        k.icon(kit::icons::MEND, Vec2::new(100.0, 230.0), 30.0, k.ink.ink, 2.2);
        k.runes("ko sisti", Vec2::new(200.0, 230.0), 14.0, k.ink.ink, 3.0, 0.0);
        #[cfg(feature = "script")]
        self.script.drawn();
    }
}

/// The card in the menu.
pub fn emblem(_frame: &Frame, _at: Vec2, _size: f32, _clock: f32) {}
