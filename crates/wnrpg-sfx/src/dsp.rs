//! The small studio: load, tune, layer, filter, reverberate, normalise.
//!
//! Everything is mono `f32` at [`RATE`], and every operation is plain
//! arithmetic in a fixed order, so a bake reproduces itself.

use std::f32::consts::TAU;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

/// Output sample rate. Plenty for short effects, and half the bytes of 44.1k.
pub const RATE: u32 = 22_050;

/// A mono sound.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Buffer {
    pub samples: Vec<f32>,
}

impl Buffer {
    #[must_use]
    pub fn silence(seconds: f32) -> Self {
        Self {
            samples: vec![0.0; secs(seconds)],
        }
    }

    #[must_use]
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / RATE as f32
    }

    #[must_use]
    pub fn peak(&self) -> f32 {
        self.samples.iter().fold(0.0, |m, s| m.max(s.abs()))
    }

    /// Add `other` into this one, `at` seconds in, growing as needed.
    pub fn mix(&mut self, other: &Self, at: f32, gain: f32) {
        let start = secs(at);
        let end = start + other.samples.len();
        if self.samples.len() < end {
            self.samples.resize(end, 0.0);
        }
        for (i, s) in other.samples.iter().enumerate() {
            self.samples[start + i] += s * gain;
        }
    }

    /// Scale so the loudest sample sits at `peak`.
    pub fn normalise(&mut self, peak: f32) {
        let p = self.peak();
        if p > 0.0 {
            for s in &mut self.samples {
                *s *= peak / p;
            }
        }
    }

    /// Fade in over `fade_in` seconds and out over `fade_out`.
    pub fn fade(&mut self, fade_in: f32, fade_out: f32) {
        let n = self.samples.len();
        let (a, b) = (secs(fade_in).min(n), secs(fade_out).min(n));
        for (i, s) in self.samples[..a].iter_mut().enumerate() {
            *s *= i as f32 / a as f32;
        }
        for i in 0..b {
            self.samples[n - 1 - i] *= i as f32 / b as f32;
        }
    }

    /// Keep `start..start+len` seconds (`len` 0 keeps the rest).
    #[must_use]
    pub fn slice(&self, start: f32, len: f32) -> Self {
        let a = secs(start).min(self.samples.len());
        let b = if len > 0.0 {
            (a + secs(len)).min(self.samples.len())
        } else {
            self.samples.len()
        };
        Self {
            samples: self.samples[a..b].to_vec(),
        }
    }

    /// Played backwards.
    #[must_use]
    pub fn reversed(&self) -> Self {
        let mut samples = self.samples.clone();
        samples.reverse();
        Self { samples }
    }

    /// Played faster (and higher) by `semitones`; negative is slower and
    /// lower. Linear interpolation: cheap, and fine for effects.
    #[must_use]
    pub fn pitched(&self, semitones: f32) -> Self {
        resample(&self.samples, (semitones / 12.0).exp2())
    }

    /// Drop trailing near-silence, keeping a short tail.
    pub fn trim(&mut self, floor: f32) {
        let last = self
            .samples
            .iter()
            .rposition(|s| s.abs() > floor)
            .unwrap_or(0);
        self.samples
            .truncate((last + secs(0.02)).min(self.samples.len()));
    }

    /// One-pole low-pass at `hz`.
    pub fn lowpass(&mut self, hz: f32) {
        let a = one_pole(hz);
        let mut y = 0.0;
        for s in &mut self.samples {
            y += a * (*s - y);
            *s = y;
        }
    }

    /// One-pole high-pass at `hz`.
    pub fn highpass(&mut self, hz: f32) {
        let a = one_pole(hz);
        let mut low = 0.0;
        for s in &mut self.samples {
            low += a * (*s - low);
            *s -= low;
        }
    }

    /// A small Schroeder room: four combs into two all-passes. `wet` is
    /// the reverb's share, `size` stretches the room and its tail.
    pub fn reverb(&mut self, wet: f32, size: f32) {
        if wet <= 0.0 {
            return;
        }
        let tail = 0.4 + size * 1.2;
        self.samples.extend(std::iter::repeat_n(0.0, secs(tail)));
        let dry = self.samples.clone();
        let combs = [0.0297, 0.0371, 0.0411, 0.0437].map(|t| secs(t * (0.6 + size)));
        let feedback = 0.70 + 0.2 * size;
        let mut sum = vec![0.0; dry.len()];
        for d in combs {
            let mut line = vec![0.0f32; d.max(1)];
            let mut damp = 0.0f32;
            for (i, x) in dry.iter().enumerate() {
                let j = i % line.len();
                let y = line[j];
                damp = 0.6f32.mul_add(damp, 0.4 * y);
                line[j] = x + damp * feedback;
                sum[i] += y * 0.25;
            }
        }
        for d in [0.005, 0.0017].map(secs) {
            let mut line = vec![0.0f32; d.max(1)];
            for (i, s) in sum.iter_mut().enumerate() {
                let j = i % line.len();
                let delayed = line[j];
                let y = -0.5f32.mul_add(*s, delayed);
                line[j] = 0.5f32.mul_add(y, *s);
                *s = y;
            }
        }
        for (s, (d, w)) in self.samples.iter_mut().zip(dry.iter().zip(sum)) {
            *s = d.mul_add(1.0 - wet * 0.5, w * wet);
        }
    }

    /// Fold the end into the start so it loops without a click.
    pub fn make_loop(&mut self, overlap: f32) {
        let n = secs(overlap).min(self.samples.len() / 2);
        let len = self.samples.len() - n;
        for i in 0..n {
            let t = i as f32 / n as f32;
            self.samples[i] = self.samples[i].mul_add(t, self.samples[len + i] * (1.0 - t));
        }
        self.samples.truncate(len);
    }

    /// As a 16-bit mono WAV file.
    #[must_use]
    pub fn wav(&self) -> Vec<u8> {
        let data_len = u32::try_from(self.samples.len() * 2).unwrap_or(u32::MAX);
        let mut out = Vec::with_capacity(44 + self.samples.len() * 2);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + data_len).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&RATE.to_le_bytes());
        out.extend_from_slice(&(RATE * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for s in &self.samples {
            // Clamped to full scale first, so the cast cannot overflow.
            #[allow(clippy::cast_possible_truncation)]
            let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }
}

// Durations are short and positive; a sample count fits easily.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn secs(seconds: f32) -> usize {
    (seconds.max(0.0) * RATE as f32).round() as usize
}

