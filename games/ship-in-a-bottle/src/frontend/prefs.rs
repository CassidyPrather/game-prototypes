//! What the player has set, kept between visits.

use super::assets::Assets;
use super::palette::Palette;

const PALETTE: &str = "ship-in-a-bottle/palette";
const PAINT: &str = "ship-in-a-bottle/paint";
const QUIET: &str = "ship-in-a-bottle/quiet";
/// Somebody has been told how it goes.
const MET: &str = "ship-in-a-bottle/met";
const STILL: &str = "ship-in-a-bottle/still";
/// The web page keeps this one the same as the system's own setting. It was
/// Space Trucking's first, and has its name.
const SYSTEM: &str = "space-trucking/reduced-motion";

fn get(key: &str) -> Option<String> {
    quad_storage::STORAGE.lock().ok()?.get(key)
}

fn set(key: &str, value: &str) {
    if let Ok(mut s) = quad_storage::STORAGE.lock() {
        s.set(key, value);
    }
}

#[derive(Clone, Copy, Debug, Default)]
#[expect(clippy::struct_excessive_bools, reason = "each is a switch of its own")]
pub struct Prefs {
    /// Which palette.
    pub palette: usize,
    /// The other of printed and painted from what the palette asks for.
    pub paint: bool,
    pub quiet: bool,
    /// Nothing moves that does not have to.
    pub still: bool,
    /// They have been told how it goes.
    pub met: bool,
}

impl Prefs {
    #[must_use]
    pub fn load() -> Self {
        // A script has to look the same every time.
        if cfg!(feature = "script") {
            return Self::default();
        }
        let on = |key| get(key).map(|v| v == "1");
        Self {
            palette: get(PALETTE).and_then(|v| v.parse().ok()).unwrap_or(0),
            paint: on(PAINT).unwrap_or(false),
            quiet: on(QUIET).unwrap_or(false),
            met: on(MET).unwrap_or(false),
            still: on(STILL).or_else(|| on(SYSTEM)).unwrap_or(false),
        }
    }

    pub fn save(&self) {
        if cfg!(feature = "script") {
            return;
        }
        let on = |v: bool| if v { "1" } else { "0" };
        set(PALETTE, &self.palette.to_string());
        set(PAINT, on(self.paint));
        set(QUIET, on(self.quiet));
        set(STILL, on(self.still));
        set(MET, on(self.met));
    }

    /// The inks as they are set.
    #[must_use]
    pub fn inks(&self, a: &Assets) -> Palette {
        let mut p = a.palettes[self.palette % a.palettes.len()].clone();
        if self.paint {
            p.paint = 1.0 - p.paint;
        }
        p
    }
}
