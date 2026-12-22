"""The likeness measures on recorded voices.

    python check/voices.py <heard_dir> <words.json> [--out numbers.json] [--parts pairs,across,traces,stream]
                           [--edge] [--takes N] [--words N]

``<heard_dir>`` holds ``clips.tsv`` and ``codes.bin`` as ``cargo run --release --example clips``
writes them from a folder of recorded clips (one folder a word, files named
``<speaker>_<rest>.wav``). ``<words.json>`` is the file beside the table of word codes; its
``mean_code`` is the table's mean. Needs numpy. Reads no sound and writes numbers only.

The clips compared are those the ear heard as ``one`` utterance; ``--edge`` takes those heard as
``edge`` as well (one utterance that an end of the clip cuts).

Two utterances are compared by their keys. A key is a code of the ear (16 frames of 13 bands)
with something taken out, at unit length:

    1   nothing
    2   a mean code
    4   each band's mean over the 16 frames
    5   a mean code, then each frame's mean over its 13 bands
    6   each band's mean over the 16 frames and each frame's mean over the 13 bands
    7   a level for each band (13 values), then each frame's mean over its 13 bands

The mean code of 2 and 5 and the band levels of 7 are the table's (``table``), those of the
speaker's other utterances, whether one or edge (``own``), or ones that start at the table's and
move a share of the way to each utterance of that speaker in the order of the stream
(``moving``, with the share: ``moving 0.005``).

The likeness of two keys is their cosine. With ``warped r`` after the measure it is the warped
likeness: one less a quarter of the least sum of squared distances of frames along a path from
the first frames to the last, a step in one key counted once and a step in both twice, no frame
of one key more than ``r`` frames from its partner. The straight path gives the cosine.

Parts:

    pairs    within one speaker, two takes of one word against two different words
    across   two speakers, one word against two different words
    traces   one take against traces of other takes: the word's own and the other words'
    stream   the repertoire's rule on a stream of one speaker's takes

A trace of several takes is the mean of their keys (``mean``), the takes themselves with the
nearest counting (``nearest``, in a stream the last ones: ``kept 4``), or under a warped
likeness the mean of the takes each laid on the trace along the path of the likeness (``laid``).
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np

FRAMES, BANDS = 16, 13
WIDTH = FRAMES * BANDS
BINS = 2000             # a cosine falls into one of these, from -1 to 1
SILENT = 1.5            # nats above digital silence under which a room counts as digital silence
MANY = 20               # utterances a speaker needs for a mean of that speaker's own
SHORT = ["yes", "no", "up", "go", "on", "off", "stop", "sit", "dog", "cat", "bed"]
LEVELS = [0.3, 0.4, 0.5, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9]
SHARES = [0.05, 0.02, 0.01, 0.005]
FADE, MOST_TRACES = 0.995, 64
NONE = -1.0             # a level that turns no take away: the nearest trace takes it


# keys

def bands_out(x: np.ndarray) -> np.ndarray:
    """Each band's mean over the frames taken out. `x` is `(n, FRAMES, BANDS)`."""
    return x - x.mean(axis=1, keepdims=True)


def frames_out(x: np.ndarray) -> np.ndarray:
    """Each frame's mean over its bands taken out."""
    return x - x.mean(axis=2, keepdims=True)


def unit(keys: np.ndarray) -> np.ndarray:
    flat = keys.reshape(len(keys), -1)
    return flat / np.maximum(np.linalg.norm(flat, axis=1, keepdims=True), 1e-12)


def moving(values: np.ndarray, start: np.ndarray, rate: float) -> np.ndarray:
    """For each row in order the mean before it: from `start`, `rate` of the way to each row."""
    out = np.empty_like(values)
    mean = start.copy()
    for t in range(len(values)):
        out[t] = mean
        mean = mean + rate * (values[t] - mean)
    return out


def others(values: np.ndarray, fallback: np.ndarray) -> np.ndarray:
    """For each row the mean of the other rows; `fallback` where there is one row."""
    n = len(values)
    if n < 2:
        return np.broadcast_to(fallback, values.shape).copy()
    return (values.sum(axis=0, keepdims=True) - values) / (n - 1)


