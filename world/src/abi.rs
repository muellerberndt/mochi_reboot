//! The C ABI over the room. The same functions serve `ctypes` on the native library and
//! JavaScript on the WebAssembly module.
//!
//! A room is a handle from `world_new`, `world_furnished` or `world_load`, given back with
//! `world_drop`. Text goes in and out through buffers: `world_buffer(len)` gives `len`
//! bytes to write a message into, a function that answers with text gives a buffer whose
//! length `world_buffer_len` tells, and `world_release` frees either. Numbers come out
//! into buffers of the caller: `world_senses`, `world_seen`, `world_lit`, `world_events`.
//! These four read what the last `world_moment` or `world_sense` computed.

use crate::kinds::{stock, Kind, FOODS, KIND_NAMES};
use crate::scene::{event_names, stock_look};
use crate::senses::Senses;
use crate::spec::{BODY, CELLS_X, CELLS_Z, LOOK, NEEDS, RAYS, SINCE, TOUCH};
use crate::world::{World, FIRST_ID, HAND_ID, HAND_TREAT_ID, LIGHT_ID, MAX_THINGS};
use serde_json::json;
use std::alloc::{alloc, dealloc, Layout};

/// A room and the senses of its last moment.
pub struct Room {
    world: World,
    senses: Option<Senses>,
}

/// Floats that `world_senses` writes.
pub const SENSE_FLOATS: usize = RAYS + TOUCH + BODY + NEEDS + SINCE + 5 + 5 + 8;
/// Floats per thing that `world_seen` writes.
pub const SEEN_FLOATS: usize = 4 + LOOK + 2;
/// Bytes that `world_lit` writes.
pub const LIT_BYTES: usize = CELLS_Z * 4;
/// Floats per event that `world_events` writes.
pub const EVENT_FLOATS: usize = 3;

const HEADER: usize = 8;

fn give(text: &str) -> *mut u8 {
    let ptr = world_buffer(text.len());
    if !ptr.is_null() {
        // SAFETY: `ptr` points at `text.len()` writable bytes from `world_buffer`.
        unsafe { core::ptr::copy_nonoverlapping(text.as_ptr(), ptr, text.len()) };
    }
    ptr
}

fn room<'a>(w: *mut Room) -> Option<&'a mut Room> {
    // SAFETY: the caller passes a handle from this library that it has not dropped, or null.
    unsafe { w.as_mut() }
}

fn handle(world: World) -> *mut Room {
    Box::into_raw(Box::new(Room { world, senses: None }))
}

/// A buffer of `len` bytes. Free it with `world_release`.
#[no_mangle]
pub extern "C" fn world_buffer(len: usize) -> *mut u8 {
    let Ok(layout) = Layout::from_size_align(len + HEADER, 8) else {
        return core::ptr::null_mut();
    };
    // SAFETY: the layout has a size of at least HEADER bytes.
    unsafe {
        let base = alloc(layout);
        if base.is_null() {
            return base;
        }
        (base as *mut u64).write(len as u64);
        base.add(HEADER)
    }
}

/// The length in bytes of a buffer from this library.
///
/// # Safety
/// `ptr` is null or a buffer from this library that has not been released.
#[no_mangle]
pub unsafe extern "C" fn world_buffer_len(ptr: *const u8) -> usize {
    if ptr.is_null() {
        return 0;
    }
    (ptr.sub(HEADER) as *const u64).read() as usize
}

/// Frees a buffer from this library.
///
/// # Safety
/// `ptr` is null or a buffer from this library that has not been released.
#[no_mangle]
pub unsafe extern "C" fn world_release(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    let base = ptr.sub(HEADER);
    let len = (base as *const u64).read() as usize;
    if let Ok(layout) = Layout::from_size_align(len + HEADER, 8) {
        dealloc(base, layout);
    }
}

/// An empty room with Mochi in the middle.
#[no_mangle]
pub extern "C" fn world_new(seed: u32) -> *mut Room {
    handle(World::new(seed as u64))
}

/// A furnished room for training, drawn from the seed. `difficulty` runs from 0 to 1.
#[no_mangle]
pub extern "C" fn world_furnished(seed: u32, difficulty: f32) -> *mut Room {
    handle(World::furnished(seed as u64, difficulty))
}

