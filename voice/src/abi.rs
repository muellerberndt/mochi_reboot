//! The crate as plain C functions, for WebAssembly (`wasm32-unknown-unknown`, no bindings
//! generator) and for `ctypes`. Samples, codes and keys cross as `f32`. A buffer the crate hands
//! out (`voice_say`, `voice_say_thin`, `word_speak`, `ear_log_mel`, `key_of_frames`) is released
//! with `buf_release` and its size in bytes.

use std::alloc::{alloc, dealloc, Layout};

use crate::ear::{self, Ear, Utterance, WIDTH};
use crate::key;
use crate::mel::{Frame, Stream, BANDS, RATE};
use crate::resample::resample;
use crate::speak::{speak_word, Speaker};
use crate::voice::{hear_own, say, Voice};
use crate::words;

fn layout(bytes: usize) -> Layout {
    Layout::from_size_align(bytes.max(1), 8).expect("a buffer's size")
}

/// A buffer of `bytes` bytes, aligned to 8. Null when there is no room.
#[no_mangle]
pub extern "C" fn buf_alloc(bytes: usize) -> *mut u8 {
    unsafe { alloc(layout(bytes)) }
}

/// Releases a buffer of `bytes` bytes from `buf_alloc` or from a function that hands one out.
///
/// # Safety
/// `ptr` is null or a buffer of exactly `bytes` bytes that this crate allocated.
#[no_mangle]
pub unsafe extern "C" fn buf_release(ptr: *mut u8, bytes: usize) {
    if !ptr.is_null() {
        dealloc(ptr, layout(bytes));
    }
}

/// Copies `values` into a new buffer and writes its address and length to the two outputs.
unsafe fn hand_out<T: Copy>(values: &[T], out_ptr: *mut *mut T, out_len: *mut u32) {
    let bytes = std::mem::size_of_val(values);
    let ptr = buf_alloc(bytes) as *mut T;
    if !ptr.is_null() {
        std::ptr::copy_nonoverlapping(values.as_ptr(), ptr, values.len());
    }
    *out_ptr = ptr;
    *out_len = if ptr.is_null() { 0 } else { values.len() as u32 };
}

/// An ear with the utterances it has finished.
pub struct Handle {
    ear: Ear,
    waiting: std::collections::VecDeque<Utterance>,
    level: f32,
    key: Vec<f32>,
}

/// A new ear for samples at `sample_rate` a second.
#[no_mangle]
pub extern "C" fn ear_new(sample_rate: f32) -> *mut Handle {
    let rate = if sample_rate.is_finite() && sample_rate >= 4000.0 { sample_rate as f64 } else { RATE };
    Box::into_raw(Box::new(Handle { ear: Ear::new(rate), waiting: Default::default(), level: 0.0, key: Vec::new() }))
}

/// Takes `len` mono samples at the ear's rate and returns the number of finished utterances
/// that wait to be taken.
///
/// # Safety
/// `handle` comes from `ear_new`; `ptr` holds `len` `f32`.
#[no_mangle]
pub unsafe extern "C" fn ear_push(handle: *mut Handle, ptr: *const f32, len: u32) -> u32 {
    let h = &mut *handle;
    let pcm = if ptr.is_null() { &[][..] } else { std::slice::from_raw_parts(ptr, len as usize) };
    h.waiting.extend(h.ear.push(pcm));
    h.waiting.len() as u32
}

/// Ends the utterance being heard at once and returns the number of finished utterances that
/// wait. For a clip pushed whole with nothing after it.
///
/// # Safety
/// `handle` comes from `ear_new`.
#[no_mangle]
pub unsafe extern "C" fn ear_flush(handle: *mut Handle) -> u32 {
    let h = &mut *handle;
    h.waiting.extend(h.ear.flush());
    h.waiting.len() as u32
}

