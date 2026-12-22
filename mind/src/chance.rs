//! Chance: where the mind's rules draw a number.
//!
//! The mind draws at three places: its own call is drawn once from its seed, a spoken answer
//! with no word for the moment is a word of the repertoire with the chance `recite`, and a
//! heard sound is taken up as a word with a chance that grows with its depth. Each place reads
//! a `Chance`. The shipped mind uses `Seeded`, one stream a place; a replay of a recorded life
//! feeds the numbers the reference drew.

use crate::num::{cos, ln, sqrt, TAU};

/// A source of drawn numbers.
pub trait Chance {
    /// A number drawn evenly from 0 up to 1, 1 left out.
    fn uniform(&mut self) -> f64;

    /// A number drawn from the standard normal distribution.
    fn normal(&mut self) -> f64;
}

/// The stream of the mind's own draws (the chance `recite`).
pub const STREAM_MIND: u64 = 5;
/// The stream the call is drawn from.
pub const STREAM_CALL: u64 = 6;
/// The stream of the repertoire's draws.
pub const STREAM_WORDS: u64 = 77;

/// A seeded generator (splitmix64). Its whole state is one number, which a saved mind keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seeded(pub u64);

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Seeded {
    /// The stream `stream` of the seed `seed`: two streams of one seed share no numbers.
    pub fn new(seed: u64, stream: u64) -> Self {
        Seeded(mix(mix(seed ^ 0x9E37_79B9_7F4A_7C15).wrapping_add(stream.wrapping_mul(0xD1B5_4A32_D192_ED03))))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }
}

impl Chance for Seeded {
    fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        // Box and Muller: two even draws give one normal draw
        let u = 1.0 - self.uniform();
        let v = self.uniform();
        sqrt(-2.0 * ln(u)) * cos(TAU * v)
    }
}
