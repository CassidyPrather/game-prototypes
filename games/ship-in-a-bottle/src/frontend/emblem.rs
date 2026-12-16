//! The card in the menu: a bottle on its side, a ship in it, and something
//! looking in. Drawn without loading anything, so its colours are the first
//! palette's, by hand.

use game_shell::ui::{Frame, MqVec2};
use macroquad::color::Color;
use macroquad::math::vec2;

use super::kit::{disc, fill, stroke};
use super::palette::hex;

/// Draw it `width` frame units across, round `centre`, a pixel position.
pub fn draw(frame: &Frame, centre: MqVec2, width: f32, clock: f32) {
    let s = width * frame.scale() / 100.0;
    let at = |x: f32, y: f32| centre + vec2(x, y) * s;
    let ink = hex("#16302f");
    let glass = hex("#2d7a72");
    let deep = hex("#1f5853");
    let pale = hex("#8fb89c");
    let line = 2.2 * s;
    // The bottle: a round end, shoulders, a neck and a cork.
    let mut body = Vec::new();
    for i in 0..=10 {
        let a = (i as f32).mul_add(18.0, 90.0).to_radians();
        body.push(at(a.cos().mul_add(9.0, -31.0), a.sin() * 24.0));
    }
    for (x, y) in [(16.0, -24.0), (28.0, -16.0), (33.0, -8.0), (44.0, -8.0)] {
        body.push(at(x, y));
    }
    for (x, y) in [(44.0, 8.0), (33.0, 8.0), (28.0, 16.0), (16.0, 24.0)] {
        body.push(at(x, y));
    }
    fill(&body, glass);
    // The sea in it, with a slow swell.
    let mut sea = Vec::new();
    for i in 0..=14 {
        let x = (i as f32).mul_add(4.4, -36.0);
        let y = (clock.mul_add(1.1, x * 0.13)).sin().mul_add(1.1, 7.0);
        sea.push(at(x, y));
    }
    for (x, y) in [(16.0, 22.5), (-30.0, 22.5), (-36.0, 17.0)] {
        sea.push(at(x, y));
    }
    fill(&sea, deep);
    // What is looking in. It blinks, but not often.
    let blink = ((clock * 0.31).fract() * 40.0 - 38.5).abs().min(1.0);
    let lid = 8.5 * blink;
    let eye: Vec<_> = (0..24)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 24.0;
            at(
                a.cos().mul_add(14.0, -8.0),
                a.sin() * lid * a.sin().abs().sqrt() - 8.0,
            )
        })
        .collect();
    if blink > 0.2 {
        fill(&eye, hex("#f2e8cc"));
        disc(at(-8.0, -8.0), 5.2 * s * blink, pale);
        let slit = [
            at(-8.0, -8.0 - 5.0 * blink),
            at(-6.6, -8.0),
            at(-8.0, -8.0 + 5.0 * blink),
            at(-9.4, -8.0),
        ];
        fill(&slit, ink);
    }
    let mut round = eye.clone();
    round.push(eye[0]);
    stroke(&round, line * 0.8, ink);
    // The ship, riding it.
    let bob = (clock * 1.1).sin() * 0.8;
    let hull = [
        (-27.0, 4.0),
        (-22.0, 10.5),
        (8.0, 10.5),
        (15.0, 5.5),
        (12.0, 2.5),
        (-22.0, 2.5),
    ]
    .map(|(x, y)| at(x, y + bob));
    let tower = [(-9.0, 2.5), (-7.5, -4.0), (0.5, -4.0), (2.0, 2.5)].map(|(x, y)| at(x, y + bob));
    let orange: Color = hex("#f5a742");
    for (part, colour) in [(&tower[..], pale), (&hull[..], orange)] {
        fill(part, colour);
        let mut edge = part.to_vec();
        edge.push(part[0]);
        stroke(&edge, line * 0.9, ink);
    }
    for x in [-17.0, -9.0, -1.0] {
        disc(at(x, 6.2 + bob), 1.5 * s, ink);
    }
    body.push(body[0]);
    stroke(&body, line * 1.3, ink);
    let cork = [(44.0, -6.0), (50.0, -7.0), (50.0, 7.0), (44.0, 6.0)].map(|(x, y)| at(x, y));
    fill(&cork, hex("#b98a4e"));
    let mut edge = cork.to_vec();
    edge.push(cork[0]);
    stroke(&edge, line, ink);
    // The shine on the glass.
    stroke(&[at(-30.0, -18.5), at(6.0, -18.5)], 1.8 * s, pale);
}
