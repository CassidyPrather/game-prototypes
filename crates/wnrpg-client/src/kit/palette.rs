//! wirenook's colours, from its press kit (wirenook.net/style), plus the
//! night they are seen in. Every colour the frontend uses lives here.

use macroquad::color::Color;

/// A colour from a hex triple.
#[must_use]
pub const fn hex(rgb: u32) -> Color {
    Color::new(
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
        1.0,
    )
}

/// The same colour at another alpha.
#[must_use]
pub const fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// Between two colours.
#[must_use]
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

/// Darker (or, below zero, lighter toward white) by a fraction.
#[must_use]
pub fn shade(c: Color, by: f32) -> Color {
    if by >= 0.0 {
        Color::new(c.r * (1.0 - by), c.g * (1.0 - by), c.b * (1.0 - by), c.a)
    } else {
        mix(c, Color::new(1.0, 1.0, 1.0, c.a), -by)
    }
}

// The press kit.
pub const SKY: Color = hex(0x5a_a8_dc);
pub const ICE: Color = hex(0xd7_fb_ff);
pub const CYAN: Color = hex(0x73_f4_ff);
pub const BLUE: Color = hex(0x36_5f_c6);
pub const VIOLET: Color = hex(0x6d_2c_95);
pub const LAVENDER: Color = hex(0xb9_a8_ff);
pub const PINK: Color = hex(0xff_d6_f5);
pub const MAGENTA: Color = hex(0xff_00_e6);
pub const INK: Color = hex(0x27_14_52);
pub const BANANA: Color = hex(0xff_f9_b1);
/// "Add orange. Orange is now officially a part of it."
pub const ORANGE: Color = hex(0xff_8a_3d);
pub const PANEL: Color = hex(0xe7_fc_ff);
pub const WINDOW_A: Color = Color::new(78.0 / 255.0, 171.0 / 255.0, 216.0 / 255.0, 0.92);
pub const WINDOW_B: Color = Color::new(191.0 / 255.0, 171.0 / 255.0, 1.0, 0.92);
pub const STRIPE_A: Color = Color::new(84.0 / 255.0, 80.0 / 255.0, 188.0 / 255.0, 0.35);
pub const STRIPE_B: Color = Color::new(111.0 / 255.0, 244.0 / 255.0, 1.0, 0.3);

// The night the pilot is set in.
pub const NIGHT: Color = hex(0x0b_0c_25);
pub const NIGHT_HIGH: Color = hex(0x13_15_3f);
pub const NIGHT_VIOLET: Color = hex(0x15_08_6a);

// Ground, by night and by lamplight.
pub const GRASS_DARK: Color = hex(0x1d_3f_5c);
pub const GRASS_LIT: Color = hex(0x6a_a8_6e);
pub const PAVING_DARK: Color = hex(0x36_34_68);
pub const PAVING_LIT: Color = hex(0xb4_a3_c8);
pub const WATER_DARK: Color = hex(0x10_1f_5a);
pub const WATER_LIT: Color = hex(0x3a_7c_c8);
pub const SCORCH: Color = hex(0x2a_1e_3a);
/// Cloud over land nobody has seen.
pub const FOG: Color = hex(0x3a_36_7a);
pub const EARTH: Color = hex(0x24_17_4a);
pub const STONE: Color = hex(0x5a_4f_8a);
pub const BRIAR: Color = hex(0x2e_1a_4a);
pub const LEAF: Color = hex(0x3f_8a_6a);
pub const LEAF_DARK: Color = hex(0x24_4f_4a);
pub const THORN: Color = hex(0xd6_8a_ff);
pub const RAIL: Color = hex(0x9a_a8_d8);
pub const SLEEPER: Color = hex(0x4a_33_5c);
pub const FIRE: Color = hex(0xff_b0_3a);
pub const EMBER: Color = hex(0xff_5a_3a);
pub const LAMPLIGHT: Color = hex(0xff_e0_8a);

// Who is who. Each faction also has a shape, so no one depends on colour.
pub const CREW: [Color; 3] = [ORANGE, CYAN, BANANA];
pub const MOTH: Color = PINK;
pub const SCRAPPER: Color = LAVENDER;
pub const HOSTILE: Color = MAGENTA;
pub const FRIENDLY: Color = CYAN;
pub const TRAM: Color = hex(0x9b_e8_ff);
pub const DANGER: Color = hex(0xff_4f_7a);