class Voices:
    """The utterances the ear cut from the clips, speaker by speaker in the order of a stream."""

    def __init__(self, heard: Path, table_json: Path, edge: bool = False) -> None:
        rows = [line.rstrip("\n").split("\t") for line in (heard / "clips.tsv").read_text().splitlines()[1:]]
        self.states: dict[str, int] = {}
        for row in rows:
            self.states[row[4]] = self.states.get(row[4], 0) + 1
        cut = [row for row in rows if row[4] in ("one", "edge")]
        codes = np.fromfile(heard / "codes.bin", dtype="<f4").astype(float).reshape(-1, WIDTH)
        assert len(codes) == len(cut), (len(codes), len(cut))
        room = np.array([float(row[7]) for row in cut])
        keep = room > SILENT
        self.silent = int((~keep).sum())
        cut = [row for row, k in zip(cut, keep) if k]
        self.lines = np.flatnonzero(keep)       # each utterance's place among those heard as one or edge
        self.codes = codes[keep]
        self.room = room[keep]
        self.all_speakers = len({row[0] for row in rows})
        self.word_names = sorted({row[1] for row in rows})
        names = sorted({row[0] for row in cut})
        index = {name: k for k, name in enumerate(names)}
        self.speaker = np.array([index[row[0]] for row in cut])
        self.word = np.array([self.word_names.index(row[1]) for row in cut])
        self.frames = np.array([int(row[5]) for row in cut])
        self.level = np.array([float(row[6]) for row in cut])
        self.whole = np.array([row[4] == "one" for row in cut])
        self.taken = self.whole | edge          # the utterances compared
        # the lines of one speaker lie together, in the order of that speaker's stream
        starts = np.flatnonzero(np.diff(self.speaker, prepend=-1))
        self.spans = list(zip(starts, list(starts[1:]) + [len(cut)]))
        self.table_mean = np.array(json.loads(table_json.read_text())["mean_code"], dtype=float)
        self.rows = [a + np.flatnonzero(self.taken[a:b]) for a, b in self.spans]    # compared, by speaker
        self.heard = np.array([b - a for a, b in self.spans])                         # utterances a speaker
        self._keys: dict[str, np.ndarray] = {}

    def keys(self, measure: str) -> np.ndarray:
        """The keys of every utterance under `measure`, `(n, WIDTH)` at unit length."""
        if measure in self._keys:
            return self._keys[measure]
        x = self.codes
        number, _, mean = measure.partition(" ")
        kind, _, rate = mean.partition(" ")
        if number in ("2", "5"):
            if kind == "table":
                x = x - self.table_mean
            elif kind == "own":
                x = x - np.concatenate([others(x[a:b], self.table_mean) for a, b in self.spans])
            elif kind == "moving":
                x = x - np.concatenate([moving(x[a:b], self.table_mean, float(rate)) for a, b in self.spans])
            else:
                raise ValueError(measure)
        x = x.reshape(-1, FRAMES, BANDS)
        if number == "7":
            levels = x.mean(axis=1)
            table = self.table_mean.reshape(FRAMES, BANDS).mean(axis=0)
            if kind == "table":
                given = np.broadcast_to(table, levels.shape)
            elif kind == "own":
                given = np.concatenate([others(levels[a:b], table) for a, b in self.spans])
            elif kind == "moving":
                given = np.concatenate([moving(levels[a:b], table, float(rate)) for a, b in self.spans])
            else:
                raise ValueError(measure)
            x = x - given[:, None, :]
        if number in ("4", "6"):
            x = bands_out(x)
        if number in ("5", "6", "7"):
            x = frames_out(x)
        self._keys[measure] = unit(x)
        return self._keys[measure]


def warped(a: np.ndarray, b: np.ndarray, reach: int) -> np.ndarray:
    """The warped likeness of the unit keys `a` and `b`, each `(pairs, WIDTH)`."""
    a, b = a.reshape(-1, FRAMES, BANDS), b.reshape(-1, FRAMES, BANDS)
    inf = np.full(len(a), np.inf)
    aa, bb = (a * a).sum(axis=2), (b * b).sum(axis=2)
    cost: dict[tuple[int, int], np.ndarray] = {}
    for i in range(FRAMES):
        for j in range(max(0, i - reach), min(FRAMES, i + reach + 1)):
            d = aa[:, i] + bb[:, j] - 2 * (a[:, i] * b[:, j]).sum(axis=1)
            if i == 0 and j == 0:
                cost[i, j] = 2 * d
            else:
                cost[i, j] = np.minimum(np.minimum(cost.get((i - 1, j), inf), cost.get((i, j - 1), inf)) + d, cost.get((i - 1, j - 1), inf) + 2 * d)
    return 1.0 - 0.25 * cost[FRAMES - 1, FRAMES - 1]


