//! A brain's whole moment in Rust, the state kept here between moments: the core of the
//! Cadence library (release 1.0.0rc1) for one composed brain. The library's Python is the
//! reference: every part of a moment here computes what its Python computes, a brain's state
//! crosses as named arrays (`state`), and the checks run both side by side (`check/`). The same
//! source builds natively (a shared library the checks load, and an `rlib` for a native runner)
//! and to WebAssembly with its own memory (for a page, with no Python in the moment).
//!
//! Three doors lead to a brain: the typed API for Rust callers (`api::Animal`), the handles of
//! the C ABI below for a host outside Rust (`core_brain_new`, `core_brain_call`, ...), and
//! `core_call` for the checks that replay one call of one part. Every door makes its calls by
//! name on `parts::brain::Brain::call`. The crate starts no thread: a moment runs on the thread
//! that calls it.

pub mod api;
pub mod np;
pub mod parts;
pub mod rng;
pub mod state;
pub(crate) mod ziggurat;

// The compiled kernels of `cadence.fused` and `cadence.compiled`, one source with the browser
// module (`kernels/wasm`): the settle, the solve, the lessons' passes, the map's and the bound
// records' kernels, called here on the core's own arrays.
#[path = "kernels/common.rs"]
mod common;
pub(crate) use common::*;
#[path = "kernels/bound.rs"]
pub mod bound;
#[path = "kernels/fast.rs"]
pub mod fast;
#[path = "kernels/lesson.rs"]
pub mod lesson;
#[path = "kernels/map.rs"]
pub mod map;
#[path = "kernels/settle.rs"]
pub mod settle;

thread_local! {
    /// The kernels' scratch on this thread: the rooms lent to kernels and the rooms they gave
    /// back. A room keeps the largest size it was asked for and is never freed, so a thread's
    /// moments reuse the same warm memory; a kernel zeroes what it takes of it (`Scratch::take`).
    static ROOMS: std::cell::RefCell<(Vec<Vec<u128>>, Vec<Vec<u128>>)> =
        const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
}

/// Room of `n` bytes for a kernel's scratch, from this thread's rooms: the smallest returned
/// room that holds `n` bytes, else the largest, grown to them.
pub(crate) unsafe fn host_malloc(n: usize) -> *mut u8 {
    ROOMS.with(|rooms| {
        let mut rooms = rooms.borrow_mut();
        let (free, lent) = &mut *rooms;
        let words = n.div_ceil(16).max(1);
        let fits = free.iter().enumerate().filter(|(_, r)| r.len() >= words)
            .min_by_key(|(_, r)| r.len()).map(|(i, _)| i);
        let pick = fits.or_else(|| {
            free.iter().enumerate().max_by_key(|(_, r)| r.len()).map(|(i, _)| i)
        });
        let mut room = pick.map_or_else(Vec::new, |i| free.swap_remove(i));
        if room.len() < words {
            room.resize(words, 0);
        }
        let p = room.as_mut_ptr() as *mut u8;
        lent.push(room);
        p
    })
}

/// A room `host_malloc` lent, given back to this thread's rooms.
pub(crate) unsafe fn host_free(p: *mut u8) {
    if p.is_null() {
        return;
    }
    ROOMS.with(|rooms| {
        let mut rooms = rooms.borrow_mut();
        let (free, lent) = &mut *rooms;
        if let Some(i) = lent.iter().position(|r| std::ptr::eq(r.as_ptr() as *const u8, p)) {
            let room = lent.swap_remove(i);
            free.push(room);
        }
    })
}

pub(crate) fn trap() -> ! {
    std::process::abort()
}

/// The kernels' `exp`, `tanh` and square root: `np`'s, the platform's libm natively and musl's
/// in the browser.
#[inline(always)]
pub(crate) fn exp(x: f64) -> f64 {
    np::exp(x)
}
#[inline(always)]
pub(crate) fn tanh(x: f64) -> f64 {
    np::tanh(x)
}
#[inline(always)]
pub(crate) fn sqrt(x: f64) -> f64 {
    np::sqrt(x)
}

use state::{Array, Named};

/// The version a caller checks before it hands anything over.
pub const VERSION: u32 = 1;

#[no_mangle]
pub extern "C" fn core_version() -> u32 {
    VERSION
}

