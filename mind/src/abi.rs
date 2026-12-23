//! The C ABI over the mind. The same functions serve a native caller and JavaScript on the
//! WebAssembly module.
//!
//! A mind is a handle from `mind_new` or `mind_load`, given back with `mind_drop`. Bytes and
//! text go in and out through buffers, as in the room's module: `mind_buffer(len)` gives `len`
//! bytes to write into, a function that answers with text or bytes gives a buffer whose length
//! `mind_buffer_len` tells, and `mind_release` frees either. Numbers come in from buffers of
//! the caller, with their count, and `mind_answer` writes into one.
//!
//! One moment: the caller passes what the room's four buffers held to `mind_moment`, reads the
//! six answers, the bearing the head turns to and the curiosity pay with `mind_answer`, and
//! tells the room all three. `mind_view` gives the page's view of that moment.
//!
//! Between two moments the caller tells the mind what reached its ear: an utterance by its
//! code (`mind_hear`), a sharp sound (`mind_scold`), or both for an utterance that is one.
//! `mind_genes` sets genes by name and `mind_move` tells of another room.
//!
//! A mind born here (`mind_new`, `mind_born`, and `mind_load` on the bytes of a brain alone)
//! draws the traits of its seed. A save keeps them, and a mind loaded from a save has those
//! it was saved with. The view of the first moment after a mind is made or loaded, and of
//! every `BORN_EVERY`th after it, tells them as `born`.
//!
//! The functions are written once for any brain behind `BrainPort`. `ModuleBrain` names the
//! brain the exported module is built on.

use crate::brain::{Answer, BrainPort};
use crate::brainview::BrainReading;
use crate::chance::Seeded;
use crate::mind::Mind;
use crate::placeholder::PlaceholderBrain;
use crate::room::{clock, sensed, to_mind, view_json, Buffers, HANDED};
use crate::state::is_save;
use crate::traits::Traits;
use std::alloc::{alloc, dealloc, Layout};

/// The brain behind the exported module: a placeholder, which is not a pet; with the feature
/// `core`, the Cadence core, whose newborn is the bytes the page ships (`mind_born`).
#[cfg(not(feature = "core"))]
pub type ModuleBrain = PlaceholderBrain;
#[cfg(feature = "core")]
pub type ModuleBrain = crate::core_brain::CoreBrain;

/// Floats `mind_answer` writes: the six slot answers, the bearing the head turns to, the
/// curiosity pay.
pub const ANSWER_FLOATS: usize = 8;

/// The share of a moment's surprise the usual surprise of the view takes (the mean the
/// reference's adapter for the page keeps).
pub const USUAL: f64 = 0.02;

/// One view in this many tells what the Mochi was born with, the first one among them (as the
/// reference's adapter for the page tells it).
pub const BORN_EVERY: u64 = 50;

/// A brain the module makes with no bytes given: a newborn of the module's own.
pub trait Newborn: BrainPort + Sized {
    /// The newborn for a seed, None where the module carries none.
    fn newborn(seed: u32) -> Option<Self>;
}

impl Newborn for PlaceholderBrain {
    fn newborn(_seed: u32) -> Option<Self> {
        Some(PlaceholderBrain)
    }
}

#[cfg(feature = "core")]
impl Newborn for crate::core_brain::CoreBrain {
    /// The module carries no brain of its own: `mind_new` gives 0 and the page sends the
    /// bytes of its `newborn.brain` to `mind_born`.
    fn newborn(_seed: u32) -> Option<Self> {
        None
    }
}

