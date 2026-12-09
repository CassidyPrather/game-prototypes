//! A bank of sounds loaded from files at startup.
//!
//! Unlike the other prototypes, which synthesise their sounds, wnrpg
//! loads WAVs baked by `wnrpg-sfx` from CC0 recordings. They are fetched
//! at runtime rather than compiled in, which keeps them out of the shared
//! wasm budget and is the first step toward content loaded on demand.
//!
//! Browsers keep audio asleep until a real gesture, so nothing plays
//! until [`Bank::unlock`] says the player has pressed something.

use std::collections::BTreeMap;

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound, play_sound, set_sound_volume, stop_sound,
};

/// Where the baked sounds live, relative to the page (web) or the working
/// directory (native).
pub const DIR: &str = "assets/wnrpg/sfx";

/// Every sound, by name.
#[derive(Default)]
pub struct Bank {
    sounds: BTreeMap<&'static str, Sound>,
    unlocked: bool,
    /// Master volume, `0..=1`.
    pub volume: f32,
    looping: Vec<&'static str>,
    /// Names already played this frame, so a pile-up plays once.
    played: Vec<&'static str>,
}

impl Bank {
    /// Load every named sound; one that fails to load is left silent.
    pub async fn load(names: &[&'static str]) -> Self {
        let mut sounds = BTreeMap::new();
        for &name in names {
            if let Ok(s) = load_sound(&format!("{DIR}/{name}.wav")).await {
                sounds.insert(name, s);
            }
        }
        Self {
            sounds,
            unlocked: false,
            volume: 0.8,
            looping: Vec::new(),
            played: Vec::new(),
        }
    }

    /// How many sounds loaded.
    #[must_use]
    pub fn loaded(&self) -> usize {
        self.sounds.len()
    }

    /// The player has pressed something: sound may begin.
    pub const fn unlock(&mut self) {
        self.unlocked = true;
    }

    #[must_use]
    pub const fn unlocked(&self) -> bool {
        self.unlocked
    }

    /// A new frame: forget what played last frame.
    pub fn frame(&mut self) {
        self.played.clear();
    }

    /// Play once at a fraction of the master volume.
    pub fn play(&mut self, name: &'static str, volume: f32) {
        if !self.unlocked || self.played.contains(&name) {
            return;
        }
        if let Some(s) = self.sounds.get(name) {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: (volume * self.volume).clamp(0.0, 1.0),
                },
            );
            self.played.push(name);
        }
    }

    /// Start a loop, if it is not already going.
    pub fn start_loop(&mut self, name: &'static str, volume: f32) {
        if !self.unlocked || self.looping.contains(&name) {
            return;
        }
        if let Some(s) = self.sounds.get(name) {
            play_sound(
                s,
                PlaySoundParams {
                    looped: true,
                    volume: (volume * self.volume).clamp(0.0, 1.0),
                },
            );
            self.looping.push(name);
        }
    }

    /// Change a running loop's volume.
    pub fn loop_volume(&self, name: &'static str, volume: f32) {
        if let Some(s) = self
            .sounds
            .get(name)
            .filter(|_| self.looping.contains(&name))
        {
            set_sound_volume(s, (volume * self.volume).clamp(0.0, 1.0));
        }
    }

    /// Stop every loop.
    pub fn stop_loops(&mut self) {
        for name in self.looping.drain(..) {
            if let Some(s) = self.sounds.get(name) {
                stop_sound(s);
            }
        }
    }
}
