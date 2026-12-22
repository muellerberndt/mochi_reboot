//! Mochi's voice: a channel vocoder driven by an ear code.
//!
//! An ear code is 16 frames of 13 band levels with the mean taken out and the scale set to unit
//! length. `say` reads it as a pattern of band levels over time: its largest value becomes the
//! loudest level, its smallest `Tuning::dynamic` nats below it, and the 16 frames are stretched
//! over the sound by straight lines. A source in Mochi's voice (a glottal pulse train at the
//! voice's pitch, and noise) runs through 13 band-pass filters on the ear's mel band edges, each
//! multiplied by `Voice::formant`, and each band is set to its level frame by frame.
//!
//! A band between two harmonics of a high voice, or below its pitch, holds little of the pulse
//! train. There the band is filled with noise. The share is read from where the harmonics lie
//! in the band.
//!
//! The levels are set in a loop: the sound is rendered, measured by the ear's own front end on
//! the voice's band edges, and each band's gain is moved toward its level, `Tuning::rounds`
//! times. With `formant` 1 the ear hears the levels it gave. With another value it hears them
//! moved along the frequency axis, as a smaller or a larger mouth would move them.

use std::f64::consts::PI;

use crate::ear::{hear_with, Utterance, FRAMES, WIDTH};
use crate::filter::Biquad;
use crate::mel::{self, log_mel_with, Frame, Frontend, BANDS, FRAME, HOP};
use crate::resample::resample;
use crate::rng::Rng;

/// Samples a second of the sound.
pub const RATE: usize = 24000;
/// Seconds of a word at speed 1.
pub const SECONDS: f64 = 0.70;
/// Hz above which the ear's front end reads a band's level poorly: a band centred higher keeps
/// the gain it was given.
const EAR_TOP: f64 = 7000.0;

/// How the vocoder turns a code into levels and fills its bands. `say` uses `Tuning::default()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    /// Nats between the code's smallest and largest value as band levels. 6.5 nats are 28 dB.
    pub dynamic: f64,
    /// How readily a band with few harmonics is given to noise: the pulse train's share of a
    /// band is `fill / (fill + noise_fill)`, where `fill` is 1 for one harmonic at the band's
    /// centre.
    pub noise_fill: f64,
    /// The width of a band's filter against the distance between its neighbours' crossings.
    pub width: f64,
    /// Times the sound is measured and its gains corrected.
    pub rounds: usize,
    /// The share of a measured error that a round corrects.
    pub step: f64,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning { dynamic: 6.5, noise_fill: 0.05, width: 1.0, rounds: 3, step: 0.7 }
    }
}

/// At `Voice::thin` 1: the nats a band is lowered for each octave its centre lies more than half
/// an octave below the voice's pitch, and the most nats a band is lowered (2 nats are 9 dB).
pub const THIN: f64 = 2.0;

/// What makes one Mochi's voice its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    /// Base pitch, Hz: 280 to 520.
    pub pitch: f32,
    /// Pitch range, semitones the pitch moves over a word: 1.5 to 6.
    pub range: f32,
    /// Breathiness, the share of noise in a band that holds harmonics: 0.05 to 0.35.
    pub breath: f32,
    /// Vibrato rate, Hz: 5 to 9.
    pub vibrato_rate: f32,
    /// Vibrato depth, semitones: 0.1 to 0.6.
    pub vibrato_depth: f32,
    /// Formant shift, the factor on the band edges: 0.9 to 1.25.
    pub formant: f32,
    /// Speed: a word lasts `SECONDS / speed`: 0.8 to 1.3.
    pub speed: f32,
    /// Thinness: 0 to 1. A band below the voice's pitch holds no harmonic and sounds as noise.
    /// At 0 such a band sounds at the code's level. At 1 a band more than half an octave below
    /// the pitch is lowered by `THIN` nats an octave, `THIN` nats at most: less low noise, and a
    /// round trip further from the code. A seed draws no thinness: `from_seed` and
    /// `from_params` give 0, and a caller sets the field.
    pub thin: f32,
}