/// A mind and the answer of its last moment.
pub struct Pet<B: BrainPort> {
    pub mind: Mind<B, Seeded>,
    pub answer: Option<[f32; ANSWER_FLOATS]>,
    /// The map cells in view at the last moment, as the mind took them.
    lit: Vec<bool>,
    /// The brain's own surprise at the last moment, and the usual one.
    surprise: [f64; 2],
    /// The room's clock at the last moment given.
    time: Option<f64>,
    /// Moments given since the mind was made or loaded, and whether the view of the last one
    /// tells what the Mochi was born with.
    moments: u64,
    tells: bool,
    /// The brain view's reading (`crate::brainview`), made at the first moment, and what it
    /// read of the last moment.
    reading: Option<BrainReading>,
    brain_view: Option<String>,
}

impl<B: BrainPort> Pet<B> {
    fn around(mind: Mind<B, Seeded>) -> Self {
        Pet {
            mind,
            answer: None,
            lit: Vec::new(),
            surprise: [0.0; 2],
            time: None,
            moments: 0,
            tells: false,
            reading: None,
            brain_view: None,
        }
    }

    /// A mind around a brain, born from a seed: its call, its draws and its traits are the
    /// seed's.
    pub fn born(brain: B, seed: u32) -> Answer<Self> {
        let seed = seed as u64;
        Ok(Pet::around(Mind::with_traits(brain, HANDED, seed, Traits::born(seed))?))
    }

    /// A mind around the brain of these bytes (a newborn the page ships beside the module),
    /// born from a seed. None where the bytes are a save of a mind or no brain's.
    pub fn born_of(bytes: &[u8], seed: u32) -> Option<Self> {
        if is_save(bytes) {
            return None;
        }
        Pet::born(B::load(bytes)?, seed).ok()
    }

    /// A mind from bytes: a save of the mind, which has the traits it was saved with, or the
    /// bytes of a brain alone, which carry no seed and are born from the seed 0.
    pub fn loaded(bytes: &[u8]) -> Option<Self> {
        if is_save(bytes) {
            return Some(Pet::around(Mind::load(bytes, HANDED)?));
        }
        Pet::born_of(bytes, 0)
    }

    /// An utterance's code as the ear gives it.
    pub fn hear(&mut self, code: &[f32]) -> Answer<bool> {
        if code.len() != self.mind.repertoire.width || code.iter().any(|v| !v.is_finite()) {
            return Err(format!("a code of the ear holds {} numbers", self.mind.repertoire.width));
        }
        let code: Vec<f64> = code.iter().map(|v| *v as f64).collect();
        Ok(self.mind.hear(&code))
    }

    /// An utterance's code with the key of its spoken take (`voice/KEYS.md`); a key that is
    /// empty or no whole number of frames is passed over and the code heard alone.
    pub fn hear_take(&mut self, code: &[f32], key: &[f32]) -> Answer<bool> {
        if code.len() != self.mind.repertoire.width || code.iter().any(|v| !v.is_finite()) {
            return Err(format!("a code of the ear holds {} numbers", self.mind.repertoire.width));
        }
        let code: Vec<f64> = code.iter().map(|v| *v as f64).collect();
        Ok(self.mind.hear_take(&code, Some(key)))
    }

    /// A sharp sound reaches it, as a shout is: a fright with no hand in it, at the next moment.
    pub fn scold(&mut self) {
        self.mind.scold();
    }

    /// The player's hand knocks on the floor at a place of the room's floor (`x`, `z`, as the
    /// room's buffers give places); a place that is no number is passed over.
    pub fn knock(&mut self, x: f64, z: f64) {
        if x.is_finite() && z.is_finite() {
            self.mind.knock(to_mind([x, z]));
        }
    }

    /// Sets genes of the mind from JSON: an object of gene names and values (`Genes::given`),
    /// as a mind made with them has them (`Mind::set_genes`). A text that names no gene or
    /// gives a value of another kind changes no gene.
    pub fn genes(&mut self, text: &str) -> Answer<()> {
        let given = serde_json::from_str(text).map_err(|error| format!("genes are JSON ({error})"))?;
        let gene = self.mind.gene.given(&given)?;
        self.mind.set_genes(gene)
    }

