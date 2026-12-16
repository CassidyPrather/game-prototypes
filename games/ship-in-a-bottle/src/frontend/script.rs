//! Somebody at the keyboard who is not there, for looking at screens.
//!
//! `SHIP_SCRIPT` is commands with `;` between them: `wait 1.5`, `key 3`,
//! `click 700 400`, `drag 700 400 800 420`, `wheel -2`, `shot out.png`,
//! `quit`. Each happens on a frame of its own.

use std::cell::RefCell;

use macroquad::input::KeyCode;
use macroquad::math::{Vec2, vec2};
use macroquad::texture::get_screen_data;

use super::input::Input;

pub struct Script {
    steps: Vec<String>,
    wait: f32,
    /// A picture to take once this frame has been drawn.
    shot: RefCell<Option<String>>,
}

impl Default for Script {
    fn default() -> Self {
        let text = std::env::var("SHIP_SCRIPT").unwrap_or_default();
        let mut steps: Vec<String> = text
            .split(';')
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        steps.reverse();
        Self {
            steps,
            wait: 0.0,
            shot: RefCell::new(None),
        }
    }
}

fn key(name: &str) -> Option<KeyCode> {
    Some(match name {
        "0" => KeyCode::Key0,
        "1" => KeyCode::Key1,
        "2" => KeyCode::Key2,
        "3" => KeyCode::Key3,
        "4" => KeyCode::Key4,
        "5" => KeyCode::Key5,
        "6" => KeyCode::Key6,
        "7" => KeyCode::Key7,
        "8" => KeyCode::Key8,
        "enter" => KeyCode::Enter,
        "space" => KeyCode::Space,
        "tab" => KeyCode::Tab,
        "esc" => KeyCode::Escape,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "back" => KeyCode::Backspace,
        "m" => KeyCode::M,
        "p" => KeyCode::P,
        "q" => KeyCode::Q,
        "w" => KeyCode::W,
        "j" => KeyCode::J,
        "o" => KeyCode::O,
        "r" => KeyCode::R,
        "h" => KeyCode::H,
        "n" => KeyCode::N,
        "f8" => KeyCode::F8,
        _ => return None,
    })
}

impl Script {
    /// The frame is drawn: take its picture, if one was asked for.
    pub fn drawn(&self) {
        if let Some(path) = self.shot.take() {
            gl_bridge::with(|_| ());
            get_screen_data().export_png(&path);
        }
    }

    /// Put whatever comes next into this frame's input.
    pub fn play(&mut self, input: &mut Input, dt: f32) {
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        let Some(step) = self.steps.pop() else { return };
        let mut words = step.split(' ');
        let verb = words.next().unwrap_or("");
        let rest: Vec<&str> = words.collect();
        let n = |i: usize| {
            rest.get(i)
                .and_then(|w| w.parse::<f32>().ok())
                .unwrap_or(0.0)
        };
        let at = |i: usize| -> Vec2 { vec2(n(i), n(i + 1)) };
        match verb {
            "wait" => self.wait = n(0),
            "key" => input.keys.extend(rest.first().and_then(|k| key(k))),
            "click" => {
                input.at = at(0);
                input.tap = Some(at(0));
            }
            "hover" => input.at = at(0),
            "drag" => {
                input.at = at(2);
                input.drag = at(2) - at(0);
            }
            "wheel" => input.wheel = n(0),
            "shot" => *self.shot.borrow_mut() = Some(rest.join(" ")),
            "quit" => macroquad::miniquad::window::order_quit(),
            other => eprintln!("no such command: {other}"),
        }
    }
}
