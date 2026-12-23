//! Everything fetched at runtime.
//!
//! The ship and the cast are several megabytes, so none of it is in the
//! wasm. Every fetch starts at once and is looked in on each frame; the game
//! starts when the ones it cannot do without have come.

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use json_lite::Json;
use macroquad::file::load_file;
use macroquad::text::{Font, load_ttf_font_from_bytes};
use macroquad::texture::{FilterMode, Image, Texture2D};
use wnrpg_heist::game::{ROLES, Side};

use super::cast::Drawings;
use super::palette::{self, Palette};
use super::printer::{Printer, Sheet};

/// Where it all is, relative to the page or the working directory.
const DIR: &str = "assets/submarine";

/// What a file turns into: its bytes, or nothing.
type Coming = Pin<Box<dyn Future<Output = Option<Vec<u8>>>>>;

/// A file on its way.
struct Fetch {
    path: String,
    coming: Option<Coming>,
    got: Option<Vec<u8>>,
}

impl Fetch {
    fn new(path: &str) -> Self {
        let full = format!("{DIR}/{path}");
        let name = full.clone();
        Self {
            path: name,
            coming: Some(Box::pin(async move { load_file(&full).await.ok() })),
            got: None,
        }
    }

    /// Look in on it. True once it has come, or is not going to.
    fn look(&mut self) -> bool {
        let Some(f) = self.coming.as_mut() else {
            return true;
        };
        let mut context = Context::from_waker(Waker::noop());
        match f.as_mut().poll(&mut context) {
            Poll::Ready(got) => {
                self.got = got;
                self.coming = None;
                true
            }
            Poll::Pending => false,
        }
    }

    fn json(&self) -> Option<Json> {
        let text = std::str::from_utf8(self.got.as_deref()?).ok()?;
        Json::parse(text)
    }
}

/// The four faces: one for shouting, three weights for everything else.
pub struct Fonts {
    pub shout: Font,
    pub plain: Font,
    pub bold: Font,
    pub black: Font,
}

/// What the game cannot start without.
pub struct Assets {
    pub printer: Printer,
    pub palettes: Vec<Palette>,
    pub fonts: Fonts,
    pub sheets: Vec<Option<Sheet>>,
    pub drawings: Vec<Drawings>,
}

/// A sheet and what is on it.
fn sheet(doc: &Json, png: &[u8]) -> Result<Sheet, String> {
    let image = Image::from_file_with_format(png, None).map_err(|e| e.to_string())?;
    let texture = Texture2D::from_image(&image);
    // Distances, which are for reading between.
    texture.set_filter(FilterMode::Linear);
    let foot = (doc.get("foot").at(0).f32(), doc.get("foot").at(1).f32());
    let cells = doc.get("cells").list().iter().map(|c| {
        let at = |i: usize| c.at(i).f32();
        [at(0), at(1), at(2), at(3), at(4) - foot.0, at(5) - foot.1]
    });
    Ok(Sheet {
        texture,
        cells: cells.collect(),
        unit: doc.get("units_per_px").f32(),
        head: doc.get("head").f32(),
    })
}

pub struct Loading {
    files: Vec<Fetch>,
}

const FONTS: [&str; 4] = ["dela", "zen5", "zen7", "zen9"];

impl Default for Loading {
    fn default() -> Self {
        let mut files = vec![
            Fetch::new("ship.json"),
            Fetch::new("ship.bin"),
            Fetch::new("palettes.json"),
        ];
        files.extend(FONTS.iter().map(|f| Fetch::new(&format!("fonts/{f}.ttf"))));
        for r in &ROLES {
            for sheet in ["", "-face"] {
                files.push(Fetch::new(&format!("cast/{}{sheet}.json", r.key)));
                files.push(Fetch::new(&format!("cast/{}{sheet}.png", r.key)));
            }
        }
        for r in ROLES.iter().filter(|r| r.side == Side::Hijackers) {
            files.push(Fetch::new(&format!("cast/{}-cover.json", r.key)));
            files.push(Fetch::new(&format!("cast/{}-cover.png", r.key)));
        }
        Self { files }
    }
}

impl Loading {
    /// Look in on every file. The fraction that has come.
    pub fn look(&mut self) -> f32 {
        let here = self.files.iter_mut().map(|f| usize::from(f.look()));
        let here: usize = here.sum();
        here as f32 / self.files.len() as f32
    }

    /// The fraction that had come, last time.
    #[must_use]
    pub fn part(&self) -> f32 {
        let here = self.files.iter().filter(|f| f.coming.is_none()).count();
        here as f32 / self.files.len() as f32
    }

    /// Make everything from what has come.
    pub fn finish(&self) -> Result<Assets, String> {
        let want = |i: usize| {
            let f = &self.files[i];
            f.got
                .as_deref()
                .ok_or_else(|| format!("{} is missing", f.path))
        };
        let json = |i: usize| {
            let f = &self.files[i];
            f.json().ok_or_else(|| format!("{} is unreadable", f.path))
        };
        let ship = json(0)?;
        let keys: Vec<String> = ship
            .get("keys")
            .list()
            .iter()
            .map(|k| k.text().to_owned())
            .collect();
        let palettes = palette::load(&json(2)?, &keys);
        if palettes.is_empty() {
            return Err("palettes.json has no palettes".to_owned());
        }
        let font = |i: usize| {
            let f = load_ttf_font_from_bytes(want(i)?).map_err(|e| e.to_string())?;
            Ok::<Font, String>(f)
        };
        let fonts = Fonts {
            shout: font(3)?,
            plain: font(4)?,
            bold: font(5)?,
            black: font(6)?,
        };
        let first = 3 + FONTS.len();
        // Everybody, and then everybody's face.
        let mut sheets = Vec::new();
        let mut drawings = Vec::new();
        for face in 0..2 {
            for (who, role) in ROLES.iter().enumerate() {
                // Somebody whose sheet is missing is played by somebody else,
                // rather than not at all.
                let file = |w: usize| first + w * 4 + face * 2;
                let have = |w: &usize| {
                    self.files[file(*w)].got.is_some() && self.files[file(*w) + 1].got.is_some()
                };
                let cast = std::iter::once(who)
                    .chain((0..ROLES.len()).filter(|&w| ROLES[w].side == role.side))
                    .chain(0..ROLES.len())
                    .find(have)
                    .ok_or("there is nobody to draw")?;
                let doc = json(file(cast))?;
                sheets.push(Some(sheet(&doc, want(file(cast) + 1)?)?));
                drawings.push(Drawings::read(&doc));
            }
        }
        // Whoever is on the cover, or nobody if that has not come.
        for files in self.files[first + ROLES.len() * 4..].chunks(2) {
            let doc = files[0].json().unwrap_or(Json::Null);
            let image = files[1].got.as_deref();
            sheets.push(image.and_then(|i| sheet(&doc, i).ok()));
            drawings.push(Drawings::read(&doc));
        }
        Ok(Assets {
            printer: Printer::new(&ship, want(1)?)?,
            palettes,
            fonts,
            sheets,
            drawings,
        })
    }
}
