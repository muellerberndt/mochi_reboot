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
//! The functions are written once for any brain behind `BrainPort`. `ModuleBrain` names the
//! brain the exported module is built on.

use crate::brain::{Answer, BrainPort};
use crate::chance::Seeded;
use crate::mind::Mind;
use crate::placeholder::PlaceholderBrain;
use crate::room::{clock, sensed, view_json, Buffers, HANDED};
use crate::state::is_save;
use std::alloc::{alloc, dealloc, Layout};

/// The brain behind the exported module: a placeholder. A module built on it is not a pet.
pub type ModuleBrain = PlaceholderBrain;

/// Floats `mind_answer` writes: the six slot answers, the bearing the head turns to, the
/// curiosity pay.
pub const ANSWER_FLOATS: usize = 8;

/// The share of a moment's surprise the usual surprise of the view takes (the mean the
/// reference's adapter for the page keeps).
pub const USUAL: f64 = 0.02;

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
}

impl<B: BrainPort> Pet<B> {
    fn around(mind: Mind<B, Seeded>) -> Self {
        Pet { mind, answer: None, lit: Vec::new(), surprise: [0.0; 2], time: None }
    }

    /// A mind around a brain, born from a seed.
    pub fn born(brain: B, seed: u32) -> Answer<Self> {
        Ok(Pet::around(Mind::new(brain, HANDED, seed as u64)?))
    }

    /// A mind from bytes: a save of the mind, or the bytes of a brain alone (a newborn the
    /// page ships beside the module), which carry no seed and are given the seed 0.
    pub fn loaded(bytes: &[u8]) -> Option<Self> {
        let mind = if is_save(bytes) {
            Mind::load(bytes, HANDED)?
        } else {
            Mind::new(B::load(bytes)?, HANDED, 0).ok()?
        };
        Some(Pet::around(mind))
    }

    /// An utterance's code as the ear gives it.
    pub fn hear(&mut self, code: &[f32]) -> Answer<bool> {
        if code.len() != self.mind.repertoire.width || code.iter().any(|v| !v.is_finite()) {
            return Err(format!("a code of the ear holds {} numbers", self.mind.repertoire.width));
        }
        let code: Vec<f64> = code.iter().map(|v| *v as f64).collect();
        Ok(self.mind.hear(&code))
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
        Ok(())
    }

    /// The mind's view of the last moment for the page, as JSON.
    pub fn view(&self) -> String {
        view_json(&self.mind, &self.lit, self.surprise)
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

/// A mind around a newborn of the module's own, born from a seed; null where the module
/// carries none.
#[no_mangle]
pub extern "C" fn mind_new(seed: u32) -> *mut Pet<ModuleBrain> {
    match ModuleBrain::newborn(seed).and_then(|brain| Pet::born(brain, seed).ok()) {
        Some(pet) => Box::into_raw(Box::new(pet)),
        None => core::ptr::null_mut(),
    }
}

/// A mind from the bytes `mind_save` gave, or from the bytes of a brain alone; null where
/// they cannot be read.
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

/// The mind's view of the last moment, as a buffer of JSON.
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
