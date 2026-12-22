"""The classroom: a brain is taught the mother's answers from the rows of many lives.

    python nursery/classroom.py --rows 'runs/a/round_*/life_*/rows.npz' --held 'runs/a/held/rows.npz' \
        --brain in.npz --out out.npz --epochs 2

A lesson holds `--batch` rows drawn across every life and every hour of the rows given. A lesson
a moment in the order lived does not teach a habit: each stretch of one habit carries the brain to
that habit's answers, and it answers every moment with the most recent ones (`README.md`).

A row is drawn more often the more seldom the answers it shows (`--balance`): its chance grows
with the inverse share of its most seldom answer among a slot's answers, raised to that power (0
draws every row alike, 1 draws every answer of a slot equally often). Taking the food is shown at
one moment in a hundred, and rows drawn alike teach the brain to hold its mouth still. A row is
also drawn more often the more seldom the habit it shows (`--habits`, the same power on the
inverse share of the habit among the habits): fleeing a hand is one moment in a hundred, and its
answers are as common as walking. `--only flee,come` teaches and scores the rows of the named
habits alone: a test of whether a brain can learn them at all.
`--eta` gives the lesson's step for each pass, the bias step a tenth of it. With `--rest` every
lesson starts from rest; without it a lesson's rows start from the activity the lesson before
left, as a moment of a life starts from the moment before.

The log (`--log`) holds one line every `--report-every` lessons: on the held-out rows, how often
the brain's best answer is the mother's by slot, by answer (`recall`) and by the habit she shows,
and the `mark`, the mean over the slots of the mean recall of a slot's answers. The brain saved
is the one of the best mark (`--keep best`) or the last one (`--keep last`).
"""
from __future__ import annotations

import argparse
import dataclasses
import json
import time

import numpy as np
from cadence import Brain

from compose import compose
from contract import SLOTS
from rows import load

NAMES = ("drive", "turn", "hop", "mouth", "voice", "lie")


def score(brain, data: dict, most: int = 3000, seed: int = 0) -> dict:
    """How often the brain's best answer on `data`'s rows is the mother's: on a sample of
    `most` rows, and for the recall of each answer also on every row that shows an answer
    fewer than one row in fifty shows."""
    labels = data["labels"]
    n = len(labels)
    sample = np.arange(n) if n <= most else np.sort(
        np.random.default_rng(seed).choice(n, most, replace=False))
    seldom = np.zeros(n, dtype=bool)
    for s, width in enumerate(SLOTS):
        share = np.bincount(labels[:, s], minlength=width) / n
        seldom |= share[labels[:, s]] < 0.02
    index = np.union1d(sample, np.flatnonzero(seldom))
    own = np.concatenate([np.asarray(brain.predict(data["rows"][index[k:k + 500]].astype(float)))
                          .reshape(-1, len(SLOTS)) for k in range(0, len(index), 500)])
    shown = labels[index]
    recall, marks = {}, []
    for s, name in enumerate(NAMES):
        recall[name] = [round(float((own[shown[:, s] == c, s] == c).mean()), 3)
                        if (shown[:, s] == c).any() else None for c in range(SLOTS[s])]
        marks.append(float(np.mean([v for v in recall[name] if v is not None])))
    sampled = np.isin(index, sample)
    own, shown, doing = own[sampled], shown[sampled], data["doing"][index][sampled]
    by = {str(d): [round(float((own[doing == d, s] == shown[doing == d, s]).mean()), 3)
                   for s in range(len(SLOTS))] + [int((doing == d).sum())]
          for d in np.unique(doing)}
    return {"same": [round(float(v), 3) for v in (own == shown).mean(axis=0)],
            "recall": recall, "by_habit": by, "scored": int(len(index)),
            "mark": round(float(np.mean(marks)), 4)}


def chances(labels: np.ndarray, balance: float, doing: np.ndarray | None = None,
            habits: float = 0.0) -> np.ndarray:
    """Each row's chance to be drawn: the inverse share of its most seldom answer among its
    slot's answers (1 for an answer as frequent as a slot's answers on average, or more
    frequent), raised to `balance`, times the same of its habit among the habits, raised to
    `habits`."""
    seldom = np.ones(len(labels))
    for s, width in enumerate(SLOTS):
        share = np.bincount(labels[:, s], minlength=width) / len(labels)
        seldom = np.maximum(seldom, 1.0 / np.maximum(width * share[labels[:, s]], 1e-9))
    chance = seldom ** balance
    if doing is not None and habits > 0.0:
        names, which, counts = np.unique(doing, return_inverse=True, return_counts=True)
        share = counts / len(doing)
        chance = chance * np.maximum(1.0, 1.0 / (len(names) * share[which])) ** habits
    return chance / chance.sum()


