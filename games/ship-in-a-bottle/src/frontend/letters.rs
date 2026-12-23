//! What everybody in the ship writes in, and what their speech is drawn in:
//! an alphabet for Lojban, where a word is a stretch of sea.
//!
//! The strokes, and the reasons for them, are in `letters.txt`. A font made
//! from the same file is in `art/submarine/letters`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use macroquad::math::{Vec2, vec2};

use super::kit::trace;

/// How deep the deepest letter goes, in the units of `letters.txt`.
pub const DEEP: f32 = 20.0;
/// How high a wave is.
const WAVE: f32 = 5.5;
/// Between two letters, and between two words.
const GAP: f32 = 5.0;
const SPACE: f32 = 9.0;
/// The middle of a line of it, up and down, waves and all.
const MIDDLE: f32 = 8.0;

struct Letter {
    wide: f32,
    strokes: Vec<Vec<Vec2>>,
    /// Said with the voice: there is a wave over it.
    hums: bool,
}

impl Letter {
    /// The surface over it, from one edge of its place to the other. A wave
    /// is highest where the letter hangs from.
    fn surface(&self) -> Vec<Vec2> {
        let (from, to) = (-GAP * 0.5, self.wide + GAP * 0.5);
        if !self.hums {
            return vec![vec2(from, 0.0), vec2(to, 0.0)];
        }
        let crest = self.strokes[0][0].x;
        let side = |i: i32| {
            let t = i as f32 / 8.0;
            let x = if t < 0.0 {
                (crest - from) * t + crest
            } else {
                (to - crest) * t + crest
            };
            let up = (t * std::f32::consts::PI).cos() * 0.5 + 0.5;
            vec2(x, -WAVE * up.powf(0.8))
        };
        (-8..=8).map(side).collect()
    }
}

#[allow(clippy::option_if_let_else)] // Neither half fits on a line.
fn alphabet() -> &'static BTreeMap<char, Letter> {
    static ALL: OnceLock<BTreeMap<char, Letter>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: BTreeMap<char, Letter> = BTreeMap::new();
        let lines = include_str!("letters.txt").lines();
        for line in lines.filter(|l| !l.starts_with('#')) {
            let mut parts = line.splitn(3, ' ');
            let name = parts.next().and_then(|n| n.chars().next());
            let (Some(name), Some(wide)) = (name, parts.next()) else {
                continue;
            };
            let letter = match wide.strip_prefix('~') {
                Some(of) => {
                    let of = &all[&of.chars().next().unwrap_or(' ')];
                    let mut strokes = of.strokes.clone();
                    for p in strokes.iter_mut().flatten().filter(|p| p.y <= 0.0) {
                        p.y -= WAVE;
                    }
                    Letter {
                        wide: of.wide,
                        strokes,
                        hums: true,
                    }
                }
                None => Letter {
                    wide: wide.parse().unwrap_or(10.0),
                    strokes: trace(parts.next().unwrap_or("")),
                    hums: false,
                },
            };
            all.insert(name, letter);
        }
        all
    })
}

/// How wide some words are.
#[must_use]
pub fn wide(text: &str) -> f32 {
    let all = alphabet();
    text.chars()
        .map(|c| all.get(&c).map_or(SPACE, |l| l.wide + GAP))
        .sum()
}

/// Every stroke of some words, with their middle at nought: first the surface
/// of each word, and then what is under it.
#[must_use]
pub fn strokes(text: &str) -> Vec<Vec<Vec2>> {
    let all = alphabet();
    let mut out: Vec<Vec<Vec2>> = Vec::new();
    let mut under: Vec<Vec<Vec2>> = Vec::new();
    let mut x = wide(text) * -0.5 + GAP * 0.5;
    let mut fresh = true;
    for c in text.chars() {
        let Some(l) = all.get(&c) else {
            x += SPACE;
            fresh = true;
            continue;
        };
        let here = |p: &Vec2| *p + vec2(x, -MIDDLE);
        let surface = l.surface();
        if fresh {
            out.push(vec![here(&surface[0])]);
            fresh = false;
        }
        if let Some(line) = out.last_mut() {
            line.extend(surface.iter().skip(1).map(here));
        }
        under.extend(l.strokes.iter().map(|s| s.iter().map(here).collect()));
        x += l.wide + GAP;
    }
    out.extend(under);
    out
}

