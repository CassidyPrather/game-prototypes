//! The card in the menu: a bottle on its side, a ship in it, and something
//! looking in. Drawn without loading anything, so its colours are the first
//! palette's, by hand.

use game_shell::ui::{Frame, MqVec2};
use macroquad::color::Color;
use macroquad::math::{Vec2, vec2};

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
    ship(&at, s, (clock * 1.1).sin() * 0.8);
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

/// The ship, riding it: a fish with rivets, and a lantern to see by. `at` is
/// where something in the drawing is on the screen, and `s` how big it is.
fn ship(at: &impl Fn(f32, f32) -> Vec2, s: f32, bob: f32) {
    let ink = hex("#16302f");
    let pale = hex("#8fb89c");
    let line = 2.2 * s;
    let put =
        |points: &[(f32, f32)]| -> Vec<_> { points.iter().map(|&(x, y)| at(x, y + bob)).collect() };
    let brass = hex("#e0a53c");
    let edged = |points: &[(f32, f32)], colour: Color| {
        let mut shape = put(points);
        fill(&shape, colour);
        shape.push(shape[0]);
        stroke(&shape, line * 0.8, ink);
    };
    edged(
        &[(-25.0, 6.0), (-33.0, -1.5), (-31.5, 6.0), (-33.0, 13.5)],
        brass,
    );
    edged(
        &[(-19.0, 0.0), (-20.5, -6.5), (-12.0, -4.5), (-3.0, -2.5)],
        brass,
    );
    edged(
        &[(-7.0, -2.0), (-5.5, -7.5), (2.0, -7.5), (4.0, -2.0)],
        pale,
    );
    let boom = [(5.0, -2.5), (10.0, -9.0), (17.0, -11.0), (22.0, -7.5)];
    stroke(&put(&boom), line * 0.9, ink);
    let hull = [
        (-27.0, 6.0),
        (-20.0, 0.0),
        (-8.0, -3.0),
        (5.0, -3.0),
        (13.0, -0.5),
        (18.5, 4.5),
        (17.5, 11.0),
        (12.0, 14.0),
        (-6.0, 14.0),
        (-20.0, 11.0),
    ];
    edged(&hull, pale);
    // All the better to be looked at with.
    let mouth = [(18.5, 4.8), (4.5, 9.8), (12.0, 10.6), (17.8, 10.2)];
    fill(&put(&mouth), ink);
    for i in 0..4 {
        let x = (i as f32).mul_add(-3.1, 17.0);
        let y = (17.0 - x).mul_add(0.36, 5.4);
        let paper = hex("#f2e8cc");
        fill(
            &put(&[(x, y), (x - 2.4, y + 0.9), (x - 1.0, y + 3.2)]),
            paper,
        );
    }
    let one = |x: f32, y: f32| at(x, y + bob);
    disc(one(9.5, 2.0), 2.9 * s, ink);
    disc(one(9.5, 2.0), 2.1 * s, hex("#f2e8cc"));
    disc(one(10.3, 2.3), 1.0 * s, ink);
    stroke(&put(&[(5.5, -1.8), (12.5, 0.6)]), line * 1.1, ink);
    for x in [-15.0, -8.5, -2.0] {
        disc(one(x, 4.5), 2.2 * s, ink);
        disc(one(x, 4.5), 1.3 * s, hex("#ffe9a8"));
    }
    disc(one(22.0, -5.0), 3.4 * s, ink);
    disc(one(22.0, -5.0), 2.3 * s, hex("#ffe9a8"));
}