/// Room of `n` bytes the caller fills (a page writes its inputs there); released with
/// `core_release(room, n)`. Null where the memory holds no room of that size. In a WebAssembly
/// module the room may lie in memory the module grew for it: a host reads the module's memory
/// anew after every call (`check/wasm_host.mjs`).
#[no_mangle]
pub extern "C" fn core_buffer(n: usize) -> *mut u8 {
    let mut v: Vec<u8> = Vec::new();
    if v.try_reserve_exact(n.max(1)).is_err() {
        return std::ptr::null_mut();
    }
    v.resize(n.max(1), 0);
    let mut room = v.into_boxed_slice();
    let p = room.as_mut_ptr();
    std::mem::forget(room);
    p
}

/// # Safety
/// `p` and `n` are what `core_buffer`, or an output of this library, gave, released once.
#[no_mangle]
pub unsafe extern "C" fn core_release(p: *mut u8, n: usize) {
    if !p.is_null() {
        drop(Vec::from_raw_parts(p, n.max(1), n.max(1)));
    }
}

/// The caller's `n` bytes at `p`. A null pointer or a length of zero gives no bytes: a slice
/// is never made from a null pointer.
unsafe fn given<'a>(p: *const u8, n: usize) -> &'a [u8] {
    if p.is_null() || n == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(p, n)
    }
}

/// Hand `out`'s bytes to the caller: their address and length, released with
/// `core_release(address, length)`. The two cells the caller gives for them need no alignment.
unsafe fn give(mut out: Vec<u8>, at: *mut *mut u8, len: *mut usize) {
    let n = out.len();
    if out.is_empty() {
        out.push(0);  // a release of length 0 frees room of one byte
    }
    let mut boxed = out.into_boxed_slice();
    at.write_unaligned(boxed.as_mut_ptr());
    len.write_unaligned(n);
    std::mem::forget(boxed);
}

/// One primitive by name on named arrays, for the checks that hold the core's arithmetic
/// against NumPy's (`check/primitives.py`). Returns 0, or a negative code: -1 a name that is
/// no UTF-8 or a null pointer for the output, -2 input that is no named arrays, -3 a probe
/// that is unknown or whose input does not fit.
///
/// # Safety
/// The pointers are the caller's buffers of the given lengths.
#[no_mangle]
pub unsafe extern "C" fn core_probe(
    name: *const u8, name_len: usize, input: *const u8, input_len: usize, out: *mut *mut u8,
    out_len: *mut usize,
) -> i32 {
    if out.is_null() || out_len.is_null() {
        return -1;
    }
    let name = match std::str::from_utf8(given(name, name_len)) {
        Ok(x) => x,
        Err(_) => return -1,
    };
    let input = match Named::read(given(input, input_len)) {
        Ok(x) => x,
        Err(_) => return -2,
    };
    match probe(name, &input) {
        Ok(named) => {
            give(named.write(), out, out_len);
            0
        }
        Err(_) => -3,
    }
}

/// The most a probe counts: draws, rows, columns.
const MOST: usize = 1 << 24;

/// A count a probe is given: a whole number from zero to `MOST`.
fn whole(value: i64, name: &str) -> Result<usize, state::Error> {
    usize::try_from(value).ok().filter(|n| *n <= MOST)
        .ok_or_else(|| state::Error::Shape(name.to_string()))
}

fn count(input: &Named, name: &str) -> Result<usize, state::Error> {
    whole(input.i64(name)?, name)
}

fn generator(input: &Named) -> Result<rng::Pcg64, state::Error> {
    let s = input.u64s("state")?;
    let i = input.u64s("inc")?;
    if s.len() != 2 || i.len() != 2 {
        return Err(state::Error::Shape("state".into()));
    }
    Ok(rng::Pcg64 {
        state: ((s[0] as u128) << 64) | s[1] as u128,
        inc: ((i[0] as u128) << 64) | i[1] as u128,
        has_uint32: input.i64("has_uint32")? != 0,
        uinteger: input.i64("uinteger")? as u32,
    })
}