def path_of(a: np.ndarray, b: np.ndarray, reach: int) -> list[tuple[int, int]]:
    """The path of the warped likeness of two keys: pairs of frames (of `a`, of `b`) from the
    first frames to the last."""
    a, b = a.reshape(FRAMES, BANDS), b.reshape(FRAMES, BANDS)
    d = ((a[:, None, :] - b[None, :, :]) ** 2).sum(axis=2)
    cost = np.full((FRAMES, FRAMES), np.inf)
    back = np.zeros((FRAMES, FRAMES), dtype=int)
    for i in range(FRAMES):
        for j in range(max(0, i - reach), min(FRAMES, i + reach + 1)):
            if i == 0 and j == 0:
                cost[i, j] = 2 * d[i, j]
                continue
            steps = (cost[i - 1, j] + d[i, j] if i else np.inf,
                     cost[i, j - 1] + d[i, j] if j else np.inf,
                     cost[i - 1, j - 1] + 2 * d[i, j] if i and j else np.inf)
            back[i, j] = int(np.argmin(steps))
            cost[i, j] = steps[back[i, j]]
    i = j = FRAMES - 1
    path = [(i, j)]
    while i or j:
        step = back[i, j]
        i, j = (i - 1, j) if step == 0 else ((i, j - 1) if step == 1 else (i - 1, j - 1))
        path.append((i, j))
    return path[::-1]


def laid(key: np.ndarray, trace: np.ndarray, reach: int) -> np.ndarray:
    """`key` laid on the frames of `trace`: for each frame of the trace the mean of the frames
    of the key that the path of their warped likeness pairs with it."""
    path = path_of(key, trace / max(float(np.linalg.norm(trace)), 1e-12), reach)
    frames = key.reshape(FRAMES, BANDS)
    out, count = np.zeros((FRAMES, BANDS)), np.zeros(FRAMES)
    for i, j in path:
        out[j] += frames[i]
        count[j] += 1
    return (out / count[:, None]).reshape(-1)


def trace_of(keys: np.ndarray, reach: int) -> np.ndarray:
    """A trace of `keys` in their order, each laid on the trace before it joins the mean."""
    trace = keys[0].copy()
    for n, key in enumerate(keys[1:], start=2):
        trace = trace + (laid(key, trace, reach) - trace) / n
    return trace


class Rule:
    """A measure and a way to compare: `"6"`, `"5 own"`, `"6 warped 2"`, `"7 moving 0.02 warped 2"`."""

    def __init__(self, text: str) -> None:
        self.text = text
        self.measure, _, reach = text.partition(" warped ")
        self.reach = int(reach) if reach else 0

    def pairs(self, keys: np.ndarray, i: np.ndarray, j: np.ndarray) -> np.ndarray:
        """The likeness of rows `i` and rows `j` of `keys`, pair by pair."""
        if not self.reach:
            return np.einsum("ij,ij->i", keys[i], keys[j])
        out = np.empty(len(i))
        for lo in range(0, len(i), 100_000):
            sl = slice(lo, lo + 100_000)
            out[sl] = warped(keys[i[sl]], keys[j[sl]], self.reach)
        return out

    def to(self, key: np.ndarray, traces: np.ndarray) -> np.ndarray:
        """The likeness of one key to each of `traces` (keys or means of keys)."""
        traces = traces / np.maximum(np.linalg.norm(traces, axis=1, keepdims=True), 1e-12)
        if not self.reach:
            return traces @ key
        return warped(np.broadcast_to(key, traces.shape), traces, self.reach)


NAMES = {
    "1": "1 the cosine of two codes",
    "2": "2 a mean code out",
    "4": "4 each band's mean out",
    "5": "5 a mean code and frame means out",
    "6": "6 band means and frame means out",
    "7": "7 band levels and frame means out",
}


def name_of(text: str) -> str:
    number, _, rest = text.partition(" ")
    if number not in NAMES:
        return text
    return NAMES[number] + (": " + rest if rest else "")


PAIRS = ["1", "2 table", "2 own", "2 moving 0.005", "4", "5 table", "5 own", "5 moving 0.005", "6",
         "7 table", "7 own", "7 moving 0.005", "7 moving 0.02", "7 moving 0.05",
         "6 warped 1", "6 warped 2", "6 warped 3", "5 own warped 2", "7 own warped 2", "7 moving 0.02 warped 2"]
# the level each measure is shown at by word, beside its level point: that of the table of made-up words
SHOWN = {"1": 0.9, "2 table": 0.7, "4": 0.65, "5 table": 0.8, "6": 0.75, "6 warped 2": 0.8}


# counts of cosines

def bin_at(level: float) -> int:
    return int(round((level + 1.0) * (BINS / 2)))


