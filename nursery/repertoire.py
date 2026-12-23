"""The repertoire: the few heard sounds a Mochi takes up as words of its own.

Every utterance that reaches the ear leaves a trace. An utterance like an earlier one (cosine
`agree` between their keys, `contract.keyed`: on the word table, of 24 words heard 40 times
each in mixed order, 94 hearings of 100 fall into the largest trace of their word and 3 into a
trace of another word) deepens that trace by one and moves it toward the new take; every other
trace fades by `fade`. At each hearing the trace heard may be taken up as a word, with a
chance of `take` times its depth squared: a sound heard once is taken up once in ten thousand
hearings, and a sound heard thirty times in a row has been taken up by then in three lives of
five. A word taken up stays. The repertoire holds `most` words; a deeper trace taken up after that replaces the
shallowest word.

A spoken take (a hearing that comes with its key, `spoken.py`) is compared with the takes a
trace keeps: the last `kept` spoken takes that joined it. It is like the trace whose nearest
kept take lies at a likeness of `spoken_agree` or more, the warped likeness of the voice's ear,
which pairs the frames of two takes said a little faster or cut a little apart. A spoken take
like no trace that keeps takes is compared as a take with no key is. A take with no key (a
code alone) is compared by the cosine of the keyed codes. The code of a trace, which the brain
and the voice take, is the mean of the codes that joined it in either case: the brain sees no
key.

A born rule, with its constants. Learned: every trace, its depth and so which sounds become
words. The gene `repertoire=False` of the mind leaves it out, and the voice says what the
brain's records of bound moments give (`Brain.say`), which holds every heard sound alike.
"""
from __future__ import annotations

import numpy as np

from contract import keyed
from spoken import WIDTH, likeness_to


