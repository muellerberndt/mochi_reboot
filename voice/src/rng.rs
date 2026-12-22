//! The crate's one random source: mulberry32, a 32-bit generator of four lines that a page can
//! repeat in JavaScript to show the same draws.

#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(seed)
    }

    /// The next 32 bits.
    pub fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }

    /// A number from 0 (included) to 1 (excluded): the next 32 bits over 2^32.
    pub fn unit(&mut self) -> f64 {
        self.next_u32() as f64 / 4294967296.0
    }

    /// A number from `low` to `high`: `low + (high - low) * unit()`.
    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// A whole number below `n`: `floor(unit() * n)`.
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f64) as usize).min(n.saturating_sub(1))
    }

    /// White noise of unit variance: a uniform draw from -sqrt(3) to sqrt(3).
    pub fn noise(&mut self) -> f64 {
        (2.0 * self.unit() - 1.0) * 1.7320508075688772
    }
}
