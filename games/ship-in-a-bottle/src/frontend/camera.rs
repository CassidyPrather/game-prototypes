//! Where the ship is looked at from, and how its tiles sit in the world.
//!
//! Metres, with the bow along +x, port along +y and up along +z. The deck
//! plan counts its rows from port, so a row further down the plan is further
//! to starboard.

use macroquad::math::{Mat4, Vec2, Vec3, vec3};
use wnrpg_heist::Tile;

use super::printer::Lens;

/// How high a deck's floor is.
#[must_use]
pub const fn floor(deck: u8) -> f32 {
    if deck == 0 { 3.1 } else { 0.0 }
}

/// The middle of a tile, at floor level.
#[must_use]
pub fn ground(t: Tile) -> Vec3 {
    vec3(f32::from(t.x) + 0.5, 8.5 - f32::from(t.y), floor(t.deck))
}

/// Where each room's lamp hangs, by room. The two halves of the engine room
/// share one.
pub const LAMPS: [Vec3; 12] = [
    vec3(1.9, 4.5, 2.6),
    vec3(8.0, 6.3, 5.03),
    vec3(8.0, 2.1, 5.03),
    vec3(14.0, 6.5, 5.03),
    vec3(13.9, 1.7, 5.03),
    vec3(19.0, 4.5, 5.03),
    vec3(1.9, 4.5, 2.6),
    vec3(8.0, 6.9, 1.93),
    vec3(9.0, 1.9, 1.93),
    vec3(14.0, 6.1, 1.93),
    vec3(14.0, 1.6, 1.93),
    vec3(18.9, 4.5, 1.93),
];

/// The tile under a point.
#[must_use]
pub fn tile_at(p: Vec3, deck: u8) -> Tile {
    Tile {
        deck,
        x: p.x.floor() as i8,
        y: (9.0 - p.y).floor() as i8,
    }
}

/// A camera.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub eye: Vec3,
    pub look: Vec3,
    /// Degrees, top to bottom.
    pub fov: f32,
    /// Degrees. Positive leans the picture to the left.
    pub roll: f32,
    /// In the room with them, rather than following from outside the hull.
    pub inside: bool,
    /// Whoever the peel opens the ship round, at chest height.
    pub with: Vec3,
    /// 0 close in, 1 pulled all the way back.
    pub pulled: f32,
    /// How far over the whole picture is moved, in half-pictures.
    pub shift: Vec2,
}

impl Camera {
    /// The follow camera: an orbit round somebody.
    #[must_use]
    pub fn orbit(with: Vec3, yaw: f32, pitch: f32, dist: f32, wide: bool) -> Self {
        let at = with
            + dist
                * vec3(
                    pitch.cos() * yaw.cos(),
                    pitch.cos() * yaw.sin(),
                    pitch.sin(),
                );
        Self {
            eye: at,
            look: with,
            fov: if wide { 35.5 } else { 54.4 },
            roll: 0.0,
            inside: false,
            with,
            pulled: 0.0,
            shift: Vec2::ZERO,
        }
    }

    #[must_use]
    pub fn lens(&self, aspect: f32) -> Lens {
        let back = (self.eye - self.look).normalize_or_zero();
        let side = vec3(0.0, 0.0, 1.0).cross(back).normalize_or_zero();
        let over = back.cross(side);
        let lean = self.roll.to_radians();
        let right = side * lean.cos() + over * lean.sin();
        let up = over * lean.cos() - side * lean.sin();
        let view = Mat4::from_cols(
            vec3(right.x, up.x, back.x).extend(0.0),
            vec3(right.y, up.y, back.y).extend(0.0),
            vec3(right.z, up.z, back.z).extend(0.0),
            vec3(-right.dot(self.eye), -up.dot(self.eye), -back.dot(self.eye)).extend(1.0),
        );
        let near = if self.inside {
            0.08
        } else if self.pulled < 0.0 {
            // A long way off, where a coarse depth buffer needs the help.
            4.0
        } else {
            0.3
        };
        let over = Mat4::from_translation(self.shift.extend(0.0));
        let all = over * Mat4::perspective_rh_gl(self.fov.to_radians(), aspect, near, 100.0) * view;
        Lens {
            all,
            view,
            eye: self.eye,
            back,
            right,
            up,
        }
    }

    /// How far off whoever it is with is, along the line of sight.
    #[must_use]
    pub fn reach(&self) -> f32 {
        let back = (self.eye - self.look).normalize_or_zero();
        (self.eye - self.with).dot(back)
    }

    /// The height of the floor they are standing on. Pulled back, it is the
    /// top deck's, so that both decks show.
    #[must_use]
    pub fn deck(&self) -> f32 {
        if self.with.z > 2.9 || self.pulled > 0.0 {
            floor(0)
        } else {
            floor(1)
        }
    }

    /// The hole the peel opens: its middle and its radii, in half-pictures.
    #[must_use]
    pub fn hole(&self, aspect: f32) -> [f32; 4] {
        let (x, y) = self
            .lens(aspect)
            .project(self.with)
            .map_or((0.0, 0.0), |p| {
                (p.x.mul_add(2.0, -1.0), p.y.mul_add(-2.0, 1.0))
            });
        let grow = self.pulled.mul_add(1.6, 1.0);
        let (w, h) = if self.inside {
            (0.75, 0.95)
        } else if aspect > 1.0 {
            (0.78, 0.92)
        } else {
            (1.15, 0.62)
        };
        [x, y, w * grow, h * grow]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wnrpg_heist::deck::ROOMS;

    #[test]
    fn the_lamps_are_where_the_mesh_hangs_them() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/submarine/ship.json"
        );
        let text = std::fs::read_to_string(path).expect("the ship is in the repository");
        let doc = json_lite::Json::parse(&text).expect("it parses");
        for (room, at) in ROOMS.iter().zip(LAMPS) {
            let key = if room.key == "engineL" {
                "engineU"
            } else {
                room.key
            };
            let there = doc.get("lamps").get(key);
            let there = vec3(there.at(0).f32(), there.at(1).f32(), there.at(2).f32());
            assert!(there.distance(at) < 0.01, "{}: {there}", room.name);
        }
    }

    #[test]
    fn tiles_and_places_agree() {
        for r in &ROOMS {
            let t = r.middle();
            assert_eq!(tile_at(ground(t), t.deck), t);
        }
    }
}