/// Copies the oldest waiting utterance's code (208 `f32`) to `out_code_ptr` and returns its
/// duration in milliseconds. Returns 0 and writes nothing when none waits.
///
/// # Safety
/// `handle` comes from `ear_new`; `out_code_ptr` has room for 208 `f32`.
#[no_mangle]
pub unsafe extern "C" fn ear_take(handle: *mut Handle, out_code_ptr: *mut f32) -> u32 {
    let h = &mut *handle;
    match h.waiting.pop_front() {
        Some(u) => {
            std::ptr::copy_nonoverlapping(u.code.as_ptr(), out_code_ptr, WIDTH);
            h.level = u.level;
            h.key = u.key;
            (u.duration * 1000.0).round().max(1.0) as u32
        }
        None => 0,
    }
}

/// Values of the key of the utterance last taken with `ear_take`: `key_width()` a frame of the
/// key. 0 before the first utterance is taken.
///
/// # Safety
/// `handle` comes from `ear_new`.
#[no_mangle]
pub unsafe extern "C" fn ear_key_len(handle: *const Handle) -> u32 {
    (*handle).key.len() as u32
}

/// Copies the key of the utterance last taken with `ear_take` to `out_key_ptr`.
///
/// # Safety
/// `handle` comes from `ear_new`; `out_key_ptr` has room for `ear_key_len(handle)` `f32`.
#[no_mangle]
pub unsafe extern "C" fn ear_key(handle: *const Handle, out_key_ptr: *mut f32) {
    let key = &(*handle).key;
    std::ptr::copy_nonoverlapping(key.as_ptr(), out_key_ptr, key.len());
}

/// The key of `frames` log-mel frames (`frames * 13` `f64`, frame after frame): a new buffer of
/// `f32`, its address to `out_ptr_ptr` and its length in values to `out_len_ptr`.
///
/// # Safety
/// `frames_ptr` holds `frames * 13` `f64`; the two outputs are valid.
#[no_mangle]
pub unsafe extern "C" fn key_of_frames(frames_ptr: *const f64, frames: u32, out_ptr_ptr: *mut *mut f32, out_len_ptr: *mut u32) {
    let flat = std::slice::from_raw_parts(frames_ptr, frames as usize * BANDS);
    let own: Vec<Frame> = flat.chunks_exact(BANDS).map(|c| std::array::from_fn(|b| c[b])).collect();
    hand_out(&key::key(&own), out_ptr_ptr, out_len_ptr);
}

/// The likeness of two keys (`key::likeness`): `a_len` and `b_len` are their lengths in values.
///
/// # Safety
/// `a_ptr` holds `a_len` `f32` and `b_ptr` holds `b_len` `f32`.
#[no_mangle]
pub unsafe extern "C" fn key_likeness(a_ptr: *const f32, a_len: u32, b_ptr: *const f32, b_len: u32) -> f32 {
    let a = if a_ptr.is_null() { &[][..] } else { std::slice::from_raw_parts(a_ptr, a_len as usize) };
    let b = if b_ptr.is_null() { &[][..] } else { std::slice::from_raw_parts(b_ptr, b_len as usize) };
    key::likeness(a, b) as f32
}

/// Values of a frame of a key: 26.
#[no_mangle]
pub extern "C" fn key_width() -> u32 {
    key::WIDTH as u32
}

/// The mean level (nats, log power) of the utterance last taken with `ear_take`.
///
/// # Safety
/// `handle` comes from `ear_new`.
#[no_mangle]
pub unsafe extern "C" fn ear_level(handle: *const Handle) -> f32 {
    (*handle).level
}

/// The room's level as the ear tracks it (nats, log power).
///
/// # Safety
/// `handle` comes from `ear_new`.
#[no_mangle]
pub unsafe extern "C" fn ear_floor(handle: *const Handle) -> f32 {
    (*handle).ear.floor() as f32
}

/// Gates the ear for `seconds` of its own input from here.
///
/// # Safety
/// `handle` comes from `ear_new`.
#[no_mangle]
pub unsafe extern "C" fn ear_mute(handle: *mut Handle, seconds: f32) {
    (*handle).ear.mute(if seconds.is_finite() { seconds as f64 } else { 0.0 });
}

/// Releases an ear.
///
/// # Safety
/// `handle` is null or comes from `ear_new` and is not used again.
#[no_mangle]
pub unsafe extern "C" fn ear_drop(handle: *mut Handle) {
    if !handle.is_null() {
        drop(Box::from_raw(handle));
    }
}

