//! Lantern Line's pixel art, drawn as data: rows of palette characters.
//!
//! The direction: a floating hexagon of night on a wirenook sky. Ground
//! is cool and dark until lamplight warms it; anything that matters
//! carries a warm or a bright colour *and* a silhouette of its own, so
//! nobody has to tell factions apart by colour alone. No flowers, only
//! leaves (the press kit's rule): the briar is leaves and thorns.
//!
//! People are abstract: hooded shapes with one bright feature each, the
//! way a TTRPG token is a disc with a picture. `r` in a sprite is the
//! token's own colour, swapped in at draw time.

use macroquad::color::Color;

use crate::kit::palette::{
    BANANA, BRIAR, CYAN, EMBER, FIRE, ICE, INK, LAMPLIGHT, LAVENDER, LEAF, LEAF_DARK, MAGENTA,
    NIGHT, ORANGE, PINK, RAIL, SLEEPER, STONE, THORN, VIOLET, hex, shade,
};
use crate::kit::pixel::Rows;

/// The palette. `r` is the caller's colour.
#[must_use]
pub fn ink(c: char, r: Color) -> Option<Color> {
    Some(match c {
        'k' => INK,
        'n' => NIGHT,
        'v' => VIOLET,
        'l' => LAVENDER,
        'i' => ICE,
        'c' => CYAN,
        'p' => PINK,
        'm' => MAGENTA,
        'b' => BANANA,
        'o' => ORANGE,
        'w' => Color::new(1.0, 1.0, 1.0, 1.0),
        'g' => LEAF,
        'G' => LEAF_DARK,
        't' => THORN,
        'B' => BRIAR,
        'y' => LAMPLIGHT,
        'f' => FIRE,
        'e' => EMBER,
        's' => STONE,
        'S' => shade(STONE, 0.35),
        'h' => hex(0xc9_8f_7a),
        'd' => hex(0x8a_5a_6a),
        'D' => hex(0x5a_3a_52),
        'a' => RAIL,
        'A' => SLEEPER,
        'r' => r,
        'R' => shade(r, 0.35),
        'q' => shade(r, -0.45),
        _ => return None,
    })
}

pub const LAMPLIGHTER: Rows = &[
    "....y......",
    "...yby.....",
    "....y......",
    "....k..kk..",
    "....k.kqrk.",
    "....k.krrk.",
    "....kkriik.",
    "......krrk.",
    ".....krrrrk",
    ".....kRrrRk",
    ".....kRrrRk",
    ".....kRrrRk",
    "....kRRrRRk",
    "....kk.kk..",
];

pub const HAULER: Rows = &[
    "...kkk.....",
    "..kqrrk....",
    "..krrrk.kk.",
    "..kriik.kdk",
    ".kkrrrkkddk",
    "krrrrrrkddk",
    "kRrrrrRkddk",
    "kRrrrrRkDdk",
    "kRrrrrRkkk.",
    ".kRrrRk....",
    ".kRrrRk....",
    ".kRk.kRk...",
    ".kk...kk...",
];

pub const SURVEYOR: Rows = &[
    "...kkkk....",
    "..kqqqqk...",
    ".kkkkkkkk..",
    "...krrk....",
    "...kriikkkk",
    "...krrkaaak",
    "..krrrrkkkk",
    "..kRrrRk...",
    "..kRrrRk...",
    "..kRrrRk...",
    "..kRrrRk...",
    "..kRrrRk...",
    "...kk.kk...",
];

pub const SCRAPPER: Rows = &[
    "....kkk...",
    "...ksssk..",
    "..kssiisk.",
    "..krrrrk..",
    ".kRrrrrRk.",
    "kddkssssk.",
    "kddkssssk.",
    "kDdkSssSk.",
    ".kkkSssSk.",
    "...kSssSk.",
    "...kSk.kSk",
    "...kk...kk",
];

pub const MOTH_A: Rows = &[
    "p.....p", "pp...pp", "pplwlpp", ".plwlp.", "..lkl..", "...l...",
];
pub const MOTH_B: Rows = &[
    ".......", "pp...pp", "ppplppp", "pplwlpp", "..lkl..", "...l...",
];