class Counts:
    """Likenesses of pairs of one word (`same`) and of two words (`different`), word by word."""

    def __init__(self, words: int) -> None:
        self.same = np.zeros((words, BINS))
        self.different = np.zeros((words, BINS))     # a pair counts under both of its words

    def add(self, cosines: np.ndarray, first: np.ndarray, second: np.ndarray) -> None:
        b = np.clip(((cosines + 1.0) * (BINS / 2)).astype(int), 0, BINS - 1)
        alike = first == second
        words = len(self.same)
        self.same += np.bincount(first[alike] * BINS + b[alike], minlength=words * BINS).reshape(words, BINS)
        for w in (first[~alike], second[~alike]):
            self.different += np.bincount(w * BINS + b[~alike], minlength=words * BINS).reshape(words, BINS)

    def below(self, level: float, words=None) -> float:
        """The share of pairs of one word under `level`: takes of one word called unlike."""
        h = self.same.sum(axis=0) if words is None else self.same[words].reshape(-1, BINS).sum(axis=0)
        return float(h[: bin_at(level)].sum() / max(h.sum(), 1))

    def above(self, level: float, words=None) -> float:
        """The share of pairs of two words at `level` or more: two words called alike."""
        h = self.different.sum(axis=0) if words is None else self.different[words].reshape(-1, BINS).sum(axis=0)
        return float(h[bin_at(level):].sum() / max(h.sum(), 1))

    def pairs(self, words=None) -> tuple[int, int]:
        if words is None:
            return int(self.same.sum()), int(self.different.sum() / 2)
        return int(self.same[words].sum()), int(self.different[words].sum())

    def level_point(self) -> tuple[float, float, float]:
        """The level where as many pairs of one word fall under as pairs of two words stand at
        or above, with both shares there."""
        s, d = self.same.sum(axis=0), self.different.sum(axis=0)
        under = np.concatenate([[0.0], np.cumsum(s)]) / max(s.sum(), 1)
        over = np.concatenate([np.cumsum(d[::-1])[::-1], [0.0]]) / max(d.sum(), 1)
        k = int(np.argmax(under >= over))
        return -1.0 + 2.0 * k / BINS, float(under[k]), float(over[k])

    def matched(self, share: float) -> tuple[float, float]:
        """The lowest level at which two words are called alike in `share` of pairs or fewer, and
        the share of pairs of one word under it."""
        d = self.different.sum(axis=0)
        over = np.concatenate([np.cumsum(d[::-1])[::-1], [0.0]]) / max(d.sum(), 1)
        level = -1.0 + 2.0 * int(np.argmax(over <= share)) / BINS
        return level, self.below(level)

    def order(self) -> float:
        """The chance that a pair of one word is more alike than a pair of two words."""
        s, d = self.same.sum(axis=0), self.different.sum(axis=0)
        under = np.cumsum(d) - d
        return float((s * (under + 0.5 * d)).sum() / max(s.sum() * d.sum(), 1))

    def quantile(self, kind: str, q: float) -> float:
        h = (self.same if kind == "same" else self.different).sum(axis=0)
        k = int(np.searchsorted(np.cumsum(h), q * h.sum()))
        return -1.0 + 2.0 * (min(k, BINS - 1) + 0.5) / BINS


def upper(n: int):
    return np.triu_indices(n, 1)


def table_of(counts: dict[str, Counts], listed: list[str], v: Voices, title: str, levels=None, shown=None) -> dict:
    """Prints what one population of pairs gives under each measure, and gives it as numbers.
    `levels` are the likenesses the shares are given at, `shown` the level of a measure in the
    table by word."""
    LEVELS, SHOWN = (levels or globals()["LEVELS"]), (globals()["SHOWN"] if shown is None else shown)
    same, different = counts[listed[0]].pairs()
    print(f"\n== {title} ({same} pairs of one word, {different} pairs of two words)")
    print(f"\n{'':58} one word                 two words")
    print(f"{'':58} 5 %    median  95 %     median  95 %    99 %     order")
    for m in listed:
        c = counts[m]
        print(f"{name_of(m):58} {c.quantile('same', 0.05):6.3f}  {c.quantile('same', 0.5):6.3f}  {c.quantile('same', 0.95):6.3f}"
              f"   {c.quantile('different', 0.5):6.3f}  {c.quantile('different', 0.95):6.3f}  {c.quantile('different', 0.99):6.3f}   {c.order():6.4f}")
    print("\ntakes of one word called unlike / two words called alike, at a likeness of")
    print(f"{'':58} " + "  ".join(f"{level:13.2f}" for level in LEVELS))
    for m in listed:
        c = counts[m]
        print(f"{name_of(m):58} " + "  ".join(f"{c.below(level):6.4f}/{c.above(level):6.4f}" for level in LEVELS))
    print(f"\n{'':58} level point            two words alike in " + ", ".join(f"{s}" for s in SHARES) + " of pairs: the level, one word unlike")
    for m in listed:
        c = counts[m]
        level, unlike, alike = c.level_point()
        print(f"{name_of(m):58} {level:5.3f}  {unlike:6.4f} {alike:6.4f}  " + "   ".join("{:5.3f} {:6.4f}".format(*c.matched(share)) for share in SHARES))
    short = [w for w in SHORT if w in v.word_names]
    print("\nby word: takes of the word called unlike / another word of the speaker called alike to it;")
    print("each measure at its level point, at the level that calls two words alike in 0.02 of pairs, and at the level it is given in the record")
    for group, words in (("the short words", short), ("every word", v.word_names)):
        print(f"\n{group}")
        print(f"{'':66} " + " ".join(f"{w:>13}" for w in words))
        print(f"{'pairs of one word':66} " + " ".join(f"{counts[listed[0]].pairs([v.word_names.index(w)])[0]:13d}" for w in words))
        for m in listed:
            levels = [counts[m].level_point()[0], counts[m].matched(0.02)[0]] + ([SHOWN[m]] if m in SHOWN else [])
            for level in levels:
                cells = ["{:6.4f}/{:6.4f}".format(counts[m].below(level, [v.word_names.index(w)]), counts[m].above(level, [v.word_names.index(w)])) for w in words]
                print(f"{name_of(m):58} {level:6.3f}  " + " ".join(cells))
    return {m: {
        "level point": counts[m].level_point(), "order": counts[m].order(),
        "unlike/alike": {str(level): (counts[m].below(level), counts[m].above(level)) for level in LEVELS},
        "matched": {str(share): counts[m].matched(share) for share in SHARES},
        "one word": [counts[m].quantile("same", q) for q in (0.05, 0.5, 0.95)],
        "two words": [counts[m].quantile("different", q) for q in (0.5, 0.95, 0.99)],
        "by word": {w: {"pairs": counts[m].pairs([k])[0],
                        "level point": (counts[m].level_point()[0], counts[m].below(counts[m].level_point()[0], [k]), counts[m].above(counts[m].level_point()[0], [k])),
                        "0.02": (counts[m].matched(0.02)[0], counts[m].below(counts[m].matched(0.02)[0], [k]), counts[m].above(counts[m].matched(0.02)[0], [k])),
                        **({"table": (SHOWN[m], counts[m].below(SHOWN[m], [k]), counts[m].above(SHOWN[m], [k]))} if m in SHOWN else {})}
                    for k, w in enumerate(v.word_names)},
    } for m in listed}


