//! Ship in a Bottle's sounds. They score the page, not events: a panel
//! landing is the beat, and each panel has one sound of its own.
//!
//! Everything is cut from a recording. Nothing here is synthesised, which
//! is why there is not a bell or a pluck in it. Paths start from `assets/`.
//! `cargo run -p wnrpg-sfx submarine` rewrites `assets/submarine/sfx/`.

use super::{Layer, Recipe, f, r};

/// Paper and wood, a step lower for every panel in the round: a major scale
/// going down.
const LAND: [(&str, f32); 8] = [
    ("land0", 0.0),
    ("land1", -1.0),
    ("land2", -3.0),
    ("land3", -5.0),
    ("land4", -7.0),
    ("land5", -8.0),
    ("land6", -10.0),
    ("land7", -12.0),
];

/// Three creaks, each lower than the one before.
const CREAKS: [(&str, &str, f32); 3] = [
    ("creak0", "submarine/sfx-src/kenney-rpg/creak1.ogg", -9.0),
    ("creak1", "submarine/sfx-src/kenney-rpg/creak2.ogg", -13.0),
    ("creak2", "submarine/sfx-src/kenney-rpg/creak3.ogg", -18.0),
];

/// Everybody's voice: one short recording, at three pitches.
const PIPS: [([&str; 3], &str, f32, f32); 6] = [
    // The Breaker: wood, low.
    (
        ["pip0a", "pip0b", "pip0c"],
        "submarine/sfx-src/kenney-impact/impactWood_light_001.ogg",
        -5.0,
        0.5,
    ),
    // The Splicer: a key.
    (
        ["pip1a", "pip1b", "pip1c"],
        "submarine/sfx-src/kenney-impact/impactGeneric_light_002.ogg",
        7.0,
        0.45,
    ),
    // The Medic: soft.
    (
        ["pip2a", "pip2b", "pip2c"],
        "wnrpg/sfx-src/rubberduck-100/plop_01.ogg",
        3.0,
        0.45,
    ),
    // The Captain: a plank.
    (
        ["pip3a", "pip3b", "pip3c"],
        "submarine/sfx-src/kenney-impact/impactPlank_medium_001.ogg",
        -9.0,
        0.5,
    ),
    // Signals: tin.
    (
        ["pip4a", "pip4b", "pip4c"],
        "submarine/sfx-src/kenney-impact/impactTin_medium_001.ogg",
        9.0,
        0.4,
    ),
    // The Engineer: a pipe.
    (
        ["pip5a", "pip5b", "pip5c"],
        "submarine/sfx-src/kenney-impact/impactPlate_light_002.ogg",
        -2.0,
        0.4,
    ),
];

const fn impact(l: Layer) -> Layer {
    l.cut(0.0, 0.5)
}

/// A gong with its stroke cut off, backwards, so that it only ever swells.
const fn swell(step: f32) -> Layer {
    f("wnrpg/sfx-src/rubberduck-100/gong_01.ogg")
        .cut(0.12, 1.3)
        .rev()
        .pitch(step)
        .fade(1.1)
}

