//! A word said aloud by a formant synthesizer, for a player without a microphone.
//!
//! The word is said in one breath. One voice source runs through it: the harmonics of a pitch
//! that glides from each syllable's start to its end, shaped by five resonances (the vowel's
//! three formants, which glide from one syllable's targets to the next, and two fixed ones
//! above). The voice drops under a voiceless consonant. Stops are a closure and a burst of noise
//! in the band of their place, fricatives shaped noise, nasals a low hum, glides a vowel that
//! moves into the next, the trill a voice beaten 26 times a second. One rise at the word's
//! start, one fall at its end.

use std::f64::consts::PI;

use crate::filter::Biquad;
use crate::rng::Rng;
use crate::words::{syllable, syllables_of};

/// Samples a second of the sound.
pub const RATE: f64 = 24000.0;

/// Who says the word.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speaker {
    /// Hz.
    pub pitch: f32,
    /// The formants are multiplied by this: below 1 a bigger, deeper body.
    pub scale: f32,
    /// Syllables a second.
    pub speed: f32,
    /// 0 to 1: the melody of the word. Each syllable's pitch contour is read from it.
    pub accent: f32,
    /// The draw of the consonants' noise.
    pub seed: u32,
}

impl Speaker {
    /// The player's voice: an adult's pitch and formants, a calm pace. A Mochi voice lies half
    /// an octave to an octave and a half above it and speaks through a filter bank.
    pub fn player() -> Speaker {
        Speaker { pitch: 190.0, scale: 1.0, speed: 4.6, accent: 0.5, seed: 0 }
    }

    /// The player's voice on another day. Seed 0 is `player()`. Any other seed draws, from
    /// `Rng::new(seed)`: the pitch times `range(0.94, 1.06)`, the speed times
    /// `range(0.92, 1.08)`, the accent `range(0.47, 0.53)`, and the noise from the same seed.
    pub fn varied(seed: u32) -> Speaker {
        let mut out = Speaker::player();
        if seed != 0 {
            let mut rng = Rng::new(seed);
            out.pitch *= rng.range(0.94, 1.06) as f32;
            out.speed *= rng.range(0.92, 1.08) as f32;
            out.accent = rng.range(0.47, 0.53) as f32;
            out.seed = seed;
        }
        out
    }
}

fn formants(vowel: &str) -> [f64; 3] {
    match vowel {
        "a" => [800.0, 1200.0, 2600.0],
        "e" => [480.0, 1900.0, 2600.0],
        "i" => [300.0, 2300.0, 3100.0],
        "o" => [500.0, 880.0, 2500.0],
        _ => [330.0, 760.0, 2350.0],
    }
}

/// The widths (Hz) of the five resonances.
const WIDTHS: [f64; 5] = [80.0, 100.0, 150.0, 220.0, 300.0];
/// The two fixed resonances above the vowel's three (Hz).
const UPPER: [f64; 2] = [3500.0, 4500.0];

/// A consonant's band (Hz): where its noise or burst lies.
fn band(cons: &str) -> Option<(f64, f64)> {
    Some(match cons {
        "b" | "p" => (300.0, 1200.0),
        "d" => (2500.0, 4500.0),
        "t" => (2500.0, 5000.0),
        "g" => (1300.0, 2600.0),
        "k" => (1300.0, 3000.0),
        "s" => (4500.0, 9000.0),
        "sh" => (2000.0, 4200.0),
        "f" => (1200.0, 7000.0),
        "!" => (1500.0, 6000.0),
        _ => return None,
    })
}

/// Where the mouth is during a glide or a nasal: its formants.
fn glide(cons: &str) -> Option<[f64; 3]> {
    Some(match cons {
        "l" => [380.0, 1300.0, 2800.0],
        "w" => [300.0, 650.0, 2200.0],
        "y" => [280.0, 2300.0, 3000.0],
        "m" => [260.0, 1000.0, 2400.0],
        "n" => [260.0, 1500.0, 2500.0],
        _ => return None,
    })
}

const VOICELESS: [&str; 7] = ["p", "t", "k", "s", "sh", "f", "!"];
const BURSTS: [&str; 7] = ["b", "d", "g", "p", "t", "k", "!"];

/// The k-th syllable's pitch at its start and its end (shares of the pitch), its vowel shift and
/// its consonant's length, smooth in the accent.
fn accent(speaker: &Speaker, k: usize) -> [f64; 4] {
    let a = 2.0 * PI * speaker.accent as f64;
    let k = k as f64;
    [
        1.0 + 0.13 * (3.0 * a + 1.9 * k).sin(),
        1.0 + 0.13 * (5.0 * a + 2.7 * k + 1.3).sin(),
        1.0 + 0.05 * (7.0 * a + 1.1 * k + 0.4).sin(),
        1.0 + 0.2 * (2.0 * a + 2.3 * k + 2.1).sin(),
    ]
}

