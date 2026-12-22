"""The key of an utterance and the likeness of two keys in plain numpy, against the Rust crate.

    python check/key.py [--lib PATH] [--corrupt]

``key_of`` and ``likeness`` are the reference of ``key::key`` and ``key::likeness`` (src/key.rs)
for a caller in Python. ``likeness_to`` compares one key with many at once and gives what
``likeness`` gives one by one. Run as a script, the three are checked on drawn frames against
the crate's ``key_of_frames`` and ``key_likeness``: the largest differences are printed, and the
run fails (exit status 1) when a key value differs by more than 1e-5 or a likeness by more than
1e-6. ``--lib`` is the native library (default: ``target/release`` beside this folder, or the
``MOCHI_VOICE_LIB`` variable). ``--corrupt`` adds 1e-4 to one value of a reference key and 1e-5
to one reference likeness before comparing: that run must fail. Needs numpy.
"""
from __future__ import annotations

import argparse
import ctypes
import os
from pathlib import Path

import numpy as np

BANDS = 13
MARGIN = 4              # frames of the stream kept before and after the ear's cut
POOL = 2                # frames of 10 ms pooled into one frame of a key, at the least
MOST = 50               # the most frames of a key
WIDTH = 2 * BANDS       # values of a frame of a key: 13 terms and their differences
FLOOR = 12.0            # nats under a pooled frame's loudest band at which its bands are floored
LEVEL = 0.3             # the weight of the first term, the frame's level
MOVES = 0.7             # the size of the differences beside the terms
REACH = 500             # thousandths of the length a frame may lie from its partner
ENDS = 100              # thousandths of a key's length a path may leave out at each end
SPARE = 2               # frames of a key a path may leave out at each end beside that share
KEY_TOLERANCE = 1e-5
LIKENESS_TOLERANCE = 1e-6