/// One whole clip (`len` samples at `sample_rate`) heard as one utterance: its code (208 `f32`)
/// to `out_code_ptr`, its duration in milliseconds returned. Returns 0 and writes nothing for a
/// clip with no sound.
///
/// # Safety
/// `ptr` holds `len` `f32`; `out_code_ptr` has room for 208 `f32`.
#[no_mangle]
pub unsafe extern "C" fn ear_hear(ptr: *const f32, len: u32, sample_rate: f32, out_code_ptr: *mut f32) -> u32 {
    let pcm = std::slice::from_raw_parts(ptr, len as usize);
    match ear::hear(pcm, sample_rate as f64) {
        Some(u) => {
            std::ptr::copy_nonoverlapping(u.code.as_ptr(), out_code_ptr, WIDTH);
            (u.duration * 1000.0).round().max(1.0) as u32
        }
        None => 0,
    }
}

/// A Mochi voice's own sound (`len` samples at `sample_rate`, from `voice_say` with the same 7
/// voice parameters) heard by that voice's own ear: through the ear's front end on the voice's
/// band edges. The code (208 `f32`) goes to `out_code_ptr`, the duration in milliseconds is
/// returned, 0 for a clip with no sound. `ear_hear` is the ear every other sound is heard with.
///
/// # Safety
/// `ptr` holds `len` `f32`; `voice_params_ptr` holds 7 `f32`; `out_code_ptr` has room for 208
/// `f32`.
#[no_mangle]
pub unsafe extern "C" fn ear_hear_own(ptr: *const f32, len: u32, sample_rate: f32, voice_params_ptr: *const f32, out_code_ptr: *mut f32) -> u32 {
    let pcm = std::slice::from_raw_parts(ptr, len as usize);
    let mut params = [0.0f32; Voice::PARAMS];
    params.copy_from_slice(std::slice::from_raw_parts(voice_params_ptr, Voice::PARAMS));
    match hear_own(pcm, sample_rate as f64, &Voice::from_params(&params)) {
        Some(u) => {
            std::ptr::copy_nonoverlapping(u.code.as_ptr(), out_code_ptr, WIDTH);
            (u.duration * 1000.0).round().max(1.0) as u32
        }
        None => 0,
    }
}

/// The log-mel frames of `len` samples at `sample_rate`, read through the ear's streaming front
/// end: a new buffer of `frames * 13` `f64`, its address to `out_ptr_ptr` and the number of
/// frames to `out_frames_ptr`. For the parity check against the library.
///
/// # Safety
/// `ptr` holds `len` `f32`; the two outputs are valid.
#[no_mangle]
pub unsafe extern "C" fn ear_log_mel(ptr: *const f32, len: u32, sample_rate: f32, out_ptr_ptr: *mut *mut f64, out_frames_ptr: *mut u32) {
    let pcm = std::slice::from_raw_parts(ptr, len as usize);
    let audio = resample(pcm, sample_rate as f64, RATE);
    let mut stream = Stream::new();
    let mut flat: Vec<f64> = Vec::new();
    for &sample in &audio {
        if let Some(frame) = stream.push(sample) {
            flat.extend_from_slice(&frame);
        }
    }
    let mut count = 0u32;
    hand_out(&flat, out_ptr_ptr, &mut count);
    *out_frames_ptr = count / BANDS as u32;
}

/// The code of `frames` log-mel frames (`frames * 13` `f64`, frame after frame): 208 `f64` to
/// `out_code_ptr`. For the parity check against the library.
///
/// # Safety
/// `frames_ptr` holds `frames * 13` `f64`; `out_code_ptr` has room for 208 `f64`.
#[no_mangle]
pub unsafe extern "C" fn ear_code(frames_ptr: *const f64, frames: u32, out_code_ptr: *mut f64) {
    let flat = std::slice::from_raw_parts(frames_ptr, frames as usize * BANDS);
    let rows: Vec<Frame> = flat.chunks_exact(BANDS).map(|c| c.try_into().expect("a frame of 13 bands")).collect();
    let code = ear::code(&rows);
    std::ptr::copy_nonoverlapping(code.as_ptr(), out_code_ptr, WIDTH);
}