/// The lowest and highest value of each of the seven parameters a seed draws, in the order of
/// `Voice::params`.
pub const LIMITS: [(f32, f32); Voice::PARAMS] =
    [(280.0, 520.0), (1.5, 6.0), (0.05, 0.35), (5.0, 9.0), (0.1, 0.6), (0.9, 1.25), (0.8, 1.3)];

impl Voice {
    /// The number of parameters a seed draws.
    pub const PARAMS: usize = 7;

    /// A voice from a seed. Seven draws from `Rng::new(seed)` (mulberry32), each `u = unit()`,
    /// in this order: pitch `280 * (520 / 280)^u`, range `1.5 + 4.5 u`, breath `0.05 + 0.3 u`,
    /// vibrato rate `5 + 4 u`, vibrato depth `0.1 + 0.5 u`, formant `0.9 + 0.35 u`, speed
    /// `0.8 + 0.5 u`. The thinness is 0.
    pub fn from_seed(seed: u32) -> Voice {
        let mut rng = Rng::new(seed);
        let mut p = [0.0f32; Voice::PARAMS];
        for (i, (low, high)) in LIMITS.iter().enumerate() {
            let u = rng.unit();
            p[i] = if i == 0 { (*low as f64 * (*high as f64 / *low as f64).powf(u)) as f32 } else { (*low as f64 + (*high - *low) as f64 * u) as f32 };
        }
        Voice::from_params(&p)
    }

    /// The seven parameters in order: pitch, range, breath, vibrato rate, vibrato depth, formant,
    /// speed.
    pub fn params(&self) -> [f32; Voice::PARAMS] {
        [self.pitch, self.range, self.breath, self.vibrato_rate, self.vibrato_depth, self.formant, self.speed]
    }

    /// The voice with each parameter held inside its limits and the thinness from 0 to 1.
    fn held(&self) -> Voice {
        let thin = if self.thin.is_finite() { self.thin.max(0.0).min(1.0) } else { 0.0 };
        Voice { thin, ..Voice::from_params(&self.params()) }
    }

    /// A voice from its seven parameters in that order, each held inside its limits, at
    /// thinness 0.
    pub fn from_params(p: &[f32; Voice::PARAMS]) -> Voice {
        let at = |i: usize| if p[i].is_finite() { p[i].max(LIMITS[i].0).min(LIMITS[i].1) } else { LIMITS[i].0 };
        Voice { pitch: at(0), range: at(1), breath: at(2), vibrato_rate: at(3), vibrato_depth: at(4), formant: at(5), speed: at(6), thin: 0.0 }
    }
}

/// The band centres of a voice, and the nats each band is lowered below the code's level.
fn bands_of(voice: &Voice) -> ([f64; BANDS], [f64; BANDS]) {
    let edges = mel::edges();
    let centre: [f64; BANDS] = std::array::from_fn(|b| edges[b + 1] * voice.formant as f64);
    let most = THIN * voice.thin as f64;
    let thin = centre.map(|c| (most * ((voice.pitch as f64 / c).log2() - 0.5)).max(0.0).min(most));
    (centre, thin)
}

/// A voice's sound heard by that voice's own ear: through the ear's front end on the voice's
/// band edges, with the bands its thinness lowered raised again. The brain of a Mochi that hears
/// its own word this way gets the code it said, whatever its formant shift. `ear::hear` is the
/// ear every other sound is heard with.
pub fn hear_own(pcm: &[f32], sample_rate: f64, voice: &Voice) -> Option<Utterance> {
    let voice = voice.held();
    let (_, thin) = bands_of(&voice);
    hear_with(pcm, sample_rate, &mut Frontend::scaled(voice.formant as f64), &thin)
}

/// The 10 ms frames of a word at `speed`.
fn frames_of(speed: f64) -> usize {
    ((SECONDS / speed * 100.0).round() as usize).clamp(30, 120)
}

