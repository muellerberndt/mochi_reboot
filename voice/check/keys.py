"""Keys at the ear's frame rate on recorded voices: the numbers behind a rule's likenesses.

    python check/keys.py <heard_dir> <words.json> <like_dir> [--rules a,b] [--out numbers.json]
                         [--parts pairs,traces,stream] [--edge] [--takes N] [--words N]

``<heard_dir>`` holds ``clips.tsv`` and ``codes.bin`` as ``cargo run --release --example clips``
writes them. ``<like_dir>`` holds what ``cargo run --release --example keys -- ... --write``
wrote for the same clips: ``index.tsv`` and for each rule ``<rule>.bin``, the likeness of every
pair of one speaker's utterances. ``--edge`` must be given here when it was given there. ``--over X`` compares only the utterances whose mean level
stands X nats or more over the level of their room. Needs numpy. Reads no sound and writes
numbers only.

The populations are those of ``check/voices.py``: the same speakers, pairs, takes and streams.
A trace is the takes themselves and the nearest one counts: a trace of 1, 2 or 4 takes in
``traces``, and in ``stream`` the last 1, 2 or 4 takes that joined it.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))      # `voices.py` lies beside this file
from voices import BANDS, FADE, MANY, MOST_TRACES, NONE, SHORT, Counts, Voices, streams_of, table_of, upper, vocabulary

GRID = [round(0.40 + 0.0125 * k, 4) for k in range(45)]       # the levels a rule is tried at
KEPT = [1, 2, 4]


class Squares:
    """The likenesses of one rule: for each speaker a square over that speaker's utterances."""

    def __init__(self, like: Path, rule: str, v: Voices) -> None:
        lines = (like / "index.tsv").read_text().splitlines()[1:]
        place = np.full(int(v.lines.max()) + 1, -1)             # a line of frames.tsv -> the utterance here
        place[v.lines] = np.arange(len(v.lines))
        self.data = np.fromfile(like / f"{rule}.bin", dtype="<f4")
        self.at = np.full(len(v.lines), -1)                     # where an utterance's row begins
        self.pos = np.full(len(v.lines), -1)                    # its place in that row
        offset = 0
        for line in lines:
            _, count, rows = line.split("\t")
            n = int(count)
            if n:
                here = place[np.array(rows.split(","), dtype=int)]
                assert (here >= 0).all(), "an utterance of the squares is not among those compared"
                self.at[here] = offset + np.arange(n) * n
                self.pos[here] = np.arange(n)
            offset += n * n
        assert offset == len(self.data), (offset, len(self.data))
        taken = np.concatenate([r for r in v.rows]) if v.rows else np.array([], dtype=int)
        assert (self.at[taken] >= 0).all(), "the squares lack utterances that are compared: is --edge the same?"

    def pairs(self, i: np.ndarray, j: np.ndarray) -> np.ndarray:
        """The likeness of utterances `i` and `j` of one speaker, pair by pair."""
        return self.data[self.at[i] + self.pos[j]].astype(float)

    def square(self, rows: np.ndarray) -> np.ndarray:
        """The likenesses among `rows`, utterances of one speaker."""
        return self.data[self.at[rows][:, None] + self.pos[rows][None, :]].astype(float)


def part_pairs(v: Voices, squares: dict[str, Squares], out: dict, args) -> None:
    words = len(v.word_names)
    listed = list(squares)
    short = [w for w in SHORT if w in v.word_names]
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
                likeness = squares[m].pairs(rows[i], rows[j])
                counts[m].add(likeness, first, second)
                by_speaker[m].append((likeness[alike], likeness[~alike]))
        got = table_of(counts, listed, v, f"{title}: {speakers} speakers", levels=GRID[::4], shown={})
        print("\nthe short words one by one: takes of the word called unlike / another word of the speaker called alike to it, at a likeness of")
        for m in listed:
            print(f"\n{m}")
            print(f"{'':8} " + " ".join(f"{w:>13}" for w in short + ["together"]))
            for level in GRID:
                cells = [(counts[m].below(level, [v.word_names.index(w)]), counts[m].above(level, [v.word_names.index(w)])) for w in short]
                both = [v.word_names.index(w) for w in short]
                cells.append((counts[m].below(level, both), counts[m].above(level, both)))
                print(f"{level:8.3f} " + " ".join(f"{a:6.4f}/{b:6.4f}" for a, b in cells))
                got[m].setdefault("short words", {})[str(level)] = {w: c for w, c in zip(short + ["together"], cells)}
            got[m]["unlike/alike, fine"] = {str(level): (counts[m].below(level), counts[m].above(level)) for level in GRID}
        print("\nby speaker (those with 20 pairs of one word or more): the share of pairs of one word called unlike (lower quartile, median,")
        print("upper quartile over the speakers), and of two words called alike")
        spread = {}
        for m in listed:
            for level in GRID:
                shares = np.array([((s < level).mean(), (d >= level).mean()) for s, d in by_speaker[m] if len(s) >= 20 and len(d)])
                if len(shares):
                    q, p = np.percentile(shares[:, 0], [25, 50, 75]), np.percentile(shares[:, 1], [25, 50, 75])
                    print(f"{m:40} at {level:5.3f}  {len(shares):5d} speakers   {q[0]:6.4f} {q[1]:6.4f} {q[2]:6.4f}    {p[0]:6.4f} {p[1]:6.4f} {p[2]:6.4f}")
                    spread[f"{m} at {level:.3f}"] = {"speakers": len(shares), "unlike": q.tolist(), "alike": p.tolist()}
        out[f"pairs, {title}"] = {"speakers": speakers, "measures": got, "by speaker": spread}