/// Every recipe.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn all() -> Vec<Recipe> {
    let mut out = Vec::new();
    for (name, step) in LAND {
        out.push(
            r(
                name,
                0.62,
                vec![
                    f("submarine/sfx-src/kenney-casino/card-place-1.ogg")
                        .cut(0.0, 0.16)
                        .pitch(step * 0.5 - 2.0)
                        .gain(0.9),
                    f("submarine/sfx-src/kenney-impact/impactWood_medium_002.ogg")
                        .pitch(step - 2.0)
                        .gain(0.8)
                        .at(0.006),
                ],
            )
            .room(0.08, 0.15),
        );
    }
    for (name, file, step) in CREAKS {
        out.push(
            r(name, 0.5, vec![f(file).pitch(step).lp(1400.0)])
                .hp(60.0)
                .room(0.45, 0.9),
        );
    }
    for (names, file, base, peak) in PIPS {
        for (name, step) in names.into_iter().zip([0.0, 2.0, 5.0]) {
            out.push(
                r(name, peak, vec![f(file).pitch(base + step).cut(0.0, 0.11)]).room(0.06, 0.1),
            );
        }
    }
    out.extend([
        // ------------------------------------------------- one for a panel
        r(
            "grab",
            0.85,
            vec![
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactPunch_heavy_001.ogg",
                ))
                .pitch(-2.0),
                f("submarine/sfx-src/kenney-rpg/cloth2.ogg").gain(0.8),
                f("submarine/sfx-src/kenney-impact/impactSoft_medium_002.ogg")
                    .gain(0.5)
                    .at(0.09),
            ],
        )
        .room(0.15, 0.2),
        r(
            "stumble",
            0.6,
            vec![
                f("submarine/sfx-src/kenney-impact/footstep_wood_001.ogg").pitch(-3.0),
                f("submarine/sfx-src/kenney-impact/footstep_wood_003.ogg")
                    .pitch(-4.0)
                    .at(0.13),
                f("submarine/sfx-src/kenney-rpg/dropLeather.ogg")
                    .gain(0.7)
                    .at(0.2),
            ],
        ),
        r(
            "steps",
            0.5,
            vec![
                f("submarine/sfx-src/kenney-impact/footstep_concrete_002.ogg"),
                f("submarine/sfx-src/kenney-impact/footstep_wood_003.ogg")
                    .at(0.21)
                    .gain(0.9),
                f("submarine/sfx-src/kenney-impact/footstep_concrete_002.ogg")
                    .pitch(-1.0)
                    .at(0.42)
                    .gain(0.8),
            ],
        )
        .room(0.25, 0.4),
        r(
            "shot",
            0.9,
            vec![
                f("submarine/sfx-src/kenney-rpg/chop.ogg").pitch(2.0),
                f("submarine/sfx-src/kenney-rpg/drawKnife1.ogg")
                    .pitch(5.0)
                    .gain(0.5),
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactMetal_light_001.ogg",
                ))
                .pitch(-5.0)
                .at(0.08),
            ],
        )
        .room(0.22, 0.5),
        r(
            "glass",
            0.8,
            vec![
                f("submarine/sfx-src/kenney-impact/impactGlass_heavy_001.ogg"),
                f("wnrpg/sfx-src/kenney-impact/impactGlass_light_003.ogg")
                    .at(0.12)
                    .gain(0.5),
                f("wnrpg/sfx-src/kenney-impact/impactGlass_light_001.ogg")
                    .at(0.27)
                    .pitch(3.0)
                    .gain(0.3),
            ],
        )
        .room(0.2, 0.4),
        r(
            "breach",
            0.95,
            vec![
                f("submarine/sfx-src/kenney-rpg/doorClose_4.ogg").pitch(-7.0),
                f("submarine/sfx-src/kenney-impact/impactMetal_heavy_003.ogg").pitch(-4.0),
                f("submarine/sfx-src/kenney-scifi/impactMetal_002.ogg")
                    .pitch(-6.0)
                    .gain(0.5)
                    .at(0.02),
            ],
        )
        .room(0.35, 0.7),
        r(
            "latch",
            0.6,
            vec![
                f("submarine/sfx-src/kenney-rpg/metalLatch.ogg").pitch(-5.0),
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactPlate_heavy_001.ogg",
                ))
                .pitch(-3.0)
                .gain(0.6)
                .at(0.16),
            ],
        )
        .room(0.3, 0.5),
        r(
            "keys",
            0.45,
            vec![
                f("wnrpg/sfx-src/kenney-ui/switch2.wav").pitch(-2.0),
                f("wnrpg/sfx-src/kenney-ui/switch7.wav")
                    .pitch(-3.0)
                    .at(0.11),
                f("wnrpg/sfx-src/kenney-ui/switch2.wav")
                    .pitch(-4.0)
                    .at(0.19),
                f("wnrpg/sfx-src/kenney-ui/switch13.wav")
                    .pitch(-5.0)
                    .at(0.36),
                f("submarine/sfx-src/kenney-scifi/computerNoise_000.ogg")
                    .cut(0.0, 0.5)
                    .gain(0.12)
                    .at(0.3),
            ],
        ),
        r(
            "cloth",
            0.5,
            vec![
                f("submarine/sfx-src/kenney-rpg/cloth2.ogg"),
                f("wnrpg/sfx-src/artisticdude-rpg/cloth.wav")
                    .at(0.24)
                    .gain(0.7),
            ],
        ),
        r(
            "wrench",
            0.7,
            vec![
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactMetal_light_001.ogg",
                )),
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactMetal_light_001.ogg",
                ))
                .pitch(-2.0)
                .at(0.17),
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactMetal_heavy_000.ogg",
                ))
                .pitch(1.0)
                .gain(0.7)
                .at(0.36),
            ],
        )
        .room(0.3, 0.5),
        r(
            "water",
            0.55,
            vec![
                f("wnrpg/sfx-src/rubberduck-water/loop_water_02.ogg")
                    .cut(0.4, 1.1)
                    .pitch(-4.0),
                f("wnrpg/sfx-src/rubberduck-water/bubble_01.ogg")
                    .pitch(-6.0)
                    .gain(0.6)
                    .at(0.2),
            ],
        )
        .room(0.35, 0.7),
        r(
            "strike",
            1.0,
            vec![
                f("submarine/sfx-src/kenney-scifi/lowFrequency_explosion_000.ogg")
                    .cut(0.0, 1.6)
                    .gain(0.9),
                f("submarine/sfx-src/kenney-impact/impactMetal_heavy_000.ogg").pitch(-12.0),
                f("wnrpg/sfx-src/rubberduck-water/loop_water_02.ogg")
                    .cut(0.0, 1.4)
                    .pitch(-2.0)
                    .gain(0.5)
                    .at(0.12),
            ],
        )
        .room(0.35, 0.9),
        r(
            "groan",
            0.8,
            vec![
                f("submarine/sfx-src/kenney-rpg/creak3.ogg")
                    .pitch(-26.0)
                    .lp(700.0),
                f("wnrpg/sfx-src/rubberduck-100/gong_02.ogg")
                    .pitch(-17.0)
                    .cut(0.0, 3.0)
                    .gain(0.7),
            ],
        )
        .hp(30.0)
        .room(0.5, 1.0),
        r(
            "beacon",
            0.7,
            vec![
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactBell_heavy_001.ogg",
                ))
                .pitch(5.0),
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactBell_heavy_001.ogg",
                ))
                .pitch(5.0)
                .gain(0.6)
                .at(0.32),
                impact(f(
                    "submarine/sfx-src/kenney-impact/impactBell_heavy_001.ogg",
                ))
                .pitch(5.0)
                .gain(0.35)
                .at(0.64),
            ],
        )
        .room(0.5, 1.0),
        // --------------------------------------------------- the interface
        r(
            "tick",
            0.35,
            vec![f("submarine/sfx-src/kenney-impact/impactWood_light_001.ogg").cut(0.0, 0.09)],
        )
        .room(0.0, 0.0),
        r(
            "panel",
            0.5,
            vec![
                f("submarine/sfx-src/kenney-casino/card-slide-3.ogg").cut(0.0, 0.25),
                f("submarine/sfx-src/kenney-casino/card-place-1.ogg").at(0.1),
            ],
        )
        .room(0.05, 0.1),
        r(
            "stop",
            0.8,
            vec![
                f("submarine/sfx-src/kenney-impact/impactWood_heavy_001.ogg").pitch(-5.0),
                f("submarine/sfx-src/kenney-impact/impactPlank_medium_001.ogg")
                    .pitch(-8.0)
                    .gain(0.7)
                    .at(0.1),
            ],
        )
        .room(0.2, 0.3),
        // -------------------------------------------------------- the beds
        // The hull, all the time.
        r(
            "hull",
            0.4,
            vec![
                f("submarine/sfx-src/kenney-scifi/spaceEngineLow_000.ogg")
                    .cut(0.0, 4.4)
                    .pitch(-7.0)
                    .lp(300.0),
                f("wnrpg/sfx-src/rubberduck-water/loop_water_02.ogg")
                    .cut(0.0, 2.9)
                    .pitch(-14.0)
                    .lp(420.0)
                    .gain(0.5),
            ],
        )
        .room(0.0, 0.0)
        .looped(1.2),
        // The only music there is: one note, held, once it has come.
        r(
            "note",
            0.5,
            vec![
                swell(-21.0),
                swell(-21.0).at(1.1),
                swell(-21.0).at(2.2),
                swell(-21.0).at(3.3),
                swell(-21.0).at(4.4),
                swell(-14.0).gain(0.25).at(1.6),
                swell(-14.0).gain(0.25).at(3.8),
            ],
        )
        .lp(600.0)
        .room(0.6, 1.0)
        .looped(2.0),
    ]);
    out
}
