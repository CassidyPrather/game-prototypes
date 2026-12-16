//! wnrpg's sound baker.
//!
//! The sounds are not synthesised at startup like the other prototypes'
//! are, and not dropped in raw from a pack either. They are *composed*:
//! [`recipes`] layers CC0 recordings with in-key bells and plucks, tunes
//! and filters them, and puts them in a small room, and [`dsp`] does it
//! with plain arithmetic so the result is the same every time. The baked
//! WAVs are committed under `assets/wnrpg/sfx/`; the game only loads
//! them. Rebake with `cargo run -p wnrpg-sfx`.

// Signal arithmetic reads as the formula it is; fused multiply-adds would
// hide it.
#![allow(clippy::suboptimal_flops)]

pub mod dsp;
pub mod recipes;

use std::collections::BTreeMap;
use std::path::Path;

use dsp::Buffer;
use recipes::{Layer, Recipe, Source};

/// Render one recipe, reading source files from `src_dir`.
pub fn render(
    recipe: &Recipe,
    src_dir: &Path,
    cache: &mut BTreeMap<&'static str, Buffer>,
) -> Result<Buffer, String> {
    let mut out = Buffer::default();
    for layer in &recipe.layers {
        let buf = layer_buffer(layer, src_dir, cache)?;
        out.mix(&buf, layer.at, layer.gain);
    }
    if recipe.highpass > 0.0 {
        out.highpass(recipe.highpass);
    }
    if recipe.lowpass > 0.0 {
        out.lowpass(recipe.lowpass);
    }
    out.reverb(recipe.room.0, recipe.room.1);
    if recipe.looped > 0.0 {
        out.make_loop(recipe.looped);
    } else {
        // Trim the tail where it falls 46 dB under the peak, then fade the
        // last few milliseconds so the cut never clicks.
        let floor = out.peak() * 0.005;
        out.trim(floor);
        out.fade(0.002, 0.06);
    }
    out.normalise(recipe.peak);
    Ok(out)
}

fn layer_buffer(
    layer: &Layer,
    src_dir: &Path,
    cache: &mut BTreeMap<&'static str, Buffer>,
) -> Result<Buffer, String> {
    let mut buf = match layer.source {
        Source::File(path) => {
            if !cache.contains_key(path) {
                cache.insert(path, dsp::load(&src_dir.join(path))?);
            }
            cache[path].clone()
        }
        Source::Bell(freq, decay) => dsp::bell(freq, decay),
        Source::Pluck(freq, decay) => dsp::pluck(freq, decay),
        Source::Wind(secs, from, to) => dsp::wind(secs, from, to),
        Source::Whistle(from, to, secs) => dsp::whistle(from, to, secs),
    };
    if layer.cut != (0.0, 0.0) {
        buf = buf.slice(layer.cut.0, layer.cut.1);
    }
    if layer.reverse {
        buf = buf.reversed();
    }
    if layer.semitones != 0.0 {
        buf = buf.pitched(layer.semitones);
    }
    if layer.lowpass > 0.0 {
        buf.lowpass(layer.lowpass);
    }
    if layer.fade_out > 0.0 {
        buf.fade(0.0, layer.fade_out);
    }
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each game's recipes, where their recordings are, and where they go.
    fn sets() -> [(Vec<recipes::Recipe>, std::path::PathBuf, std::path::PathBuf); 2] {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        [
            (
                recipes::all(),
                assets.join("wnrpg/sfx-src"),
                assets.join("wnrpg/sfx"),
            ),
            (
                recipes::submarine::all(),
                assets.clone(),
                assets.join("submarine/sfx"),
            ),
        ]
    }

    #[test]
    fn every_recipe_has_a_unique_name_and_real_sources() {
        for (all, src, _) in sets() {
            let mut names = std::collections::BTreeSet::new();
            for r in all {
                assert!(names.insert(r.name), "{} twice", r.name);
                for l in &r.layers {
                    if let Source::File(p) = l.source {
                        assert!(src.join(p).exists(), "{}: {p} missing", r.name);
                    }
                }
            }
        }
    }

    #[test]
    fn ship_in_a_bottle_is_made_of_recordings() {
        for r in recipes::submarine::all() {
            let real = |l: &Layer| matches!(l.source, Source::File(_));
            assert!(r.layers.iter().all(real), "{} is synthesised", r.name);
        }
    }

    #[test]
    fn every_baked_file_matches_a_recipe() {
        for (all, _, baked) in sets() {
            for r in all {
                let path = baked.join(format!("{}.wav", r.name));
                let bytes = std::fs::read(&path)
                    .unwrap_or_else(|_| panic!("{} not baked; run cargo run -p wnrpg-sfx", r.name));
                assert_eq!(&bytes[0..4], b"RIFF");
            }
        }
    }
}
