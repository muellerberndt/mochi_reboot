//! Measures how fast a furnished room runs on one thread: physics steps per second with
//! no senses, and whole moments per second (six steps, then the senses with `seen` and
//! `lit`). The answers change at random every moment, so the body keeps moving. The
//! seconds are processor seconds of this process; the wall clock is printed beside them.
//!
//! cargo run --release --example speed

use mochi_world::math::Rng;
use mochi_world::World;
use std::time::Instant;

const STEPS: u32 = 120_000;
const MOMENTS: u32 = 20_000;

/// Processor time of this process in seconds. On a busy machine the wall clock counts
/// the waiting as well.
#[cfg(unix)]
fn cpu_seconds() -> f64 {
    extern "C" {
        fn clock() -> std::ffi::c_ulong;
    }
    // SAFETY: `clock` of the C library takes no argument and reads the process's own time.
    unsafe { clock() as f64 / 1.0e6 }
}

/// With no processor clock, the wall clock.
#[cfg(not(unix))]
fn cpu_seconds() -> f64 {
    use std::sync::OnceLock;
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn answers(rng: &mut Rng) -> [u8; 6] {
    [
        rng.below(3) as u8,
        rng.below(3) as u8,
        (rng.below(20) == 0) as u8,
        rng.below(3) as u8,
        (rng.below(10) == 0) as u8,
        (rng.below(50) == 0) as u8,
    ]
}

fn main() {
    // The first seed from 1 whose room holds 15 things.
    let seed = (1..200u64)
        .find(|s| World::furnished(*s, 0.8).things().len() == 15)
        .unwrap_or(1);

    let mut room = World::furnished(seed, 0.8);
    room.play(Some(seed));
    let things = room.things().len();
    let mut rng = Rng::new(11);
    let (start, cpu) = (Instant::now(), cpu_seconds());
    for k in 0..STEPS {
        if k % 6 == 0 {
            room.act(answers(&mut rng));
        }
        room.step();
    }
    let steps_cpu = STEPS as f64 / (cpu_seconds() - cpu);
    let steps_wall = STEPS as f64 / start.elapsed().as_secs_f64();

    let mut room = World::furnished(seed, 0.8);
    room.play(Some(seed));
    let mut rng = Rng::new(11);
    let mut seen = 0usize;
    let (start, cpu) = (Instant::now(), cpu_seconds());
    for _ in 0..MOMENTS {
        room.act(answers(&mut rng));
        seen += room.moment().seen.len();
    }
    let moments_cpu = MOMENTS as f64 / (cpu_seconds() - cpu);
    let moments_wall = MOMENTS as f64 / start.elapsed().as_secs_f64();

    println!("room: seed {seed}, {things} things at the start, {} at the end", room.things().len());
    println!(
        "physics steps per processor second: {:.0} ({:.0} times real time); per wall second: {:.0}",
        steps_cpu,
        steps_cpu / 60.0,
        steps_wall
    );
    println!(
        "moments per processor second, senses included: {:.0} ({:.0} times real time); per wall second: {:.0}",
        moments_cpu,
        moments_cpu / 10.0,
        moments_wall
    );
    println!("things in view on average: {:.1}", seen as f64 / MOMENTS as f64);
}