/// The voice of a seed: 7 `f32` to `out_params_ptr` (pitch in Hz, pitch range in semitones,
/// breathiness, vibrato rate in Hz, vibrato depth in semitones, formant shift, speed).
///
/// # Safety
/// `out_params_ptr` has room for 7 `f32`.
#[no_mangle]
pub unsafe extern "C" fn voice_from_seed(seed: u32, out_params_ptr: *mut f32) {
    let params = Voice::from_seed(seed).params();
    std::ptr::copy_nonoverlapping(params.as_ptr(), out_params_ptr, Voice::PARAMS);
}

/// One ear code (208 `f32`) said in a voice (7 `f32`, each held inside its limits): a new buffer
/// of samples at 24 kHz, its address to `out_ptr_ptr` and its length in samples to
/// `out_len_ptr`. The length is 0 for a code that cannot be said.
///
/// # Safety
/// `code_ptr` holds 208 `f32`; `voice_params_ptr` holds 7 `f32`; the two outputs are valid.
#[no_mangle]
pub unsafe extern "C" fn voice_say(code_ptr: *const f32, voice_params_ptr: *const f32, out_ptr_ptr: *mut *mut f32, out_len_ptr: *mut u32) {
    voice_say_thin(code_ptr, voice_params_ptr, 0.0, out_ptr_ptr, out_len_ptr)
}

/// `voice_say` at a thinness from 0 to 1. At 1 a band more than half an octave below the voice's
/// pitch is lowered by 2 nats an octave, 2 nats (9 dB) at most: less noise below the pitch, and a
/// round trip further from the code. At 0 the sound is `voice_say`'s.
///
/// # Safety
/// As `voice_say`.
#[no_mangle]
pub unsafe extern "C" fn voice_say_thin(code_ptr: *const f32, voice_params_ptr: *const f32, thin: f32, out_ptr_ptr: *mut *mut f32, out_len_ptr: *mut u32) {
    let code = std::slice::from_raw_parts(code_ptr, WIDTH);
    let mut params = [0.0f32; Voice::PARAMS];
    params.copy_from_slice(std::slice::from_raw_parts(voice_params_ptr, Voice::PARAMS));
    let samples = say(code, &Voice { thin, ..Voice::from_params(&params) });
    hand_out(&samples, out_ptr_ptr, out_len_ptr);
}

/// The made-up word of a seed, in letters (ASCII, no end mark): at most `max` bytes to
/// `out_text_ptr`, the number written returned. A word is at most 12 bytes.
///
/// # Safety
/// `out_text_ptr` has room for `max` bytes.
#[no_mangle]
pub unsafe extern "C" fn word_of(seed: u32, out_text_ptr: *mut u8, max: u32) -> u32 {
    let text = words::spell(&words::word_of(seed));
    let n = text.len().min(max as usize);
    std::ptr::copy_nonoverlapping(text.as_ptr(), out_text_ptr, n);
    n as u32
}

/// A word in letters (`len` bytes of UTF-8) said in the player's voice: a new buffer of samples
/// at 24 kHz, its address to `out_ptr_ptr` and its length in samples to `out_len_ptr`.
/// `variation_seed` 0 is the player's voice itself; any other seed varies its pitch, speed and
/// accent a little. The length is 0 for a text with no syllable.
///
/// # Safety
/// `text_ptr` holds `len` bytes; the two outputs are valid.
#[no_mangle]
pub unsafe extern "C" fn word_speak(text_ptr: *const u8, len: u32, variation_seed: u32, out_ptr_ptr: *mut *mut f32, out_len_ptr: *mut u32) {
    let bytes = std::slice::from_raw_parts(text_ptr, len as usize);
    let text = String::from_utf8_lossy(bytes);
    let samples = speak_word(&text, &Speaker::varied(variation_seed));
    hand_out(&samples, out_ptr_ptr, out_len_ptr);
}

/// Samples a second of the sound from `voice_say` and `word_speak`: 24000.
#[no_mangle]
pub extern "C" fn voice_rate() -> u32 {
    crate::voice::RATE as u32
}

/// Values of an ear code: 208.
#[no_mangle]
pub extern "C" fn ear_width() -> u32 {
    WIDTH as u32
}
