//! A bank of sounds loaded from files, in the background.
//!
//! Unlike the other prototypes, which synthesise their sounds, wnrpg
//! loads WAVs baked by `wnrpg-sfx` from CC0 recordings. They are fetched
//! at runtime rather than compiled in, which keeps them out of the shared
//! wasm budget and is the first step toward content loaded on demand.
//!
//! Nothing waits for them. Every fetch starts at once, and each sound joins
//! the bank on whichever frame it is ready; until then it is silent. Asked
//! for one after another they kept the screen black for several seconds.
//!
//! Browsers keep audio asleep until a real gesture, so nothing plays
//! until [`Bank::unlock`] says the player has pressed something.

use std::collections::BTreeMap;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound, play_sound, set_sound_volume, stop_sound,
};

/// Where the baked sounds live, relative to the page (web) or the working
/// directory (native).
pub const DIR: &str = "assets/wnrpg/sfx";

/// Things on their way, by name. One that comes to `None` is given up on.
type Pending<T> = Vec<(&'static str, Pin<Box<dyn Future<Output = Option<T>>>>)>;

/// Every sound, by name.
#[derive(Default)]
pub struct Bank {
    sounds: BTreeMap<&'static str, Sound>,
    /// The ones still being fetched or decoded.
    pending: Pending<Sound>,
    unlocked: bool,
    /// Master volume, `0..=1`.
    pub volume: f32,
    looping: Vec<&'static str>,
    /// Names already played this frame, so a pile-up plays once.
    played: Vec<&'static str>,
}

impl Bank {
    /// Start loading every named sound, without waiting for any of them;
    /// [`frame`](Self::frame) takes them in as they come. One that fails to
    /// load is left silent.
    #[must_use]
    pub fn load(names: &[&'static str]) -> Self {
        let pending = names
            .iter()
            .map(|&name| {
                let sound = async move { load_sound(&format!("{DIR}/{name}.wav")).await.ok() };
                (name, Box::pin(sound) as Pin<Box<dyn Future<Output = _>>>)
            })
            .collect();
        let mut bank = Self {
            sounds: BTreeMap::new(),
            pending,
            unlocked: false,
            volume: 0.8,
            looping: Vec::new(),
            played: Vec::new(),
        };
        // A future does nothing until it is polled, and this is what sends
        // the requests. Natively it is also the whole load.
        collect(&mut bank.pending, &mut bank.sounds);
        bank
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

    /// A new frame: take in the sounds that have arrived, and forget what
    /// played last frame.
    pub fn frame(&mut self) {
        collect(&mut self.pending, &mut self.sounds);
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

/// Move whatever is ready out of `pending` and into `ready`.
///
/// Polled by hand, once a frame: macroquad's futures only look at whether
/// their answer has come and never call the waker.
fn collect<T>(pending: &mut Pending<T>, ready: &mut BTreeMap<&'static str, T>) {
    let mut cx = Context::from_waker(Waker::noop());
    pending.retain_mut(|(name, future)| match future.as_mut().poll(&mut cx) {
        Poll::Ready(found) => {
            if let Some(found) = found {
                ready.insert(name, found);
            }
            false
        }
        Poll::Pending => true,
    });
}

#[cfg(test)]
mod tests {
    use std::future::{pending, poll_fn, ready};

    use super::*;

    #[test]
    fn a_slow_or_missing_sound_holds_nothing_up() {
        // Ready on its third poll, as a fetch is some frames later.
        let mut polls = 0;
        let late = poll_fn(move |_| {
            polls += 1;
            if polls < 3 {
                Poll::Pending
            } else {
                Poll::Ready(Some(2))
            }
        });
        let mut waiting: Pending<i32> = vec![
            ("never", Box::pin(pending())),
            ("missing", Box::pin(ready(None))),
            ("late", Box::pin(late)),
            ("prompt", Box::pin(ready(Some(1)))),
        ];
        let mut arrived = BTreeMap::new();

        collect(&mut waiting, &mut arrived);
        assert_eq!(arrived, BTreeMap::from([("prompt", 1)]));
        collect(&mut waiting, &mut arrived);
        collect(&mut waiting, &mut arrived);
        assert_eq!(arrived, BTreeMap::from([("late", 2), ("prompt", 1)]));
        assert_eq!(waiting.len(), 1, "only the one that never comes is left");
    }
}