# parts

def part_pairs(v: Voices, out: dict, args) -> None:
    words = len(v.word_names)
    listed = [m for m in PAIRS if "warped" not in m or not args.edge or m == "6 warped 2"]
    for title, least in (("within one speaker: every speaker", 2), (f"within one speaker: speakers with {MANY} utterances or more", MANY)):
        counts = {m: Counts(words) for m in listed}
        by_speaker = {m: [] for m in listed}
        speakers = 0
        for rows, heard in zip(v.rows, v.heard):
            if len(rows) < 2 or heard < least:
                continue
            speakers += 1
            i, j = upper(len(rows))
            first, second = v.word[rows][i], v.word[rows][j]
            alike = first == second
            for m in listed:
                rule = Rule(m)
                cosines = rule.pairs(v.keys(rule.measure), rows[i], rows[j])
                counts[m].add(cosines, first, second)
                by_speaker[m].append((cosines[alike], cosines[~alike]))
        out[f"pairs, {title}"] = {"speakers": speakers, "measures": table_of(counts, listed, v, f"{title}: {speakers} speakers")}
        print("\nby speaker (those with 20 pairs of one word or more), each measure at its level point and at the level it is given in the")
        print("record: the share of pairs of one word called unlike (lower quartile, median, upper quartile over the speakers), and of two")
        print("words called alike")
        spread = {}
        for m in listed:
            for level in [counts[m].level_point()[0]] + ([SHOWN[m]] if m in SHOWN else []):
                shares = np.array([((s < level).mean(), (d >= level).mean()) for s, d in by_speaker[m] if len(s) >= 20 and len(d)])
                if len(shares):
                    q, p = np.percentile(shares[:, 0], [25, 50, 75]), np.percentile(shares[:, 1], [25, 50, 75])
                    print(f"{name_of(m):58} at {level:5.3f}  {len(shares):5d} speakers   {q[0]:6.4f} {q[1]:6.4f} {q[2]:6.4f}    {p[0]:6.4f} {p[1]:6.4f} {p[2]:6.4f}")
                    spread[f"{m} at {level:.3f}"] = {"speakers": len(shares), "unlike": q.tolist(), "alike": p.tolist()}
        out[f"pairs, {title}"]["by speaker"] = spread