/// Gives a room back.
///
/// # Safety
/// `w` is null or a handle from this library that has not been dropped.
#[no_mangle]
pub unsafe extern "C" fn world_drop(w: *mut Room) {
    if !w.is_null() {
        drop(Box::from_raw(w));
    }
}

/// Takes one player message (JSON, `len` bytes at `ptr`) and gives the answer as a buffer.
///
/// # Safety
/// `ptr` points at `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn world_message(w: *mut Room, ptr: *const u8, len: usize) -> *mut u8 {
    let Some(r) = room(w) else {
        return core::ptr::null_mut();
    };
    if ptr.is_null() {
        return give("{\"error\":\"no message\"}");
    }
    let bytes = core::slice::from_raw_parts(ptr, len);
    match core::str::from_utf8(bytes) {
        Ok(text) => give(&r.world.message(text)),
        Err(_) => give("{\"error\":\"the message is not UTF-8\"}"),
    }
}

/// Sets the six answers. Each holds until the next call.
#[no_mangle]
pub extern "C" fn world_act(w: *mut Room, drive: u32, turn: u32, hop: u32, mouth: u32, voice: u32, lie: u32) {
    if let Some(r) = room(w) {
        let cut = |x: u32| x.min(255) as u8;
        r.world
            .act([cut(drive), cut(turn), cut(hop), cut(mouth), cut(voice), cut(lie)]);
    }
}

/// Sets the bearing the head turns to, in radians to the left of the body's heading.
#[no_mangle]
pub extern "C" fn world_set_head(w: *mut Room, bearing: f32) {
    if let Some(r) = room(w) {
        r.world.set_head(bearing);
    }
}

/// Reports the curiosity pay of a moment.
#[no_mangle]
pub extern "C" fn world_curiosity(w: *mut Room, amount: f32) {
    if let Some(r) = room(w) {
        r.world.curiosity(amount);
    }
}

/// Sets how fast the needs' clock runs against physics time (1 is real time).
#[no_mangle]
pub extern "C" fn world_set_day(w: *mut Room, scale: f32) {
    if let Some(r) = room(w) {
        r.world.set_day(scale);
    }
}

/// Sets the five needs: hunger, tiredness, boredom, loneliness, pain.
#[no_mangle]
pub extern "C" fn world_set_needs(w: *mut Room, hunger: f32, tiredness: f32, boredom: f32, loneliness: f32, pain: f32) {
    if let Some(r) = room(w) {
        let n = [hunger, tiredness, boredom, loneliness, pain];
        if n.iter().all(|x| x.is_finite()) {
            r.world.set_needs(n);
        }
    }
}

/// Puts Mochi at a place on the floor with a heading, at rest.
#[no_mangle]
pub extern "C" fn world_place(w: *mut Room, x: f32, z: f32, heading: f32) {
    if let Some(r) = room(w) {
        if x.is_finite() && z.is_finite() && heading.is_finite() {
            let [fx, fz] = r.world.spec().floor;
            let m = r.world.spec().radius;
            r.world.place_mochi(x.clamp(m, fx - m), z.clamp(m, fz - m), heading);
        }
    }
}

/// Starts the scripted player with a seed (`on` not 0) or stops it (`on` 0).
#[no_mangle]
pub extern "C" fn world_play(w: *mut Room, seed: u32, on: u32) {
    if let Some(r) = room(w) {
        r.world.play(if on != 0 { Some(seed as u64) } else { None });
    }
}

/// One physics step.
#[no_mangle]
pub extern "C" fn world_step(w: *mut Room) {
    if let Some(r) = room(w) {
        r.world.step();
    }
}

/// One moment: the physics steps of a moment, then the senses.
#[no_mangle]
pub extern "C" fn world_moment(w: *mut Room) {
    if let Some(r) = room(w) {
        r.senses = Some(r.world.moment());
    }
}

/// The senses of this instant, with no step.
#[no_mangle]
pub extern "C" fn world_sense(w: *mut Room) {
    if let Some(r) = room(w) {
        r.senses = Some(r.world.senses());
    }
}

fn last(r: &mut Room) -> &Senses {
    if r.senses.is_none() {
        r.senses = Some(r.world.senses());
    }
    r.senses.as_ref().unwrap()
}

