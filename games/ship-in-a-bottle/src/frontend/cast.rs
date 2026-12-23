//! Which drawing of somebody to use.
//!
//! Nothing here knows who anybody is. A sheet says what clips it has, and a
//! clip it does not have is played by the nearest one it does.

use json_lite::Json;
use macroquad::math::Vec3;

/// What somebody is doing, as the sheets name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clip {
    Idle,
    Walk,
    Run,
    Use,
    Grab,
    Stagger,
    Brace,
    Crouch,
    Kneel,
    Point,
    HandsUp,
    Swing,
    Shoot,
    /// On the floor.
    Down,
    /// Both arms up, and pleased about it.
    Cheer,
    /// Head and shoulders only, from the other sheet.
    Bust(Look),
    /// The one big drawing of each hijacker.
    Cover,
}

/// What a face is doing, close to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Calm,
    Talk,
    Grit,
    Shout,
    Wide,
    Glad,
    Hurt,
    Shut,
}

impl Look {
    const fn key(self) -> &'static str {
        match self {
            Self::Calm => "calm",
            Self::Talk => "talk",
            Self::Grit => "grit",
            Self::Shout => "shout",
            Self::Wide => "wide",
            Self::Glad => "glad",
            Self::Hurt => "hurt",
            Self::Shut => "shut",
        }
    }
}

impl Clip {
    const fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Walk => "walk",
            Self::Run => "run",
            Self::Use => "use",
            Self::Grab => "grab",
            Self::Stagger => "stagger",
            Self::Brace => "brace",
            Self::Crouch => "crouch",
            Self::Kneel => "kneel",
            Self::Point => "point",
            Self::HandsUp => "hands_up",
            Self::Swing => "swing",
            Self::Shoot => "shoot",
            Self::Down => "down",
            Self::Cheer => "cheer",
            Self::Bust(look) => look.key(),
            Self::Cover => "cover",
        }
    }

    /// What will do instead.
    const fn or(self) -> Self {
        match self {
            Self::Swing => Self::Grab,
            Self::Shoot => Self::Point,
            Self::Run => Self::Walk,
            Self::Down => Self::Kneel,
            Self::Cheer => Self::HandsUp,
            _ => Self::Idle,
        }
    }
}

/// A sheet's clips: where each starts, and how many drawings it has.
pub struct Drawings {
    clips: Vec<(String, usize, usize)>,
    yaws: usize,
}

impl Drawings {
    #[must_use]
    pub fn read(doc: &Json) -> Self {
        let clips = doc.get("clips").fields().map(|(name, c)| {
            (
                name.to_owned(),
                c.get("first").size(),
                c.get("frames").size().max(1),
            )
        });
        Self {
            clips: clips.collect(),
            yaws: doc.get("yaws").list().len().max(1),
        }
    }

    fn find(&self, clip: Clip) -> (usize, usize) {
        let named = |c: Clip| self.clips.iter().find(|x| x.0 == c.key());
        named(clip)
            .or_else(|| named(clip.or()))
            .or_else(|| self.clips.first())
            .map_or((0, 1), |c| (c.1, c.2))
    }

    /// The cell of a drawing of somebody facing `face` degrees, seen from
    /// `eye`, and whether to mirror it. The sheets have five of the eight
    /// directions, starting from the one that faces us.
    #[must_use]
    pub fn cell(&self, clip: Clip, frame: usize, face: f32, at: Vec3, eye: Vec3) -> (usize, bool) {
        let to_eye = (eye.y - at.y).atan2(eye.x - at.x).to_degrees();
        let turn = (face - to_eye).rem_euclid(360.0);
        if matches!(clip, Clip::Bust(_) | Clip::Cover) {
            // Drawn once, turned a little to our left.
            return (self.find(clip).0, turn < 180.0);
        }
        let eighth = (turn / 45.0).round() as usize % 8;
        let (yaw, mirrored) = if eighth > 4 {
            (8 - eighth, true)
        } else {
            (eighth, false)
        };
        let (first, frames) = self.find(clip);
        (
            first + frame % frames * self.yaws + yaw.min(self.yaws - 1),
            mirrored,
        )
    }
}
