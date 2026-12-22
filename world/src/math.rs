//! Small math helpers. Every transcendental function goes through `libm`, so the native
//! build and the WebAssembly build compute the same bits.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const PI: f32 = core::f32::consts::PI;
pub const TAU: f32 = core::f32::consts::TAU;

pub fn sin(x: f32) -> f32 {
    libm::sinf(x)
}

pub fn cos(x: f32) -> f32 {
    libm::cosf(x)
}

pub fn atan2(y: f32, x: f32) -> f32 {
    libm::atan2f(y, x)
}

pub fn exp(x: f32) -> f32 {
    libm::expf(x)
}

pub fn log10(x: f32) -> f32 {
    libm::log10f(x)
}

pub fn sqrt(x: f32) -> f32 {
    libm::sqrtf(x)
}

pub fn floor(x: f32) -> f32 {
    libm::floorf(x)
}

pub fn hypot(x: f32, z: f32) -> f32 {
    sqrt(x * x + z * z)
}

pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

pub fn clamp01(x: f32) -> f32 {
    clamp(x, 0.0, 1.0)
}

/// An angle brought into (-pi, pi].
pub fn wrap(a: f32) -> f32 {
    let mut r = libm::fmodf(a, TAU);
    if r > PI {
        r -= TAU;
    } else if r <= -PI {
        r += TAU;
    }
    r
}

/// The unit vector on the floor for a heading: heading 0 faces +z, counted to the left
/// (counter-clockwise seen from above). Returns (x, z).
pub fn heading_dir(h: f32) -> (f32, f32) {
    (sin(h), cos(h))
}

/// The heading of a floor vector (x, z).
pub fn heading_of(x: f32, z: f32) -> f32 {
    atan2(x, z)
}

/// Quaternion [x, y, z, w] of a turn about the y axis.
pub fn quat_yaw(h: f32) -> [f32; 4] {
    [0.0, sin(0.5 * h), 0.0, cos(0.5 * h)]
}

/// The turn about the y axis held in a quaternion [x, y, z, w].
pub fn yaw_of(q: [f32; 4]) -> f32 {
    let [x, y, z, w] = q;
    atan2(2.0 * (w * y + x * z), 1.0 - 2.0 * (x * x + y * y))
}

/// A bell-shaped field: exp(-((v - centre) / width)^2 / 2).
pub fn bell(v: f32, centre: f32, width: f32) -> f32 {
    let d = (v - centre) / width;
    exp(-0.5 * d * d)
}

/// The splitmix64 generator. All randomness of a room comes from one of these.
/// In a save its state is written as a decimal string, so that a JSON reader with
/// 53-bit numbers keeps it whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng(pub u64);

impl Serialize for Rng {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for Rng {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        text.parse::<u64>().map(Rng).map_err(serde::de::Error::custom)
    }
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in [lo, hi).
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// Uniform integer in 0..n.
    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as u32
        }
    }
}

/// FNV-1a over 64 bits, used for the state hash.
#[derive(Debug, Clone, Copy)]
pub struct Fnv(pub u64);

impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    pub fn bytes(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= *b as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    pub fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }

    pub fn f32s(&mut self, vs: &[f32]) {
        for v in vs {
            self.f32(*v);
        }
    }
}