fn one_pole(hz: f32) -> f32 {
    1.0 - (-TAU * hz / RATE as f32).exp()
}

// Positions are non-negative and inside the input.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn resample(input: &[f32], ratio: f32) -> Buffer {
    if input.is_empty() || ratio <= 0.0 {
        return Buffer::default();
    }
    let n = (input.len() as f32 / ratio).floor() as usize;
    let samples = (0..n)
        .map(|i| {
            let pos = i as f32 * ratio;
            let j = pos as usize;
            let frac = pos - j as f32;
            let a = input[j.min(input.len() - 1)];
            let b = input[(j + 1).min(input.len() - 1)];
            (b - a).mul_add(frac, a)
        })
        .collect();
    Buffer { samples }
}

/// Read a WAV or Ogg Vorbis file, mixed to mono at [`RATE`].
pub fn load(path: &Path) -> Result<Buffer, String> {
    let (rate, samples) = match path.extension().and_then(|e| e.to_str()) {
        Some("ogg") => load_ogg(path)?,
        Some("wav") => load_wav(path)?,
        other => return Err(format!("{}: unknown kind {other:?}", path.display())),
    };
    Ok(resample(&samples, rate as f32 / RATE as f32))
}

fn load_wav(path: &Path) -> Result<(u32, Vec<f32>), String> {
    let mut reader =
        hound::WavReader::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let spec = reader.spec();
    let channels = usize::from(spec.channels.max(1));
    let raw: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .map(Result::unwrap_or_default)
            .collect(),
        hound::SampleFormat::Int => {
            let scale = 2f32.powi(i32::from(spec.bits_per_sample) - 1);
            reader
                .samples::<i32>()
                .map(|s| s.unwrap_or_default() as f32 / scale)
                .collect()
        }
    };
    Ok((spec.sample_rate, to_mono(&raw, channels)))
}

fn load_ogg(path: &Path) -> Result<(u32, Vec<f32>), String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut reader = lewton::inside_ogg::OggStreamReader::new(BufReader::new(file))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let channels = usize::from(reader.ident_hdr.audio_channels.max(1));
    let rate = reader.ident_hdr.audio_sample_rate;
    let mut raw = Vec::new();
    while let Some(packet) = reader
        .read_dec_packet_itl()
        .map_err(|e| format!("{}: {e}", path.display()))?
    {
        raw.extend(packet.into_iter().map(|s| f32::from(s) / 32768.0));
    }
    Ok((rate, to_mono(&raw, channels)))
}

