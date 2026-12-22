"""How far brains lie apart in their ways.

    python nursery/battery.py BRAIN --only ways --out a.json     (once for each brain)
    python nursery/ways.py a.json b.json c.json ...

The scene `ways` of the battery lets a brain live the same rooms as every other brain, each
room twice with other chance in its choices, and writes each life as a list of numbers: where
it was, what it touched, what it answered and what it did. This reads the files of several
brains.

Every number is first divided by its spread over all lives read, so a share and a count weigh
alike. The distance of two lives is the root of the mean square of their differences. `chance`
is the mean distance of two lives of one brain in one room: what chance alone moves. `apart`
is the mean distance of two lives of two brains in one room, taken over the same pairs of
draws, so a brain read twice lies at 1 times chance. Brains whose `apart` lies at their
`chance` live alike. A ratio above 1 says the two brains have ways of their own, and the
lines under the table name, for each brain, the numbers in which it stands furthest from the
others.
"""
from __future__ import annotations

import json
import sys

import numpy as np


def read(path: str):
    with open(path) as f:
        told = json.load(f)
    told = told.get("ways", told)
    rooms = sorted({life["room"] for life in told["lives"]})
    draws = sorted({life["draw"] for life in told["lives"]})
    way = np.full((len(rooms), len(draws), len(told["names"])), np.nan)
    for life in told["lives"]:
        way[rooms.index(life["room"]), draws.index(life["draw"])] = life["way"]
    return told["names"], way


def distance(a: np.ndarray, b: np.ndarray) -> float:
    return float(np.sqrt(np.mean((a - b) ** 2)))


def compare(ways: list) -> dict:
    """`ways`: one array a brain, rooms by draws by numbers, each divided by its spread."""
    count, rooms, draws = len(ways), ways[0].shape[0], ways[0].shape[1]
    chance = [float(np.mean([distance(w[k, i], w[k, j]) for k in range(rooms)
                             for i in range(draws) for j in range(i + 1, draws)])) for w in ways]
    apart = np.zeros((count, count))
    for a in range(count):
        for b in range(count):
            if a != b:
                apart[a, b] = np.mean([distance(ways[a][k, i], ways[b][k, j]) for k in range(rooms)
                                       for i in range(draws) for j in range(draws) if i != j])
    return {"chance": chance, "apart": apart}


if __name__ == "__main__":
    paths = sys.argv[1:]
    if len(paths) < 2:
        raise SystemExit(__doc__)
    names, first = read(paths[0])
    raw = [first] + [read(path)[1] for path in paths[1:]]
    if any(w.shape != first.shape for w in raw):
        raise SystemExit("the files hold lives of other rooms, draws or numbers")
    spread = np.std(np.concatenate([w.reshape(-1, w.shape[-1]) for w in raw]), axis=0)
    kept = spread > 1e-9
    ways = [w[..., kept] / spread[kept] for w in raw]
    kept_names = [name for name, keep in zip(names, kept) if keep]
    told = compare(ways)
    chance = float(np.mean(told["chance"]))
    print(f"{len(paths)} brains, {first.shape[0]} rooms, {first.shape[1]} draws a room, "
          f"{int(kept.sum())} numbers of {len(names)} that vary")
    print(f"chance: {chance:.3f} (a brain against itself, by brain: "
          + " ".join(f"{v:.3f}" for v in told["chance"]) + ")")
    own = np.asarray(told["chance"])
    times = told["apart"] / np.maximum((own[:, None] + own[None, :]) / 2.0, 1e-9)
    print("apart over the chance of the two brains, brain by brain:")
    for a in range(len(paths)):
        print("  " + " ".join("  .  " if a == b else f"{times[a, b]:5.2f}"
                              for b in range(len(paths))) + f"   {paths[a]}")
    off = times[~np.eye(len(paths), dtype=bool)]
    print(f"apart: {off.mean():.2f} times chance in the mean (least {off.min():.2f}, most {off.max():.2f})")
    means = np.array([w.reshape(-1, w.shape[-1]).mean(axis=0) for w in ways])
    lives = first.shape[0] * first.shape[1]
    noise = np.sqrt(np.mean([np.var(w, axis=1, ddof=1).mean(axis=0) for w in ways], axis=0) / lives)
    for a, path in enumerate(paths):
        others = np.delete(means, a, axis=0).mean(axis=0)
        z = (means[a] - others) / np.maximum(noise, 1e-9)
        top = np.argsort(-np.abs(z))[:4]
        raw_means = raw[a].reshape(-1, raw[a].shape[-1]).mean(axis=0)[kept]
        raw_others = np.mean([w.reshape(-1, w.shape[-1]).mean(axis=0)[kept]
                              for b, w in enumerate(raw) if b != a], axis=0)
        print(f"{path}: " + "; ".join(f"{kept_names[i]} {raw_means[i]:.3g} against {raw_others[i]:.3g}"
                                      for i in top))
