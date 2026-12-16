//! Where everything goes while planning, for three shapes of window.

use macroquad::math::{Rect, Vec2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// A desktop, or a tablet on its side.
    Wide,
    /// A phone held upright.
    Tall,
    /// A phone on its side.
    Short,
}

/// Somebody's place: their face, and a panel for each action. On a phone
/// only whoever is picked has panels.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub face: Rect,
    pub name: Rect,
    pub acts: [Rect; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub shape: Shape,
    /// Logical pixels to a unit of the design.
    pub u: f32,
    pub window: Vec2,
    pub people: [Place; 3],
    pub big: Rect,
    /// The dark strip the buttons sit on, on a phone held upright.
    pub foot: Option<Rect>,
    pub verbs: [Rect; 8],
    pub map: Rect,
    pub undo: Rect,
    pub play: Rect,
    /// How far in the header starts, to leave the menu its way out.
    pub room: f32,
}

/// Which shape a window is.
#[must_use]
pub fn shape(w: f32, h: f32) -> Shape {
    if w < h * 0.95 {
        Shape::Tall
    } else if h < 520.0 {
        Shape::Short
    } else {
        Shape::Wide
    }
}

/// A design unit, for a window this size.
#[must_use]
pub fn unit(w: f32, h: f32) -> f32 {
    match shape(w, h) {
        Shape::Wide => (h / 810.0).min(w / 1180.0),
        Shape::Tall => (w / 390.0).min(h / 700.0),
        Shape::Short => (h / 390.0).min(w / 660.0),
    }
    .max(0.4)
}

impl Layout {
    /// `hosted` leaves the menu's way out its corner.
    #[must_use]
    pub fn new(w: f32, h: f32, hosted: bool) -> Self {
        let shape = shape(w, h);
        let u = unit(w, h);
        let r = |x: f32, y: f32, w: f32, h: f32| Rect::new(x * u, y * u, w * u, h * u);
        let (dw, dh) = (w / u, h / u);
        let mut out = Self {
            shape,
            u,
            window: vec2(w, h),
            people: [Place::default(); 3],
            big: Rect::default(),
            foot: None,
            verbs: [Rect::default(); 8],
            map: Rect::default(),
            undo: Rect::default(),
            play: Rect::default(),
            room: if hosted { 52.0 * u } else { 0.0 },
        };
        match shape {
            Shape::Wide => {
                let each = (dw - 66.0) / 3.0;
                for (i, p) in out.people.iter_mut().enumerate() {
                    let x = (i as f32).mul_add(each + 13.0, 20.0);
                    let half = (each - 72.0) * 0.5;
                    p.face = r(x, 54.0, 76.0, 142.0);
                    p.name = r(x, 160.0, 76.0, 36.0);
                    p.acts = [0.0f32, 1.0].map(|n| r(half.mul_add(n, x + 72.0), 54.0, half, 142.0));
                }
                out.big = r(20.0, 208.0, dw - 40.0, dh - 328.0);
                for (i, v) in out.verbs.iter_mut().enumerate() {
                    *v = r((i as f32).mul_add(122.0, 20.0), dh - 108.0, 112.0, 88.0);
                }
                out.verbs[7] = r(874.0, dh - 86.0, 78.0, 66.0);
                out.map = r(dw - 250.0, 5.0, 130.0, 44.0);
                out.undo = r(dw - 112.0, 5.0, 92.0, 44.0);
                out.play = r(dw - 198.0, dh - 108.0, 178.0, 88.0);
            }
            Shape::Tall => {
                let each = (dw - 32.0) / 3.0;
                let half = (dw - 20.0) * 0.5;
                for (i, p) in out.people.iter_mut().enumerate() {
                    let x = (i as f32).mul_add(each + 6.0, 10.0);
                    p.face = r(x, 50.0, 52.0, 54.0);
                    p.name = r(x, 50.0, each, 54.0);
                    p.acts = [0.0f32, 1.0].map(|n| r(half.mul_add(n, 10.0), 112.0, half, 92.0));
                }
                out.big = r(10.0, 212.0, dw - 20.0, dh - 212.0 - 190.0);
                let foot = dh - 182.0;
                out.foot = Some(r(0.0, foot, dw, 182.0));
                let wide = (dw - 20.0 - 24.0) / 7.0;
                for (i, v) in out.verbs.iter_mut().enumerate() {
                    *v = r(
                        (i as f32).mul_add(wide + 4.0, 10.0),
                        foot + 12.0,
                        wide,
                        82.0,
                    );
                }
                let y = foot + 102.0;
                out.verbs[7] = r(10.0, y, 62.0, 66.0);
                out.map = r(78.0, y, 52.0, 66.0);
                out.undo = r(136.0, y, 52.0, 66.0);
                out.play = r(196.0, y, dw - 206.0, 66.0);
            }
            Shape::Short => {
                for (i, p) in out.people.iter_mut().enumerate() {
                    let y = (i as f32).mul_add(48.0, 50.0);
                    p.face = r(8.0, y, 44.0, 44.0);
                    p.name = r(8.0, y, 168.0, 44.0);
                    p.acts = [0.0f32, 1.0].map(|n| r(8.0, n.mul_add(96.0, 196.0), 168.0, 90.0));
                }
                let x = dw - 184.0;
                out.big = r(184.0, 8.0, x - 192.0, dh - 16.0);
                for (i, v) in out.verbs.iter_mut().enumerate() {
                    let (c, l) = ((i % 2) as f32, (i / 2) as f32);
                    *v = r(c.mul_add(90.0, x), l.mul_add(65.0, 8.0), 86.0, 61.0);
                }
                out.map = r(x, 270.0, 86.0, 46.0);
                out.undo = r(x + 90.0, 270.0, 86.0, 46.0);
                out.play = r(x, 322.0, 176.0, dh - 330.0);
            }
        }
        out
    }

    /// Whether everybody's panels are on show, or only whoever is picked's.
    #[must_use]
    pub fn all(&self) -> bool {
        self.shape == Shape::Wide
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_off_the_window_or_too_small_to_press() {
        for (w, h) in [
            (1440.0, 810.0),
            (1920.0, 1080.0),
            (1024.0, 768.0),
            (390.0, 844.0),
            (360.0, 640.0),
            (844.0, 390.0),
            (667.0, 375.0),
        ] {
            let l = Layout::new(w, h, true);
            let all: Vec<&Rect> = l.verbs.iter().chain([&l.map, &l.undo, &l.play]).collect();
            for r in &all {
                assert!(r.x >= 0.0 && r.x + r.w <= w + 0.1, "{w}x{h}: {r:?}");
                assert!(r.y >= 0.0 && r.y + r.h <= h + 0.1, "{w}x{h}: {r:?}");
                assert!(r.h >= 38.0 && r.w >= 43.0, "{w}x{h}: {r:?}");
            }
            for (i, a) in all.iter().enumerate() {
                for b in &all[i + 1..] {
                    assert!(!a.overlaps(b), "{w}x{h}: {a:?} and {b:?}");
                }
            }
            assert!(l.big.h > 150.0, "{w}x{h}: {:?}", l.big);
        }
    }
}