/// Writes the sense floats of the last moment and gives their number. The layout is in
/// `world_layout`.
///
/// # Safety
/// `out` points at `cap` writable floats.
#[no_mangle]
pub unsafe extern "C" fn world_senses(w: *mut Room, out: *mut f32, cap: usize) -> usize {
    let Some(r) = room(w) else {
        return 0;
    };
    if out.is_null() {
        return 0;
    }
    let pos = r.world.mochi().pos;
    let s = last(r);
    let mut buf = [0.0f32; SENSE_FLOATS];
    let flat = s.flat();
    let mut at = flat.len();
    buf[..at].copy_from_slice(&flat);
    for v in [s.pay.meal, s.pay.treat, s.pay.stroke, s.pay.sleep, s.pay.hit] {
        buf[at] = v;
        at += 1;
    }
    buf[at..at + 5].copy_from_slice(&s.raw_needs);
    at += 5;
    for v in [
        s.time,
        s.heading,
        s.head,
        s.seen.len() as f32,
        s.events.len() as f32,
        pos[0],
        pos[1],
        pos[2],
    ] {
        buf[at] = v;
        at += 1;
    }
    let n = cap.min(SENSE_FLOATS);
    core::ptr::copy_nonoverlapping(buf.as_ptr(), out, n);
    n
}

/// Writes the things in view, `SEEN_FLOATS` floats each (id, kind, x, z, look[8],
/// distance, bearing), and gives the number of things written.
///
/// # Safety
/// `out` points at `cap` writable floats.
#[no_mangle]
pub unsafe extern "C" fn world_seen(w: *mut Room, out: *mut f32, cap: usize) -> usize {
    let Some(r) = room(w) else {
        return 0;
    };
    if out.is_null() {
        return 0;
    }
    let s = last(r);
    let n = s.seen.len().min(cap / SEEN_FLOATS);
    let dst = core::slice::from_raw_parts_mut(out, n * SEEN_FLOATS);
    for (k, t) in s.seen.iter().take(n).enumerate() {
        let row = &mut dst[k * SEEN_FLOATS..(k + 1) * SEEN_FLOATS];
        row[0] = t.id as f32;
        row[1] = t.kind.index() as f32;
        row[2] = t.place[0];
        row[3] = t.place[1];
        row[4..4 + LOOK].copy_from_slice(&t.look);
        row[4 + LOOK] = t.distance;
        row[5 + LOOK] = t.bearing;
    }
    n
}

/// Writes the mask of the map cells in view (`LIT_BYTES` bytes: cell (i, j) is bit
/// i + 32 j) and gives the number of bytes written.
///
/// # Safety
/// `out` points at `cap` writable bytes.
#[no_mangle]
pub unsafe extern "C" fn world_lit(w: *mut Room, out: *mut u8, cap: usize) -> usize {
    let Some(r) = room(w) else {
        return 0;
    };
    if out.is_null() {
        return 0;
    }
    let bytes = last(r).lit_bytes();
    let n = cap.min(LIT_BYTES);
    core::ptr::copy_nonoverlapping(bytes.as_ptr(), out, n);
    n
}

/// Writes the events of the last moment, three floats each (index into the event names,
/// id, value), and gives the number of events written.
///
/// # Safety
/// `out` points at `cap` writable floats.
#[no_mangle]
pub unsafe extern "C" fn world_events(w: *mut Room, out: *mut f32, cap: usize) -> usize {
    let Some(r) = room(w) else {
        return 0;
    };
    if out.is_null() {
        return 0;
    }
    let s = last(r);
    let n = s.events.len().min(cap / EVENT_FLOATS);
    let dst = core::slice::from_raw_parts_mut(out, n * EVENT_FLOATS);
    for (k, e) in s.events.iter().take(n).enumerate() {
        dst[3 * k] = e.e as u8 as f32;
        dst[3 * k + 1] = e.id as f32;
        dst[3 * k + 2] = e.v;
    }
    n
}

/// The scene for the page, as a buffer of JSON.
#[no_mangle]
pub extern "C" fn world_scene(w: *mut Room) -> *mut u8 {
    match room(w) {
        Some(r) => give(&r.world.scene_json()),
        None => core::ptr::null_mut(),
    }
}

/// The room as a compact description, as a buffer of JSON.
#[no_mangle]
pub extern "C" fn world_save(w: *mut Room) -> *mut u8 {
    match room(w) {
        Some(r) => give(&r.world.save()),
        None => core::ptr::null_mut(),
    }
}