fn probe(name: &str, input: &Named) -> Result<Named, state::Error> {
    let mut out = Named::new();
    match name {
        "random" => {
            let mut g = generator(input)?;
            let n = count(input, "n")?;
            let draws: Vec<f64> = (0..n).map(|_| g.random()).collect();
            out.put("draws", Array::from_f64(&[n], &draws));
            out.put("after", Array::from_u64(&[2], &[(g.state >> 64) as u64, g.state as u64]));
        }
        "integers" => {
            let mut g = generator(input)?;
            let (low, high, n) = (input.i64("low")?, input.i64("high")?, count(input, "n")?);
            let draws: Vec<i64> = (0..n).map(|_| g.integers(low, high)).collect();
            out.put("draws", Array::from_i64(&[n], &draws));
        }
        "choice_p" => {
            let mut g = generator(input)?;
            let p = input.f64s("p")?;
            let n = count(input, "n")?;
            let draws: Vec<i64> = (0..n).map(|_| g.choice_p(&p) as i64).collect();
            out.put("draws", Array::from_i64(&[n], &draws));
        }
        "standard_normal" => {
            let mut g = generator(input)?;
            let n = count(input, "n")?;
            let draws: Vec<f64> = (0..n).map(|_| g.standard_normal()).collect();
            out.put("draws", Array::from_f64(&[n], &draws));
            out.put("after", Array::from_u64(&[2], &[(g.state >> 64) as u64, g.state as u64]));
        }
        "normal" => {
            let mut g = generator(input)?;
            let (loc, scale, n) = (input.f64("loc")?, input.f64("scale")?, count(input, "n")?);
            let draws: Vec<f64> = (0..n).map(|_| g.normal(loc, scale)).collect();
            out.put("draws", Array::from_f64(&[n], &draws));
        }
        "uniform" => {
            let mut g = generator(input)?;
            let (low, high, n) = (input.f64("low")?, input.f64("high")?, count(input, "n")?);
            let draws: Vec<f64> = (0..n).map(|_| g.uniform(low, high)).collect();
            out.put("draws", Array::from_f64(&[n], &draws));
        }
        "permutation" => {  // permutations of 0..m for each m of "sizes", one after another
            let mut g = generator(input)?;
            let mut draws = Vec::new();
            for m in input.i64s("sizes")? {
                let m = whole(m, "sizes")?;
                if draws.len() + m > MOST {
                    return Err(state::Error::Shape("sizes".into()));
                }
                draws.extend(g.permutation(m));
            }
            out.put("draws", Array::from_i64(&[draws.len()], &draws));
        }
        "world_mixed" => {  // the draws a world's moment interleaves: a permutation of the biters,
            // a plant's regrowth, two normals a word heard, a uniform, an integer
            let mut g = generator(input)?;
            let n = count(input, "n")?;
            let mut draws = Vec::new();
            for k in 0..n {
                draws.extend(g.permutation(k % 11).into_iter().map(|v| v as f64));
                draws.push(g.random());
                draws.push(g.normal(0.0, 0.25));
                draws.push(g.normal(0.0, 0.25));
                draws.push(g.uniform(1.0, 23.0));
                draws.push(g.integers(0, (k % 5) as i64 + 1) as f64);
                draws.push(g.standard_normal());
            }
            out.put("draws", Array::from_f64(&[draws.len()], &draws));
        }
        "seeded" => {  // `default_rng(tuple of integers)`: its state, then draws as "mixed"
            let g0 = rng::Pcg64::from_entropy(&input.u64s("entropy")?);
            out.put("state", Array::from_u64(&[2], &[(g0.state >> 64) as u64, g0.state as u64]));
            out.put("inc", Array::from_u64(&[2], &[(g0.inc >> 64) as u64, g0.inc as u64]));
            let mut g = g0;
            let n = count(input, "n")?;
            let mut draws = Vec::new();
            for k in 0..n {
                draws.push(g.integers(0, (k % 9) as i64 + 1) as f64);
                draws.push(g.random());
            }
            out.put("draws", Array::from_f64(&[draws.len()], &draws));
        }
        "mixed" => {  // the draws a moment interleaves: random, integers, a 32-bit buffer
            let mut g = generator(input)?;
            let n = count(input, "n")?;
            let mut draws = Vec::new();
            for k in 0..n {
                draws.push(g.random());
                draws.push(g.integers(0, (k % 7) as i64 + 2) as f64);
            }
            out.put("draws", Array::from_f64(&[draws.len()], &draws));
        }
        "sum" => {
            let a = input.f64s("a")?;
            out.put("sum", Array::scalar_f64(np::sum(&a)));
            out.put("dot", Array::scalar_f64(np::dot(&a, &a)));
            out.put("mean", Array::scalar_f64(np::mean(&a)));
        }
        "elementwise" => {
            let (a, b) = (input.f64s("a")?, input.f64s("b")?);
            let (lo, hi) = (input.f64s("lo")?, input.f64s("hi")?);
            let n = a.len();
            if n == 0 || b.len() != n || lo.len() != n || hi.len() != n {
                return Err(state::Error::Shape("elementwise".into()));
            }
            let pick = |f: &dyn Fn(usize) -> f64| -> Vec<f64> { (0..n).map(f).collect() };
            out.put("maximum", Array::from_f64(&[n], &pick(&|i| np::maximum(a[i], b[i]))));
            out.put("minimum", Array::from_f64(&[n], &pick(&|i| np::minimum(a[i], b[i]))));
            out.put("clip", Array::from_f64(&[n], &pick(&|i| np::clip(a[i], lo[i], hi[i]))));
            out.put("max", Array::scalar_f64(np::max(&a)));
        }
        "sum_rows" => {  // a.sum(axis=0) of rows of `cols`
            let a = input.f64s("a")?;
            let cols = count(input, "cols")?;
            let sums = np::sum_rows(&a, cols);
            out.put("sums", Array::from_f64(&[sums.len()], &sums));
        }
        "tanh" => {  // np.tanh as NumPy's ufunc computes it, and the C library's
            let a = input.f64s("a")?;
            let ufunc: Vec<f64> = a.iter().map(|&x| np::tanh_ufunc(x)).collect();
            let libm: Vec<f64> = a.iter().map(|&x| np::tanh(x)).collect();
            out.put("ufunc", Array::from_f64(&[a.len()], &ufunc));
            out.put("libm", Array::from_f64(&[a.len()], &libm));
        }
        "einsum" => {  // each row of a against the same row of b, in both of einsum's orders
            let (rows, cols) = (count(input, "rows")?, count(input, "cols")?);
            let (a, b) = (input.f64s("a")?, input.f64s("b")?);
            let total = rows.checked_mul(cols);
            if total != Some(a.len()) || total != Some(b.len()) {
                return Err(state::Error::Shape("einsum".into()));
            }
            let row = |x: &[f64], r: usize| x[r * cols..(r + 1) * cols].to_vec();
            let dot: Vec<f64> = (0..rows).map(|r| np::einsum_dot(&row(&a, r), &row(&b, r))).collect();
            let fused: Vec<f64> =
                (0..rows).map(|r| np::einsum_fused(&row(&a, r), &row(&b, r))).collect();
            out.put("dot", Array::from_f64(&[rows], &dot));
            out.put("fused", Array::from_f64(&[rows], &fused));
        }
        "argpartition" => {
            let (rows, cols) = (count(input, "rows")?, count(input, "cols")?);
            let v = input.f64s("v")?;
            let kth = count(input, "kth")?;
            if rows.checked_mul(cols) != Some(v.len()) || (rows > 0 && kth >= cols) {
                return Err(state::Error::Shape("argpartition".into()));
            }
            let mut all = Vec::with_capacity(rows * cols);
            for r in 0..rows {
                all.extend(np::argpartition(&v[r * cols..(r + 1) * cols], kth)
                           .into_iter().map(|i| i as i64));
            }
            out.put("index", Array::from_i64(&[rows, cols], &all));
        }
        "matmul" => {
            let (a, b) = (input.get("a")?, input.get("b")?);
            let (n, k, m) = match (a.shape.as_slice(), b.shape.as_slice()) {
                (&[n, k], &[k2, m]) if k == k2 => (n, k, m),
                _ => return Err(state::Error::Shape("matmul".into())),
            };
            let product = np::matmul(&input.f64s("a")?, n, k, &input.f64s("b")?, m);
            out.put("product", Array::from_f64(&[n, m], &product));
        }
        "orders" => {  // the recall memory's: a run's maximum, running sum and stable order
            let v = input.f64s("v")?;
            let (x, y) = (input.f64s("x")?, input.f64s("y")?);
            if v.is_empty() {
                return Err(state::Error::Shape("orders".into()));
            }
            out.put("max", Array::scalar_f64(np::max(&v)));
            out.put("cumsum", Array::from_f64(&[v.len()], &np::cumsum(&v)));
            let order: Vec<i64> = np::argsort_stable(&v).into_iter().map(|i| i as i64).collect();
            out.put("argsort", Array::from_i64(&[v.len()], &order));
            let both: Vec<f64> = x.iter().zip(&y).map(|(&a, &b)| np::logaddexp(a, b)).collect();
            out.put("logaddexp", Array::from_f64(&[both.len()], &both));
        }
        _ => return Err(state::Error::Missing(name.to_string())),
    }
    Ok(out)
}