pub const CRATE: Rows = &[
    ".kkkkkkk.",
    "khhhhhhhk",
    "khdDdDdhk",
    "khDdhdDhk",
    "khdDdDdhk",
    "khDdhdDhk",
    "khhhhhhhk",
    ".kkkkkkk.",
];

pub const LANTERN_DARK: Rows = &[
    ".kkk.", "kSsSk", "kn.nk", "kn.nk", "kSsSk", ".kkk.", "..k..", "..k..", "..k..", "..k..",
    "..k..", "..k..", ".kkk.",
];
pub const LANTERN_LIT: Rows = &[
    ".kkk.", "kbybk", "kyfyk", "kyfyk", "kbybk", ".kkk.", "..k..", "..k..", "..k..", "..k..",
    "..k..", "..k..", ".kkk.",
];

pub const BRIAR_A: Rows = &[
    "...t.g...",
    "..GgGgt..",
    ".tgBgGgG.",
    "GgBGtgBgt",
    "gBGgBGgBg",
    ".BkBkBkB.",
];
pub const BRIAR_B: Rows = &["..g..t.", ".tGgGg.", "gGBgBGt", "GBtBGBg", ".kBkBk."];

pub const BUD: Rows = &[".g.", "gtg", ".G."];

pub const STONE_PILLAR: Rows = &[
    "..kkkk...",
    ".ksssSk..",
    "kssissSk.",
    "ksssssSk.",
    "kslsssSSk",
    "ksssssSSk",
    "kssslsSSk",
    "ksssssSSk",
    "kSssssSSk",
    "kSSssSSSk",
    ".kkkkkkk.",
];

pub const TENT: Rows = &[
    "......k......",
    ".....klk.....",
    "....kllvk....",
    "...kllvvvk...",
    "..kllvkvvvk..",
    ".kllvkkkvvvk.",
    "kllvvkkkvvvvk",
    "kkkkkkkkkkkkk",
];

pub const DEPOT: Rows = &[
    "kkkkkkkkkkk",
    "kbbbbbbbbbk",
    "kbkkbbbkkbk",
    "kkkkkkkkkkk",
    "...k...k...",
    "...k...k...",
    "kkkkkkkkkkk",
    "kssssssssSk",
];

/// The night bell, hung in its frame.
pub const BELL: Rows = &[
    "kkkkkkkkkkk",
    "kdhhhhhhhdk",
    "kkkkkkkkkkk",
    ".kd..k..dk.",
    ".kd.kbk.dk.",
    ".kdkbybkdk.",
    ".kdkbbokdk.",
    ".kkbbbookk.",
    ".kdkkkkkdk.",
    ".kd..o..dk.",
    ".kd.....dk.",
    ".kd.....dk.",
    ".kk.....kk.",
];

/// The beacon: a lamp too big for a post, on a stone tower.
pub const BEACON_DARK: Rows = &[
    "....k....",
    "..kkkkk..",
    ".kSSSSSk.",
    ".kn.n.nk.",
    ".kn.n.nk.",
    ".kn.n.nk.",
    "kkkkkkkkk",
    ".kssssSk.",
    ".ksssSSk.",
    ".kssslSk.",
    ".kslssSk.",
    ".ksssSSk.",
    "kssssSSSk",
    "ksslssSSk",
    "ksssssSSk",
    "kkkkkkkkk",
];
pub const BEACON_LIT: Rows = &[
    "....k....",
    "..kkkkk..",
    ".kbbbbbk.",
    ".kyfyfyk.",
    ".kywwwyk.",
    ".kyfyfyk.",
    "kkkkkkkkk",
    ".kssssSk.",
    ".ksssSSk.",
    ".kssslSk.",
    ".kslssSk.",
    ".ksssSSk.",
    "kssssSSSk",
    "ksslssSSk",
    "ksssssSSk",
    "kkkkkkkkk",
];

/// A pointing hand, its fingertip at the top left: where a note means.
pub const HAND: Rows = &[
    ".kk.......",
    "kwwk......",
    "kwwk......",
    "kwwkkk....",
    "kwwkwwkk..",
    "kwwkwwkwk.",
    "kwwwwwwwwk",
    "kbwwwwwwwk",
    ".kbwwwwwwk",
    "..kbbwwwk.",
    "...kkkkk..",
];

/// The sun, half up: what the nine rounds are counting to.
pub const DAWN: Rows = &[
    "....o....",
    ".o.....o.",
    "...bbb...",
    "..bbybb..",
    "o.bywyb.o",
    "kkkkkkkkk",
];

