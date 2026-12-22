//! The log-mel front end of the Cadence library (`cadence.speech.frontend.log_mel`) for 13
//! bands: audio at 16,000 samples a second, frames of 400 samples (25 ms) under a symmetric Hann
//! window, one every 160 samples (10 ms), a 512-point spectrum, 13 triangular filters evenly
//! spaced on the mel scale from 0 Hz to 8 kHz, the natural log of each filter's power plus 1e-6.
//!
//! `log_mel` reads a whole clip as the library does. `Stream` gives the same frames from samples
//! as they arrive.

use std::f64::consts::PI;

use crate::fft::Fft;

/// Samples a second the front end reads.
pub const RATE: f64 = 16000.0;
/// Samples of a frame: 25 ms.
pub const FRAME: usize = 400;
/// Samples between frames: 10 ms.
pub const HOP: usize = 160;
/// Points of a frame's spectrum.
pub const FFT: usize = 512;
/// Bins of the spectrum of a real frame.
pub const BINS: usize = FFT / 2 + 1;
/// Mel bands of a frame.
pub const BANDS: usize = 13;
/// The power added before the log.
pub const LOG_FLOOR: f64 = 1e-6;
/// A sample at or below this size is digital silence (80 dB under full scale).
pub const SILENT: f64 = 1e-4;
/// Samples at a frame's edge that are looked at for digital silence: 2.5 ms, where the window
/// weighs a sample at less than a tenth.
pub const EDGE: usize = 40;

/// One frame: the log power of each band.
pub type Frame = [f64; BANDS];

/// Hz to mel: `2595 log10(1 + hz / 700)`.
pub fn mel(hz: f64) -> f64 {
    2595.0 * (1.0 + hz / 700.0).log10()
}

/// The band edges in Hz: `BANDS + 2` points evenly spaced on the mel scale from 0 Hz to half the
/// rate (`np.linspace` on mels, then back to Hz). Band `b` rises from `edges[b]` to its centre
/// `edges[b + 1]` and falls to `edges[b + 2]`.
pub fn edges() -> [f64; BANDS + 2] {
    let (start, stop) = (mel(0.0), mel(RATE / 2.0));
    let step = (stop - start) / (BANDS as f64 + 1.0);
    let mut out = [0.0; BANDS + 2];
    for (i, e) in out.iter_mut().enumerate() {
        let m = if i == BANDS + 1 { stop } else { i as f64 * step + start };
        *e = 700.0 * (10f64.powf(m / 2595.0) - 1.0);
    }
    out
}

/// The weight of band `b` at `hz`, with the band edges multiplied by `scale`: a triangle that is
/// 1 at the band's centre and 0 at its neighbours' centres.
pub fn triangle(edges: &[f64; BANDS + 2], b: usize, scale: f64, hz: f64) -> f64 {
    let (low, mid, high) = (edges[b] * scale, edges[b + 1] * scale, edges[b + 2] * scale);
    let rise = (hz - low) / (mid - low).max(1e-9);
    let fall = (high - hz) / (high - mid).max(1e-9);
    rise.min(fall).max(0.0)
}

struct Band {
    start: usize,
    weights: Vec<f64>,
}

/// The front end's tools: the window, the filters and the transform.
pub struct Frontend {
    window: Vec<f64>,
    bank: Vec<Band>,
    fft: Fft,
    re: Vec<f64>,
    im: Vec<f64>,
    power: Vec<f64>,
}

impl Default for Frontend {
    fn default() -> Self {
        Frontend::new()
    }
}

impl Frontend {
    /// The library's front end.
    pub fn new() -> Frontend {
        Frontend::scaled(1.0)
    }

