"""Rows of lived moments: what the brain was given, and what the mother answers there.

A life writes one row a moment (`life.py`); the classroom teaches from the rows of many lives in
mixed lessons (`classroom.py`). A row holds the brain's whole observation as the brain itself
makes it from the senses by name: each sense in its columns, the senses left silent filled by the
bound records, and the map's read.
"""
from __future__ import annotations

import glob

import numpy as np


def whole(brain, observation: dict) -> np.ndarray:
    """The row the brain makes of `observation` (the senses by name), `(1, brain.inputs)`."""
    row = np.zeros((1, brain.inputs))
    back = brain.complete(observation) if brain.bound is not None else {}
    for name, columns in brain.senses.items():
        if name == "space":   # the map's read, which the brain takes from its map itself
            spans = list(columns.values()) if isinstance(columns, dict) else [columns]
            row[:, min(c.start for c in spans):max(c.stop for c in spans)] = (
                brain.space.observation())
            continue
        given = observation.get(name)
        if isinstance(columns, dict):
            for field, span in columns.items():
                part = None if given is None else np.asarray(given[field], dtype=float).reshape(1, -1)
                if part is None or not part.any():
                    part = (back.get(name) or {}).get(field)
                if part is not None:
                    row[:, span] = part
        else:
            part = None if given is None else np.asarray(given, dtype=float).reshape(1, -1)
            if (part is None or not part.any()) and name != "voice":
                part = back.get(name)
            if part is not None:
                row[:, columns] = part
    return row


class Recorder:
    """The rows of one life, written as one compressed file."""

    def __init__(self) -> None:
        self.rows, self.labels, self.own, self.doing, self.led = [], [], [], [], []

    def add(self, row: np.ndarray, labels, own, doing: str, led: bool) -> None:
        self.rows.append(np.asarray(row, dtype=np.float16).reshape(-1))
        self.labels.append(np.asarray(labels, dtype=np.int8))
        self.own.append(np.asarray(own, dtype=np.int8))
        self.doing.append(doing)
        self.led.append(bool(led))

    def save(self, path: str) -> None:
        np.savez_compressed(path, rows=np.array(self.rows), labels=np.array(self.labels),
                            own=np.array(self.own), doing=np.array(self.doing),
                            led=np.array(self.led))


def load(patterns: str, most: int | None = None, seed: int = 0, only=None) -> dict:
    """The rows of every file that matches `patterns` (globs joined by commas), side by side;
    with `most`, a uniform sample of that many rows; with `only`, the rows of these habits of
    the mother and no others."""
    paths = sorted(p for pattern in patterns.split(",") if pattern for p in glob.glob(pattern))
    if not paths:
        raise ValueError(f"no rows at {patterns!r}")
    keys = ("rows", "labels", "own", "doing", "led")
    parts = []
    for k, path in enumerate(paths):
        part = np.load(path, allow_pickle=False)
        kept = (np.ones(len(part["labels"]), dtype=bool) if not only
                else np.isin(part["doing"], list(only)))
        parts.append({**{key: part[key][kept] for key in keys},
                      "life": np.full(int(kept.sum()), k)})
    out = {key: np.concatenate([part[key] for part in parts]) for key in keys + ("life",)}
    if not len(out["labels"]):
        raise ValueError(f"no rows of the habits {only!r} at {patterns!r}")
    if most is not None and len(out["labels"]) > most:
        keep = np.sort(np.random.default_rng(seed).choice(len(out["labels"]), most, replace=False))
        out = {key: value[keep] for key, value in out.items()}
    out["labels"] = out["labels"].astype(int)
    out["own"] = out["own"].astype(int)
    return out
