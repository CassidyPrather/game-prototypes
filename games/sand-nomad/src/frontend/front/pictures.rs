//! The pictures in how to play: one a page, each acting its idea out with
//! the game's own art, over and over.

// Pixel drawing is x, y, w, h and a colour, over and over.
#![allow(clippy::many_single_char_names)]

use std::f32::consts::PI;

use crate::art;
use crate::item::{ANIMA_WEIGHT, Item, ItemId, Kind};
use crate::journey::{self, PAR};
use crate::motive::Motive;
use crate::world::Site;
use macroquad::math::{Rect, Vec2, vec2};
use macroquad::texture::{DrawTextureParams, Texture2D, draw_texture_ex};

use super::super::draw::jar_at;
use super::super::paint::{
    self, Align, Art, card, disc, dotted, fade, ink, line, outline, rect, sprite, sprite_big,
    sprite_ex,
};
use super::WHITE;

/// Draw page `page`'s picture in `p`, `t` seconds in.
pub fn draw(art: &Art, page: usize, p: Rect, t: f32) {
    match page {
        0 => circuit(art, p, t),
        1 => weight(art, p, t),
        2 => burden(art, p, t),
        3 => trading(art, p, t),
        _ => legend(art, p, t),
    }
}

/// Part of a baked background, pixel for pixel.
fn backdrop(texture: &Texture2D, from: Vec2, p: Rect) {
    draw_texture_ex(
        texture,
        p.x,
        p.y,
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(from.x, from.y, p.w, p.h)),
            ..DrawTextureParams::default()
        },
    );
}

/// A thing to show, its weight known.
const fn thing(kind: Kind, motive: Motive, weight: u8) -> Item {
    let mut item = Item::new(ItemId(0), kind, Some(motive), weight);
    item.known = true;
    item
}

/// A thing at twice its size, with its mark and its rune, as in the hold.
fn big_thing(art: &Art, item: Item, x: f32, y: f32) {
    sprite_big(art, art::item(item.kind), x, y, 2.0);
    if let Some(m) = item.motive {
        sprite(art, art::mark(m), x, y + 24.0);
    }
    paint::rune(x + 25.0, y, item, 0.0);
}

/// The ship calls at three stones, each lighting as it does, and goes home.
fn circuit(art: &Art, p: Rect, t: f32) {
    // The north-west of the real map.
    let from = vec2(4.0, 2.0);
    backdrop(&art.ground, from, p);
    let at = |s: Site| p.point() - from + vec2(s.pos().0, s.pos().1);
    let stops = [
        Site::Tether,
        Site::Lighthouse,
        Site::Hearthring,
        Site::Drydock,
        Site::Tether,
    ];
    let legs = stops.len() - 1;
    let along = (t / 1.3) % (legs as f32 + 1.2);
    // Small and positive.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let leg = (along as usize).min(legs);
    for pair in stops.windows(2) {
        dotted(at(pair[0]), at(pair[1]), 1, 3, 0.0, ink('3'));
    }
    for (i, &s) in stops[..legs].iter().enumerate() {
        let c = at(s);
        sprite(art, art::place(s), c.x - 16.0, c.y - 24.0);
        if let Some(m) = s.waystone() {
            let q = c + vec2(10.0, -26.0);
            rect(q.x - 1.0, q.y - 1.0, 10.0, 10.0, ink('0'));
            let given = leg >= i;
            rect(q.x, q.y, 8.0, 8.0, ink(if given { 'F' } else { '1' }));
            sprite(art, art::mark(m), q.x, q.y);
        }
    }
    let ship = if leg == legs {
        at(stops[legs])
    } else {
        // Resting a moment at each stop.
        let part = (along.fract() * 1.25).min(1.0);
        at(stops[leg]).lerp(at(stops[leg + 1]), part)
    };
    sprite(art, art::SHIP, ship.x - 8.0, ship.y - 10.0);
}

/// A locket grows heavier, and a stone has an opinion of it.
fn weight(art: &Art, p: Rect, t: f32) {
    rect(p.x, p.y, p.w, p.h, ink('2'));
    // Small and positive.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let weight = (((t / 0.8) % 8.5) as u8).min(ANIMA_WEIGHT);
    let item = thing(Kind::Locket, Motive::Love, weight);
    let mid = p.y + p.h / 2.0;
    let shiver = if item.is_anima() {
        (t * 40.0).sin().round()
    } else {
        0.0
    };
    big_thing(art, item, p.x + 34.0 + shiver, mid - 16.0);
    card(p.x + 92.0, mid - 22.0, 44.0, 44.0);
    paint::big_rune(vec2(p.x + 114.0, mid), item, t);
    verdict(vec2(p.x + 172.0, mid), (1..ANIMA_WEIGHT).contains(&weight));
    let stone = vec2(p.x + 214.0, mid - 32.0);
    sprite_big(art, art::WAYSTONE, stone.x, stone.y, 2.0);
    let mark = art::mark(Motive::Love);
    sprite_big(art, mark, stone.x + 8.0, stone.y + 14.0, 2.0);
}

