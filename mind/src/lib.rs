//! The mind of Mochi 2.0: what stands between the room and the brain at every moment.
//!
//! The mind takes what the room senses, keeps the brain's map of the room, fills the senses
//! the brain is given, tells the room where the head turns and what curiosity pays, holds an
//! utterance on the ear and its own utterance on the voice, keeps its mood, its trust, its
//! memory of heard words, its memory of quirks and what it comes to like, and gives the body
//! the brain's six answers. It chooses no action. A Mochi is born with traits, each of which
//! moves one of the mind's rules for it (see `traits`). The reference is `nursery/mind.py`;
//! the contract with the room, the brain and the page is `spec/interface.json` (see `spec`).
//!
//! The same source builds as a native library and as a WebAssembly module with a plain C ABI
//! (see `abi`). The brain is behind the trait `BrainPort`. The exported module is built on
//! `PlaceholderBrain`, which answers `stay` and holds an empty map: that module is not a pet.

pub mod abi;
pub mod brain;
pub mod brainview;
pub mod chance;
pub mod coding;
#[cfg(feature = "core")]
pub mod core_brain;
pub mod mind;
pub mod num;
pub mod placeholder;
pub mod quirk;
pub mod recall;
pub mod repertoire;
pub mod room;
pub mod spec;
pub mod state;
pub mod traits;

pub use brain::{Answer, BrainPort, Focus, MapThing, Observation, Report, Source};
pub use chance::{Chance, Seeded};
pub use mind::{Event, Genes, Mind, Moment, Pay, RoomPay, Seen, Sensed, TaughtBy, Thing, View, What};
pub use placeholder::PlaceholderBrain;
pub use quirk::Quirks;
pub use recall::Recall;
pub use repertoire::Repertoire;
pub use spec::{spec, Spec};
pub use traits::Traits;
