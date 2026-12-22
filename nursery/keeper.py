"""The keeper: a scripted player for the nursery, and the words it says.

The keeper fills the bowl, brings a toy from time to time, moves the bowl on rare days, strokes the
young one and names the thing its eyes rest on. It moves the room's things and never the young
one. A pet in the page has its player instead.
"""
from __future__ import annotations

import numpy as np

from contract import EAR, KINDS

TOYS = ["ball", "block", "box", "bell", "mouse", "lamp", "ramp", "other", "lever"]


class Words:
    """One made-up word a kind: a smooth pattern of 13 bands over time. A take is the pattern
    said again: stretched, louder or softer, with noise."""

    def __init__(self, seed: int = 0, bands: int = 13) -> None:
        rng = np.random.default_rng(seed)
        self.patterns = []
        for _ in KINDS:
            rough = rng.normal(size=(6, bands))
            at = np.linspace(0.0, 5.0, 24)
            low = np.floor(at).astype(int).clip(0, 4)
            w = (at - low)[:, None]
            self.patterns.append(3.0 * (rough[low] * (1 - w) + rough[low + 1] * w))
        self.rng = rng

    def take(self, kind: int) -> np.ndarray:
        pattern = self.patterns[int(kind)]
        length = int(self.rng.integers(18, 33))
        at = np.linspace(0.0, len(pattern) - 1.0, length)
        low = np.floor(at).astype(int).clip(0, len(pattern) - 2)
        w = (at - low)[:, None]
        frames = pattern[low] * (1 - w) + pattern[low + 1] * w
        frames = frames * self.rng.uniform(0.8, 1.2) + self.rng.normal(0.0, 0.3, frames.shape)
        return EAR.code(frames)


class Keeper:
    def __init__(self, room, mind, seed: int = 0, refill=(30, 200), toy_every: int = 1500,
                 most_toys: int = 6, bowl_every: int = 6000, stroke_every: int = 800,
                 naming: float = 0.03, words: Words | None = None) -> None:
        self.room, self.mind = room, mind
        self.rng = np.random.default_rng(seed)
        self.refill, self.toy_every, self.most_toys = refill, toy_every, most_toys
        self.bowl_every, self.stroke_every, self.naming = bowl_every, stroke_every, naming
        self.words = words or Words(seed)
        self.empty_for = 0
        self.fill_after = int(self.rng.integers(*refill))
        self.stroking = 0
        self.named = 0

    def moment(self, sensed) -> None:
        room, rng = self.room, self.rng
        if not room.of_kind("food"):
            self.empty_for += 1
            if self.empty_for >= self.fill_after and room.of_kind("bowl"):
                bowl = room.of_kind("bowl")[0]
                room.message("add", kind="food", pos=bowl.at + rng.normal(0.0, 0.01, 2),
                             taste=float(rng.choice([1.0, 1.0, 1.2])))
                self.empty_for, self.fill_after = 0, int(rng.integers(*self.refill))
        if rng.random() < 1.0 / self.toy_every:
            toys = [t for t in room.things.values() if t.kind in TOYS and not t.held]
            if len(toys) >= self.most_toys:
                room.message("remove", id=toys[0].id)
            kind = str(rng.choice(TOYS))
            room.message("add", kind=kind, hue=float(rng.uniform(0.0, 2.0 * np.pi))
                         if kind in ("ball", "block", "other") else None)
        if rng.random() < 1.0 / self.bowl_every and room.of_kind("bowl"):
            bowl = room.of_kind("bowl")[0]
            place = room.free(bowl.radius)
            for piece in room.of_kind("food"):
                if np.linalg.norm(piece.at - bowl.at) < bowl.radius:
                    room.message("move", id=piece.id, pos=place + rng.normal(0.0, 0.01, 2))
            room.message("move", id=bowl.id, pos=place)
        if self.stroking == 0 and rng.random() < 1.0 / self.stroke_every and not sensed.body[5] > 0.5:
            self.stroking = 5
        if self.stroking:
            self.stroking -= 1
            room.message("stroke")
        kind = self.mind.view.get("attended")
        if kind is not None and self.mind.heard is None and rng.random() < self.naming:
            self.mind.hear(self.words.take(kind))
            self.named += 1
