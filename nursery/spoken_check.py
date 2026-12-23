"""The kept takes of the repertoire and the likeness of spoken takes, checked on scripted takes
(`spoken.py`, `repertoire.py`).

    python nursery/spoken_check.py

No brain and no room. The takes are made-up log-mel frames: a word, the same word said slower
and cut at its start, and another word. Their codes for the brain are the frames laid on the
ear's 16 frames, as the ear lays an utterance. Each line states what must hold. Where
`voice/check/key.py` lies beside the nursery, the first lines hold the copies of `spoken.py`
against it.
"""
from __future__ import annotations

import importlib.util
import pathlib
import sys

import numpy as np

from contract import EAR
from repertoire import Repertoire
import spoken

HERE = pathlib.Path(__file__).resolve().parent
REFERENCE = HERE.parent / "voice" / "check" / "key.py"
held = failed = 0


def line(holds: bool, what: str) -> None:
    global held, failed
    held, failed = held + bool(holds), failed + (not holds)
    print(("holds   " if holds else "FAILS   ") + what)


def word(seed: int, frames: int = 44) -> np.ndarray:
    """A made-up word: log-mel frames that move smoothly, with quiet frames at both ends."""
    rng = np.random.default_rng(seed)
    body = np.cumsum(rng.normal(0.0, 1.0, (frames, EAR.bands)), axis=0)
    body = body - body.mean() + 10.0
    quiet = np.full((4, EAR.bands), body.min() - 14.0)
    return np.concatenate([quiet, body, quiet])


def stretched(frames: np.ndarray, factor: float, cut: int = 0, seed: int = 0) -> np.ndarray:
    """The same word said `factor` times as long, its first `cut` frames missing, a little noise."""
    n = len(frames)
    at = np.linspace(0, n - 1, int(round(n * factor)))
    out = np.stack([np.interp(at, np.arange(n), frames[:, b]) for b in range(frames.shape[1])], axis=1)
    return out[cut:] + np.random.default_rng(seed).normal(0.0, 0.3, out[cut:].shape)


def code_of(frames: np.ndarray) -> np.ndarray:
    """The code the brain takes: the frames laid on the ear's 16 frames."""
    at = np.linspace(0, len(frames) - 1, EAR.frames)
    laid = np.stack([np.interp(at, np.arange(len(frames)), frames[:, b]) for b in range(EAR.bands)], axis=1)
    return laid.reshape(-1)


def take(frames: np.ndarray):
    return code_of(frames), spoken.key_of(frames)


A, B = word(1), word(2)
A_SLOW, A_CUT, A_LATE = stretched(A, 1.3, seed=3), stretched(A, 1.0, cut=7, seed=4), stretched(A, 0.85, cut=3, seed=5)

def main() -> int:
    # -- the copies against the voice's reference
    if REFERENCE.exists():
        spec = importlib.util.spec_from_file_location("voice_key", REFERENCE)
        reference = importlib.util.module_from_spec(spec)
        sys.modules["voice_key"] = reference
        spec.loader.exec_module(reference)
        keys = [spoken.key_of(f) for f in (A, A_SLOW, A_CUT, B)]
        line(all(np.array_equal(k, reference.key_of(f)) for k, f in zip(keys, (A, A_SLOW, A_CUT, B))),
             "the key of a take is the voice's reference key, value for value")
        pairs = [(a, b) for a in keys for b in keys]
        line(max(abs(spoken.likeness(a, b) - reference.likeness(a, b)) for a, b in pairs) == 0.0,
             "the likeness of two takes is the voice's reference likeness")
        line(np.array_equal(spoken.likeness_to(keys[0], keys[1:]), reference.likeness_to(keys[0], keys[1:])),
             "one take against kept takes at once is the reference's")
    else:
        print("(no voice/check/key.py beside the nursery: the copies are not held against it)")

    # -- the takes themselves
    ka, ks, kc, kb = (spoken.key_of(f) for f in (A, A_SLOW, A_CUT, B))
    line(spoken.likeness(ka, ks) >= 0.75 and spoken.likeness(ka, kc) >= 0.75,
         f"a word said slower and the word cut at its start lie at {spoken.likeness(ka, ks):.2f} and "
         f"{spoken.likeness(ka, kc):.2f} of it: alike at 0.75")
    line(spoken.likeness(ka, kb) < 0.75, f"another word lies at {spoken.likeness(ka, kb):.2f}: apart")
    cosine = lambda a, b: float(np.dot(a, b) / (np.linalg.norm(a) * np.linalg.norm(b)))
    from contract import keyed
    c_cut = cosine(keyed(code_of(A)), keyed(code_of(A_CUT)))
    line(c_cut < 0.75, f"laid on 16 frames the cut take lies at a cosine of {c_cut:.2f} of the word: "
         "the codes take it for another word")

    # -- the repertoire with spoken takes
    r = Repertoire(EAR.width, 0)
    for f in (A, A_SLOW, A_CUT):
        r.hear(*take(f))
    line(len(r.codes) == 1 and r.depth[0] > 2.9 and len(r.takes[0]) == 3,
         "three spoken takes of one word make one trace, about 3 deep, that keeps the three takes")
    r.hear(*take(B))
    line(len(r.codes) == 2 and len(r.takes[1]) == 1 and r.last == 1,
         "a spoken take of another word begins a trace of its own")
    for seed in range(6):
        r.hear(*take(stretched(A, 1.0 + 0.05 * seed, seed=10 + seed)))
    line(len(r.takes[0]) == r.kept == 4 and r.depth[0] > 8.0,
         "a trace keeps the last 4 spoken takes of its word")

    plain = Repertoire(EAR.width, 0)
    for f in (A, A_SLOW, A_CUT):
        plain.hear(code_of(f))
    line(len(plain.codes) == 2 and all(len(t) == 0 for t in plain.takes),
         "the same three takes with no key, compared by the cosine of their codes, make two traces")
    r.hear(code_of(A))
    line(r.last == 0 and len(r.takes[0]) == 4, "a take with no key joins the trace its code is like, and adds no kept take")

    # -- what a save keeps
    copy = Repertoire(EAR.width, 0)
    copy.restore(r.arrays())
    line(len(copy.takes) == len(r.takes)
         and all(len(a) == len(b) and all(np.array_equal(x, y) for x, y in zip(a, b)) for a, b in zip(copy.takes, r.takes)),
         "a saved repertoire comes back with every kept take")
    old = {k: v for k, v in r.arrays().items() if not k.startswith("take")}
    copy.restore(old)
    line(len(copy.takes) == len(copy.codes) and not any(copy.takes),
         "a repertoire saved with no kept takes comes back with none")

    # -- the traces stay in step with their takes
    small = Repertoire(EAR.width, 0, traces=3)
    for seed in range(5):
        small.hear(*take(word(20 + seed)))
    line(len(small.codes) == len(small.takes) == 3 and all(len(t) == 1 for t in small.takes),
         "a trace that goes for a new one takes its kept takes with it")

    print(f"{held} of {held + failed} hold")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