    /// Another room: the map is emptied and keeps what it learned, and the next moment is the
    /// first on the new room's clock.
    pub fn moved(&mut self) -> Answer<()> {
        self.mind.move_room(HANDED)?;
        self.time = None;
        Ok(())
    }

    /// One moment on what the room's four buffers held.
    pub fn moment(&mut self, buffers: &Buffers) -> Answer<()> {
        let sensed = sensed(buffers, self.time)?;
        self.time = clock(buffers);
        let answers = self.mind.moment(&sensed)?;
        let mut out = [0.0f32; ANSWER_FLOATS];
        for (o, a) in out.iter_mut().zip(&answers) {
            *o = *a as f32;
        }
        out[ANSWER_FLOATS - 2] = self.mind.head_to() as f32;
        out[ANSWER_FLOATS - 1] = self.mind.curiosity_pay() as f32;
        self.answer = Some(out);
        let told = self.mind.brain.view_surprise().unwrap_or(0.0);
        self.surprise = [told, self.surprise[1] + USUAL * (told - self.surprise[1])];
        self.lit = sensed.lit;
        if self.reading.is_none() {
            let (populations, senses) = self.mind.brain.view_regions();
            self.reading = Some(BrainReading::new(&populations, &senses));
        }
        self.brain_view = match (self.reading.as_mut(), self.mind.brain.view_neural()) {
            (Some(reading), Some(neural)) if !reading.is_empty() => Some(reading.read(&neural).to_string()),
            _ => None,
        };
        self.tells = self.moments % BORN_EVERY == 0;
        self.moments += 1;
        Ok(())
    }

    /// The room's clock at the last moment given, in seconds: none before the first moment of
    /// a room.
    pub fn clock(&self) -> Option<f64> {
        self.time
    }

    /// The mind's view of the last moment for the page, as JSON.
    pub fn view(&self) -> String {
        let view = view_json(&self.mind, &self.lit, self.surprise, self.tells);
        match (&self.brain_view, view.strip_suffix('}')) {
            // the view is one JSON object: the brain's reading joins it as its last field
            (Some(brain), Some(open)) => format!("{open},\"brain\":{brain}}}"),
            _ => view,
        }
    }

    /// The mind and its brain as bytes.
    pub fn save(&mut self) -> Answer<Vec<u8>> {
        self.mind.save()
    }
}

const HEADER: usize = 8;

