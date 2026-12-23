//! What every screen draws with: the assets, the inks, and the time.

use macroquad::math::{Rect, Vec2, vec2};

use super::assets::Assets;
use super::kit::{self, Kit};
use super::palette::Palette;
use super::printer::{Sight, View};
use super::scene;
use super::shots::{self, Shot};

#[derive(Clone, Copy)]
pub struct Desk<'a> {
    pub assets: &'a Assets,
    pub ink: &'a Palette,
    pub now: f32,
    /// Nothing moves that does not have to.
    pub still: bool,
    /// Real pixels to a logical one.
    pub dpi: f32,
}

impl Desk<'_> {
    fn pixels(&self, size: Vec2) -> (u32, u32) {
        let px = |v: f32| (v * self.dpi).round().max(8.0) as u32;
        (px(size.x), px(size.y))
    }

    /// Whether a view is the size of this box.
    #[must_use]
    pub fn fits(&self, view: &View, size: Vec2) -> bool {
        let (w, h) = self.pixels(size);
        view.fits(w, h)
    }

    /// A view the size of this box, keeping the old one if it will do.
    pub fn fit(&self, view: &mut Option<View>, size: Vec2) {
        let (w, h) = self.pixels(size);
        if !view.as_ref().is_some_and(|v| v.fits(w, h)) {
            *view = Some(View::new(w, h));
        }
    }

    /// How tall somebody is.
    #[must_use]
    pub fn head(&self, who: usize) -> f32 {
        let sheet = self.assets.sheets.get(who).and_then(Option::as_ref);
        sheet.map_or(1.75, |s| s.head)
    }

    /// How tall everybody is.
    #[must_use]
    pub fn heights(&self) -> shots::Heights {
        std::array::from_fn(|who| self.head(who))
    }

    /// Print a shot as it is `t` seconds in.
    pub fn expose(&self, view: &mut View, shot: &Shot, t: f32) {
        let g = shot.ship(t);
        let a = self.assets;
        let mut ship = scene::scene(g, 0.6);
        ship.flat = shot.flat;
        let poses = shot.poses(t);
        let mut people = scene::figures(g, &poses, &a.drawings, self.ink, shot.camera.eye);
        for p in &mut people {
            p.sight = if shot.flat || shot.alone {
                Sight::Clear
            } else {
                Sight::Solid
            };
        }
        let mut marks = shot.marks(t, self.ink);
        if !shot.eye && !shot.jaws && !shot.flat {
            shots::lamps(&mut marks, g, &shot.camera, self.ink);
        }
        let now = if self.still { 0.0 } else { self.now };
        a.printer.print(
            view,
            &shot.camera,
            &ship,
            &people,
            &a.sheets,
            &marks,
            self.ink,
            now,
            self.dpi,
        );
    }

    pub const fn kit(&self, u: f32) -> Kit<'_> {
        Kit {
            fonts: &self.assets.fonts,
            ink: self.ink,
            u,
        }
    }
}

/// Show a view in a shape cut out of `frame`. The picture is cropped rather
/// than squashed if it is not the same shape.
pub fn show(view: &View, points: &[Vec2], frame: Rect) {
    kit::picture(points, &view.picture, macroquad::color::WHITE, |p| {
        let at = (p - frame.point()) / frame.size();
        let (shape, want) = (
            view.size.0 as f32 / view.size.1 as f32,
            frame.w / frame.h.max(1.0),
        );
        let keep = if shape > want {
            vec2(want / shape, 1.0)
        } else {
            vec2(1.0, shape / want)
        };
        let at = (at - 0.5) * keep + 0.5;
        // Render textures are the other way up.
        vec2(at.x, 1.0 - at.y)
    });
}