fn to_mono(raw: &[f32], channels: usize) -> Vec<f32> {
    raw.chunks(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

/// A struck bell: a few inharmonic partials, each dying away.
#[must_use]
pub fn bell(freq: f32, decay: f32) -> Buffer {
    let partials = [
        (1.0, 1.0, 1.0),
        (2.0, 0.5, 0.7),
        (2.76, 0.35, 0.5),
        (5.4, 0.15, 0.3),
        (8.9, 0.06, 0.2),
    ];
    let n = secs(decay * 1.2);
    let samples = (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let attack = (t / 0.003).min(1.0);
            partials
                .iter()
                .map(|(mult, amp, life)| {
                    amp * (TAU * freq * mult * t).sin() * (-t / (decay * life)).exp()
                })
                .sum::<f32>()
                * attack
                * 0.4
        })
        .collect();
    Buffer { samples }
}

/// A plucked string (Karplus–Strong), with a fixed noise seed.
#[must_use]
pub fn pluck(freq: f32, decay: f32) -> Buffer {
    // Period in samples, for a small positive frequency.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let period = (RATE as f32 / freq).round().max(2.0) as usize;
    let mut seed: u32 = 0x9E37_79B9;
    let mut line: Vec<f32> = (0..period)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as f32 / u32::MAX as f32).mul_add(2.0, -1.0)
        })
        .collect();
    let n = secs(decay);
    let keep = 0.5 * (-1.0 / (decay * freq)).exp().max(0.9);
    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let j = i % period;
        let next = line[(j + 1) % period];
        let out = line[j];
        line[j] = (out + next) * keep;
        samples.push(out * 0.5);
    }
    Buffer { samples }
}

/// Wind: filtered noise swelling and falling, its colour sweeping from
/// `from_hz` to `to_hz`.
#[must_use]
pub fn wind(seconds: f32, from_hz: f32, to_hz: f32) -> Buffer {
    let n = secs(seconds);
    let mut seed: u32 = 0x2545_F491;
    let mut low = 0.0f32;
    let mut low2 = 0.0f32;
    let samples = (0..n)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let x = (seed as f32 / u32::MAX as f32).mul_add(2.0, -1.0);
            let t = i as f32 / n as f32;
            let a = one_pole((to_hz - from_hz).mul_add(t, from_hz));
            low += a * (x - low);
            low2 += a * (low - low2);
            low2 * (std::f32::consts::PI * t).sin() * 2.5
        })
        .collect();
    Buffer { samples }
}

/// A whistle: a sine gliding from one pitch to another, with a little
/// vibrato and breath.
#[must_use]
pub fn whistle(from_hz: f32, to_hz: f32, seconds: f32) -> Buffer {
    let n = secs(seconds);
    let mut phase = 0.0f32;
    let mut seed: u32 = 0x1234_5679;
    let samples = (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let vib = (TAU * 6.0 * t * seconds).sin() * 0.012;
            let f = (to_hz - from_hz).mul_add(t * t * (3.0 - 2.0 * t), from_hz) * (1.0 + vib);
            phase += TAU * f / RATE as f32;
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let breath = (seed as f32 / u32::MAX as f32 - 0.5) * 0.08;
            let env = (t / 0.08).min(1.0) * ((1.0 - t) / 0.2).min(1.0);
            (phase.sin() + breath) * env * 0.5
        })
        .collect();
    Buffer { samples }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wav_has_a_sound_header() {
        let b = bell(440.0, 0.3);
        let wav = b.wav();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(wav.len(), 44 + b.samples.len() * 2);
    }

    #[test]
    fn pitching_up_an_octave_halves_the_length() {
        let b = Buffer::silence(1.0);
        let up = b.pitched(12.0);
        assert!((up.seconds() - 0.5).abs() < 0.01);
    }

    #[test]
    fn synthesis_is_the_same_every_time() {
        assert_eq!(pluck(220.0, 0.5), pluck(220.0, 0.5));
        assert_eq!(wind(0.5, 200.0, 800.0), wind(0.5, 200.0, 800.0));
    }
}