/// Noise in a band: white noise through two band-pass filters at the band's geometric middle,
/// at most 1 in size.
fn noise_band(n: usize, low: f64, high: f64, rng: &mut Rng) -> Vec<f64> {
    let centre = (low * high).sqrt();
    let q = centre / (high - low);
    let mut first = Biquad::band_pass(centre, q, RATE);
    let mut second = Biquad::band_pass(centre, q, RATE);
    for _ in 0..256 {
        second.step(first.step(rng.noise())); // the filters ring in before the sound begins
    }
    let out: Vec<f64> = (0..n).map(|_| second.step(first.step(rng.noise()))).collect();
    let top = out.iter().fold(0.0f64, |a, &v| a.max(v.abs()));
    out.iter().map(|&v| v / (top + 1e-9)).collect()
}

/// A resonance's gain at `hz`: 1 far below its centre, `centre / width` at it, falling above.
fn resonance(hz: f64, centre: f64, width: f64) -> f64 {
    let (c2, f2) = (centre * centre, hz * hz);
    c2 / ((c2 - f2) * (c2 - f2) + width * width * f2).sqrt()
}

/// The voice source at a gliding pitch: its harmonics, each phase integrated from the pitch, the
/// k-th at `1 / k` times the gain of the five resonances at its frequency. The gains are read
/// every 32 samples and held between. A loud vowel and a soft one are brought half way together.
fn source(pitch: &[f64], tracks: &[Vec<f64>; 3], scale: f64) -> Vec<f64> {
    let n = pitch.len();
    let mut phase = Vec::with_capacity(n);
    let mut run = 0.0;
    for &p in pitch {
        run += p;
        phase.push(2.0 * PI * run / RATE);
    }
    let low = pitch.iter().cloned().fold(f64::INFINITY, f64::min);
    let top = (8000.0 / low.max(40.0)).min(48.0) as usize;
    let mut out = vec![0.0; n];
    let mut gains = vec![0.0; top];
    for g in (0..n).step_by(32) {
        let mut power = 0.0;
        for (h, gain) in gains.iter_mut().enumerate() {
            let k = (h + 1) as f64;
            let hz = k * pitch[g];
            let mut v = 1.0 / k;
            for i in 0..5 {
                let centre = if i < 3 { tracks[i][g] } else { UPPER[i - 3] } * scale;
                v *= resonance(hz, centre, WIDTHS[i]);
            }
            *gain = if hz > 0.42 * RATE { 0.0 } else { v };
            power += *gain * *gain;
        }
        let even = 1.0 / (power.sqrt() + 1e-9).sqrt();
        for t in g..(g + 32).min(n) {
            let mut s = 0.0;
            for (h, &gain) in gains.iter().enumerate() {
                s += gain * ((h + 1) as f64 * phase[t]).sin();
            }
            out[t] = s * even;
        }
    }
    out
}

/// A moving average over `seconds` by running sums: targets that jump become glides.
fn smooth(x: &[f64], seconds: f64) -> Vec<f64> {
    let width = ((seconds * RATE) as usize).max(1);
    let half = width / 2;
    let (first, last) = (x[0], x[x.len() - 1]);
    let padded = std::iter::repeat(first).take(half + 1).chain(x.iter().copied()).chain(std::iter::repeat(last).take(width - half));
    let mut sums = Vec::with_capacity(x.len() + width + 1);
    let mut run = 0.0;
    for v in padded {
        run += v;
        sums.push(run);
    }
    (0..x.len()).map(|i| (sums[width + i] - sums[i]) / width as f64).collect()
}

/// A word in letters said by `speaker`: samples at `RATE`, from -1 to 1. Letters are read by
/// `syllables_of`. A text with no syllable gives no samples.
pub fn speak_word(text: &str, speaker: &Speaker) -> Vec<f32> {
    speak_syllables(&syllables_of(text), speaker)
}