/// One call of a part's method (`parts::call`) on its state and arguments, both named arrays.
/// Returns 0 and the state after the call with what it returned, or a negative code: -1 a name
/// that is no UTF-8 or a null pointer for the output, -2 a state or arguments that are no named
/// arrays, -5 a refusal the Python raises as `ValueError` or `RuntimeError`, -3 a fault.
///
/// # Safety
/// The pointers are the caller's buffers of the given lengths.
#[no_mangle]
pub unsafe extern "C" fn core_call(
    part: *const u8, part_len: usize, method: *const u8, method_len: usize, state: *const u8,
    state_len: usize, args: *const u8, args_len: usize, out: *mut *mut u8, out_len: *mut usize,
) -> i32 {
    if out.is_null() || out_len.is_null() {
        return -1;
    }
    let text = |p: *const u8, n: usize| std::str::from_utf8(given(p, n));
    let (part, method) = match (text(part, part_len), text(method, method_len)) {
        (Ok(a), Ok(b)) => (a, b),
        _ => return -1,
    };
    let state = match Named::read(given(state, state_len)) {
        Ok(x) => x,
        Err(_) => return -2,
    };
    let args = match Named::read(given(args, args_len)) {
        Ok(x) => x,
        Err(_) => return -2,
    };
    match parts::call(part, method, &state, &args) {
        Ok(named) => {
            give(named.write(), out, out_len);
            0
        }
        Err(e) => {
            // a check's aid: with CADENCE_CORE_TRACE set, why the call was refused or faulted
            if std::env::var_os("CADENCE_CORE_TRACE").is_some() {
                eprintln!("core_call {part}.{method}: {e:?}");
            }
            if e.refused() { -5 } else { -3 }
        }
    }
}

