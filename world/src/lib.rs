//! The physical room of Mochi 2.0.
//!
//! The room holds the body, the walls, the toys, the senses the room owns, the needs and
//! the pay. It holds no brain and no learning: the body moves by physics and by the six
//! answers the caller gives, and by nothing else.
//!
//! The same source builds as a native library and as a WebAssembly module. The contract
//! with the brain and the page is `spec/interface.json`; see `spec`.
//!
//! ```
//! use mochi_world::World;
//! let mut room = World::furnished(7, 0.3);
//! room.act([2, 1, 0, 1, 0, 0]); // drive ahead
//! let senses = room.moment();   // six physics steps, then the senses
//! assert_eq!(senses.rays.len(), 16);
//! ```

pub mod abi;
pub mod kinds;
pub mod math;
pub mod message;
pub mod nursery;
pub mod scene;
pub mod senses;
pub mod spec;
pub mod world;

pub use kinds::{Food, Form, Kind, Stock, FOODS, KIND_NAMES};
pub use nursery::Script;
pub use senses::{cell_centre, Seen, Senses};
pub use spec::{spec, Spec};
pub use world::{
    AddThing, Event, EventKind, Hand, Mochi, Pay, Tether, Thing, World, EVENT_NAMES, FIRST_ID,
    HAND_ID, HAND_TREAT_ID, LIGHT_ID,
};
