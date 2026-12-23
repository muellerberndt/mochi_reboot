//! The ear and the voice of Mochi 2.0.
//!
//! - `ear`: microphone samples into utterances, each as one ear code of 208 values (16 frames of
//!   13 mel bands), the code of the Cadence library's `Ear(frames=16, bands=13)`.
//! - `key`: an utterance at the ear's own frame rate as a key, and the likeness of two keys
//!   along a warped path, for the memories that tell one word from another.
//! - `voice`: an ear code back into sound in one Mochi's own voice, by a channel vocoder.
//! - `words` and `speak`: made-up words and a formant synthesizer that says them, for a player
//!   without a microphone.
//! - `abi`: the same as plain C functions, for WebAssembly and for `ctypes`.
//!
//! The crate has no dependencies. It builds natively and to `wasm32-unknown-unknown`.

#[cfg(feature = "abi")]
pub mod abi;
pub mod ear;
pub mod fft;
pub mod filter;
pub mod key;
pub mod mel;
pub mod resample;
pub mod rng;
pub mod speak;
pub mod voice;
pub mod words;

pub use ear::{code, cosine, hear, Ear, Utterance};
pub use speak::{speak_syllables, speak_word, Speaker};
pub use voice::{hear_own, say, Tuning, Voice};
pub use words::{spell, syllables_of, word_of};
