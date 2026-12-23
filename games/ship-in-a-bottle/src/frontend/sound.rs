//! What it sounds like: the page is scored, rather than everything on it.
//!
//! One beat for every panel that lands, one sound for each panel, and the
//! hull underneath, which creaks more often and lower the more of it is
//! under water. The sounds are baked by `wnrpg-sfx` and fetched at runtime;
//! nothing waits for them.

use std::collections::BTreeMap;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound, play_sound, set_sound_volume, stop_sound,
};
use wnrpg_heist::{Game, Id};

const DIR: &str = "assets/submarine/sfx";

/// Everybody's voice, at its three pitches.
const PIPS: [[&str; 3]; 6] = [
    ["pip0a", "pip0b", "pip0c"],
    ["pip1a", "pip1b", "pip1c"],
    ["pip2a", "pip2b", "pip2c"],
    ["pip3a", "pip3b", "pip3c"],
    ["pip4a", "pip4b", "pip4c"],
    ["pip5a", "pip5b", "pip5c"],
];
const CREAKS: [&str; 3] = ["creak0", "creak1", "creak2"];
/// The beat a panel lands on, by how many have landed before it.
pub const LAND: [&str; 8] = [
    "land0", "land1", "land2", "land3", "land4", "land5", "land6", "land7",
];
const REST: [&str; 17] = [
    "tick", "panel", "latch", "stop", "grab", "steps", "stumble", "shot", "glass", "breach",
    "keys", "cloth", "wrench", "water", "strike", "groan", "beacon",
];
const BEDS: [&str; 2] = ["hull", "note"];

/// A sound to make, and how loud.
pub type Cue = (&'static str, f32);

/// One that is as loud as anything else on the page.
#[must_use]
pub const fn cue(name: &'static str) -> Cue {
    (name, 0.75)
}

fn all() -> impl Iterator<Item = &'static str> {
    PIPS.into_iter()
        .flatten()
        .chain(CREAKS)
        .chain(LAND)
        .chain(REST)
        .chain(BEDS)
}

/// Somebody's voice, at one of its three pitches.
#[must_use]
pub const fn pip(who: Id, pitch: usize) -> &'static str {
    PIPS[who % 6][pitch % 3]
}

type Coming = Pin<Box<dyn Future<Output = Option<Sound>>>>;

#[derive(Default)]
pub struct Sounds {
    ready: BTreeMap<&'static str, Sound>,
    coming: Vec<(&'static str, Coming)>,
    /// Browsers keep sound off until somebody presses something.
    awake: bool,
    /// Whether the beds have been started, and how loud each is.
    beds: bool,
    loud: [f32; 2],
    /// Seconds until the next creak, and how many there have been.
    creak: f32,
    creaks: usize,
}

impl Sounds {
    #[must_use]
    pub fn load() -> Self {
        let coming = all().map(|name| {
            let path = format!("{DIR}/{name}.wav");
            let sound: Coming = Box::pin(async move { load_sound(&path).await.ok() });
            (name, sound)
        });
        let mut out = Self {
            coming: coming.collect(),
            creak: 5.0,
            ..Self::default()
        };
        // Nothing is asked for until it is looked at once.
        out.look();
        out
    }

    fn look(&mut self) {
        let mut context = Context::from_waker(Waker::noop());
        let ready = &mut self.ready;
        self.coming.retain_mut(|(name, f)| {
            let Poll::Ready(got) = f.as_mut().poll(&mut context) else {
                return true;
            };
            if let Some(s) = got {
                ready.insert(name, s);
            }
            false
        });
    }

    fn play(&self, name: &str, looped: bool, volume: f32) {
        if let Some(s) = self.ready.get(name) {
            play_sound(s, PlaySoundParams { looped, volume });
        }
    }

    /// Somebody has pressed something.
    pub const fn wake(&mut self) {
        self.awake = true;
    }

    /// One frame of it. `hush` is the moment before something lands.
    pub fn update(&mut self, g: &Game, cues: &[Cue], quiet: bool, hush: bool, dt: f32) {
        self.look();
        if !self.awake {
            return;
        }
        if !self.beds && self.coming.is_empty() {
            self.beds = true;
            for name in BEDS {
                self.play(name, true, 0.0);
            }
        }
        // How many rooms' worth of water there is.
        let wet: f32 = g.places.iter().map(|p| f32::from(p.water) / 6.0).sum();
        let off = quiet || hush || g.end.is_some();
        let hull = if off {
            0.0
        } else {
            wet.min(4.0).mul_add(0.07, 0.3)
        };
        // It has come once it has picked out a room, and then it stays.
        let note = if off || g.omen.is_none() { 0.0 } else { 0.32 };
        for (i, (goal, slow)) in [(hull, 3.0), (note, 0.5)].into_iter().enumerate() {
            let rate = if quiet || hush { 60.0 } else { slow };
            self.loud[i] += (goal - self.loud[i]) * (1.0 - (-dt * rate).exp());
            if let Some(s) = self.ready.get(BEDS[i]).filter(|_| self.beds) {
                set_sound_volume(s, self.loud[i]);
            }
        }
        self.creak -= dt;
        if self.creak <= 0.0 && !off {
            self.creaks += 1;
            // Never quite regular.
            let odd = (self.creaks as f32 * 2.399).sin().mul_add(0.35, 1.0);
            self.creak = 15.0 / wet.mul_add(0.9, 1.0) * odd;
            let low = ((wet * 0.9) as usize + self.creaks % 2).min(2);
            self.play(CREAKS[low], false, wet.min(3.0).mul_add(0.12, 0.2));
        }
        if !quiet {
            for (name, volume) in cues {
                self.play(name, false, *volume);
            }
        }
    }

    /// Stop what would otherwise go on for ever.
    pub fn leave(&mut self) {
        for name in BEDS {
            if let Some(s) = self.ready.get(name) {
                stop_sound(s);
            }
        }
        self.beds = false;
        self.loud = [0.0; 2];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_has_been_baked() {
        let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/submarine/sfx");
        for name in all() {
            let path = format!("{at}/{name}.wav");
            assert!(std::path::Path::new(&path).exists(), "no {name}");
        }
    }
}
