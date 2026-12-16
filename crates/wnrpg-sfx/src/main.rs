//! `cargo run -p wnrpg-sfx`: bake every recipe into `assets/wnrpg/sfx/` and
//! `assets/submarine/sfx/`. Name one of those two folders to bake only it.

use std::collections::BTreeMap;
use std::path::Path;

use wnrpg_sfx::recipes::{self, Recipe};

fn main() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let wnrpg = assets.join("wnrpg");
    let only = std::env::args().nth(1);
    let wanted = |name: &str| only.as_deref().is_none_or(|o| o == name);
    if wanted("wnrpg") {
        bake(&recipes::all(), &wnrpg.join("sfx-src"), &wnrpg.join("sfx"));
    }
    if wanted("submarine") {
        bake(
            &recipes::submarine::all(),
            &assets,
            &assets.join("submarine/sfx"),
        );
    }
}

fn bake(all: &[Recipe], src: &Path, out: &Path) {
    std::fs::create_dir_all(out).expect("can make the output folder");
    let mut cache = BTreeMap::new();
    let mut total = 0usize;
    println!("{:<16} {:>6} {:>6}", "sound", "secs", "kB");
    for recipe in all {
        let buf = match wnrpg_sfx::render(recipe, src, &mut cache) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("{}: {e}", recipe.name);
                std::process::exit(1);
            }
        };
        let wav = buf.wav();
        total += wav.len();
        println!(
            "{:<16} {:>6.2} {:>6}",
            recipe.name,
            buf.seconds(),
            wav.len() / 1024
        );
        std::fs::write(out.join(format!("{}.wav", recipe.name)), wav).expect("can write the sound");
    }
    println!("total {} kB", total / 1024);
}