/// A tick or a cross.
fn verdict(c: Vec2, yes: bool) {
    let strokes = if yes {
        [
            (vec2(-6.0, 0.0), vec2(-2.0, 5.0)),
            (vec2(-2.0, 5.0), vec2(7.0, -6.0)),
        ]
    } else {
        [
            (vec2(-5.0, -5.0), vec2(5.0, 5.0)),
            (vec2(-5.0, 5.0), vec2(5.0, -5.0)),
        ]
    };
    let colour = ink(if yes { 'q' } else { 'j' });
    for (a, b) in strokes {
        for down in [0.0, 1.0, 2.0] {
            let (a, b) = (c + a, c + b);
            line(a.x, a.y + down, b.x, b.y + down, colour);
        }
    }
}

/// Grains fall from the hold into the jar, and the stones it would earn go
/// out one by one as it fills.
fn burden(art: &Art, p: Rect, t: f32) {
    for (y, h) in [(0.0, 72.0), (72.0, p.h - 72.0)] {
        backdrop(&art.deck, Vec2::ZERO, Rect::new(p.x, p.y + y, p.w, h));
    }
    let things = [
        thing(Kind::Doll, Motive::Love, 3),
        thing(Kind::Dagger, Motive::Pain, 1),
        thing(Kind::Flute, Motive::Bliss, 4),
    ];
    let y = p.y + 58.0;
    let mouth = vec2(p.x + 183.0, p.y + 34.0);
    for (i, item) in things.into_iter().enumerate() {
        let x = (i as f32).mul_add(38.0, p.x + 24.0);
        rect(x - 2.0, y - 2.0, 36.0, 36.0, ink('1'));
        outline(x - 2.0, y - 2.0, 36.0, 36.0, ink('0'));
        big_thing(art, item, x, y);
        for k in 0..item.weight {
            // A grain a dot, every beat.
            let n = f32::from(k);
            let s = n.mul_add(-0.07, (t / 1.2).fract()) * 1.5;
            if (0.0..1.0).contains(&s) {
                let a = vec2(n.mul_add(4.0, x + 8.0), y + 8.0);
                let q = a.lerp(mouth, s) - vec2(0.0, (s * PI).sin() * 26.0);
                rect(q.x, q.y, 2.0, 2.0, ink('6'));
            }
        }
    }
    // Fills a little past the last notch, waits, and starts over.
    let filled = ((t / 9.0).fract() * 1.15).min(1.0) * PAR[2] as f32 * 1.1;
    jar_at(Rect::new(p.x + 171.0, p.y + 34.0, 26.0, 76.0), filled);
    // Small and positive.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let earned = journey::marks(filled as u32);
    for i in 0..3 {
        let x = (i as f32).mul_add(24.0, p.x + 216.0);
        // As the ending has them: gold, silver, bronze.
        let c = if i < earned {
            ink(['g', 'd', '5'][i])
        } else {
            fade(ink('m'), 0.6)
        };
        sprite_ex(art, art::WAYSTONE, x, p.y + 56.0, c, false);
    }
}

