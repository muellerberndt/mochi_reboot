//! Sound from one sample rate to another: a Kaiser-windowed sinc of 24 zero crossings a side,
//! its cutoff at 0.475 of the lower rate. The ear reads 16 kHz, a microphone gives 44.1 or
//! 48 kHz, the voice speaks at 24 kHz.
//!
//! Output sample `j` lies at input time `j * from / to`. Where the two rates stand in a ratio of
//! small whole numbers (48 to 16, 44.1 to 16, 24 to 16) the output times fall on a few positions
//! between input samples, and the filter is laid out once for each of them.

use std::f64::consts::PI;

const ZEROS: f64 = 24.0; // zero crossings of the sinc on each side
const BETA: f64 = 8.6; // the Kaiser window's shape: side lobes about 90 dB down
const OVER: usize = 256; // kernel table points per input sample
const PHASES: usize = 640; // the most positions between input samples a filter is laid out for

fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > 1e-16 * sum {
        term *= (x / (2.0 * k)) * (x / (2.0 * k));
        sum += term;
        k += 1.0;
    }
    sum
}

struct Kernel {
    step: f64,
    half: usize,
    /// The kernel on one side, every `1 / OVER` input sample from 0 to `half`.
    table: Vec<f64>,
    /// `from / to` as `up / down` in whole numbers, and for each of the `down` positions between
    /// input samples the `2 half + 1` filter weights, summing to 1. Empty when the ratio has no
    /// small whole numbers.
    ratio: (u64, u64),
    phases: Vec<Vec<f64>>,
}

impl Kernel {
    fn new(from: f64, to: f64) -> Kernel {
        let cutoff = 0.475 * (to / from).min(1.0); // cycles per input sample
        let half = (ZEROS / (2.0 * cutoff)).ceil() as usize;
        let norm = bessel_i0(BETA);
        let table = (0..=half * OVER + 1)
            .map(|i| {
                let t = i as f64 / OVER as f64;
                let u = t / half as f64;
                if u >= 1.0 {
                    return 0.0;
                }
                let x = 2.0 * cutoff * t;
                let sinc = if x == 0.0 { 1.0 } else { (PI * x).sin() / (PI * x) };
                2.0 * cutoff * sinc * bessel_i0(BETA * (1.0 - u * u).sqrt()) / norm
            })
            .collect();
        let step = from / to;
        let mut kernel = Kernel { step, half, table, ratio: (0, 0), phases: Vec::new() };
        for down in 1..=PHASES as u64 {
            let up = step * down as f64;
            if (up - up.round()).abs() < 1e-9 {
                kernel.ratio = (up.round() as u64, down);
                kernel.phases = (0..down)
                    .map(|p| {
                        let frac = p as f64 / down as f64;
                        let taps: Vec<f64> = (0..=2 * half).map(|i| kernel.at(frac - (i as f64 - half as f64))).collect();
                        let sum: f64 = taps.iter().sum();
                        taps.iter().map(|h| h / sum).collect()
                    })
                    .collect();
                break;
            }
        }
        kernel
    }

    #[inline]
    fn at(&self, distance: f64) -> f64 {
        let x = distance.abs() * OVER as f64;
        let i = x as usize;
        if i + 1 >= self.table.len() {
            return 0.0;
        }
        let frac = x - i as f64;
        self.table[i] + frac * (self.table[i + 1] - self.table[i])
    }

    /// Output sample `j` from the input `sample(k)` (zero outside the sound).
    #[inline]
    fn output(&self, j: u64, sample: impl Fn(i64) -> f64) -> f64 {
        let half = self.half as i64;
        if !self.phases.is_empty() {
            let (up, down) = self.ratio;
            let base = (j * up / down) as i64;
            let taps = &self.phases[(j * up % down) as usize];
            let mut sum = 0.0;
            for (i, h) in taps.iter().enumerate() {
                sum += h * sample(base + i as i64 - half);
            }
            return sum;
        }
        let t = j as f64 * self.step;
        let (first, last) = ((t - half as f64).ceil() as i64, (t + half as f64).floor() as i64);
        let (mut sum, mut weight) = (0.0, 0.0);
        for k in first..=last {
            let h = self.at(t - k as f64);
            weight += h;
            sum += h * sample(k);
        }
        sum / weight
    }
}

/// A whole clip from `from` to `to` samples a second: one output sample for every output time
/// inside the clip. Samples outside the clip read as zero.
pub fn resample(x: &[f32], from: f64, to: f64) -> Vec<f64> {
    if x.is_empty() {
        return Vec::new();
    }
    if (from - to).abs() < 1e-9 {
        return x.iter().map(|&v| v as f64).collect();
    }
    let kernel = Kernel::new(from, to);
    let count = ((x.len() - 1) as f64 / kernel.step).floor() as u64 + 1;
    let n = x.len() as i64;
    (0..count).map(|j| kernel.output(j, |k| if k >= 0 && k < n { x[k as usize] as f64 } else { 0.0 })).collect()
}

/// The same resampling for a stream: samples in at `from` a second, samples out at `to` a
/// second, late by the kernel's half width.
pub struct Resampler {
    kernel: Kernel,
    ring: Vec<f64>,
    taken: u64, // input samples taken in all
    given: u64, // output samples given in all
}

impl Resampler {
    pub fn new(from: f64, to: f64) -> Resampler {
        let kernel = Kernel::new(from, to);
        let size = 2 * kernel.half + 4;
        Resampler { kernel, ring: vec![0.0; size], taken: 0, given: 0 }
    }

    /// Input samples the output lags behind.
    pub fn delay(&self) -> usize {
        self.kernel.half
    }

    /// Takes `x` and appends the output samples that are complete to `out`.
    pub fn push(&mut self, x: &[f32], out: &mut Vec<f64>) {
        let size = self.ring.len() as u64;
        let half = self.kernel.half as f64;
        for &v in x {
            self.ring[(self.taken % size) as usize] = v as f64;
            self.taken += 1;
            while self.given as f64 * self.kernel.step + half <= (self.taken - 1) as f64 {
                let ring = &self.ring;
                out.push(self.kernel.output(self.given, |k| if k >= 0 { ring[(k as u64 % size) as usize] } else { 0.0 }));
                self.given += 1;
            }
        }
    }
}