def part_traces(v: Voices, squares: dict[str, Squares], out: dict, args) -> None:
    """One take against traces, as in `voices.py`: every word of a speaker has a trace of other
    takes, the take heard is left out of its own word's trace, and it is taken for the word of
    the nearest trace when their likeness is at the level or more. A trace is its takes, and
    the nearest of them counts."""
    takes, least = args.takes, args.words
    depths = [d for d in KEPT if d < takes]
    words = len(v.word_names)
    short = [v.word_names.index(w) for w in SHORT if w in v.word_names]
    levels = [NONE] + GRID
    tally = {(m, d): np.zeros((len(levels), words, 4)) for m in squares for d in depths}
    speakers, vocabularies = 0, []
    for rows in v.rows:
        vocab = vocabulary(v, rows, takes)
        if len(vocab) < least:
            continue
        speakers += 1
        vocabularies.append(len(vocab))
        names = list(vocab)
        where = {int(r): k for k, r in enumerate(rows)}
        for m, sq in squares.items():
            like = sq.square(rows)
            for d in depths:
                kept = [[where[int(r)] for r in vocab[w][:d]] for w in names]       # the other words' traces: their first takes
                for n, w in enumerate(names):
                    mine = vocab[w]
                    for t, row in enumerate(mine):
                        own = [where[int(mine[(t + 1 + s) % len(mine)])] for s in range(d)]
                        mine_row = like[where[int(row)]]
                        likeness = np.array([mine_row[own if o == n else kept[o]].max() for o in range(len(names))])
                        best = int(likeness.argmax())
                        rest = float(np.delete(likeness, n).max())
                        cell = tally[m, d]
                        for k, level in enumerate(levels):
                            cell[k, w, 0 if likeness[best] < level else (1 if best == n else 2)] += 1
                            cell[k, w, 3] += rest >= level
    print(f"\n== one take against traces: {speakers} speakers with {least} words of {takes} takes or more, {np.mean(vocabularies) if vocabularies else 0:.1f} such words a speaker")
    print("\ntaken for its own word / for another word / for a new sound, in brackets the same for the short words' takes, then the share")
    print("of takes that another word's trace takes when the word has no trace of its own")
    result = {}
    for m in squares:
        for d in depths:
            print(f"\n{m}: the nearest of {d}")
            for k, level in enumerate(levels):
                t = tally[m, d][k]
                every = t.sum(axis=0) / max(t[:, :3].sum(), 1)
                few = t[short].sum(axis=0) / max(t[short][:, :3].sum(), 1)
                print(f"{level:7.3f}   {every[1]:6.4f}/{every[2]:6.4f}/{every[0]:6.4f} ({few[1]:6.4f}/{few[2]:6.4f}/{few[0]:6.4f})  {every[3]:6.4f}")
                result[f"{m} at {level}, nearest of {d}"] = {
                    "own": every[1], "other": every[2], "new": every[0], "stranger taken": every[3],
                    "short own": few[1], "short other": few[2], "short new": few[0], "short stranger taken": few[3],
                    "by word": {v.word_names[w]: (t[w] / t[w, :3].sum()).tolist() for w in range(words) if t[w, :3].sum()}}
    out["traces"] = {"speakers": speakers, "takes": takes, "words": least, "words a speaker": float(np.mean(vocabularies)) if vocabularies else 0.0, "rules": result}


