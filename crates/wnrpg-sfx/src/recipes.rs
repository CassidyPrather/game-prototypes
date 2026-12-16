//! Every sound wnrpg's pilot makes, as a recipe of layers.
//!
//! The raw material is CC0 recordings (see `CREDITS.md`) in
//! `assets/wnrpg/sfx-src/`, by pack. A recipe tunes and stacks them, adds
//! a struck or plucked note where a sound should *mean* something, and
//! puts the lot in a small night-time room. Pitched layers keep to E major
//! pentatonic, the menu's key, so a busy round is a chord and not a clash.
//!
//! To change a sound: edit its recipe here and run
//! `cargo run -p wnrpg-sfx`, which rewrites `assets/wnrpg/sfx/`.

pub mod submarine;

/// E major pentatonic, and a few octaves of it.
pub mod note {
    pub const E3: f32 = 164.81;
    pub const B3: f32 = 246.94;
    pub const E4: f32 = 329.63;
    pub const FS4: f32 = 369.99;
    pub const GS4: f32 = 415.30;
    pub const B4: f32 = 493.88;
    pub const CS5: f32 = 554.37;
    pub const E5: f32 = 659.26;
    pub const FS5: f32 = 739.99;
    pub const GS5: f32 = 830.61;
    pub const B5: f32 = 987.77;
    pub const E6: f32 = 1318.51;
}

use note::{B3, B4, B5, E3, E4, E5, E6, FS5, GS4, GS5};

/// Where a layer's sound comes from.
#[derive(Clone, Copy, Debug)]
pub enum Source {
    /// A file under `assets/wnrpg/sfx-src/`.
    File(&'static str),
    /// A struck bell at a pitch, dying over seconds.
    Bell(f32, f32),
    /// A plucked string at a pitch, dying over seconds.
    Pluck(f32, f32),
    /// Wind for seconds, its colour sweeping between two cutoffs.
    Wind(f32, f32, f32),
    /// A whistle gliding between two pitches over seconds.
    Whistle(f32, f32, f32),
}

/// One layer of a sound.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub source: Source,
    pub gain: f32,
    /// Seconds after the sound starts.
    pub at: f32,
    pub semitones: f32,
    /// Part of the source to use: start and length in seconds (0 = rest).
    pub cut: (f32, f32),
    pub fade_out: f32,
    pub reverse: bool,
    /// Low-pass cutoff for this layer alone, 0 for none.
    pub lowpass: f32,
}

impl Layer {
    const fn new(source: Source) -> Self {
        Self {
            source,
            gain: 1.0,
            at: 0.0,
            semitones: 0.0,
            cut: (0.0, 0.0),
            fade_out: 0.0,
            reverse: false,
            lowpass: 0.0,
        }
    }
    const fn gain(mut self, g: f32) -> Self {
        self.gain = g;
        self
    }
    const fn at(mut self, t: f32) -> Self {
        self.at = t;
        self
    }
    const fn pitch(mut self, semitones: f32) -> Self {
        self.semitones = semitones;
        self
    }
    const fn cut(mut self, start: f32, len: f32) -> Self {
        self.cut = (start, len);
        self.fade_out = 0.03;
        self
    }
    const fn fade(mut self, seconds: f32) -> Self {
        self.fade_out = seconds;
        self
    }
    const fn rev(mut self) -> Self {
        self.reverse = true;
        self
    }
    const fn lp(mut self, hz: f32) -> Self {
        self.lowpass = hz;
        self
    }
}

const fn f(path: &'static str) -> Layer {
    Layer::new(Source::File(path))
}
const fn bell(freq: f32, decay: f32) -> Layer {
    Layer::new(Source::Bell(freq, decay))
}
const fn pluck(freq: f32, decay: f32) -> Layer {
    Layer::new(Source::Pluck(freq, decay))
}