def classroom(a) -> None:
    if a.brain:
        brain = Brain.load(a.brain)
        if getattr(brain, "decision_id", None) is not None:
            raise ValueError("this brain awaits the outcome of an act: save it after a led moment")
        brain.reset()               # the lessons' rows are streams of their own
    else:
        brain = compose(a.seed, a.size, a.coding, **json.loads(a.compose))
    if json.loads(a.retune):
        brain.retune(**json.loads(a.retune))
    only = [h for h in a.only.split(",") if h]
    data = load(a.rows, most=a.most or None, seed=a.seed, only=only)
    held = load(a.held, only=only) if a.held else None
    n = len(data["labels"])
    chance = chances(data["labels"], a.balance, data["doing"], a.habits)
    etas = [float(v) for v in a.eta.split(",") if v]
    rng = np.random.default_rng(a.seed)
    log = open(a.log, "a") if a.log else None
    lessons, started, best = 0, time.perf_counter(), [-1.0, 0.0]

    def tell(epoch: float) -> None:
        line = {"lessons": lessons, "epoch": round(epoch, 2), "rows": n,
                "seconds": round(time.perf_counter() - started),
                **({} if held is None else score(brain, held))}
        if a.keep == "best" and lessons and line.get("mark", -1.0) > best[0]:
            best[:] = [line["mark"], epoch]
            brain.reset()           # saved with no stream of a lesson alive
            brain.save(a.out)
            line["saved"] = True
        text = json.dumps(line)
        print(text, flush=True)
        if log is not None:
            log.write(text + "\n")
            log.flush()

    tell(0.0)
    for epoch in range(a.epochs):
        if etas:    # the teaching point holds its step; an expert configuration sets another
            eta = etas[min(epoch, len(etas) - 1)]
            brain.retune(learning=dataclasses.replace(brain.learner.config, eta=eta,
                                                      eta_bias=eta / 10.0))
        order = rng.choice(n, size=n, p=chance)     # a pass: as many draws as rows
        for k in range(0, n - a.batch + 1, a.batch):
            rows = np.sort(order[k:k + a.batch])
            if a.rest:
                brain.reset()
            brain.lesson(data["rows"][rows].astype(float), data["labels"][rows],
                         record_demo=a.demo)
            lessons += 1
            if a.report_every and lessons % a.report_every == 0:
                tell(epoch + (k + a.batch) / n)
    tell(float(a.epochs))
    if a.keep != "best" or held is None or best[0] < 0:
        brain.reset()
        brain.save(a.out)
    else:
        print(json.dumps({"kept": {"mark": best[0], "epoch": round(best[1], 2)}}), flush=True)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--rows", required=True, help="row files (globs, joined by commas)")
    p.add_argument("--held", default="", help="row files the brain is scored on and never taught")
    p.add_argument("--brain", default="", help="a saved brain; without it a brain is composed")
    p.add_argument("--out", required=True)
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--size", default="standard")
    p.add_argument("--coding", default="tuned", choices=["tuned", "plain"])
    p.add_argument("--compose", default="{}", help="genes of the composition, as JSON")
    p.add_argument("--retune", default="{}", help="settings changed after composing or loading, as JSON")
    p.add_argument("--epochs", type=int, default=2)
    p.add_argument("--batch", type=int, default=32)
    p.add_argument("--balance", type=float, default=0.5)
    p.add_argument("--habits", type=float, default=0.0,
                   help="the power a row's chance grows by with the rarity of its habit")
    p.add_argument("--eta", default="", help="the lesson's step for each pass, such as 0.003,0.001")
    p.add_argument("--most", type=int, default=0, help="teach from a sample of this many rows")
    p.add_argument("--only", default="", help="teach and score the rows of these habits alone, such as flee,come")
    p.add_argument("--report-every", type=int, default=200)
    p.add_argument("--keep", default="best", choices=["best", "last"])
    p.add_argument("--rest", action="store_true", help="every lesson starts from rest")
    p.add_argument("--demo", action="store_true",
                   help="a brain with the episodic vote records each lesson's rows as shown acts")
    p.add_argument("--log", default="")
    classroom(p.parse_args())