def part_across(v: Voices, out: dict, args, each: int = 250, seed: int = 1) -> None:
    """Two speakers: one word against two words, on `each` utterances of every word drawn at
    random from the speakers with `MANY` utterances or more."""
    rng = np.random.default_rng(seed)
    held = [rows for rows, heard in zip(v.rows, v.heard) if heard >= MANY]
    if len(held) < 2:
        print(f"\n== across speakers: fewer than two speakers with {MANY} utterances or more")
        return
    many = np.concatenate(held)
    rows = np.concatenate([rng.permutation(many[v.word[many] == w])[:each] for w in range(len(v.word_names))])
    i, j = upper(len(rows))
    apart = v.speaker[rows][i] != v.speaker[rows][j]
    i, j = i[apart], j[apart]
    first, second = v.word[rows][i], v.word[rows][j]
    listed = [m for m in PAIRS if "warped" not in m] + ["6 warped 2"]
    counts = {m: Counts(len(v.word_names)) for m in listed}
    for m in listed:
        rule = Rule(m)
        keys = v.keys(rule.measure)
        if rule.reach:      # the warped likeness on a twentieth of the pairs
            pick = np.random.default_rng(seed).random(len(i)) < 0.05
            counts[m].add(rule.pairs(keys, rows[i[pick]], rows[j[pick]]), first[pick], second[pick])
        else:
            counts[m].add((keys[rows] @ keys[rows].T)[i, j], first, second)
    out["across speakers"] = table_of(counts, listed, v, f"across speakers: {len(rows)} utterances, {each} a word at the most, of speakers with {MANY} or more; each pair by two speakers")


def vocabulary(v: Voices, rows: np.ndarray, takes: int) -> dict[int, np.ndarray]:
    """The words of one speaker with `takes` takes or more: for each the rows of its takes."""
    words = v.word[rows]
    return {int(w): rows[words == w] for w in np.unique(words) if (words == w).sum() >= takes}


TRACES = [("1", [0.9]), ("2 table", [0.7]), ("4", [0.65]), ("5 table", [0.7, 0.8]), ("5 own", [0.4, 0.5]),
          ("6", [NONE, 0.5, 0.6, 0.65, 0.7, 0.75]), ("7 own", [0.5, 0.6]), ("7 moving 0.05", [0.5, 0.6]),
          ("6 warped 2", [NONE, 0.7, 0.75, 0.8, 0.85]), ("6 warped 3", [0.8, 0.85]), ("7 own warped 2", [0.8])]


def kinds_of(rule: Rule, depth: int) -> list[str]:
    """The traces a rule is tried with: the mean of the takes' keys, the takes themselves with
    the nearest counting, and under a warped likeness the mean of the takes laid on the trace."""
    if depth < 2:
        return ["mean"]
    return ["mean", "nearest"] + (["laid"] if rule.reach else [])


def part_traces(v: Voices, out: dict, args) -> None:
    """One take against traces. For a speaker with `--words` words of `--takes` takes or more,
    every word has a trace of other takes: the mean of their keys (`mean`), the takes
    themselves, the nearest counting (`nearest`), or the mean of the takes each laid on the
    trace (`laid`). The take heard is left out of its own word's trace. It is taken for the word
    of the nearest trace when their likeness is at the level or more, and for a new sound
    otherwise. With its own word's trace away it is a stranger: the last number is the share of
    takes that one of the other words' traces takes all the same. The level `NONE` turns no take
    away, and its row tells how often the nearest trace is the word's own."""
    takes, least = args.takes, args.words
    depths = [d for d in (1, 2, 4) if d < takes]
    words = len(v.word_names)
    short = [v.word_names.index(w) for w in SHORT if w in v.word_names]
    tally: dict[tuple, np.ndarray] = {}
    speakers = 0
    for rows in v.rows:
        vocab = vocabulary(v, rows, takes)
        if len(vocab) < least:
            continue
        speakers += 1
        names = list(vocab)
        for m, levels in TRACES:
            rule = Rule(m)
            k = v.keys(rule.measure)
            for d in depths:
                for kind in kinds_of(rule, d):
                    def trace(rows_of_takes: np.ndarray) -> np.ndarray:
                        if kind == "nearest":
                            return k[rows_of_takes]
                        if kind == "laid":
                            return trace_of(k[rows_of_takes], rule.reach)[None]
                        return k[rows_of_takes].mean(axis=0)[None]
                    kept = [trace(vocab[w][:d]) for w in names]         # the other words' traces: their first takes
                    for n, w in enumerate(names):
                        mine = vocab[w]
                        for t, row in enumerate(mine):
                            own = trace(mine[[(t + 1 + s) % len(mine) for s in range(d)]])
                            each = [own if o == n else kept[o] for o in range(len(names))]
                            size = len(own)
                            likeness = rule.to(k[row], np.concatenate(each)).reshape(len(names), size).max(axis=1)
                            best = int(likeness.argmax())
                            rest = float(np.delete(likeness, n).max())
                            for l in levels:
                                cell = tally.setdefault((m, kind, d, l), np.zeros((words, 4)))
                                cell[w, 0 if likeness[best] < l else (1 if best == n else 2)] += 1
                                cell[w, 3] += rest >= l
    print(f"\n== one take against traces: {speakers} speakers with {least} words of {takes} takes or more")
    print("\ntaken for its own word / for another word / for a new sound, in brackets the share of the short words' takes taken for")
    print("their own word, then the share of takes that another word's trace takes when the word has no trace of its own")
    result = {}
    for d in depths:
        for kind in ("mean", "nearest", "laid"):
            if not any((m, kind, d, l) in tally for m, levels in TRACES for l in levels):
                continue
            print(f"\ntraces of {d}: {kind}")
            for m, levels in TRACES:
                for l in levels:
                    if (m, kind, d, l) not in tally:
                        continue
                    t = tally[m, kind, d, l]
                    every = t.sum(axis=0) / max(t[:, :3].sum(), 1)
                    few = t[short].sum(axis=0) / max(t[short][:, :3].sum(), 1)
                    print(f"{name_of(m):58} {l:5.2f}   {every[1]:6.4f}/{every[2]:6.4f}/{every[0]:6.4f} ({few[1]:6.4f})  {every[3]:6.4f}")
                    result[f"{m} at {l}, {kind} of {d}"] = {
                        "own": every[1], "other": every[2], "new": every[0], "stranger taken": every[3],
                        "short own": few[1], "short other": few[2], "short new": few[0], "short stranger taken": few[3],
                        "by word": {v.word_names[w]: (t[w] / t[w, :3].sum()).tolist() for w in range(words) if t[w, :3].sum()}}
    out["traces"] = {"speakers": speakers, "takes": takes, "words": least, "rules": result}


