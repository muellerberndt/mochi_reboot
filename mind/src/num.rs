//! Small numeric helpers. Every transcendental function goes through `libm`, so the native
//! build and the WebAssembly build compute the same bits. Each helper follows the arithmetic
//! of the NumPy call the reference makes, step for step.

pub const PI: f64 = core::f64::consts::PI;
pub const TAU: f64 = 2.0 * PI;

pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

pub fn log2(x: f64) -> f64 {
    libm::log2(x)
}

pub fn ln(x: f64) -> f64 {
    libm::log(x)
}

pub fn sqrt(x: f64) -> f64 {
    libm::sqrt(x)
}

pub fn floor(x: f64) -> f64 {
    libm::floor(x)
}

/// The remainder with the sign of the divisor (`a % b` of Python and NumPy).
pub fn floor_mod(a: f64, b: f64) -> f64 {
    let mut r = libm::fmod(a, b);
    if r != 0.0 {
        if (b < 0.0) != (r < 0.0) {
            r += b;
        }
    } else {
        r = libm::copysign(0.0, b);
    }
    r
}

/// The nearest whole number, a half going to the even one (`round` of Python on one number).
pub fn round_half_even(x: f64) -> f64 {
    libm::rint(x)
}

/// A number cut to the range from `low` to `high` (`np.clip`).
pub fn clip(x: f64, low: f64, high: f64) -> f64 {
    if x < low {
        low
    } else if x > high {
        high
    } else {
        x
    }
}

/// `n` numbers from `low` to `high` at even steps (`np.linspace`): `k * step + low`, the last
/// one `high` itself.
pub fn linspace(low: f64, high: f64, n: usize) -> Vec<f64> {
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![low];
    }
    let step = (high - low) / (n as f64 - 1.0);
    let mut out: Vec<f64> = (0..n).map(|k| k as f64 * step + low).collect();
    out[n - 1] = high;
    out
}

/// The sum of a run of numbers in NumPy's order (`np.add.reduce` over a contiguous run): one
/// after the other under 8 numbers, eight partial sums up to 128, halves above that.
pub fn sum(a: &[f64]) -> f64 {
    let n = a.len();
    if n < 8 {
        let mut res = 0.0;
        for x in a {
            res += *x;
        }
        res
    } else if n <= 128 {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let whole = n - n % 8;
        let mut i = 8;
        while i < whole {
            for j in 0..8 {
                r[j] += a[i + j];
            }
            i += 8;
        }
        let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
        while i < n {
            res += a[i];
            i += 1;
        }
        res
    } else {
        let mut half = n / 2;
        half -= half % 8;
        sum(&a[..half]) + sum(&a[half..])
    }
}

/// The sum of a run of numbers as Python's `sum` gives it from version 3.12 on: the first
/// number as it is, each further one added with a running correction of the rounding, and the
/// correction added at the end.
pub fn py_sum(values: &[f64]) -> f64 {
    let Some((first, rest)) = values.split_first() else {
        return 0.0;
    };
    let mut total = 0.0 + *first;
    let mut correction = 0.0;
    for x in rest {
        let t = total + *x;
        if total.abs() >= x.abs() {
            correction += (total - t) + *x;
        } else {
            correction += (*x - t) + total;
        }
        total = t;
    }
    if correction != 0.0 && correction.is_finite() {
        total += correction;
    }
    total
}

/// The dot product of two runs of the same length, one term after the other.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    let mut res = 0.0;
    for (x, y) in a.iter().zip(b) {
        res += x * y;
    }
    res
}

/// The length of a vector (`np.linalg.norm`).
pub fn norm(a: &[f64]) -> f64 {
    sqrt(dot(a, a))
}

/// The distance between two points of the plane.
pub fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = [a[0] - b[0], a[1] - b[1]];
    sqrt(d[0] * d[0] + d[1] * d[1])
}