fn give(bytes: &[u8]) -> *mut u8 {
    let ptr = mind_buffer(bytes.len());
    if !ptr.is_null() {
        // SAFETY: `ptr` points at `bytes.len()` writable bytes from `mind_buffer`.
        unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    ptr
}

fn pet<'a>(m: *mut Pet<ModuleBrain>) -> Option<&'a mut Pet<ModuleBrain>> {
    // SAFETY: the caller passes a handle from this library that it has not dropped, or null.
    unsafe { m.as_mut() }
}

/// `count` values at `ptr`, none for a null pointer.
///
/// # Safety
/// `ptr` is null or points at `count` readable values.
unsafe fn slice<'a, T>(ptr: *const T, count: usize) -> &'a [T] {
    if ptr.is_null() || count == 0 {
        &[]
    } else {
        core::slice::from_raw_parts(ptr, count)
    }
}

/// A buffer of `len` bytes, aligned to 8. Free it with `mind_release`.
#[no_mangle]
pub extern "C" fn mind_buffer(len: usize) -> *mut u8 {
    let Some(size) = len.checked_add(HEADER) else {
        return core::ptr::null_mut();
    };
    let Ok(layout) = Layout::from_size_align(size, 8) else {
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
pub unsafe extern "C" fn mind_buffer_len(ptr: *const u8) -> usize {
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
pub unsafe extern "C" fn mind_release(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    let base = ptr.sub(HEADER);
    let len = (base as *const u64).read() as usize;
    if let Ok(layout) = Layout::from_size_align(len + HEADER, 8) {
        dealloc(base, layout);
    }
}

/// A mind around a newborn of the module's own, born from a seed: its call, its draws and
/// its traits are the seed's. Null where the module carries no newborn.
#[no_mangle]
pub extern "C" fn mind_new(seed: u32) -> *mut Pet<ModuleBrain> {
    match ModuleBrain::newborn(seed).and_then(|brain| Pet::born(brain, seed).ok()) {
        Some(pet) => Box::into_raw(Box::new(pet)),
        None => core::ptr::null_mut(),
    }
}

/// A mind around the brain of these bytes, born from a seed: a newborn that a page ships
/// beside the module becomes a Mochi of its own seed. Null where the bytes are a save of a
/// mind (`mind_load` reads those) or no brain's.
///
/// # Safety
/// `ptr` points at `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn mind_born(ptr: *const u8, len: usize, seed: u32) -> *mut Pet<ModuleBrain> {
    match Pet::born_of(slice(ptr, len), seed) {
        Some(pet) => Box::into_raw(Box::new(pet)),
        None => core::ptr::null_mut(),
    }
}

/// A mind from the bytes `mind_save` gave, with the traits it was saved with, or from the
/// bytes of a brain alone, born from the seed 0; null where they cannot be read.
///
/// # Safety
/// `ptr` points at `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn mind_load(ptr: *const u8, len: usize) -> *mut Pet<ModuleBrain> {
    match Pet::loaded(slice(ptr, len)) {
        Some(pet) => Box::into_raw(Box::new(pet)),
        None => core::ptr::null_mut(),
    }
}

/// Gives a mind back.
///
/// # Safety
/// `m` is null or a handle from this library that has not been dropped.
#[no_mangle]
pub unsafe extern "C" fn mind_drop(m: *mut Pet<ModuleBrain>) {
    if !m.is_null() {
        drop(Box::from_raw(m));
    }
}

/// An utterance reaches the ear: the `count` numbers of its code as the ear gives it. A code
/// of another length is passed over. The room is told of the voice by the caller.
///
/// # Safety
/// `code` points at `count` readable floats.
#[no_mangle]
pub unsafe extern "C" fn mind_hear(m: *mut Pet<ModuleBrain>, code: *const f32, count: usize) {
    if let Some(pet) = pet(m) {
        let _ = pet.hear(slice(code, count));
    }
}

/// An utterance reaches the ear with the key of its spoken take (`voice/KEYS.md`, the voice
/// module's `ear_key`): the `count` numbers of its code and the `key_count` numbers of its key,
/// whole frames of 26. A code of another length is passed over; a key that is empty or no whole
/// number of frames leaves the code heard alone.
///
/// # Safety
/// `code` points at `count` readable floats and `key` at `key_count`.
#[no_mangle]
pub unsafe extern "C" fn mind_hear_key(
    m: *mut Pet<ModuleBrain>,
    code: *const f32,
    count: usize,
    key: *const f32,
    key_count: usize,
) {
    if let Some(pet) = pet(m) {
        let _ = pet.hear_take(slice(code, count), slice(key, key_count));
    }
}

/// A sharp sound reaches the ear, as a shout is: a fright with no hand in it at the next
/// moment, at most one fright in the contract's `every` moments. An utterance that is a sharp
/// sound is told with `mind_hear` and then with this.
#[no_mangle]
pub extern "C" fn mind_scold(m: *mut Pet<ModuleBrain>) {
    if let Some(pet) = pet(m) {
        pet.scold();
    }
}

/// The player's hand knocks on the floor at the place `x`, `z` of the room's floor: something
/// sudden the orienting reflex reads at the next moment (gene `orient`).
#[no_mangle]
pub extern "C" fn mind_knock(m: *mut Pet<ModuleBrain>, x: f32, z: f32) {
    if let Some(pet) = pet(m) {
        pet.knock(x as f64, z as f64);
    }
}

/// Sets genes of the mind: `len` bytes of JSON, an object of gene names and values as the
/// reference takes them (`{"startle": 0, "taught_by": "player", "consolidation": null}`).
/// Gives 1 where every gene named was set, and 0 with no gene changed where the text cannot be
/// read, names no gene of the mind, gives a value of another kind, or the brain refuses its
/// recall consolidation. Genes are no part of a save: a caller sets them after `mind_new` or
/// `mind_load`.
///
/// # Safety
/// `text` points at `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn mind_genes(m: *mut Pet<ModuleBrain>, text: *const u8, len: usize) -> u32 {
    let Some(pet) = pet(m) else {
        return 0;
    };
    match core::str::from_utf8(slice(text, len)) {
        Ok(text) => pet.genes(text).is_ok() as u32,
        Err(_) => 0,
    }
}

/// Another room: the map is emptied and keeps what it learned, what was on the ear and where
/// the hand was are let go, and the next moment is the first on the new room's clock. A move
/// the brain refuses stops the module with the refusal.
#[no_mangle]
pub extern "C" fn mind_move(m: *mut Pet<ModuleBrain>) {
    let Some(pet) = pet(m) else {
        return;
    };
    if let Err(refusal) = pet.moved() {
        panic!("the mind's move stopped: {refusal}");
    }
}

/// One moment on what the room's four buffers held: `count` sense floats, `things` things in
/// view (14 floats each), `bytes` bytes of the mask of the map cells in view, `events_count`
/// events (3 floats each). A moment the brain refuses stops the module with the refusal.
///
/// # Safety
/// Each pointer points at as many readable values as its count says.
#[no_mangle]
pub unsafe extern "C" fn mind_moment(
    m: *mut Pet<ModuleBrain>,
    senses: *const f32,
    count: usize,
    seen: *const f32,
    things: usize,
    lit: *const u8,
    bytes: usize,
    events: *const f32,
    events_count: usize,
) {
    let Some(pet) = pet(m) else {
        return;
    };
    let buffers = Buffers {
        senses: slice(senses, count),
        seen: slice(seen, things * crate::room::SEEN_FLOATS),
        lit: slice(lit, bytes),
        events: slice(events, events_count * crate::room::EVENT_FLOATS),
    };
    if let Err(refusal) = pet.moment(&buffers) {
        panic!("the mind's moment stopped: {refusal}");
    }
}

/// Writes the answer of the last moment (the six slot answers, the bearing the head turns to,
/// the curiosity pay) and gives the number of floats written: none before the first moment.
///
/// # Safety
/// `out` points at `cap` writable floats.
#[no_mangle]
pub unsafe extern "C" fn mind_answer(m: *mut Pet<ModuleBrain>, out: *mut f32, cap: usize) -> usize {
    let Some(pet) = pet(m) else {
        return 0;
    };
    let Some(answer) = &pet.answer else {
        return 0;
    };
    if out.is_null() {
        return 0;
    }
    let n = cap.min(ANSWER_FLOATS);
    core::ptr::copy_nonoverlapping(answer.as_ptr(), out, n);
    n
}

/// The mind's view of the last moment, as a buffer of JSON. The view of the first moment
/// after the mind was made or loaded, and of every 50th after it, holds `born`: the traits
/// this Mochi was born with, the taste as a number by the name of the kind of toy.
#[no_mangle]
pub extern "C" fn mind_view(m: *mut Pet<ModuleBrain>) -> *mut u8 {
    match pet(m) {
        Some(pet) => give(pet.view().as_bytes()),
        None => core::ptr::null_mut(),
    }
}

/// The mind and its brain, as a buffer of bytes for `mind_load`; null where the brain gives
/// no bytes.
#[no_mangle]
pub extern "C" fn mind_save(m: *mut Pet<ModuleBrain>) -> *mut u8 {
    match pet(m).map(|pet| pet.save()) {
        Some(Ok(bytes)) => give(&bytes),
        _ => core::ptr::null_mut(),
    }
}
