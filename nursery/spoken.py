"""The likeness of two spoken takes of a word: the key of the voice crate's ear and its warped
likeness (`voice/KEYS.md`; the reference is `voice/check/key.py`, and `spoken_check.py` holds
these copies against it).

A take is keyed at the ear's own frame rate, one frame of `WIDTH` values for every `POOL` frames
of 10 ms, at most `MOST` frames, so two takes of one word said a little faster or cut a little
apart lie on frames that a warped path pairs. The likeness is 1 for a key and itself, about 0 for
two keys with nothing in common, and never under -1. A born rule with its constants.
"""
from __future__ import annotations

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