/// The code's value at frame `f` of `count` and band `b`: the 16 frames stretched over the
/// sound by straight lines.
fn stretched(code: &[f32], f: usize, count: usize, b: usize) -> f64 {
    let at = f as f64 * (FRAMES - 1) as f64 / (count - 1) as f64;
    let low = (at.floor() as usize).min(FRAMES - 1);
    let high = (low + 1).min(FRAMES - 1);
    let w = at - low as f64;
    code[low * BANDS + b] as f64 * (1.0 - w) + code[high * BANDS + b] as f64 * w
}

/// The rise and fall of the pitch over a word: `u` from 0 to 1, the value within about half a
/// range above and below zero.
fn arc(u: f64) -> f64 {
    ((PI * u.powf(0.7)).sin() * 0.5 - 0.35 * u) / 0.75
}

/// One ear code said in a voice: samples at `RATE`, from -1 to 1, `SECONDS / speed` long (0.55
/// to 0.9 s). The same code and voice give the same samples. A code that is not 208 finite
/// values, or one of a single level, gives no samples.
pub fn say(code: &[f32], voice: &Voice) -> Vec<f32> {
    render(code, voice, &Tuning::default()).samples
}

/// What `render` gives beside the sound.
#[derive(Clone, Debug, Default)]
pub struct Rendering {
    /// The samples `say` returns.
    pub samples: Vec<f32>,
    /// The cosine between the code and what the voice's own ear (`hear_own`) reads in the
    /// sound.
    pub agreement: f64,
    /// The share of the sound's energy that comes from the pulse train. The rest is noise.
    pub voiced: f64,
}