def stream_of(rule: Rule, keys: np.ndarray, said: np.ndarray, level: float, trace: str = "mean") -> tuple[float, float, float, float]:
    """The repertoire's rule on one stream. `keys[h]` is the key of hearing `h` and `said[h]`
    its word. A trace is the mean of its keys (`mean`), the mean of its keys each laid on the
    trace (`laid`), or its last keys with the nearest counting (`kept 4`). Gives the traces a
    word, the share of words with no trace of their own, the share of hearings that joined a
    trace of another word and the share in their word's largest."""
    kept = int(trace.split()[1]) if trace.startswith("kept") else 0
    traces: list[np.ndarray] = []             # a mean key, or the kept keys
    depth: list[float] = []
    live: list[int] = []                      # each trace's place in `joined`
    words = int(said.max()) + 1
    joined: list[np.ndarray] = []             # per trace ever begun: hearings of each word
    for key, word in zip(keys, said):
        best, likeness = -1, -np.inf
        if traces:
            depth = [d * FADE for d in depth]
            if kept:
                each = rule.to(key, np.concatenate(traces))
                owner = np.repeat(np.arange(len(traces)), [len(t) for t in traces])
                at = int(each.argmax())
                best, likeness = int(owner[at]), float(each[at])
            else:
                each = rule.to(key, np.stack(traces))
                best = int(each.argmax())
                likeness = float(each[best])
        if likeness >= level:
            depth[best] += 1.0
            if kept:
                traces[best] = np.concatenate([traces[best], key[None]])[-kept:]
            else:
                given = laid(key, traces[best], rule.reach) if trace == "laid" else key
                traces[best] = traces[best] + (given - traces[best]) / depth[best]
            joined[live[best]][word] += 1
        else:
            if len(traces) >= MOST_TRACES:
                gone = int(np.argmin(depth))
                del traces[gone], depth[gone], live[gone]
            traces.append(key[None].copy() if kept else key.copy())
            depth.append(1.0)
            live.append(len(joined))
            joined.append(np.zeros(words, dtype=int))
            joined[-1][word] += 1
    counts = np.stack(joined)
    owner = counts.argmax(axis=1)
    present = np.unique(said)
    none = sum(1 for w in present if not (owner == w).any())
    main = sum(int(counts[owner == w, w].max()) if (owner == w).any() else 0 for w in present)
    strange = sum(int(counts[owner != w, w].sum()) for w in present)
    return len(joined) / len(present), none / len(present), strange / len(said), main / len(said)


STREAMS = [("1", 0.9, "mean"), ("2 table", 0.7, "mean"), ("4", 0.65, "mean"), ("5 table", 0.8, "mean"), ("5 own", 0.5, "mean"),
           ("6", 0.6, "mean"), ("6", 0.65, "mean"), ("6", 0.7, "mean"), ("6", 0.75, "mean"), ("6", 0.7, "kept 4"), ("6", 0.75, "kept 4"),
           ("7 own", 0.5, "mean"), ("7 moving 0.05", 0.6, "mean"),
           ("6 warped 2", 0.75, "mean"), ("6 warped 2", 0.8, "mean"), ("6 warped 2", 0.85, "mean"),
           ("6 warped 2", 0.8, "laid"), ("6 warped 2", 0.8, "kept 4"), ("6 warped 2", 0.85, "kept 4"),
           ("6 warped 3", 0.8, "mean"), ("6 warped 3", 0.85, "mean"), ("7 own warped 2", 0.8, "mean")]