/// One finished sound.
#[derive(Clone, Debug)]
pub struct Recipe {
    pub name: &'static str,
    pub layers: Vec<Layer>,
    pub highpass: f32,
    pub lowpass: f32,
    /// Reverb share and room size, both `0..=1`.
    pub room: (f32, f32),
    /// Loudest sample, as a fraction of full scale.
    pub peak: f32,
    /// Seconds of overlap to fold into a seamless loop, 0 for a one-shot.
    pub looped: f32,
}

const fn r(name: &'static str, peak: f32, layers: Vec<Layer>) -> Recipe {
    Recipe {
        name,
        layers,
        highpass: 40.0,
        lowpass: 0.0,
        room: (0.15, 0.3),
        peak,
        looped: 0.0,
    }
}

impl Recipe {
    const fn room(mut self, wet: f32, size: f32) -> Self {
        self.room = (wet, size);
        self
    }
    const fn lp(mut self, hz: f32) -> Self {
        self.lowpass = hz;
        self
    }
    const fn hp(mut self, hz: f32) -> Self {
        self.highpass = hz;
        self
    }
    const fn looped(mut self, overlap: f32) -> Self {
        self.looped = overlap;
        self
    }
}

/// Every recipe.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn all() -> Vec<Recipe> {
    let plot = [E5, FS5, GS5, B5];
    let mut out = vec![
        // ------------------------------------------------------------ UI
        r("hover", 0.3, vec![f("kenney-ui/rollover2.wav").pitch(2.0)]).room(0.05, 0.1),
        r(
            "select",
            0.5,
            vec![f("kenney-ui/switch7.wav"), bell(B5, 0.25).gain(0.25)],
        ),
        r(
            "act",
            0.5,
            vec![
                f("kenney-ui/switch2.wav"),
                bell(E5, 0.4).gain(0.3),
                bell(B5, 0.3).gain(0.2).at(0.05),
            ],
        ),
        r(
            "undo",
            0.4,
            vec![
                f("kenney-ui/click1.wav").rev(),
                pluck(GS4, 0.2).gain(0.25).at(0.03),
            ],
        ),
        r(
            "deny",
            0.45,
            vec![
                f("rubberduck-100/hit_01.ogg").pitch(-7.0).lp(800.0),
                pluck(E3, 0.3).gain(0.35),
            ],
        ),
        r(
            "go",
            0.7,
            vec![
                f("rubberduck-100/bell_01.ogg").gain(0.7),
                bell(E4, 1.2).gain(0.5),
                bell(B4, 1.0).gain(0.35).at(0.08),
                f("artisticdude-rpg/swing.wav").pitch(-3.0).gain(0.4),
            ],
        )
        .room(0.3, 0.6),
        r(
            "rotate",
            0.35,
            vec![
                f("artisticdude-rpg/cloth.wav").pitch(3.0).gain(0.8),
                f("rubberduck-100/paper_01.ogg").gain(0.3),
            ],
        ),
        r(
            "open",
            0.4,
            vec![
                f("rubberduck-rpg/book_01.ogg").cut(0.0, 0.35),
                bell(GS5, 0.3).gain(0.15),
            ],
        ),
        r(
            "close",
            0.35,
            vec![f("rubberduck-rpg/book_02.ogg").cut(0.0, 0.3)],
        ),
        r(
            "lesson",
            0.45,
            vec![
                f("rubberduck-rpg/item_gem_01.ogg").gain(0.6),
                bell(E5, 0.6).gain(0.3),
                bell(GS5, 0.6).gain(0.25).at(0.09),
                bell(B5, 0.6).gain(0.2).at(0.18),
            ],
        )
        .room(0.35, 0.6),
        // ----------------------------------------------------- the round
        r(
            "tick",
            0.22,
            vec![f("rubberduck-100/wooden_01.ogg").cut(0.0, 0.12).pitch(5.0)],
        )
        .room(0.05, 0.1),
        r(
            "downbeat",
            0.3,
            vec![
                f("rubberduck-100/wooden_01.ogg").cut(0.0, 0.12).pitch(2.0),
                pluck(E4, 0.35).gain(0.35),
            ],
        ),
        // Feet on what they are walking on, three ways each, so that a
        // walk is not one pebble over and over.
        r(
            "step-grass-1",
            0.32,
            vec![f("kenney-impact/footstep_grass_000.ogg")],
        ),
        r(
            "step-grass-2",
            0.32,
            vec![f("kenney-impact/footstep_grass_001.ogg")],
        ),
        r(
            "step-grass-3",
            0.32,
            vec![f("kenney-impact/footstep_grass_003.ogg")],
        ),
        r(
            "step-stone-1",
            0.3,
            vec![f("kenney-impact/footstep_concrete_000.ogg").pitch(-2.0)],
        ),
        r(
            "step-stone-2",
            0.3,
            vec![f("kenney-impact/footstep_concrete_001.ogg").pitch(-2.0)],
        ),
        r(
            "step-stone-3",
            0.3,
            vec![f("kenney-impact/footstep_concrete_003.ogg").pitch(-2.0)],
        ),
        r(
            "flutter",
            0.3,
            vec![
                f("rubberduck-100/paper_02.ogg").pitch(7.0),
                f("rubberduck-100/paper_01.ogg")
                    .pitch(9.0)
                    .at(0.05)
                    .gain(0.6),
            ],
        )
        .hp(800.0),
        r(
            "tram",
            0.55,
            vec![
                f("rubberduck-100/machine_01.ogg").pitch(-5.0).gain(0.8),
                // Two cars, two axles each, over a joint in the rail.
                f("kenney-impact/impactMetal_light_000.ogg").pitch(-5.0),
                f("kenney-impact/impactMetal_light_002.ogg")
                    .pitch(-6.0)
                    .at(0.09),
                f("kenney-impact/impactMetal_light_000.ogg")
                    .pitch(-7.0)
                    .at(0.25)
                    .gain(0.7),
                f("kenney-impact/impactMetal_light_002.ogg")
                    .pitch(-8.0)
                    .at(0.34)
                    .gain(0.7),
            ],
        )
        .room(0.25, 0.5),
        r(
            "tram-bell",
            0.65,
            vec![
                f("rubberduck-100/bell_02.ogg"),
                f("rubberduck-100/bell_02.ogg").at(0.18).pitch(-0.5),
                bell(B4, 0.8).gain(0.3),
                bell(GS4, 0.8).gain(0.3).at(0.18),
            ],
        )
        .room(0.3, 0.6),
        r(
            "bump",
            0.5,
            vec![
                f("kenney-impact/impactSoft_medium_000.ogg"),
                f("artisticdude-rpg/cloth-heavy.wav").gain(0.4),
            ],
        ),
        r(
            "clash",
            0.65,
            vec![
                f("kenney-impact/impactPunch_medium_001.ogg"),
                f("kenney-impact/impactPlate_medium_000.ogg").gain(0.5),
            ],
        )
        .room(0.2, 0.4),
        r(
            "push",
            0.6,
            vec![
                f("artisticdude-rpg/swing.wav").pitch(-2.0).gain(0.7),
                f("kenney-impact/impactSoft_heavy_001.ogg").at(0.07),
            ],
        ),
        r(
            "hurt",
            0.6,
            vec![
                f("kenney-impact/impactPunch_heavy_000.ogg"),
                f("artisticdude-rpg/cloth-heavy.wav").gain(0.4),
            ],
        ),
        r(
            "down",
            0.7,
            vec![
                f("rubberduck-100/gong_01.ogg").pitch(-5.0),
                f("rubberduck-100/hit_03.ogg").gain(0.6),
                bell(E3, 1.5).gain(0.4),
            ],
        )
        .room(0.4, 0.8),
        r(
            "moth-gone",
            0.4,
            vec![
                f("rubberduck-rpg/spell_fire_05.ogg")
                    .cut(0.0, 0.4)
                    .pitch(5.0),
                f("rubberduck-water/bubble_01.ogg").pitch(7.0).gain(0.4),
            ],
        ),
        r(
            "scrapper-gone",
            0.45,
            vec![
                f("rubberduck-rpg/creature_misc_03.ogg").pitch(-2.0),
                f("rubberduck-100/wooden_02.ogg").gain(0.5),
            ],
        ),
        r(
            "stagger",
            0.5,
            vec![
                f("kenney-impact/impactGlass_light_001.ogg"),
                f("kenney-impact/impactGlass_light_003.ogg")
                    .pitch(3.0)
                    .at(0.05)
                    .gain(0.7),
                f("kenney-impact/impactGlass_light_001.ogg")
                    .pitch(6.0)
                    .at(0.11)
                    .gain(0.4),
            ],
        )
        .hp(500.0)
        .room(0.2, 0.4),
        r(
            "fizzle",
            0.4,
            vec![
                f("rubberduck-100/plop_01.ogg").pitch(3.0),
                f("rubberduck-water/bubble_01.ogg").pitch(5.0).gain(0.3),
            ],
        ),
        r(
            "lit",
            0.6,
            vec![
                f("rubberduck-rpg/spell_fire_01.ogg")
                    .cut(0.0, 0.6)
                    .gain(0.8),
                bell(E5, 1.0).gain(0.45),
                bell(B5, 0.9).gain(0.3).at(0.06),
            ],
        )
        .room(0.35, 0.6),
        r(
            "dimmed",
            0.35,
            vec![
                f("rubberduck-100/glass_02.ogg").pitch(-3.0).gain(0.5),
                bell(GS4, 0.5).gain(0.2),
            ],
        )
        .lp(2000.0),
        r(
            "ignite",
            0.6,
            vec![
                f("rubberduck-rpg/spell_fire_03.ogg").cut(0.0, 1.0),
                f("rubberduck-100/noise_01.ogg").gain(0.3).lp(2500.0),
            ],
        ),
        r(
            "burnout",
            0.35,
            vec![
                f("rubberduck-rpg/spell_fire_05.ogg")
                    .cut(0.3, 0.8)
                    .pitch(-5.0)
                    .lp(1500.0),
            ],
        ),
        r(
            "grew",
            0.4,
            vec![
                f("rubberduck-rpg/wood_03.ogg").pitch(-9.0),
                f("artisticdude-rpg/cloth.wav")
                    .pitch(-5.0)
                    .at(0.05)
                    .gain(0.6),
                f("rubberduck-100/paper_02.ogg").pitch(-7.0).gain(0.3),
            ],
        )
        .lp(1800.0),
        r(
            "cleared",
            0.5,
            vec![
                f("artisticdude-rpg/cloth-heavy.wav").pitch(2.0),
                f("rubberduck-100/paper_01.ogg").gain(0.7),
                f("rubberduck-rpg/wood_01.ogg").at(0.1).gain(0.5),
            ],
        ),
        r(
            "lift",
            0.45,
            vec![
                f("kenney-impact/impactWood_light_000.ogg").pitch(-2.0),
                f("kenney-rpg/handleSmallLeather.ogg").gain(0.6),
            ],
        ),
        r(
            "drop",
            0.5,
            vec![
                f("kenney-impact/impactPlank_medium_000.ogg").pitch(-2.0),
                f("kenney-impact/impactWood_light_002.ogg")
                    .at(0.06)
                    .gain(0.4),
            ],
        ),
        r(
            "home",
            0.6,
            vec![
                f("rubberduck-rpg/item_coins_01.ogg"),
                bell(E5, 0.8).gain(0.35),
                bell(GS5, 0.8).gain(0.3).at(0.1),
                bell(B5, 0.8).gain(0.3).at(0.2),
            ],
        )
        .room(0.3, 0.5),
        r(
            "give",
            0.5,
            vec![
                f("artisticdude-rpg/beads.wav"),
                bell(B4, 0.8).gain(0.3),
                bell(E5, 0.9).gain(0.3).at(0.12),
            ],
        )
        .room(0.3, 0.5),
        r(
            "stash",
            0.45,
            vec![
                f("rubberduck-rpg/chain_01.ogg"),
                f("artisticdude-rpg/metal-small1.wav").gain(0.6),
            ],
        ),
        r(
            "grab",
            0.45,
            vec![
                f("artisticdude-rpg/cloth.wav").pitch(4.0),
                f("artisticdude-rpg/swing.wav").pitch(4.0).gain(0.5),
            ],
        ),
        r(
            "woke",
            0.55,
            vec![
                f("rubberduck-rpg/spell_01.ogg").cut(0.0, 0.5).gain(0.6),
                bell(E4, 0.9).gain(0.4),
                bell(B4, 0.9).gain(0.35).at(0.1),
                bell(E5, 0.9).gain(0.3).at(0.2),
            ],
        )
        .room(0.35, 0.6),
        r(
            "rallied",
            0.5,
            vec![
                pluck(E4, 0.6),
                pluck(GS4, 0.6).at(0.08),
                pluck(B4, 0.6).at(0.16),
                f("rubberduck-rpg/spell_01.ogg").cut(0.0, 0.5).gain(0.4),
            ],
        )
        .room(0.3, 0.5),
        r(
            "switch",
            0.55,
            vec![
                f("kenney-rpg/metalLatch.ogg").pitch(-3.0),
                f("kenney-impact/impactMetal_medium_001.ogg")
                    .pitch(-4.0)
                    .at(0.12)
                    .gain(0.8),
            ],
        )
        .room(0.2, 0.4),
        r(
            "whistle",
            0.5,
            vec![
                Layer::new(Source::Whistle(1200.0, 1800.0, 0.35)),
                Layer::new(Source::Whistle(1800.0, 1300.0, 0.3)).at(0.38),
            ],
        )
        .room(0.3, 0.5),
        r(
            "watch",
            0.55,
            vec![
                f("rubberduck-rpg/blade_01.ogg"),
                f("rubberduck-100/hit_01.ogg").at(0.08).gain(0.7),
            ],
        ),
        r(
            "moth-arrive",
            0.35,
            vec![
                f("rubberduck-scifi/weird_01.ogg")
                    .pitch(5.0)
                    .gain(0.4)
                    .lp(3000.0),
                f("rubberduck-100/paper_02.ogg").pitch(9.0).gain(0.5),
            ],
        )
        .room(0.4, 0.7),
        r(
            "scrapper-arrive",
            0.45,
            vec![
                f("rubberduck-rpg/creature_misc_01.ogg").pitch(-2.0),
                f("rubberduck-rpg/stones_01.ogg").cut(0.0, 0.3).gain(0.5),
            ],
        ),
        r(
            "friendly",
            0.45,
            vec![
                f("rubberduck-rpg/item_gem_02.ogg"),
                bell(GS5, 0.6).gain(0.3),
                bell(B5, 0.6).gain(0.25).at(0.08),
            ],
        ),
        r(
            "hostile",
            0.5,
            vec![
                f("rubberduck-rpg/creature_roar_01.ogg")
                    .pitch(3.0)
                    .gain(0.6)
                    .lp(2500.0),
                pluck(B3, 0.6).gain(0.4),
            ],
        ),
        r(
            "heard",
            0.3,
            vec![f("rubberduck-100/hit_03.ogg").pitch(-7.0).lp(500.0)],
        )
        .room(0.5, 0.9),
        r(
            "mark",
            0.65,
            vec![
                bell(E5, 1.0).gain(0.4),
                bell(GS5, 1.0).gain(0.35).at(0.09),
                bell(B5, 1.0).gain(0.35).at(0.18),
                bell(E6, 1.2).gain(0.3).at(0.27),
                f("rubberduck-rpg/item_gem_01.ogg").gain(0.5),
                f("rubberduck-rpg/item_gem_02.ogg").gain(0.5).at(0.27),
            ],
        )
        .room(0.45, 0.7),
        r(
            "load",
            0.5,
            vec![
                f("kenney-impact/impactPlank_medium_002.ogg").pitch(-3.0),
                f("kenney-impact/impactMetal_light_000.ogg")
                    .pitch(-9.0)
                    .at(0.05)
                    .gain(0.35),
            ],
        ),
        r(
            "deliver",
            0.65,
            vec![
                f("kenney-impact/impactPlank_medium_000.ogg"),
                f("kenney-impact/impactWood_heavy_000.ogg")
                    .at(0.16)
                    .gain(0.8),
                f("kenney-impact/impactPlank_medium_004.ogg")
                    .at(0.31)
                    .gain(0.8),
                bell(E5, 0.9).gain(0.3).at(0.4),
                bell(GS5, 0.9).gain(0.25).at(0.49),
                bell(B5, 1.0).gain(0.25).at(0.58),
            ],
        )
        .room(0.3, 0.5),
        // Struck twice, the second let ring.
        r(
            "bell",
            0.8,
            vec![
                f("kenney-impact/impactBell_heavy_000.ogg").pitch(-5.0),
                bell(E4, 2.4).gain(0.45),
                bell(B4, 1.8).gain(0.25),
                f("kenney-impact/impactBell_heavy_002.ogg")
                    .pitch(-5.0)
                    .at(0.55),
                bell(E4, 2.6).gain(0.4).at(0.55),
                bell(GS4, 2.0).gain(0.2).at(0.55),
            ],
        )
        .room(0.55, 0.95),
        r(
            "look",
            0.35,
            vec![
                f("kenney-rpg/cloth1.ogg").pitch(3.0).gain(0.7),
                bell(B4, 0.9).gain(0.2).at(0.08),
                bell(E5, 1.0).gain(0.2).at(0.2),
            ],
        )
        .room(0.4, 0.7),
        r(
            "storm",
            0.6,
            vec![
                Layer::new(Source::Wind(2.2, 200.0, 900.0)),
                f("rubberduck-100/explosion.ogg")
                    .pitch(-12.0)
                    .lp(400.0)
                    .at(0.3)
                    .gain(0.6),
            ],
        )
        .room(0.4, 0.9),
        r(
            "round-end",
            0.5,
            vec![
                f("rubberduck-100/bell_03.ogg").pitch(-5.0).gain(0.6),
                bell(E4, 1.5).gain(0.35),
            ],
        )
        .room(0.4, 0.8),
        r(
            "dawn",
            0.7,
            vec![
                f("rubberduck-100/bell_01.ogg").gain(0.6),
                bell(E4, 1.6).gain(0.35),
                bell(B4, 1.6).gain(0.3).at(0.15),
                bell(E5, 1.6).gain(0.3).at(0.3),
                bell(GS5, 1.6).gain(0.28).at(0.45),
                bell(B5, 1.8).gain(0.26).at(0.6),
            ],
        )
        .room(0.5, 0.9),
        r(
            "night",
            0.22,
            vec![
                f("rubberduck-water/loop_water_02.ogg").gain(0.35).lp(900.0),
                Layer::new(Source::Wind(7.0, 150.0, 420.0)).gain(0.7),
                f("rubberduck-scifi/terminal_01.ogg")
                    .pitch(-24.0)
                    .gain(0.05)
                    .lp(300.0)
                    .at(2.0),
            ],
        )
        .room(0.3, 0.9)
        .looped(1.0),
    ];
    for (i, n) in plot.into_iter().enumerate() {
        let name = ["plot-1", "plot-2", "plot-3", "plot-4"][i];
        out.push(r(
            name,
            0.45,
            vec![
                f("kenney-ui/click3.wav").pitch([0.0, 2.0, 4.0, 7.0][i]),
                pluck(n, 0.25).gain(0.3),
            ],
        ));
    }
    out
}