def stream_of(like: np.ndarray, heard: list[int], said: np.ndarray, level: float, kept: int) -> tuple[float, float, float, float]:
    """The repertoire's rule on one stream, a trace being the last `kept` takes that joined it.
    `like` holds the likenesses among the speaker's utterances, `heard[h]` is the utterance of
    hearing `h` and `said[h]` its word. Gives the traces a word, the share of words with no
    trace of their own, the share of hearings that joined a trace of another word and the share
    in their word's largest."""
    traces: list[list[int]] = []
    depth: list[float] = []
    live: list[int] = []
    words = int(said.max()) + 1
    joined: list[np.ndarray] = []
    for h, word in zip(heard, said):
        best, likeness = -1, -np.inf
        if traces:
            depth = [d * FADE for d in depth]
            each = [like[h, t].max() for t in traces]
            best = int(np.argmax(each))
            likeness = float(each[best])
        if likeness >= level:
            depth[best] += 1.0
            traces[best] = (traces[best] + [h])[-kept:]
            joined[live[best]][word] += 1
        else:
            if len(traces) >= MOST_TRACES:
                gone = int(np.argmin(depth))
                del traces[gone], depth[gone], live[gone]
            traces.append([h])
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


def part_stream(v: Voices, squares: dict[str, Squares], out: dict, args) -> None:
    result = {}
    for setting, streams in streams_of(v, args):
        if not setting.startswith("every take once"):
            continue        # a take that comes again is its own nearest take: no measure of a trace of takes
        if not streams:
            print(f"\n== the repertoire's rule on a stream of one speaker: no speaker with {args.words} words of {args.takes} takes")
            continue
        hearings = float(np.mean([len(heard) for heard, _ in streams]))
        size = float(np.mean([len(np.unique(said)) for _, said in streams]))
        print(f"\n== the repertoire's rule on a stream of one speaker: {setting} ({len(streams)} speakers with {args.words} words of"
              f" {args.takes} takes or more; {size:.1f} words and {hearings:.0f} hearings a stream)")
        print("\na trace is the last takes that joined it       traces a word   no own trace   in another's trace   in largest trace")
        for m, sq in squares.items():
            # each stream's utterances are one speaker's: the square over them
            laid = []
            for heard, said in streams:
                rows = np.unique(heard)
                laid.append((sq.square(rows), np.searchsorted(rows, heard).tolist(), said))
            for kept in KEPT:
                print(f"\n{m}: the last {kept}")
                for level in GRID:
                    got = np.mean([stream_of(like, heard, said, level, kept) for like, heard, said in laid], axis=0)
                    print(f"{level:7.3f} {'':38} {got[0]:12.2f}   {got[1]:12.4f}   {got[2]:18.4f}   {got[3]:16.4f}")
                    result[f"{setting}: {m} at {level}, kept {kept}"] = got.tolist()
                sys.stdout.flush()
        result[f"{setting}: streams"] = {"speakers": len(streams), "words": size, "hearings": hearings}
    out["stream"] = result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("heard", type=Path)
    parser.add_argument("table", type=Path)
    parser.add_argument("like", type=Path)
    parser.add_argument("--rules", default="", help="the rules read, by name; every rule of <like_dir> when left out")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--parts", default="pairs,traces,stream")
    parser.add_argument("--edge", action="store_true", help="compare the utterances heard as `edge` as well")
    parser.add_argument("--takes", type=int, default=3, help="takes a word needs in `traces` and `stream`")
    parser.add_argument("--words", type=int, default=10, help="such words a speaker needs there")
    parser.add_argument("--over", type=float, default=None, help="compare only utterances that stand this many nats over their room")
    args = parser.parse_args()
    v = Voices(args.heard, args.table, args.edge)
    if args.over is not None:
        over = v.level - (np.log(BANDS * 1e-6) + v.room)
        v.taken = v.taken & (over >= args.over)
        v.rows = [a + np.flatnonzero(v.taken[a:b]) for a, b in v.spans]
    names = [n for n in args.rules.split(",") if n] or sorted(p.stem for p in args.like.glob("*.bin"))
    squares = {name: Squares(args.like, name, v) for name in names}
    count = np.array([len(rows) for rows in v.rows])
    print(f"{int(v.taken.sum())} utterances of {int((count > 0).sum())} speakers are compared under {len(names)} rules: {', '.join(names)}")
    out: dict = {"compared": int(v.taken.sum()), "speakers": int((count > 0).sum()), "rules": names}
    parts = {"pairs": part_pairs, "traces": part_traces, "stream": part_stream}
    for name in args.parts.split(","):
        parts[name](v, squares, out, args)
        sys.stdout.flush()
    if args.out:
        args.out.write_text(json.dumps(out, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