def streams_of(v: Voices, args, most_words: int = 24, seed: int = 2):
    """The streams the repertoire's rule is tried on: for each of two settings its name and, for
    each speaker with `--words` words of `--takes` takes or more, the utterances heard in order
    and the word of each (a number among that speaker's words)."""
    takes, least = args.takes, args.words
    chosen = [rows for rows in v.rows if len(vocabulary(v, rows, takes)) >= least]
    settings = [("every take once, in mixed order", chosen, 0), ("40 hearings a word, takes drawn at random", chosen[:: max(1, len(chosen) // 30)], 40)]
    for setting, speakers, repeat in settings:
        rng = np.random.default_rng(seed)
        streams = []
        for rows in speakers:
            vocab = vocabulary(v, rows, takes)
            names = np.sort(rng.permutation(list(vocab))[:most_words])
            if repeat:
                said = rng.integers(0, len(names), repeat * len(names))
                heard = np.array([rng.choice(vocab[int(names[w])]) for w in said])
            else:
                heard = rng.permutation(np.concatenate([vocab[int(w)] for w in names]))
                said = np.searchsorted(names, v.word[heard])
            streams.append((heard, said))
        yield setting, streams


def part_stream(v: Voices, out: dict, args, most_words: int = 24, seed: int = 2) -> None:
    takes, least = args.takes, args.words
    result = {}
    for setting, streams in streams_of(v, args, most_words, seed):
        hearings = float(np.mean([len(heard) for heard, _ in streams]))
        size = float(np.mean([len(np.unique(said)) for _, said in streams]))
        print(f"\n== the repertoire's rule on a stream of one speaker: {setting} ({len(streams)} speakers with {least} words of"
              f" {takes} takes or more; {size:.1f} words and {hearings:.0f} hearings a stream)")
        print(f"\n{'':76} traces a word   no own trace   in another's trace   in largest trace")
        for m, level, trace in STREAMS:
            rule = Rule(m)
            keys = v.keys(rule.measure)
            got = np.mean([stream_of(rule, keys[heard], said, level, trace) for heard, said in streams], axis=0)
            label = f"{name_of(m)}, at {level:.2f}" + ("" if trace == "mean" else f", {trace}")
            print(f"{label:76} {got[0]:12.2f}   {got[1]:12.4f}   {got[2]:18.4f}   {got[3]:16.4f}")
            sys.stdout.flush()
            result[f"{setting}: {m} at {level}, {trace}"] = got.tolist()
    out["stream"] = result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("heard", type=Path)
    parser.add_argument("table", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--parts", default="pairs,across,traces,stream")
    parser.add_argument("--edge", action="store_true", help="compare the utterances heard as `edge` as well")
    parser.add_argument("--takes", type=int, default=3, help="takes a word needs in `traces` and `stream`")
    parser.add_argument("--words", type=int, default=10, help="such words a speaker needs there")
    args = parser.parse_args()
    v = Voices(args.heard, args.table, args.edge)
    total = sum(v.states.values())
    print(f"{total} clips of {v.all_speakers} speakers and {len(v.word_names)} words")
    for state, count in sorted(v.states.items(), key=lambda item: -item[1]):
        print(f"  heard as {state:8} {count:7d}  {count / total:.4f}")
    print(f"of the clips heard as one or edge, {v.silent} were heard in a room of digital silence and are left out")
    taken = v.taken
    count = np.array([len(rows) for rows in v.rows])
    print(f"{int(taken.sum())} utterances of {int((count > 0).sum())} speakers are compared; such a speaker has {np.median(count[count > 0]):.0f} of them at the median")
    over = v.level - (np.log(BANDS * 1e-6) + v.room)
    print(f"an utterance compared has {np.median(v.frames[taken]):.0f} frames at the median (5 % {np.percentile(v.frames[taken], 5):.0f}, 95 % {np.percentile(v.frames[taken], 95):.0f})"
          f" and stands {np.median(over[taken]):.1f} nats over its room (5 % {np.percentile(over[taken], 5):.1f}, 95 % {np.percentile(over[taken], 95):.1f})")
    out: dict = {"clips": total, "states": v.states, "silent": v.silent, "compared": int(taken.sum()), "speakers": int((count > 0).sum())}
    parts = {"pairs": part_pairs, "across": part_across, "traces": part_traces, "stream": part_stream}
    for name in args.parts.split(","):
        parts[name](v, out, args)
        sys.stdout.flush()
    if args.out:
        args.out.write_text(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
