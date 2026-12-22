//! Steps a furnished room 600 moments with fixed answers and prints two hashes: one of the
//! final scene text and one of the room's exact state. `check/wasm_smoke.mjs` runs the same
//! life on the WebAssembly build and prints the same two lines.
//!
//! cargo run --release --example smoke

use mochi_world::math::Fnv;
use mochi_world::World;

/// The seed and difficulty of the room, the seed of the scripted player and the length of
/// the life. `check/wasm_smoke.mjs` holds the same four numbers.
const SEED: u64 = 7;
const DIFFICULTY: f32 = 0.8;
const PLAYER: u64 = 3;
const MOMENTS: u32 = 600;

/// The answers of moment `m`: a fixed round of driving, turning, hopping, taking and lying.
fn answers(m: u32) -> [u8; 6] {
    let drive = if m % 50 < 35 {
        2
    } else if m % 50 < 40 {
        0
    } else {
        1
    };
    let turn = (m / 30) % 3;
    let hop = (m % 45 == 0) as u32;
    let mouth = (m / 25) % 3;
    let voice = (m % 60 < 3) as u32;
    let lie = (m % 200 >= 180) as u32;
    [drive as u8, turn as u8, hop as u8, mouth as u8, voice as u8, lie as u8]
}

fn main() {
    let mut room = World::furnished(SEED, DIFFICULTY);
    room.play(Some(PLAYER));
    let mut pay = 0.0f64;
    for m in 0..MOMENTS {
        room.act(answers(m));
        room.set_head(((m % 40) as f64 - 20.0) as f32 / 20.0 * 0.75);
        room.curiosity((m % 7) as f32 * 0.0078125);
        let senses = room.moment();
        pay += senses.pay.total() as f64;
    }
    let scene = room.scene_json();
    let mut h = Fnv::default();
    h.bytes(scene.as_bytes());
    println!("things {}", room.things().len());
    println!("pay {:.6}", pay);
    println!("scene {:016x}", h.0);
    println!("state {:016x}", room.hash());
}