    /// A front end whose band edges are multiplied by `scale` (1 is the library's). The voice
    /// measures its own sound with the bank it speaks through.
    pub fn scaled(scale: f64) -> Frontend {
        let window = (0..FRAME).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / (FRAME as f64 - 1.0)).cos()).collect();
        let e = edges();
        let mut bank = Vec::with_capacity(BANDS);
        for b in 0..BANDS {
            let row: Vec<f64> = (0..BINS).map(|j| triangle(&e, b, scale, j as f64 * RATE / FFT as f64)).collect();
            let start = row.iter().position(|&w| w > 0.0).unwrap_or(BINS);
            let end = row.iter().rposition(|&w| w > 0.0).map_or(start, |j| j + 1);
            bank.push(Band { start, weights: row[start..end].to_vec() });
        }
        Frontend { window, bank, fft: Fft::new(FFT), re: vec![0.0; FFT], im: vec![0.0; FFT], power: vec![0.0; BINS] }
    }

    /// The sum of band `b`'s weights over the bins.
    pub fn area(&self, b: usize) -> f64 {
        self.bank[b].weights.iter().sum()
    }

    fn bands(&mut self) -> Frame {
        self.fft.forward(&mut self.re, &mut self.im);
        for j in 0..BINS {
            self.power[j] = self.re[j] * self.re[j] + self.im[j] * self.im[j];
        }
        let mut out = [0.0; BANDS];
        for (o, band) in out.iter_mut().zip(&self.bank) {
            let mut e = 0.0;
            for (w, p) in band.weights.iter().zip(&self.power[band.start..]) {
                e += w * p;
            }
            *o = (e + LOG_FLOOR).ln();
        }
        out
    }

    /// One frame's log-mel values from `FRAME` samples.
    pub fn frame(&mut self, samples: &[f64]) -> Frame {
        debug_assert_eq!(samples.len(), FRAME);
        for i in 0..FRAME {
            self.re[i] = samples[i] * self.window[i];
        }
        self.re[FRAME..].fill(0.0);
        self.im.fill(0.0);
        self.bands()
    }

    /// One frame from a ring of `FRAME` samples whose oldest sample is at `pos`.
    fn frame_ring(&mut self, ring: &[f64], pos: usize) -> Frame {
        for i in 0..FRAME {
            self.re[i] = ring[(pos + i) % FRAME] * self.window[i];
        }
        self.re[FRAME..].fill(0.0);
        self.im.fill(0.0);
        self.bands()
    }
}

/// True for a frame of `FRAME` samples that reaches into digital silence: its first or its last
/// `EDGE` samples hold nothing above `SILENT`. The ear counts such a frame as digital silence, so
/// a clip between zeros is cut where its own sound begins and ends.
pub fn reaches_silence(samples: &[f64]) -> bool {
    let silent = |part: &[f64]| part.iter().all(|v| v.abs() <= SILENT);
    silent(&samples[..EDGE.min(samples.len())]) || silent(&samples[samples.len().saturating_sub(EDGE)..])
}

/// `log_mel` of a whole clip at 16 kHz: one frame every `HOP` samples, the first at sample 0. A
/// clip shorter than a frame is padded with zeros to one frame.
pub fn log_mel(audio: &[f64]) -> Vec<Frame> {
    log_mel_with(&mut Frontend::new(), audio)
}

/// `log_mel` with a given front end.
pub fn log_mel_with(front: &mut Frontend, audio: &[f64]) -> Vec<Frame> {
    if audio.len() < FRAME {
        let mut padded = audio.to_vec();
        padded.resize(FRAME, 0.0);
        return vec![front.frame(&padded)];
    }
    let count = 1 + (audio.len() - FRAME) / HOP;
    (0..count).map(|f| front.frame(&audio[f * HOP..f * HOP + FRAME])).collect()
}

/// The front end as a stream: samples in, a frame out every `HOP` samples once `FRAME` are in.
/// Frames start where `log_mel`'s do, at samples 0, 160, 320, ... of the stream.
pub struct Stream {
    front: Frontend,
    ring: Vec<f64>,
    pos: usize,
    count: u64,
}

impl Default for Stream {
    fn default() -> Self {
        Stream::new()
    }
}

impl Stream {
    pub fn new() -> Stream {
        Stream { front: Frontend::new(), ring: vec![0.0; FRAME], pos: 0, count: 0 }
    }

    /// One more sample. Returns a frame when one is complete.
    pub fn push(&mut self, sample: f64) -> Option<Frame> {
        self.ring[self.pos] = sample;
        self.pos = (self.pos + 1) % FRAME;
        self.count += 1;
        if self.count >= FRAME as u64 && (self.count - FRAME as u64) % HOP as u64 == 0 {
            Some(self.front.frame_ring(&self.ring, self.pos))
        } else {
            None
        }
    }

    /// `reaches_silence` for the frame that `push` gave last.
    pub fn reaches_silence(&self) -> bool {
        let silent = |from: usize| (from..from + EDGE).all(|i| self.ring[(self.pos + i) % FRAME].abs() <= SILENT);
        silent(0) || silent(FRAME - EDGE)
    }
}