class Repertoire:
    def __init__(self, width: int, seed: int = 0, agree: float = 0.75, fade: float = 0.995,
                 take: float = 0.0001, most: int = 12, traces: int = 64, kept: int = 4,
                 spoken_agree: float = 0.75) -> None:
        self.width, self.agree, self.fade, self.take = int(width), agree, fade, take
        self.kept, self.spoken_agree = int(kept), float(spoken_agree)
        self.most, self.traces = int(most), int(traces)
        self.rng = np.random.default_rng((seed, 77))
        self.codes = np.zeros((0, self.width))     # each trace as the brain takes it
        self.keys = np.zeros((0, self.width))      # and as it is compared (`contract.keyed`)
        self.depth = np.zeros(0)
        self.word = np.zeros(0, dtype=bool)
        self.takes: list[list[np.ndarray]] = []    # each trace's last spoken takes, (frames, WIDTH) each
        self.heard = 0
        self.last: int | None = None    # the trace of the last utterance heard
        self.follow: list = []          # memories kept trace by trace (`recall.py`)

    def _like(self, code: np.ndarray, key: np.ndarray | None = None) -> int | None:
        """The trace like `code`, None where none is. A spoken take (`key`) is first compared
        with the kept takes of the traces that keep any."""
        if not len(self.codes):
            return None
        if key is not None and len(key):
            likeness = np.full(len(self.codes), -np.inf)
            for k, takes in enumerate(self.takes):
                if takes:
                    likeness[k] = float(likeness_to(key, takes).max())
            k = int(likeness.argmax())
            if likeness[k] >= self.spoken_agree:
                return k
        key = keyed(code)
        if not key.any():
            return None
        cosine = (self.keys @ key) / (np.linalg.norm(self.keys, axis=1) + 1e-12)
        k = int(cosine.argmax())
        return k if cosine[k] >= self.agree else None

    def hear(self, code: np.ndarray, key: np.ndarray | None = None) -> bool:
        """One utterance heard, with the key of the spoken take where the ear gives one. Gives
        whether it was taken up as a word at this hearing."""
        code = np.asarray(code, dtype=float).reshape(-1)
        if key is not None:
            key = np.asarray(key, dtype=np.float32).reshape(-1, WIDTH)
            key = key if len(key) and np.isfinite(key).all() else None
        self.last = None
        if not code.any():
            return False
        self.heard += 1
        self.depth *= self.fade
        k = self._like(code, key)
        if k is None:
            if len(self.codes) >= self.traces:      # the shallowest trace that is no word goes
                spare = np.flatnonzero(~self.word)
                if not len(spare):
                    return False
                gone = int(spare[self.depth[spare].argmin()])
                keep = np.arange(len(self.codes)) != gone
                self.codes, self.keys, self.depth, self.word = (
                    self.codes[keep], self.keys[keep], self.depth[keep], self.word[keep])
                del self.takes[gone]
                for memory in self.follow:
                    memory.gone(gone)
            self.codes = np.concatenate([self.codes, code[None]])
            self.keys = np.concatenate([self.keys, keyed(code)[None]])
            self.depth = np.append(self.depth, 1.0)
            self.word = np.append(self.word, False)
            self.takes.append([])
            k = len(self.codes) - 1
            for memory in self.follow:
                memory.new()
        else:
            self.depth[k] += 1.0
            self.codes[k] += (code - self.codes[k]) / self.depth[k]
            self.keys[k] += (keyed(code) - self.keys[k]) / self.depth[k]
        if key is not None:
            self.takes[k] = (self.takes[k] + [key])[-self.kept:]
        self.last = k
        if self.word[k] or self.rng.random() >= min(1.0, self.take * self.depth[k] ** 2):
            return False
        words = np.flatnonzero(self.word)
        if len(words) >= self.most:
            least = int(words[self.depth[words].argmin()])
            if self.depth[least] >= self.depth[k]:
                return False
            self.word[least] = False
        self.word[k] = True
        return True

    def of(self, sound: np.ndarray) -> np.ndarray | None:
        """The word of the repertoire like `sound`, None where it is no word."""
        k = self._like(np.asarray(sound, dtype=float).reshape(-1))
        return self.codes[k].copy() if k is not None and self.word[k] else None

    def draw(self) -> np.ndarray | None:
        """A word of the repertoire, each with a chance by its depth; None where it holds none."""
        words = np.flatnonzero(self.word)
        if not len(words):
            return None
        depth = np.maximum(self.depth[words], 1e-9)
        return self.codes[int(self.rng.choice(words, p=depth / depth.sum()))].copy()

    def words(self) -> np.ndarray:
        return self.codes[self.word].copy()

    # -- what a saved Mochi keeps

    def arrays(self) -> dict:
        """The traces, and their kept takes one after another: `take_count` takes a trace,
        `take_frames` frames a take, `takes` their frames."""
        flat = [take for takes in self.takes for take in takes]
        return {"codes": self.codes, "keys": self.keys, "depth": self.depth, "word": self.word,
                "heard": np.array(self.heard),
                "take_count": np.array([len(takes) for takes in self.takes], dtype=np.int64),
                "take_frames": np.array([len(take) for take in flat], dtype=np.int64),
                "takes": (np.concatenate(flat) if flat else np.zeros((0, WIDTH))).astype(np.float32)}

    def restore(self, arrays: dict) -> None:
        self.codes = np.asarray(arrays["codes"], dtype=float).reshape(-1, self.width)
        self.keys = np.asarray(arrays["keys"], dtype=float).reshape(-1, self.width)
        self.depth = np.asarray(arrays["depth"], dtype=float)
        self.word = np.asarray(arrays["word"], dtype=bool)
        self.heard = int(arrays["heard"])
        self.takes = [[] for _ in range(len(self.codes))]
        if "take_count" in arrays:          # a Mochi saved before spoken takes were kept has none
            frames = np.asarray(arrays["takes"], dtype=np.float32).reshape(-1, WIDTH)
            lengths = iter(np.asarray(arrays["take_frames"], dtype=np.int64))
            at = 0
            for k, count in enumerate(np.asarray(arrays["take_count"], dtype=np.int64)):
                for _ in range(int(count)):
                    n = int(next(lengths))
                    self.takes[k].append(frames[at:at + n].copy())
                    at += n