// -- brains held between moments: a handle each, their state in the core ---------------------

use std::sync::{Mutex, MutexGuard};

/// What the handles hold, a slot each. A handle names its slot (its low 32 bits) and how many
/// times the slot was let go before (the bits above): the handle of a brain let go names no
/// brain, also after its slot holds another.
struct Slots<T> {
    held: Vec<(u32, Option<T>)>,
}

/// The times a slot is let go before it is retired: its handles stay positive.
const TURNS: u32 = i32::MAX as u32;

impl<T> Slots<T> {
    const fn new() -> Slots<T> {
        Slots { held: Vec::new() }
    }

    /// Takes `value` into a free slot: its handle, or None where no slot is left.
    fn put(&mut self, value: T) -> Option<i64> {
        let free = self.held.iter().position(|(turn, held)| held.is_none() && *turn < TURNS);
        let slot = match free {
            Some(slot) => slot,
            None if self.held.len() > u32::MAX as usize => return None,
            None => {
                self.held.push((0, None));
                self.held.len() - 1
            }
        };
        self.held[slot].1 = Some(value);
        Some(((self.held[slot].0 as i64) << 32) | slot as i64)
    }

    /// The slot `handle` names, where it holds what the handle was given for.
    fn slot(&self, handle: i64) -> Option<usize> {
        if handle < 0 {
            return None;
        }
        let (slot, turn) = ((handle & 0xFFFF_FFFF) as usize, (handle >> 32) as u32);
        match self.held.get(slot) {
            Some((held, Some(_))) if *held == turn => Some(slot),
            _ => None,
        }
    }

    fn get(&self, handle: i64) -> Option<&T> {
        self.slot(handle).and_then(|slot| self.held[slot].1.as_ref())
    }

    fn get_mut(&mut self, handle: i64) -> Option<&mut T> {
        self.slot(handle).and_then(|slot| self.held[slot].1.as_mut())
    }