def key_of(frames) -> np.ndarray:
    """The key of an utterance from its log-mel frames, `(frames, 13)`, the kept frames of the
    stream before and after it among them: `(n, WIDTH)` as float32. No frames, or a value that
    is not finite, give an empty key."""
    x = np.asarray(frames, dtype=float).reshape(-1, BANDS)
    if len(x) == 0 or not np.isfinite(x).all():
        return np.zeros((0, WIDTH), dtype=np.float32)
    pool = max(POOL, -(-len(x) // MOST))
    x = np.stack([x[i:i + pool].mean(axis=0) for i in range(0, len(x), pool)])
    x = np.maximum(x, x.max(axis=1, keepdims=True) - FLOOR)
    k, b = np.arange(BANDS)[:, None], np.arange(BANDS)[None, :]
    table = np.sqrt(np.maximum(k, 1)) * np.sqrt(2.0 / BANDS) * np.cos(np.pi * k * (b + 0.5) / BANDS)
    table[0] = LEVEL * np.sqrt(1.0 / BANDS)
    terms = x @ table.T
    terms = terms - terms.mean(axis=0, keepdims=True)
    n = len(terms)
    at = lambda t: terms[np.clip(np.arange(n) + t, 0, n - 1)]
    moves = (at(1) - at(-1) + 2.0 * (at(2) - at(-2))) / 10.0
    steady, moving = float((terms ** 2).sum()), float((moves ** 2).sum())
    beside = MOVES * np.sqrt(steady / moving) if moving > 1e-12 else 0.0
    whole = (steady + beside * beside * moving) / n
    scale = 1.0 / np.sqrt(whole) if whole > 1e-18 else 0.0
    return (np.concatenate([terms, moves * beside], axis=1) * scale).astype(np.float32)


def likeness(a, b) -> float:
    """The likeness of two keys: 1 for a key and itself, about 0 for two keys with nothing in
    common, never under -1, and 0 where a key is empty."""
    a = np.asarray(a, dtype=float).reshape(-1, WIDTH)
    b = np.asarray(b, dtype=float).reshape(-1, WIDTH)
    n, m = len(a), len(b)
    if n == 0 or m == 0:
        return 0.0
    open_a, open_b = min(ENDS * n // 1000 + SPARE, n - 1), min(ENDS * m // 1000 + SPARE, m - 1)
    wide = max(REACH * (n - 1) * (m - 1) // 1000, n - 1, m - 1)
    d = ((a[:, None, :] - b[None, :, :]) ** 2).sum(axis=2)
    cost = np.full((n, m), np.inf)      # the least cost of a path to each pair of frames
    start = np.zeros((n, m))            # where that path began: its frame of `a` plus its frame of `b`
    best = np.inf
    for i in range(n):
        for j in range(m):
            if abs(i * (m - 1) - j * (n - 1)) > wide:
                continue
            offers = []                 # of two paths at one cost the one that began earlier
            if (j == 0 and i <= open_a) or (i == 0 and j <= open_b):
                offers.append((2.0 * d[i, j], i + j))
            if i > 0 and j > 0:
                offers.append((cost[i - 1, j - 1] + 2.0 * d[i, j], start[i - 1, j - 1]))
            if i > 0:
                offers.append((cost[i - 1, j] + d[i, j], start[i - 1, j]))
            if j > 0:
                offers.append((cost[i, j - 1] + d[i, j], start[i, j - 1]))
            if not offers:
                continue
            cost[i, j], start[i, j] = min(offers)
            if cost[i, j] < np.inf and ((i == n - 1 and j + open_b >= m - 1) or (j == m - 1 and i + open_a >= n - 1)):
                best = min(best, cost[i, j] / (i + j + 2 - start[i, j]))
    return max(1.0 - 0.5 * best, -1.0)


def likeness_to(key, others) -> np.ndarray:
    """The likeness of `key` to each key of `others`, as `likeness` gives it one by one: the
    paths of all of them are walked together."""
    a = np.asarray(key, dtype=float).reshape(-1, WIDTH)
    n = len(a)
    out = np.zeros(len(others))
    sizes = np.array([np.asarray(o).size // WIDTH for o in others], dtype=int)
    live = np.flatnonzero(sizes > 0)
    if n == 0 or len(live) == 0:
        return out
    m = sizes[live]
    most = int(m.max())
    b = np.zeros((len(live), most, WIDTH))
    for row, k in enumerate(live):
        b[row, :m[row]] = np.asarray(others[k], dtype=float).reshape(-1, WIDTH)
    open_a, open_b = min(ENDS * n // 1000 + SPARE, n - 1), np.minimum(ENDS * m // 1000 + SPARE, m - 1)
    wide = np.maximum(REACH * (n - 1) * (m - 1) // 1000, np.maximum(n - 1, m - 1))
    inf = np.inf
    before, before_from = np.full((len(live), most), inf), np.zeros((len(live), most))
    best = np.full(len(live), inf)
    for i in range(n):
        row, row_from = np.full((len(live), most), inf), np.zeros((len(live), most))
        d_row = ((a[i][None, None, :] - b) ** 2).sum(axis=2)
        inside_row = (np.arange(most)[None, :] < m[:, None]) & (np.abs(i * (m[:, None] - 1) - np.arange(most)[None, :] * (n - 1)) <= wide[:, None])
        for j in np.flatnonzero(inside_row.any(axis=0)):
            inside, d = inside_row[:, j], d_row[:, j]
            cost, start = np.full(len(live), inf), np.full(len(live), inf)

            def offer(c, f):
                better = (c < cost) | ((c == cost) & (f < start))
                cost[better], start[better] = c[better], f[better]

            if (j == 0 and i <= open_a) or i == 0:
                begins = inside & ((j == 0 and i <= open_a) | ((i == 0) & (j <= open_b)))
                offer(np.where(begins, 2.0 * d, inf), np.full(len(live), float(i + j)))
            if i > 0:
                if j > 0:
                    offer(before[:, j - 1] + 2.0 * d, before_from[:, j - 1])
                offer(before[:, j] + d, before_from[:, j])
            if j > 0:
                offer(row[:, j - 1] + d, row_from[:, j - 1])
            cost = np.where(inside, cost, inf)
            row[:, j], row_from[:, j] = cost, start
            ends = np.isfinite(cost) & (((i == n - 1) & (j + open_b >= m - 1)) | ((j == m - 1) & (i + open_a >= n - 1)))
            if ends.any():
                best[ends] = np.minimum(best[ends], cost[ends] / (i + j + 2 - start[ends]))
        before, before_from = row, row_from
    out[live] = np.maximum(1.0 - 0.5 * best, -1.0)
    return out


def find_library(given: str | None) -> Path:
    if given:
        return Path(given)
    if os.environ.get("MOCHI_VOICE_LIB"):
        return Path(os.environ["MOCHI_VOICE_LIB"])
    release = Path(__file__).resolve().parent.parent / "target" / "release"
    for name in ("libmochi_voice.dylib", "libmochi_voice.so", "mochi_voice.dll"):
        if (release / name).exists():
            return release / name
    raise SystemExit("no native library: run `cargo build --release` in voice/ or pass --lib")


def drawn_frames(rng: np.random.Generator, frames: int) -> np.ndarray:
    """Frames that move like a word: slow waves over time and bands on a level, a little noise,
    and here and there a stretch of a band with next to no sound in it, which the floor meets."""
    t, b = np.arange(frames)[:, None] / frames, np.arange(BANDS)[None, :] / BANDS
    x = -6.0 + 0.05 * rng.standard_normal((frames, BANDS))
    for _ in range(5):
        x = x + 1.5 * np.sin(6.3 * rng.uniform(0.5, 3.0) * t + rng.uniform(0, 6.3)) * np.cos(6.3 * rng.uniform(0.3, 2.5) * b + rng.uniform(0, 6.3))
    for _ in range(1 + frames // 12):
        first, band = rng.integers(0, frames), rng.integers(0, BANDS)
        x[first:first + rng.integers(1, 7), band] -= rng.uniform(10.0, 30.0)
    return x


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--lib")
    parser.add_argument("--corrupt", action="store_true")
    args = parser.parse_args()
    lib = ctypes.CDLL(str(find_library(args.lib)))
    floats, doubles = ctypes.POINTER(ctypes.c_float), ctypes.POINTER(ctypes.c_double)
    lib.key_of_frames.argtypes = [doubles, ctypes.c_uint32, ctypes.POINTER(floats), ctypes.POINTER(ctypes.c_uint32)]
    lib.key_of_frames.restype = None
    lib.key_likeness.argtypes = [floats, ctypes.c_uint32, floats, ctypes.c_uint32]
    lib.key_likeness.restype = ctypes.c_float
    lib.key_width.restype = ctypes.c_uint32
    lib.buf_release.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
    lib.buf_release.restype = None
    assert lib.key_width() == WIDTH

    def rust_key(frames: np.ndarray) -> np.ndarray:
        flat = np.ascontiguousarray(frames, dtype=np.float64).reshape(-1)
        ptr, count = floats(), ctypes.c_uint32()
        lib.key_of_frames(flat.ctypes.data_as(doubles), len(frames), ctypes.byref(ptr), ctypes.byref(count))
        out = np.ctypeslib.as_array(ptr, shape=(count.value,)).copy() if count.value else np.zeros(0, dtype=np.float32)
        lib.buf_release(ptr, 4 * count.value)
        return out.reshape(-1, WIDTH)

    def rust_likeness(a: np.ndarray, b: np.ndarray) -> float:
        a, b = np.ascontiguousarray(a, dtype=np.float32).reshape(-1), np.ascontiguousarray(b, dtype=np.float32).reshape(-1)
        return float(lib.key_likeness(a.ctypes.data_as(floats), len(a), b.ctypes.data_as(floats), len(b)))

    rng = np.random.default_rng(11)
    lengths = [1, 2, 3, 5, 9, 17, 24, 31, 40, 47, 58, 66, 73, 90, 2 * MOST, 2 * MOST + 1, 150, 308]
    words = [drawn_frames(rng, n) for n in lengths]
    # takes of the first words: said slower or faster, cut a little apart, a level laid on each band
    for n in (40, 58, 73):
        base = words[lengths.index(n)]
        for _ in range(3):
            pace = rng.uniform(0.8, 1.25)
            take = base[np.clip((np.arange(int(n * pace)) / pace).astype(int), 0, n - 1)]
            take = take[rng.integers(0, 4):len(take) - rng.integers(0, 6)] + rng.uniform(-1, 1, BANDS)[None, :]
            words.append(take + 0.2 * rng.standard_normal(take.shape))
    keys = [key_of(w) for w in words]
    key_apart = 0.0
    for w, k in zip(words, keys):
        own = rust_key(w)
        assert own.shape == k.shape, (own.shape, k.shape)
        if args.corrupt and k.size and key_apart == 0.0:
            k = k.copy()
            k[0, 0] += 1e-4
        key_apart = max(key_apart, float(np.abs(own - k).max()) if k.size else 0.0)
    likeness_apart, together_apart, pairs = 0.0, 0.0, 0
    low, high = 1.0, -1.0
    for i, a in enumerate(keys):
        together = likeness_to(a, keys)
        for j, b in enumerate(keys):
            if (i + j) % 3 and i != j:
                continue        # a third of the pairs one by one, and every key with itself
            mine = likeness(a, b)
            if args.corrupt and pairs == 0:
                mine += 1e-5
            likeness_apart = max(likeness_apart, abs(mine - rust_likeness(a, b)))
            together_apart = max(together_apart, abs(likeness(a, b) - together[j]))
            low, high = min(low, mine), max(high, mine)
            pairs += 1
    print(f"{len(keys)} keys of {min(len(k) for k in keys)} to {max(len(k) for k in keys)} frames from {min(lengths)} to {max(lengths)} frames of sound")
    print(f"a key value: the largest difference to the crate {key_apart:.2e} (allowed {KEY_TOLERANCE:.0e})")
    print(f"a likeness, {pairs} pairs from {low:.3f} to {high:.3f}: the largest difference to the crate {likeness_apart:.2e} (allowed {LIKENESS_TOLERANCE:.0e})")
    print(f"one key against many at once: the largest difference to one by one {together_apart:.2e}")
    good = key_apart <= KEY_TOLERANCE and likeness_apart <= LIKENESS_TOLERANCE and together_apart <= 1e-9
    print("the reference and the crate agree" if good else "the reference and the crate DIFFER")
    return 0 if good else 1


if __name__ == "__main__":
    raise SystemExit(main())
