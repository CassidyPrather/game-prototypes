//! What the synthesised sounds here share: samples in, a WAV out, and an
//! offline mixer to prove that a pile of them does not clip.
//!
//! The menu and most of the prototypes compute their sounds at startup. Each
//! has its own voices, in its own `synth` or `sfx`; this is only the rendering
//! loop, the file header and the sum.

/// Sample rate of every buffer.
///
/// quad-snd's native mixer runs at 44.1 kHz and nearest-neighbour resamples
/// anything else on load; matching it means that never happens.
pub const SAMPLE_RATE: u32 = 44_100;

/// Fade applied to the head and tail of every buffer, in seconds. A buffer
/// that starts or stops at a nonzero sample clicks.
const FADE: f32 = 0.004;

/// Render `secs` of mono audio, then fade both ends so it starts and stops
/// silently.
///
/// The envelope and the header are guarded by Leitmotif's synth tests, which
/// run every one of its voices through both.
#[must_use]
pub fn render(secs: f32, mut voice: impl FnMut(f32) -> f32) -> Vec<f32> {
    let mut buffer: Vec<f32> = (0..sample_count(secs))
        .map(|i| voice(i as f32 / SAMPLE_RATE as f32))
        .collect();
    let fade = sample_count(FADE);
    let len = buffer.len();
    for i in 0..fade.min(len / 2) {
        let gain = i as f32 / fade as f32;
        buffer[i] *= gain;
        buffer[len - 1 - i] *= gain;
    }
    buffer
}

/// Seconds to a whole number of samples.
// Every duration fed to this is a positive literal.
#[allow(clippy::cast_sign_loss)]
fn sample_count(secs: f32) -> usize {
    (secs * SAMPLE_RATE as f32) as usize
}

/// Pull the samples back out of a WAV from this crate, the way a decoder
/// would.
///
/// 16-bit little-endian PCM after the 44-byte header, scaled to `-1..=1`.
/// The offline mixer renders through this so what it measures is what the
/// backend plays.
#[must_use]
pub fn decode(wav: &[u8]) -> Vec<f32> {
    wav.get(44..)
        .unwrap_or_default()
        .chunks_exact(2)
        .map(|pair| f32::from(i16::from_le_bytes([pair[0], pair[1]])) / f32::from(i16::MAX))
        .collect()
}

/// Wrap mono `f32` samples as a 16-bit PCM WAV.
///
/// Hand-rolled because the format's uncompressed case is a 44-byte header and
/// pulling a crate in for it would be sillier than writing it out.
#[must_use]
pub fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = samples.len() * 2;
    let mut out = Vec::with_capacity(44 + data_len);

    // RIFF header: the size counts everything after this field, so the 44-byte
    // header minus the 8 bytes of "RIFF" and the size itself, plus the samples.
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");

    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16_u32.to_le_bytes()); // rest of this chunk
    out.extend_from_slice(&1_u16.to_le_bytes()); // uncompressed PCM
    out.extend_from_slice(&1_u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // bytes per second
    out.extend_from_slice(&2_u16.to_le_bytes()); // bytes per frame
    out.extend_from_slice(&16_u16.to_le_bytes()); // bits per sample

    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for sample in samples {
        // Clamp rather than let the cast wrap: a voice that overshoots should
        // sound squashed, not inverted.
        let scaled = sample.clamp(-1.0, 1.0) * f32::from(i16::MAX);
        out.extend_from_slice(&(scaled as i16).to_le_bytes());
    }

    out
}

/// An offline copy of what the backend does: sum scaled voices at the times
/// they start. Sample rate is [`SAMPLE_RATE`].
#[derive(Clone, Debug, Default)]
pub struct Mixer {
    out: Vec<f32>,
}

impl Mixer {
    /// An empty mix.
    #[must_use]
    pub const fn new() -> Self {
        Self { out: Vec::new() }
    }

    /// Start `samples` at `at` seconds, scaled by `gain`.
    pub fn play(&mut self, at: f32, samples: &[f32], gain: f32) {
        // Start times are non-negative by construction.
        #[allow(clippy::cast_sign_loss)]
        let start = (at.max(0.0) * SAMPLE_RATE as f32).round() as usize;
        let end = start + samples.len();
        if self.out.len() < end {
            self.out.resize(end, 0.0);
        }
        for (slot, sample) in self.out[start..end].iter_mut().zip(samples) {
            *slot = sample.mul_add(gain, *slot);
        }
    }

    /// The mix so far.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.out
    }

    /// Loudest absolute sample, `0` for silence. Over `1` clips.
    #[must_use]
    pub fn peak(&self) -> f32 {
        self.out.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()))
    }
}

/// A peak as decibels below full scale, for reports.
#[must_use]
pub fn dbfs(peak: f32) -> f32 {
    20.0 * peak.max(1e-9).log10()
}