    /// Lets go of what `handle` names. A handle that names nothing changes nothing.
    fn let_go(&mut self, handle: i64) {
        if let Some(slot) = self.slot(handle) {
            self.held[slot] = (self.held[slot].0 + 1, None);
        }
    }
}

static BRAINS: Mutex<Slots<parts::brain::Brain>> = Mutex::new(Slots::new());

/// The brains held. A thread that failed with them in hand leaves them as they stand.
fn brains() -> MutexGuard<'static, Slots<parts::brain::Brain>> {
    BRAINS.lock().unwrap_or_else(|failed| failed.into_inner())
}

/// A brain from its state (named arrays, `cadence_core.parts.brain.state_of`): its handle (0 or
/// more), or a negative code: -2 bytes that are no named arrays, -3 a state the core does not
/// take.
///
/// # Safety
/// `state` is the caller's buffer of `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn core_brain_new(state: *const u8, len: usize) -> i64 {
    let named = match Named::read(given(state, len)) {
        Ok(x) => x,
        Err(_) => return -2,
    };
    let brain = match parts::brain::Brain::import(&named) {
        Ok(x) => x,
        Err(e) => {
            // a check's aid: with CADENCE_CORE_TRACE set, why the state was not taken
            if std::env::var_os("CADENCE_CORE_TRACE").is_some() {
                eprintln!("core_brain_new: {e:?}");
            }
            return -3;
        }
    };
    brains().put(brain).unwrap_or(-3)
}

/// One method of a held brain (`live`, ...) on named arguments; 0 and what it returned, or a
/// negative code: -1 a name that is no UTF-8 or a null pointer for the output, -2 arguments
/// that are no named arrays, -5 a refusal the Python raises as `ValueError` or `RuntimeError`,
/// -4 a handle that holds no brain, -3 a fault.
///
/// # Safety
/// The pointers are the caller's buffers of the given lengths.
#[no_mangle]
pub unsafe extern "C" fn core_brain_call(
    handle: i64, method: *const u8, method_len: usize, args: *const u8, args_len: usize,
    out: *mut *mut u8, out_len: *mut usize,
) -> i32 {
    if out.is_null() || out_len.is_null() {
        return -1;
    }
    let method = match std::str::from_utf8(given(method, method_len)) {
        Ok(x) => x,
        Err(_) => return -1,
    };
    let args = match Named::read(given(args, args_len)) {
        Ok(x) => x,
        Err(_) => return -2,
    };
    let mut held = brains();
    let Some(brain) = held.get_mut(handle) else { return -4 };
    let mut named = Named::new();
    match brain.call(method, &args, &mut named) {
        Ok(()) => {
            give(named.write(), out, out_len);
            0
        }
        Err(e) => {
            // a check's aid: with CADENCE_CORE_TRACE set, why the call was refused or faulted
            if std::env::var_os("CADENCE_CORE_TRACE").is_some() {
                eprintln!("core_brain_call {method}: {e:?}");
            }
            // a refusal is the Python's ValueError or RuntimeError
            if e.refused() { -5 } else { -3 }
        }
    }
}

/// A held brain's whole state (named arrays), for a checkpoint, an inheritance or a panel; 0,
/// or a negative code: -1 a null pointer for the output, -4 a handle that holds no brain.
///
/// # Safety
/// `out` and `out_len` receive the caller's bytes, released with `core_release`.
#[no_mangle]
pub unsafe extern "C" fn core_brain_export(handle: i64, out: *mut *mut u8, out_len: *mut usize) -> i32 {
    if out.is_null() || out_len.is_null() {
        return -1;
    }
    let held = brains();
    let Some(brain) = held.get(handle) else { return -4 };
    let mut named = Named::new();
    brain.export(&mut named);
    give(named.write(), out, out_len);
    0
}

