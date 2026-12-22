//! A second-order band-pass filter (the constant-peak-gain form of the audio EQ cookbook).

use std::f64::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct Biquad {
    b0: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    /// A band-pass at `centre` Hz with quality `q` (its -3 dB width is `centre / q`), gain 1 at
    /// the centre, for samples at `rate` a second.
    pub fn band_pass(centre: f64, q: f64, rate: f64) -> Biquad {
        let w = 2.0 * PI * (centre / rate).min(0.49);
        let alpha = w.sin() / (2.0 * q.max(1e-3));
        let a0 = 1.0 + alpha;
        Biquad { b0: alpha / a0, b2: -alpha / a0, a1: -2.0 * w.cos() / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }

    /// One sample through the filter.
    #[inline]
    pub fn step(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.z2 - self.a1 * y;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}