/// A word of syllable indices said by `speaker`: samples at `RATE`, from -1 to 1, 0.8 at the
/// loudest.
pub fn speak_syllables(word: &[u8], speaker: &Speaker) -> Vec<f32> {
    if word.is_empty() {
        return Vec::new();
    }
    let mut rng = Rng::new(speaker.seed ^ 0x9E37_79B9);
    let beat = 1.0 / (speaker.speed as f64).max(0.5);
    let voice_pitch = speaker.pitch as f64;
    struct Part {
        cons: &'static str,
        vowel: &'static str,
        acc: [f64; 4],
        nc: usize,
        nv: usize,
    }
    let plan: Vec<Part> = word
        .iter()
        .enumerate()
        .map(|(k, &index)| {
            let (cons, vowel) = syllable(index);
            let acc = accent(speaker, k);
            let nc = if !cons.is_empty() && cons != "rr" { (RATE * beat * 0.2 * acc[3]) as usize } else { (RATE * 0.012) as usize };
            let nv = (RATE * beat * 0.72) as usize;
            Part { cons, vowel, acc, nc, nv }
        })
        .collect();
    let total = plan.iter().map(|p| p.nc + p.nv).sum::<usize>() + (RATE * 0.06) as usize;
    let mut pitch = vec![0.0; total];
    let mut tracks = [vec![0.0; total], vec![0.0; total], vec![0.0; total]];
    let mut level = vec![0.0; total];
    let mut noise = vec![0.0; total];
    let mut at = 0usize;
    for (i, p) in plan.iter().enumerate() {
        let f = formants(p.vowel).map(|v| v * p.acc[2]);
        let (p0, p1) = (voice_pitch * p.acc[0], voice_pitch * p.acc[1]);
        // the consonant: where the mouth is on its way into the vowel
        let target = glide(p.cons).unwrap_or(f);
        let voiced = if VOICELESS.contains(&p.cons) {
            0.12
        } else if ["b", "d", "g"].contains(&p.cons) {
            0.3
        } else if p.cons == "m" || p.cons == "n" {
            0.55
        } else {
            0.85
        };
        for t in at..at + p.nc {
            pitch[t] = p0;
            for r in 0..3 {
                tracks[r][t] = target[r];
            }
            level[t] = voiced;
        }
        if let Some((low, high)) = band(p.cons) {
            // a burst or a hiss, reaching a little back into the vowel before it
            let lead = if i > 0 { (0.25 * p.nc as f64) as usize } else { 0 };
            let span = p.nc + lead;
            let shaped = noise_band(span, low, high, &mut rng);
            let burst = BURSTS.contains(&p.cons);
            let gain = if burst {
                if ["p", "t", "k"].contains(&p.cons) {
                    0.55
                } else if p.cons != "!" {
                    0.35
                } else {
                    0.6
                }
            } else if p.cons != "f" {
                0.35
            } else {
                0.18
            };
            for (s, &v) in shaped.iter().enumerate() {
                let shape = if burst {
                    // the closure, then the burst
                    if s < (0.4 * span as f64) as usize {
                        0.0
                    } else {
                        (-(s as f64 - 0.4 * span as f64).max(0.0) / (0.006 * RATE)).exp()
                    }
                } else {
                    (s as f64 / (0.02 * RATE)).min(1.0) * ((span - s) as f64 / (0.02 * RATE)).min(1.0)
                };
                if at + s >= lead {
                    noise[at + s - lead] += gain * v * shape;
                }
            }
        }
        at += p.nc;
        for s in 0..p.nv {
            let t = at + s;
            pitch[t] = if p.nv > 1 { p0 + (p1 - p0) * s as f64 / (p.nv - 1) as f64 } else { p0 };
            for r in 0..3 {
                tracks[r][t] = f[r];
            }
            level[t] = 1.0;
            if p.cons == "rr" {
                // a trill: the voice beaten
                let wave = (2.0 * PI * 26.0 * s as f64 / RATE).sin();
                level[t] *= 0.55 + 0.45 * if wave > 0.0 { 1.0 } else if wave < 0.0 { -1.0 } else { 0.0 };
            }
        }
        at += p.nv;
    }
    // the tail: the last vowel fading on its own pitch
    let last = at - 1;
    for t in at..total {
        pitch[t] = pitch[last];
        for track in tracks.iter_mut() {
            track[t] = track[last];
        }
    }
    let mut pitch = smooth(&pitch, 0.04);
    for (t, p) in pitch.iter_mut().enumerate() {
        *p *= 1.0 + 0.012 * (2.0 * PI * 5.5 * t as f64 / RATE).sin();
    }
    let tracks = [smooth(&tracks[0], 0.045), smooth(&tracks[1], 0.045), smooth(&tracks[2], 0.045)];
    let level = smooth(&level, 0.018);
    let mut voiced = source(&pitch, &tracks, speaker.scale as f64);
    let mut top = 0.0f64;
    for (v, l) in voiced.iter_mut().zip(&level) {
        *v *= l;
        top = top.max(v.abs());
    }
    // the voice at half scale, the consonants' noise beside it
    let mut out: Vec<f64> = (0..total)
        .map(|t| {
            let edge = (t as f64 / (0.015 * RATE)).min(1.0) * ((total - t) as f64 / (0.07 * RATE)).min(1.0);
            (0.5 * voiced[t] / (top + 1e-9) + noise[t]) * edge
        })
        .collect();
    let top = out.iter().fold(0.0f64, |a, &v| a.max(v.abs()));
    for v in out.iter_mut() {
        *v /= top + 1e-9;
    }
    out.iter().map(|&v| (0.8 * v) as f32).collect()
}