/// Let a held brain go. Its handle names no brain from here on.
#[no_mangle]
pub extern "C" fn core_brain_drop(handle: i64) {
    brains().let_go(handle);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A handle names its brain alone: let go, it names none, also after its slot is taken
    /// again; a handle above 32 bits is no other name of a low slot.
    #[test]
    fn a_handle_let_go_names_nothing() {
        let mut slots: Slots<&str> = Slots::new();
        let (a, b) = (slots.put("a").unwrap(), slots.put("b").unwrap());
        assert_eq!((a, b), (0, 1));
        assert_eq!(slots.get(a), Some(&"a"));
        slots.let_go(a);
        assert_eq!(slots.get(a), None);
        slots.let_go(a);  // twice: nothing
        let c = slots.put("c").unwrap();
        assert_eq!(c, 1 << 32);  // the slot of `a`, taken again
        assert_eq!((slots.get(a), slots.get(b), slots.get(c)), (None, Some(&"b"), Some(&"c")));
        *slots.get_mut(c).unwrap() = "d";
        assert_eq!(slots.get(c), Some(&"d"));
        for stray in [-1, i64::MIN, i64::MAX, 2, 1 | 1 << 32, c + (1 << 32), 1 << 40] {
            assert_eq!(slots.get(stray), None, "{stray}");
            slots.let_go(stray);
        }
        assert_eq!((slots.get(b), slots.get(c)), (Some(&"b"), Some(&"d")));
    }

    /// A slot let go as often as its handles can count is retired.
    #[test]
    fn a_slot_is_retired_at_its_last_turn() {
        let mut slots: Slots<u8> = Slots::new();
        slots.held.push((TURNS - 1, None));
        let last = slots.put(7).unwrap();
        assert_eq!(last, ((TURNS - 1) as i64) << 32);
        slots.let_go(last);
        let next = slots.put(8).unwrap();
        assert_eq!(next, 1);  // a slot of its own
        assert!(slots.get(last).is_none() && slots.get(next) == Some(&8));
    }

    /// No bytes come of a null pointer or of a length of zero.
    #[test]
    fn no_bytes_of_a_null_pointer() {
        let held = [1u8, 2, 3];
        unsafe {
            assert!(given(std::ptr::null(), 3).is_empty());
            assert!(given(held.as_ptr(), 0).is_empty());
            assert_eq!(given(held.as_ptr(), 3), [1, 2, 3]);
        }
    }

    /// One probe through the C functions, the two cells for the output at odd addresses.
    fn probed(name: &[u8], input: &[u8]) -> Result<Named, i32> {
        let mut cells = [0u8; 2 * std::mem::size_of::<usize>() + 2];
        unsafe {
            let at = cells.as_mut_ptr().add(1) as *mut *mut u8;
            let len = cells.as_mut_ptr().add(1 + std::mem::size_of::<usize>()) as *mut usize;
            let code = core_probe(name.as_ptr(), name.len(), input.as_ptr(), input.len(), at, len);
            if code != 0 {
                return Err(code);
            }
            let (p, n) = (at.read_unaligned(), len.read_unaligned());
            let named = Named::read(std::slice::from_raw_parts(p, n));
            core_release(p, n);
            Ok(named.unwrap())
        }
    }

    /// A probe answers through cells that are not aligned, and its output is released.
    #[test]
    fn a_probe_answers_through_unaligned_cells() {
        let mut input = Named::new();
        input.put("a", Array::from_f64(&[3], &[1.0, 2.0, 4.0]));
        let out = probed(b"sum", &input.write()).unwrap();
        assert_eq!(out.f64("sum").unwrap(), 7.0);
    }

    /// What does not fit is a code, never a fault of the process: a name that is no UTF-8,
    /// bytes that are no named arrays, an unknown probe, counts below zero or beyond `MOST`,
    /// rows that the data does not hold, and no cells for the output.
    #[test]
    fn a_probe_that_does_not_fit_is_a_code() {
        let empty = Named::new().write();
        assert_eq!(probed(&[0xFF, 0xFE], &empty).unwrap_err(), -1);
        assert_eq!(probed(b"sum", b"no arrays").unwrap_err(), -2);
        assert_eq!(probed(b"sum", &[]).unwrap_err(), -2);
        assert_eq!(probed(b"no such probe", &empty).unwrap_err(), -3);
        let mut state = Named::new();
        state.put("state", Array::from_u64(&[2], &[1, 2]));
        state.put("inc", Array::from_u64(&[2], &[3, 5]));
        state.put("has_uint32", Array::scalar_i64(0));
        state.put("uinteger", Array::scalar_i64(0));
        for n in [-1, i64::MIN, MOST as i64 + 1, i64::MAX] {
            let mut input = state.clone();
            input.put("n", Array::scalar_i64(n));
            assert_eq!(probed(b"random", &input.write()).unwrap_err(), -3, "{n}");
            input.put("sizes", Array::from_i64(&[2], &[3, n]));
            assert_eq!(probed(b"permutation", &input.write()).unwrap_err(), -3, "{n}");
        }
        let mut short = state.clone();
        short.put("state", Array::from_u64(&[1], &[1]));
        short.put("n", Array::scalar_i64(1));
        assert_eq!(probed(b"random", &short.write()).unwrap_err(), -3);
        let mut sizes = state.clone();
        sizes.put("sizes", Array::from_i64(&[2], &[MOST as i64, 1]));
        assert_eq!(probed(b"permutation", &sizes.write()).unwrap_err(), -3);
        let mut runs = Named::new();
        runs.put("a", Array::from_f64(&[2], &[1.0, 2.0]));
        for name in ["b", "lo", "hi", "x", "y"] {
            runs.put(name, Array::from_f64(&[1], &[0.5]));
        }
        runs.put("v", Array::from_f64(&[0], &[]));
        assert_eq!(probed(b"elementwise", &runs.write()).unwrap_err(), -3);
        assert_eq!(probed(b"orders", &runs.write()).unwrap_err(), -3);
        let mut rows = Named::new();
        rows.put("v", Array::from_f64(&[4], &[3.0, 1.0, 2.0, 0.0]));
        for (r, c, kth) in [(2, 3, 1), (2, 2, 2), (-1, 2, 0), (1 << 62, 4, 0)] {
            rows.put("rows", Array::scalar_i64(r));
            rows.put("cols", Array::scalar_i64(c));
            rows.put("kth", Array::scalar_i64(kth));
            assert_eq!(probed(b"argpartition", &rows.write()).unwrap_err(), -3, "{r} {c} {kth}");
        }
        let name = b"sum";
        unsafe {
            let code = core_probe(name.as_ptr(), name.len(), empty.as_ptr(), empty.len(),
                                  std::ptr::null_mut(), std::ptr::null_mut());
            assert_eq!(code, -1);
            let code = core_call(name.as_ptr(), 3, name.as_ptr(), 3, empty.as_ptr(), empty.len(),
                                 empty.as_ptr(), empty.len(), std::ptr::null_mut(),
                                 std::ptr::null_mut());
            assert_eq!(code, -1);
        }
    }

    /// An output of no bytes is room of one byte, released with the length zero.
    #[test]
    fn an_output_of_no_bytes_is_released() {
        let (mut at, mut len) = (std::ptr::null_mut::<u8>(), 7usize);
        unsafe {
            give(Vec::new(), &mut at, &mut len);
            assert!(!at.is_null() && len == 0);
            core_release(at, len);
            let room = core_buffer(0);
            assert!(!room.is_null());
            core_release(room, 0);
            // room the memory does not hold is null, and a release of null is nothing
            for beyond in [usize::MAX, isize::MAX as usize] {
                assert!(core_buffer(beyond).is_null());
            }
            core_release(std::ptr::null_mut(), 16);
            let room = core_buffer(5);
            std::slice::from_raw_parts_mut(room, 5).copy_from_slice(b"abcde");
            assert_eq!(given(room, 5), b"abcde");
            core_release(room, 5);
        }
    }

    /// A handle that holds no brain is a code at every door, and bytes that are no state make
    /// no brain.
    #[test]
    fn a_handle_that_holds_no_brain_is_a_code() {
        let empty = Named::new().write();
        let name = b"layout";
        let (mut at, mut len) = (std::ptr::null_mut::<u8>(), 0usize);
        for handle in [-1, i64::MAX, 1 << 40, (1 << 32) | 7] {
            unsafe {
                let code = core_brain_call(handle, name.as_ptr(), name.len(), empty.as_ptr(),
                                           empty.len(), &mut at, &mut len);
                assert_eq!(code, -4, "{handle}");
                assert_eq!(core_brain_export(handle, &mut at, &mut len), -4, "{handle}");
            }
            core_brain_drop(handle);
        }
        unsafe {
            assert_eq!(core_brain_new(b"no state".as_ptr(), 8), -2);
            assert_eq!(core_brain_new(std::ptr::null(), 8), -2);
            assert_eq!(core_brain_new(empty.as_ptr(), empty.len()), -3);
            assert_eq!(core_brain_export(0, std::ptr::null_mut(), std::ptr::null_mut()), -1);
        }
    }
}