/// Every vowel is a syllable, or is swallowed by the one before it.
const fn vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// How many letters have been said at the end of each syllable.
#[must_use]
pub fn syllables(text: &str) -> Vec<usize> {
    let all: Vec<char> = text.chars().collect();
    let mut out: Vec<usize> = Vec::new();
    for i in 0..all.len() {
        let glides = i > 0 && vowel(all[i - 1]);
        if vowel(all[i]) && !glides {
            out.push(i + 1);
        } else if let Some(last) = out.last_mut().filter(|_| vowel(all[i])) {
            *last = i + 1;
        }
    }
    // Whatever is on the end of it belongs to the last.
    match out.last_mut() {
        Some(last) => *last = all.len(),
        None => out.push(all.len()),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const VOWELS: &str = "aeiouy";
    const PAIRS: [(char, char); 6] = [
        ('p', 'b'),
        ('f', 'v'),
        ('t', 'd'),
        ('s', 'z'),
        ('k', 'g'),
        ('c', 'j'),
    ];

    /// A letter as dots on a grid, turned over and round as asked.
    fn dots(c: char, flip: bool, over: bool) -> Vec<Vec2> {
        let l = &alphabet()[&c];
        let mut out = Vec::new();
        let all = l.strokes.iter().cloned().chain([l.surface()]);
        for s in all {
            for w in s.windows(2) {
                let n = (w[0].distance(w[1]) * 2.0).ceil().max(1.0);
                out.extend((0..=n as usize).map(|i| w[0].lerp(w[1], i as f32 / n)));
            }
        }
        for p in &mut out {
            p.x -= l.wide * 0.5;
            p.y -= DEEP * 0.5;
            *p *= vec2(if flip { -1.0 } else { 1.0 }, if over { -1.0 } else { 1.0 });
        }
        out
    }

    /// How far the worst dot of one is from the other, both ways.
    fn apart(a: &[Vec2], b: &[Vec2]) -> f32 {
        let one = |a: &[Vec2], b: &[Vec2]| {
            a.iter()
                .map(|p| b.iter().map(|q| p.distance(*q)).fold(f32::MAX, f32::min))
                .fold(0.0, f32::max)
        };
        one(a, b).max(one(b, a))
    }

    #[test]
    fn everything_lojban_is_written_with_is_there() {
        for c in "abcdefgijklmnoprstuvxyz'".chars() {
            assert!(alphabet().contains_key(&c), "no {c}");
        }
        assert_eq!(alphabet().len(), 24);
    }

    #[test]
    fn no_letter_is_another_one_the_wrong_way_round() {
        let all: Vec<char> = alphabet().keys().copied().collect();
        for &a in &all {
            for &b in all.iter().filter(|&&b| b != a) {
                for (flip, over) in [(false, false), (true, false), (false, true), (true, true)] {
                    let far = apart(&dots(a, false, false), &dots(b, flip, over));
                    assert!(far > 2.4, "{a} and {b} are {far} apart");
                }
            }
        }
    }

    #[test]
    fn the_letters_keep_to_their_reasons() {
        let all = alphabet();
        for (quiet, loud) in PAIRS {
            assert!(!all[&quiet].hums && all[&loud].hums, "{quiet} {loud}");
        }
        assert_eq!(all.values().filter(|l| l.hums).count(), PAIRS.len());
        let closed = |c: char| {
            // The last thing drawn meets itself, or rests on a foot.
            let l = &all[&c];
            let on_a_foot = l.strokes.last().is_some_and(|s| {
                let (a, b) = (s[0], s[s.len() - 1]);
                (a.y - b.y).abs() < 0.1 && a.x < 1.0 && b.x > l.wide - 1.0
            });
            let meets = l.strokes.iter().any(|s| {
                let end = s[s.len() - 1];
                s.iter().rev().skip(3).any(|p| p.distance(end) < 0.5)
            });
            meets || on_a_foot
        };
        for c in ['p', 't', 'k'] {
            assert!(closed(c), "{c} is a stop, and open");
        }
        for (c, l) in all.iter().filter(|l| l.0.is_alphabetic()) {
            let top = l
                .strokes
                .iter()
                .flatten()
                .map(|p| p.y)
                .fold(f32::MAX, f32::min);
            if VOWELS.contains(*c) {
                assert!(top > 5.0, "{c} is a vowel and touches the surface");
            } else {
                assert!(top <= 0.0, "{c} hangs from nothing");
            }
        }
    }

    #[test]
    fn a_syllable_ends_where_the_voice_does() {
        assert_eq!(syllables("ko sisti"), [2, 5, 8]);
        assert_eq!(syllables("ui sai"), [2, 6]);
        assert_eq!(syllables("krac"), [4]);
    }
}