pub const FLAME_A: Rows = &["..e..", ".efe.", ".fyf.", "efyfe", ".eye."];
pub const FLAME_B: Rows = &["...e.", "..fe.", ".fyfe", "efyfe", ".eyf."];
pub const FLAME_C: Rows = &[".e...", ".ef..", "efyf.", "efyfe", ".fye."];

pub const TUFT_A: Rows = &["g.g", ".G."];
pub const TUFT_B: Rows = &[".g..", "gGg."];

/// Little 7x7 icons for actions and lines. `r` is the icon's colour.
pub mod icon {
    use crate::kit::pixel::Rows;

    pub const SHOVE: Rows = &[
        "...r...", "...rr..", "rrrrrr.", "rrrrrrr", "rrrrrr.", "...rr..", "...r...",
    ];
    pub const HEAVE: Rows = &[
        "r..r...", "rr.rr..", "rrrrrr.", "rrrrrrr", "rrrrrr.", "rr.rr..", "r..r...",
    ];
    pub const LIGHT: Rows = &[
        ".kkkkk.", "kryyyrk", "kyywyyk", "kyywyyk", "kryyyrk", ".kkkkk.", "...k...",
    ];
    pub const BURN: Rows = &[
        "...r...", "..rr...", ".rryr..", ".ryyrr.", "rryyyrr", "rrywyrr", ".rrrrr.",
    ];
    pub const CLEAR: Rows = &[
        "r.....r", ".r...r.", "..r.r..", "...r...", "..ggg..", ".gGgGg.", "gGgGgGg",
    ];
    pub const LIFT: Rows = &[
        "...r...", "..rrr..", ".rrrrr.", "...r...", "khhhhhk", "khdhdhk", "kkkkkkk",
    ];
    pub const DROP: Rows = &[
        "khhhhhk", "khdhdhk", "kkkkkkk", "...r...", ".rrrrr.", "..rrr..", "...r...",
    ];
    pub const LOAD: Rows = &[
        "..khhhk", "..khdhk", "..kkkkk", ".......", "rrrrrrr", "r.....r", ".r...r.",
    ];
    pub const BELL: Rows = &[
        "...r...", "..rrr..", "..rrr..", ".rrrrr.", ".rrrrr.", "rrrrrrr", "...r...",
    ];
    pub const GIVE: Rows = &[
        "..r.r..", ".rrrrr.", ".rrrrr.", "..rrr..", "...r...", "r.....r", "rrrrrrr",
    ];
    pub const RALLY: Rows = &[
        "...r...", "...r...", "rrrwrrr", "...r...", "...r...", ".r...r.", "r.....r",
    ];
    pub const SWITCH: Rows = &[
        "r.....r", ".r...r.", "..r.r..", "...r...", "...r...", "...r...", "..rrr..",
    ];
    pub const WHISTLE: Rows = &[
        "..r....", ".r..r..", "r..r..r", "r.rrr.r", "r..r..r", ".r..r..", "..r....",
    ];
    pub const WATCH: Rows = &[
        ".......", "..rrr..", ".r.k.r.", "r.kwk.r", ".r.k.r.", "..rrr..", ".......",
    ];
    pub const BITE: Rows = &[
        "r.....r", "rr...rr", ".rr.rr.", "..rrr..", ".rr.rr.", "rr...rr", "r.....r",
    ];
    pub const WAIT: Rows = &[
        ".rrrrr.", "r..r..r", "r..r..r", "r..rr.r", "r.....r", "r.....r", ".rrrrr.",
    ];
    pub const STEP: Rows = &[
        ".......", "..r....", "..rr...", "rrrrr..", "..rr...", "..r....", ".......",
    ];

