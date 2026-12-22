//! A radix-2 fast Fourier transform of a fixed size, in place on separate real and imaginary
//! parts.

use std::f64::consts::PI;

pub struct Fft {
    n: usize,
    rev: Vec<u32>,
    cos: Vec<f64>,
    sin: Vec<f64>,
}

impl Fft {
    /// A transform of `n` points, `n` a power of two.
    pub fn new(n: usize) -> Fft {
        assert!(n.is_power_of_two() && n >= 2, "the size is a power of two");
        let bits = n.trailing_zeros();
        let rev = (0..n as u32).map(|i| i.reverse_bits() >> (32 - bits)).collect();
        let cos = (0..n / 2).map(|i| (2.0 * PI * i as f64 / n as f64).cos()).collect();
        let sin = (0..n / 2).map(|i| -(2.0 * PI * i as f64 / n as f64).sin()).collect();
        Fft { n, rev, cos, sin }
    }

    /// The forward transform of `re + i im`, in place.
    pub fn forward(&self, re: &mut [f64], im: &mut [f64]) {
        let n = self.n;
        for i in 0..n {
            let j = self.rev[i] as usize;
            if j > i {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut size = 2;
        while size <= n {
            let half = size / 2;
            let step = n / size;
            let mut start = 0;
            while start < n {
                for k in 0..half {
                    let (c, s) = (self.cos[k * step], self.sin[k * step]);
                    let (a, b) = (start + k, start + k + half);
                    let tr = re[b] * c - im[b] * s;
                    let ti = re[b] * s + im[b] * c;
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
                start += size;
            }
            size *= 2;
        }
    }
}