/// A room rebuilt from a description that `world_save` gave, or null.
///
/// # Safety
/// `ptr` points at `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn world_load(ptr: *const u8, len: usize) -> *mut Room {
    if ptr.is_null() {
        return core::ptr::null_mut();
    }
    let bytes = core::slice::from_raw_parts(ptr, len);
    match core::str::from_utf8(bytes).ok().and_then(|t| World::load(t).ok()) {
        Some(world) => handle(world),
        None => core::ptr::null_mut(),
    }
}

/// One half of the 64-bit hash of the room's exact state: `part` 0 the low 32 bits,
/// 1 the high 32 bits.
#[no_mangle]
pub extern "C" fn world_hash(w: *mut Room, part: u32) -> u32 {
    match room(w) {
        Some(r) => {
            let h = r.world.hash();
            if part == 0 {
                h as u32
            } else {
                (h >> 32) as u32
            }
        }
        None => 0,
    }
}

/// The layout of every buffer and the stock things, as text.
pub fn layout_json() -> String {
    let mut fields = Vec::new();
    let mut at = 0;
    for (name, width) in [
        ("rays", RAYS),
        ("touch", TOUCH),
        ("body", BODY),
        ("needs", NEEDS),
        ("since", SINCE),
        ("pay", 5),
        ("raw_needs", 5),
        ("time", 1),
        ("heading", 1),
        ("head", 1),
        ("seen_count", 1),
        ("event_count", 1),
        ("place", 3),
    ] {
        fields.push(json!({ "name": name, "at": at, "width": width }));
        at += width;
    }
    debug_assert_eq!(at, SENSE_FLOATS);
    let kinds: Vec<_> = KIND_NAMES
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let kind = Kind::from_index(i).unwrap();
            let st = stock(kind);
            json!({
                "name": name,
                "shape": st.form.name(),
                "scale": st.scale,
                "mass": st.mass,
                "color": st.color,
                "upright": st.upright,
                "look": stock_look(kind),
            })
        })
        .collect();
    let foods: Vec<_> = FOODS
        .iter()
        .map(|f| {
            json!({
                "name": f.name,
                "shape": f.form.name(),
                "scale": f.scale,
                "color": f.color,
                "taste": f.taste,
                "look": crate::kinds::look(f.form, f.scale, f.color),
            })
        })
        .collect();
    json!({
        "senses": {
            "floats": SENSE_FLOATS,
            "fields": fields,
            "own": ["rays", "touch", "body", "needs", "since"],
            "pay": ["meal", "treat", "stroke", "sleep", "hit"],
            "needs": ["hunger", "tiredness", "boredom", "loneliness", "pain"],
            "since": ["ate", "voice", "treat", "stroke", "new", "woke"],
            "touch": ["sector0", "sector1", "sector2", "sector3", "sector4", "sector5", "sector6", "sector7", "ground", "mouth", "stroke", "hit"],
            "body": ["ahead", "left", "turn", "up", "air", "lying", "mouth_empty", "mouth_holding", "mouth_biting", "heading_sin", "heading_cos", "x", "z", "drive", "turn_answer", "voice"],
        },
        "seen": {
            "floats_per_thing": SEEN_FLOATS,
            "fields": ["id", "kind", "x", "z", "hue_a", "hue_b", "light", "size", "round", "tall", "hollow", "corners", "distance", "bearing"],
            "most": MAX_THINGS + 4,
        },
        "lit": {
            "bytes": LIT_BYTES,
            "cells": [CELLS_X, CELLS_Z],
            "bit": "cell (i, j) is bit i + 32 * j; byte = bit >> 3, mask = 1 << (bit & 7)",
        },
        "events": { "floats_per_event": EVENT_FLOATS, "fields": ["name", "id", "v"], "names": event_names() },
        "ids": { "hand": HAND_ID, "light": LIGHT_ID, "hand_treat": HAND_TREAT_ID, "first_thing": FIRST_ID },
        "kinds": kinds,
        "foods": foods,
        "scale": "full extents in metres along the thing's own x, y, z",
        "heading": "0 faces +z, counted to the left (counter-clockwise seen from above)",
    })
    .to_string()
}

/// The layout of every buffer and the stock things, as a buffer of JSON.
#[no_mangle]
pub extern "C" fn world_layout() -> *mut u8 {
    give(&layout_json())
}