    pub const KEEPER: Rows = super::icon::LIGHT;
    pub const HAULER: Rows = &[
        "...r...", "..rrr..", "khhhhhk", "khdhdhk", "khhhhhk", "kkkkkkk", "r.r.r.r",
    ];
    pub const FRIEND: Rows = &[
        ".r...r.", "rrr.rrr", "rrrrrrr", ".rrrrr.", "..rrr..", "...r...", ".......",
    ];
    pub const WARDEN: Rows = &[
        "...r...", "..rrr..", ".rrGrr.", ".gGgGg.", "gGgGgGg", "..kGk..", "...k...",
    ];
    pub const STAR: Rows = &[
        "...r...", "...r...", "..rrr..", "rrrwrrr", "..rrr..", "...r...", "...r...",
    ];
    pub const EYE_OFF: Rows = &[
        "r.....r", ".rrrrr.", "r.r.rkr", "r.rkr.r", "rkr.r.r", ".rrrrr.", "r.....r",
    ];
    pub const GEAR: Rows = &[
        "..r.r..", ".rrrrr.", "rrk.krr", ".r.k.r.", "rrk.krr", ".rrrrr.", "..r.r..",
    ];
    pub const LOG: Rows = &[
        "rrrrrr.", "r....r.", "r.rr.r.", "r....r.", "r.rr.r.", "r....rr", "rrrrrrr",
    ];
    pub const TURN_L: Rows = &[
        "..rrr..", ".r...r.", "r.....r", "r......", "r...r..", ".r.rr..", "..rrr..",
    ];
    pub const TURN_R: Rows = &[
        "..rrr..", ".r...r.", "r.....r", "......r", "..r...r", "..rr.r.", "..rrr..",
    ];
    pub const ZOOM: Rows = &[
        ".rrr...", "r...r..", "r...r..", "r...r..", ".rrr...", "....rr.", ".....rr",
    ];
    pub const HEART: Rows = &[
        "...r...", "..rrr..", ".rrrrr.", "rrrwrrr", ".rrrrr.", "..rrr..", "...r...",
    ];
    pub const SPIKE: Rows = &[
        "r..r..r", ".r.r.r.", "..rrr..", "rrrrrrr", "..rrr..", ".r.r.r.", "r..r..r",
    ];
    pub const SLEEP: Rows = &[
        "rrrr...", "..r....", ".r.....", "rrrr...", "....rrr", ".....r.", "....rrr",
    ];
    pub const DOWN: Rows = &[
        "r.....r", ".r...r.", "..r.r..", "...r...", "..r.r..", ".r...r.", "r.....r",
    ];
    pub const HURT: Rows = &[
        ".rr.rr.", "rrrrrrr", "rrrrrrr", ".rrrrr.", "..rrr..", "...r...", ".......",
    ];
    pub const PLAY: Rows = &[
        "r....", "rr...", "rrr..", "rrrr.", "rrrrr", "rrrr.", "rrr..", "rr...", "r....",
    ];
    pub const SKIP: Rows = &[
        "r...r....",
        "rr..rr...",
        "rrr.rrr..",
        "rrrrrrrr.",
        "rrrrrrrrr",
        "rrrrrrrr.",
        "rrr.rrr..",
        "rr..rr...",
        "r...r....",
    ];
    pub const UNDO: Rows = &[
        "..r....", ".rr....", "rrrrrr.", ".rr...r", "..r...r", "......r", "..rrrr.",
    ];
    pub const WIPE: Rows = &[
        ".rrrrr.", "r.....r", "r.r.r.r", "r..r..r", "r.r.r.r", "r.....r", ".rrrrr.",
    ];
    pub const EYE: Rows = &[
        ".......", "..rrr..", ".r...r.", "r..r..r", ".r...r.", "..rrr..", ".......",
    ];
    pub const HEAR: Rows = &[
        "..rrr..", ".r...r.", "....r..", "...r...", "...r...", ".......", "...r...",
    ];
}

/// A hexagonal crew badge colour per crew member, by joining order.
#[must_use]
pub const fn crew_colour(i: usize) -> Color {
    crate::kit::palette::CREW[i % 3]
}

/// Mood colours, for scrappers' scarves and emotes.
#[must_use]
pub const fn mood_colour(mood: wnrpg_lantern::token::Mood) -> Color {
    match mood {
        wnrpg_lantern::token::Mood::Wary => LAVENDER,
        wnrpg_lantern::token::Mood::Friendly => CYAN,
        wnrpg_lantern::token::Mood::Hostile => MAGENTA,
    }
}

/// Glow colour for lamplight.
pub const GLOW: Color = LAMPLIGHT;
/// Pink for moths' light.
pub const MOTH_GLOW: Color = PINK;
/// Ice, for highlights.
pub const HIGHLIGHT: Color = ICE;