/// `say` with a given tuning, and its measurements.
pub fn render(code: &[f32], voice: &Voice, tuning: &Tuning) -> Rendering {
    if code.len() != WIDTH || code.iter().any(|v| !v.is_finite()) {
        return Rendering::default();
    }
    let low = code.iter().fold(f32::INFINITY, |a, &v| a.min(v)) as f64;
    let high = code.iter().fold(f32::NEG_INFINITY, |a, &v| a.max(v)) as f64;
    if high - low < 1e-6 {
        return Rendering::default();
    }
    let voice = voice.held();
    let shift = voice.formant as f64;
    let count = frames_of(voice.speed as f64);
    let n16 = FRAME + HOP * (count - 1);
    let n = n16 * 3 / 2;
    let rate = RATE as f64;
    let centre_of = |f: usize| 240 * f + 300; // a frame's middle sample at 24 kHz

    // the levels to reach: 0 at the code's largest value, `dynamic` nats lower at its smallest,
    // and a band below the voice's pitch lowered by the voice's thinness
    let edges = mel::edges();
    let (centre, thin) = bands_of(&voice);
    let target: Vec<Frame> = (0..count)
        .map(|f| {
            let mut row = [0.0; BANDS];
            for (b, v) in row.iter_mut().enumerate() {
                *v = (stretched(code, f, count, b) - high) / (high - low) * tuning.dynamic - thin[b];
            }
            row
        })
        .collect();

    // the pitch: an arc over the word, a little higher where the word is loud, and vibrato that
    // sets in after the first 120 ms
    let loud: Vec<f64> = target.iter().map(|row| row.iter().sum::<f64>() / BANDS as f64).collect();
    let mean = loud.iter().sum::<f64>() / count as f64;
    let spread = loud.iter().fold(1e-9f64, |a, &v| a.max((v - mean).abs()));
    let stress = |t: usize| {
        let p = ((t as f64 - 300.0) / 240.0).max(0.0).min((count - 1) as f64);
        let (f, w) = (p.floor() as usize, p - p.floor());
        ((loud[f] * (1.0 - w) + loud[(f + 1).min(count - 1)] * w) - mean) / spread
    };
    let mut pitch = vec![0.0f64; n];
    for (t, p) in pitch.iter_mut().enumerate() {
        let seconds = t as f64 / rate;
        let u = t as f64 / (n - 1) as f64;
        let vibrato = voice.vibrato_depth as f64 * (seconds / 0.12).min(1.0) * (2.0 * PI * voice.vibrato_rate as f64 * seconds).sin();
        let semitones = voice.range as f64 * (arc(u) + 0.2 * stress(t)) + vibrato;
        *p = voice.pitch as f64 * 2f64.powf(semitones / 12.0);
    }

    // the sources: a pulse train (harmonics of the pitch, the k-th at 1 / k) and white noise
    let top = pitch.iter().cloned().fold(0.0f64, f64::max);
    let harmonics = ((0.42 * rate / top) as usize).max(1);
    let mut seed = 0x811C_9DC5u32; // the noise's draw is read from the code and the voice
    for v in code.iter().chain(voice.params().iter()) {
        seed = (seed ^ v.to_bits()).wrapping_mul(0x0100_0193);
    }
    let mut rng = Rng::new(seed);
    let mut pulses = vec![0.0f64; n];
    let mut noise = vec![0.0f64; n];
    let mut phase = 0.0f64;
    for t in 0..n {
        phase += 2.0 * PI * pitch[t] / rate;
        if phase > 2.0 * PI {
            phase -= 2.0 * PI;
        }
        // sin(k phase) for k = 1, 2, ... by the recurrence sin(k x) = 2 cos(x) sin((k - 1) x) - sin((k - 2) x)
        let (first, twice) = (phase.sin(), 2.0 * phase.cos());
        let (mut before, mut this, mut s) = (0.0, first, 0.0);
        for k in 1..=harmonics {
            s += this / k as f64;
            let next = twice * this - before;
            before = this;
            this = next;
        }
        pulses[t] = s;
        noise[t] = rng.noise();
    }

    // the filter bank on the voice's band edges: two band-pass filters in a row for each band,
    // every other band turned over so that neighbours add where they cross
    let mut voiced = vec![vec![0.0f32; n]; BANDS];
    let mut hissed = vec![vec![0.0f32; n]; BANDS];
    for b in 0..BANDS {
        let below = if b == 0 { 0.5 * centre[0] } else { 0.5 * (centre[b - 1] + centre[b]) };
        let above = if b == BANDS - 1 { 0.5 * (centre[b] + edges[BANDS + 1] * shift) } else { 0.5 * (centre[b] + centre[b + 1]) };
        let q = centre[b] / (tuning.width * (above - below));
        let sign = if b % 2 == 0 { 1.0 } else { -1.0 };
        for (source, out) in [(&pulses, &mut voiced[b]), (&noise, &mut hissed[b])] {
            let mut first = Biquad::band_pass(centre[b], q, rate);
            let mut second = Biquad::band_pass(centre[b], q, rate);
            for (o, &x) in out.iter_mut().zip(source.iter()) {
                *o = (sign * second.step(first.step(x))) as f32;
            }
        }
    }

    // each band's two signals at unit power frame by frame, and the share of each
    let window: Vec<f64> = (0..600).map(|i| 0.5 - 0.5 * (2.0 * PI * i as f64 / 599.0).cos()).collect();
    let weight: f64 = window.iter().sum();
    let power = |x: &[f32], f: usize| {
        let at = 240 * f;
        x[at..at + 600].iter().zip(&window).map(|(&v, w)| w * v as f64 * v as f64).sum::<f64>() / weight
    };
    let mut gain_voiced = vec![[0.0f64; BANDS]; count];
    let mut gain_hissed = vec![[0.0f64; BANDS]; count];
    for f in 0..count {
        let f0 = pitch[centre_of(f).min(n - 1)];
        for b in 0..BANDS {
            // how well the harmonics fill the band: 1 for one harmonic at its centre
            let mut fill = 0.0;
            for k in 1..=harmonics {
                let hz = k as f64 * f0;
                let w = mel::triangle(&edges, b, shift, hz);
                fill += w * w * (centre[b] / hz) * (centre[b] / hz);
            }
            let breath = (voice.breath as f64 * (0.5 + centre[b] / 4000.0)).min(0.95);
            let share = (1.0 - breath) * fill / (fill + tuning.noise_fill);
            let reference = 0.5 * (f0 / centre[b]).min(1.0).powi(2); // one harmonic at the centre
            gain_voiced[f][b] = (share / (power(&voiced[b], f) + 0.02 * reference)).sqrt();
            gain_hissed[f][b] = ((1.0 - share) / (power(&hissed[b], f) + 1e-9)).sqrt();
        }
    }

    // where each sample lies between the frames' middles
    let place: Vec<(usize, usize, f64)> = (0..n)
        .map(|t| {
            let p = ((t as f64 - 300.0) / 240.0).max(0.0).min((count - 1) as f64);
            let f = p as usize;
            (f, (f + 1).min(count - 1), p - f as f64)
        })
        .collect();

    // the sound for given corrections of the levels, and the pulse train's share of its energy
    let mix = |correction: &[Frame]| -> (Vec<f32>, f64) {
        let mut buzz = vec![0.0f64; n];
        let mut hiss = vec![0.0f64; n];
        let mut a = vec![0.0f64; count];
        let mut c = vec![0.0f64; count];
        for b in 0..BANDS {
            for f in 0..count {
                let g = (0.5 * (target[f][b] + correction[f][b])).exp();
                a[f] = g * gain_voiced[f][b];
                c[f] = g * gain_hissed[f][b];
            }
            for t in 0..n {
                let (f, g, w) = place[t];
                buzz[t] += (a[f] + w * (a[g] - a[f])) * voiced[b][t] as f64;
                hiss[t] += (c[f] + w * (c[g] - c[f])) * hissed[b][t] as f64;
            }
        }
        // the fade in over 10 ms and out over 25 ms
        let (mut tonal, mut noisy) = (0.0, 0.0);
        let out = (0..n)
            .map(|t| {
                let rise = (t as f64 / 240.0).min(1.0);
                let fall = ((n - 1 - t) as f64 / 600.0).min(1.0);
                let edge = (0.5 - 0.5 * (PI * rise).cos()) * (0.5 - 0.5 * (PI * fall).cos());
                tonal += edge * edge * buzz[t] * buzz[t];
                noisy += edge * edge * hiss[t] * hiss[t];
                (edge * (buzz[t] + hiss[t])) as f32
            })
            .collect();
        (out, tonal / (tonal + noisy).max(1e-30))
    };

    // render, measure with the voice's own bank, correct
    let mut front = Frontend::scaled(shift);
    let heard: Vec<bool> = (0..BANDS).map(|b| front.area(b) > 0.5 && centre[b] < EAR_TOP).collect();
    let mut correction = vec![[0.0f64; BANDS]; count];
    let (mut out, mut tonal) = mix(&correction);
    let mut measured = log_mel_with(&mut front, &resample(&out, rate, mel::RATE));
    for _ in 0..tuning.rounds {
        let (mut offset, mut cells) = (0.0, 0.0);
        for f in 0..count {
            for b in (0..BANDS).filter(|&b| heard[b]) {
                offset += measured[f][b] - target[f][b];
                cells += 1.0;
            }
        }
        offset /= f64::max(cells, 1.0);
        for f in 0..count {
            for b in (0..BANDS).filter(|&b| heard[b]) {
                let error = target[f][b] + offset - measured[f][b];
                correction[f][b] = (correction[f][b] + tuning.step * error).clamp(-12.0, 4.0);
            }
        }
        (out, tonal) = mix(&correction);
        measured = log_mel_with(&mut front, &resample(&out, rate, mel::RATE));
    }
    for frame in measured.iter_mut() {
        for (v, t) in frame.iter_mut().zip(&thin) {
            *v += t;
        }
    }
    let own = crate::ear::code(&measured);
    let agreement = own.iter().zip(code).map(|(a, &b)| a * b as f64).sum::<f64>()
        / code.iter().map(|&v| v as f64 * v as f64).sum::<f64>().sqrt().max(1e-12);

    let peak = out.iter().fold(0.0f32, |a, &v| a.max(v.abs()));
    if peak > 0.0 {
        for v in out.iter_mut() {
            *v *= 0.7 / peak;
        }
    }
    Rendering { samples: out, agreement, voiced: tonal }
}
