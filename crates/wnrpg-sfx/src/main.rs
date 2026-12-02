//! `cargo run -p wnrpg-sfx`: bake every recipe into `assets/wnrpg/sfx/`.

use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/wnrpg");
    let src = root.join("sfx-src");
    let out = root.join("sfx");
    std::fs::create_dir_all(&out).expect("can make the output folder");
    let mut cache = BTreeMap::new();
    let mut total = 0usize;
    println!("{:<16} {:>6} {:>6}", "sound", "secs", "kB");
    for recipe in wnrpg_sfx::recipes::all() {
        let buf = match wnrpg_sfx::render(&recipe, &src, &mut cache) {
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