/// A trade: theirs goes on, then yours, the beam levels, the hands light.
fn trading(art: &Art, p: Rect, t: f32) {
    backdrop(&art.camp, Vec2::ZERO, Rect::new(p.x, p.y, p.w, 128.0));
    rect(p.x, p.y + 128.0, p.w, p.h - 128.0, ink('9'));
    let beat = t % 6.0;
    let (theirs, mine) = (beat > 0.8, beat > 2.0);
    let lean = if mine {
        -0.22 * (beat - 2.0).mul_add(-4.0, 1.0).max(0.0)
    } else if theirs {
        -0.22 * ((beat - 0.8) * 4.0).min(1.0)
    } else {
        0.0
    };
    let pivot = vec2(p.x + 110.0, p.y + 22.0);
    rect(pivot.x - 1.0, pivot.y, 3.0, 92.0, ink('e'));
    rect(pivot.x - 12.0, pivot.y + 92.0, 25.0, 4.0, ink('e'));
    let (s, c) = lean.sin_cos();
    let along = vec2(c, -s) * 60.0;
    let yours = thing(Kind::Rug, Motive::Bliss, 2);
    // Its weight is anyone's guess.
    let other = Item::new(ItemId(0), Kind::Compass, Some(Motive::Repose), 3);
    for (end, on, item) in [(pivot - along, mine, yours), (pivot + along, theirs, other)] {
        let plate = end + vec2(0.0, 62.0);
        dotted(end, plate - vec2(20.0, 0.0), 1, 1, 0.0, ink('e'));
        dotted(end, plate + vec2(20.0, 0.0), 1, 1, 0.0, ink('e'));
        if on {
            let w = f32::from(item.footprint(false).0) * 16.0;
            let o = plate - vec2(w / 2.0, 17.0);
            sprite(art, art::item(item.kind), o.x, o.y);
            if let Some(m) = item.motive {
                sprite(art, art::mark(m), o.x, o.y + 8.0);
            }
            paint::rune(o.x + w - 7.0, o.y, item, 0.0);
        }
        rect(plate.x - 26.0, plate.y, 52.0, 3.0, ink('f'));
        rect(plate.x - 26.0, plate.y, 52.0, 1.0, ink('g'));
    }
    let (a, b) = (pivot - along, pivot + along);
    line(a.x, a.y, b.x, b.y, ink('f'));
    line(a.x, a.y - 1.0, b.x, b.y - 1.0, ink('g'));
    disc(pivot.x, pivot.y, 2.5, ink('e'));
    // The hands, lit once it is even.
    let ready = beat > 2.4;
    let h = pivot + vec2(16.0, 88.0);
    let edge = ink(if ready { 'F' } else { '2' });
    rect(h.x - 2.0, h.y - 2.0, 20.0, 20.0, edge);
    rect(h.x - 1.0, h.y - 1.0, 18.0, 18.0, ink('1'));
    let bounce = if ready { (t * 5.0).sin().round() } else { 0.0 };
    let tint = if ready { WHITE } else { fade(ink('n'), 0.6) };
    sprite_ex(art, art::HANDS, h.x, h.y + bounce, tint, false);
    let trader = vec2(p.x + 222.0, p.y + 52.0);
    sprite_big(art, art::TRADER_DRIFTER, trader.x, trader.y, 2.0);
    if ready {
        sprite(art, art::EMOTE_BLISS, trader.x + 24.0, trader.y - 18.0);
    }
}

/// Everything to press that is not a thing, with what it does, and what
/// neighbours in the hold do to each other.
fn legend(art: &Art, p: Rect, t: f32) {
    rect(p.x, p.y, p.w, p.h, ink('2'));
    let cell = |i: usize| {
        vec2(
            ((i % 2) as f32).mul_add(148.0, p.x + 8.0),
            ((i / 2) as f32).mul_add(33.0, p.y + 2.0),
        )
    };
    let words = |s: &str, o: Vec2| {
        let at = o + vec2(42.0, 20.0);
        paint::text(art, s, at, 1, ink('7'), Align::Left);
    };
    let rows = [
        (art::SAIL, "To the map"),
        (art::LOUPE, "Learn a weight"),
        (art::WELL, "Fill the jars"),
        (art::PYRE, "Burn a thing"),
        (art::BENCH, "Take weight off"),
    ];
    for (i, (s, what)) in rows.into_iter().enumerate() {
        let o = cell(i);
        let (w, h) = (s.width() as f32, s.height() as f32);
        sprite(art, s, o.x + (32.0 - w) / 2.0, o.y + (32.0 - h) / 2.0);
        words(what, o);
    }
    // The sand pit, as the deck has it.
    let c = cell(5) + vec2(16.0, 17.0);
    disc(c.x, c.y, 8.0, ink('0'));
    disc(c.x, c.y, 7.0, ink('8'));
    disc(c.x, c.y + 1.0, 4.0, ink('9'));
    disc(c.x, c.y + 2.0, 2.5, ink('a'));
    words("Drop if 0 dots", cell(5));
    // Like feeds like; opposites keep each other light.
    let like = [(Kind::Doll, Motive::Love), (Kind::Shell, Motive::Love)];
    let unlike = [(Kind::Doll, Motive::Love), (Kind::Dagger, Motive::Hate)];
    for (i, pair, what) in [(6, like, "Grow faster"), (7, unlike, "Grow slower")] {
        let o = cell(i) + vec2(0.0, 8.0);
        for (k, (kind, motive)) in pair.into_iter().enumerate() {
            let x = (k as f32).mul_add(17.0, o.x);
            rect(x, o.y, 16.0, 16.0, ink('1'));
            sprite(art, art::item(kind), x, o.y);
            sprite(art, art::mark(motive), x, o.y + 8.0);
        }
        let (a, b) = (o + vec2(8.0, 8.0), o + vec2(25.0, 8.0));
        if i == 6 {
            dotted(a, b, 2, 1, -t * 12.0, ink('i'));
        } else {
            let jig = if (t * 12.0).sin() > 0.0 { 3.0 } else { -3.0 };
            let mid = a.lerp(b, 0.5) + vec2(0.0, jig);
            line(a.x, a.y, mid.x, mid.y, ink('w'));
            line(mid.x, mid.y, b.x, b.y, ink('w'));
        }
        words(what, cell(i));
    }
}
