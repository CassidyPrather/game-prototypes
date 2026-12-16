//! What the player did this frame, whatever they did it with.

use macroquad::input::{
    KeyCode, MouseButton, Touch, TouchPhase, get_keys_pressed, is_key_down, is_mouse_button_down,
    is_mouse_button_pressed, is_mouse_button_released, mouse_position, mouse_wheel, touches,
};
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::miniquad::window::dpi_scale;

/// A press that moves further than this, in logical pixels, is a drag.
const SLOP: f32 = 9.0;

#[derive(Clone, Debug, Default)]
pub struct Input {
    /// Where the pointer is.
    pub at: Vec2,
    /// Pressed and let go in one place, this frame.
    pub tap: Option<Vec2>,
    /// Twice, quickly.
    pub double: bool,
    /// How far it was dragged this frame.
    pub drag: Vec2,
    /// Where the drag started.
    pub grabbed: Option<Vec2>,
    /// Up pulls back.
    pub wheel: f32,
    /// How much further apart two fingers are than last frame, as a ratio.
    pub pinch: f32,
    pub keys: Vec<KeyCode>,
    /// The pointer is a mouse, so there is such a thing as hovering.
    pub hovers: bool,
    /// Space, or a finger, is being held.
    pub held: bool,
}

impl Input {
    #[must_use]
    pub fn key(&self, k: KeyCode) -> bool {
        self.keys.contains(&k)
    }

    #[must_use]
    pub fn tapped(&self, r: Rect) -> bool {
        self.tap.is_some_and(|t| r.contains(t))
    }

    #[must_use]
    pub const fn over(&self, r: Rect) -> bool {
        self.hovers && r.contains(self.at)
    }

    /// Anything at all that means "go on".
    #[must_use]
    pub fn any(&self) -> bool {
        self.tap.is_some() || self.key(KeyCode::Space) || self.key(KeyCode::Enter)
    }
}

/// What has to be remembered between frames to tell a tap from a drag.
#[derive(Debug, Default)]
pub struct Pointer {
    from: Option<Vec2>,
    last: Vec2,
    moved: bool,
    spread: Option<f32>,
    touched: bool,
    since_tap: f32,
    last_tap: Vec2,
    down_for: f32,
}

/// Where a finger is, in the units of everything else. macroquad gives the
/// mouse in logical pixels, but fingers in the screen's own.
fn finger(t: &Touch) -> Vec2 {
    t.position / dpi_scale()
}

impl Pointer {
    pub fn read(&mut self, dt: f32) -> Input {
        let fingers = touches();
        self.touched |= !fingers.is_empty();
        let mut out = Input {
            pinch: 1.0,
            keys: get_keys_pressed().into_iter().collect(),
            hovers: !self.touched,
            wheel: mouse_wheel().1,
            ..Input::default()
        };
        self.since_tap += dt;
        let alive: Vec<Vec2> = fingers
            .iter()
            .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
            .map(finger)
            .collect();
        // Two fingers are a pinch, and nothing else until both are up.
        if let [a, b, ..] = alive[..] {
            let spread = a.distance(b).max(1.0);
            out.pinch = self.spread.map_or(1.0, |s| spread / s);
            self.spread = Some(spread);
            self.from = None;
            self.moved = true;
            out.at = (a + b) * 0.5;
            return out;
        }
        self.spread = None;
        // macroquad passes a first finger on as the mouse, so one path does
        // for both.
        let at = fingers
            .first()
            .map_or_else(|| Vec2::from(mouse_position()), finger);
        out.at = at;
        if is_mouse_button_pressed(MouseButton::Left) {
            self.from = Some(at);
            self.last = at;
            self.moved = false;
            self.down_for = 0.0;
        }
        if let Some(from) = self.from {
            self.down_for += dt;
            self.moved |= from.distance(at) > SLOP;
            if self.moved {
                out.drag = at - self.last;
                out.grabbed = Some(from);
            }
            self.last = at;
            if is_mouse_button_released(MouseButton::Left)
                || !is_mouse_button_down(MouseButton::Left)
            {
                if !self.moved {
                    out.tap = Some(from);
                    out.double = self.since_tap < 0.35 && self.last_tap.distance(from) < 20.0;
                    self.since_tap = 0.0;
                    self.last_tap = from;
                }
                self.from = None;
            }
        }
        out.held = is_key_down(KeyCode::Space) || (self.from.is_some() && self.down_for > 0.45);
        if out.at == Vec2::ZERO {
            out.at = vec2(-1.0, -1.0);
        }
        out
    }
}
