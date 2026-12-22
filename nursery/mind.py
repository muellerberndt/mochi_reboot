"""The mind: what stands between the room and the brain at every moment.

The Python here is the reference for the Rust mind the page runs (`mind/`). One moment:

1. the eye's reports go to the brain's map (`brain.space.moment`);
2. the map's things, read in the body's frame, fill the sense `ring`;
3. the brain's focus (drawn by surprise in the library) fills `eyes` and `gaze` and turns the
   head;
4. the moment's pay is the room's (meal, treat, stroke, sleep, hit) and the curiosity pay,
   which is the surprise on the map;
5. the brain lives the moment and answers its six slots; a spoken answer takes its sound from
   the brain's bound records (`brain.say`).

Nothing here chooses an action. The ring is a fixed read of the map in the body's frame; the
gene `ring=False` leaves it silent, for a brain that reads the map's own sense alone. A brain
composed with the tuned coding takes every reading on tuned cells and the ring by kind (for
each kind the map holds, where its nearest thing lies); one composed with the plain coding
takes the room's readings side by side and the ring by bearing.
"""
from __future__ import annotations

import numpy as np

from contract import (ANSWER, BEARINGS, EAR, FLOOR, KINDS, LOOK, PER_BEARING, READINGS,
                      RING_BEARING, RING_NEAR, RING_PER_KIND, SENSES, SLOT, SLOTS, SPEC, TUNED,
                      along, around, body_tuned, look_read, look_rows, rays_tuned, wrap)

GENES = {
    "ring": True,          # the map read in the body's frame
    "curiosity": 0.25,     # pay for a thing's full surprise on the map
    "curiosity_cap": 0.5,  # the most curiosity pays a moment
    "ear_hold": 3,         # moments an utterance stays on the ear
    "rest_every": 50,      # moments between two rests while asleep
    "near": 0.3,           # metres within which a thing is the focus's thing
    "ahead": 0.26,         # radians around the head's direction the eyes rest on with no focus
}
SILENT_LOOK = {name: np.zeros((1, LOOK.widths[name])) for name in READINGS}


class Mind:
    def __init__(self, brain, room, **genes) -> None:
        unknown = set(genes) - set(GENES)
        if unknown:
            raise ValueError(f"no gene {sorted(unknown)[0]!r}")
        self.gene = {**GENES, **genes}
        self.brain, self.room, self.home = brain, room, brain.space
        ring = brain.senses["ring"]
        self.tuned = (ring.stop - ring.start) == TUNED["ring"]   # how this brain takes its senses
        room.watch(self.home.centers)
        self.heard: list | None = None      # an utterance on the ear and the moments it stays
        self.saying: np.ndarray | None = None
        # a sampled action awaits its outcome (a loaded brain may hold one)
        self.pending = getattr(brain, "decision_id", None) is not None
        self.asleep_for = 0
        self.things: list = []              # the map's things in the body's frame
        self.attended: tuple = (None, False)  # the thing the eyes rest on; whether the focus chose it
        self.view: dict = {}
        self.moments = 0

    def hear(self, code: np.ndarray) -> None:
        """An utterance reaches the ear: the code the ear gives (`contract.EAR`)."""
        self.heard = [np.asarray(code, dtype=float).reshape(1, EAR.width), self.gene["ear_hold"]]
        self.room.heard()

    # -- the senses the mind fills

    def _pose(self, body: np.ndarray) -> tuple[np.ndarray, float]:
        heading = float(np.arctan2(body[9] - 0.5, body[10] - 0.5))
        return np.array([body[11] * FLOOR[0], body[12] * FLOOR[1]]), heading

    def _read_map(self, at: np.ndarray, heading: float, seen: list) -> list:
        out = []
        for thing in self.home.things():
            place = thing.get("place")
            if place is None or not len(thing["cells"]):
                continue
            place = np.asarray(place, dtype=float)
            to = place - at
            distance = float(np.linalg.norm(to))
            bearing = 0.0 if distance < 1e-9 else self.room.handed * wrap(
                np.arctan2(to[1], to[0]) - heading)
            look = look_read(thing.get("values"))
            in_view = thing["state"] == "seen"
            if in_view and seen:   # the eye's own reading where the thing is in view
                near = min(seen, key=lambda s: float(np.linalg.norm(s["place"] - place)))
                if near["kind"] == thing["kind"] and np.linalg.norm(near["place"] - place) < 0.2:
                    look = np.asarray(near["look"], dtype=float)
            out.append({"kind": int(thing["kind"]), "place": place, "distance": distance,
                        "bearing": bearing, "look": look, "seen": in_view,
                        "since": int(thing["since"]), "cells": thing["cells"],
                        "state": thing["state"]})
        return out

    def _ring(self, things: list) -> np.ndarray:
        ring = np.zeros((BEARINGS, PER_BEARING))
        if not self.gene["ring"] or not things:
            return ring.reshape(1, -1)
        gains = self.brain.orienting.gains(np.array([t["place"] for t in things])) - 1.0
        nearest = np.full(BEARINGS, np.inf)
        for thing, gain in zip(things, gains):
            k = int(round(thing["bearing"] / (2.0 * np.pi / BEARINGS))) % BEARINGS
            if thing["distance"] < nearest[k]:
                nearest[k] = thing["distance"]
                ring[k, :8] = thing["look"]
                ring[k, 8] = np.exp(-thing["distance"])
                ring[k, 9] = float(thing["seen"])
                ring[k, 10] = float(np.clip(gain, 0.0, 1.0))
        return ring.reshape(1, -1)

    def _ring_by_kind(self, things: list) -> np.ndarray:
        """The map by kind in the body's frame: for each kind the nearest thing's bearing on
        12 fields around the body, its nearness on 3 fields, and whether it is in view."""
        ring = np.zeros((len(KINDS), RING_PER_KIND))
        if not self.gene["ring"]:
            return ring.reshape(1, -1)
        nearest = np.full(len(KINDS), np.inf)
        for thing in things:
            k = thing["kind"]
            if thing["distance"] < nearest[k]:
                nearest[k] = thing["distance"]
                ring[k, :RING_BEARING] = around(thing["bearing"], RING_BEARING)
                ring[k, RING_BEARING:RING_BEARING + RING_NEAR] = along(
                    np.exp(-thing["distance"]), RING_NEAR)
                ring[k, -1] = float(thing["seen"])
        return ring.reshape(1, -1)

    def _gaze_tuned(self, thing, focused: bool, head: float) -> np.ndarray:
        gaze = np.zeros((1, TUNED["gaze"]))
        gaze[0, 15:18] = along(head, 3, -1.31, 1.31)
        if thing is not None:
            gaze[0, :12] = around(thing["bearing"], 12)
            gaze[0, 12:15] = along(np.exp(-thing["distance"]), 3)
            gaze[0, 18] = float(focused)
            gaze[0, 19] = float(thing["seen"])
        return gaze

    def _attended(self, things: list, head: float) -> tuple[dict | None, bool]:
        """The thing the eyes rest on: the focus's thing, else the nearest thing in view
        straight ahead of the head."""
        focus = self.brain.focus
        if focus is not None and things:
            best = min(things, key=lambda t: float(np.linalg.norm(t["place"] - focus.place[:2])))
            if np.linalg.norm(best["place"] - focus.place[:2]) <= self.gene["near"]:
                return best, True
        ahead = [t for t in things if t["seen"] and abs(wrap(t["bearing"] - head))
                 <= self.gene["ahead"]]
        return (min(ahead, key=lambda t: t["distance"]), False) if ahead else (None, False)

    def _curiosity(self, things: list) -> float:
        surprise = getattr(self.home, "surprise", None)
        if surprise is None or not things:
            return 0.0
        last = np.asarray(surprise.last[0], dtype=float)
        total = sum(min(float(last[np.asarray(t["cells"], dtype=int)].max()), 3.0) / 3.0
                    for t in things)
        return float(min(self.gene["curiosity_cap"], self.gene["curiosity"] * total))

    # -- one moment

    def moment(self, sensed, mode: str = "alone", shown=None) -> np.ndarray:
        """One moment of the life: `sense`, then `decide`."""
        self.sense(sensed)
        return self.decide(mode, shown)

    def move(self, room) -> None:
        """Another room: the map is emptied and keeps what it learned."""
        self.room = room
        room.watch(self.home.centers)
        self.home.reset()
        self.heard = None
        self.things = []

    def sense(self, sensed) -> None:
        """The first half of a moment: the eye's reports reach the map, and the moment's
        observation and pay are made."""
        brain, home, room = self.brain, self.home, self.room
        at, heading = self._pose(sensed.body)
        home.moment(seen=[(s["kind"], s["place"], {f: r[0] for f, r in look_rows(s["look"]).items()})
                          for s in sensed.seen],
                    lit=np.asarray(sensed.lit, dtype=bool))
        things = self.things = self._read_map(at, heading, sensed.seen)
        thing, focused = self.attended = self._attended(things, sensed.head)
        head = float(sensed.head)
        turn_to = thing["bearing"] if focused else 0.0
        room.set_head(turn_to)
        gaze = np.zeros((1, SENSES["gaze"]))
        gaze[0, 0], gaze[0, 1] = 0.5 + 0.5 * np.sin(head), 0.5 + 0.5 * np.cos(head)
        if thing is not None:
            gaze[0, 2] = 0.5 + 0.5 * np.sin(thing["bearing"])
            gaze[0, 3] = 0.5 + 0.5 * np.cos(thing["bearing"])
            gaze[0, 4] = min(1.0, brain.focus.held / 20.0) if focused else 0.0
            gaze[0, 5] = float(abs(wrap(thing["bearing"] - head)) < 0.15)
            gaze[0, 6] = float(thing["seen"])
            gaze[0, 7] = np.exp(-thing["distance"])
        curiosity = self._curiosity(things)
        room.curiosity(curiosity)
        pay = dict(sensed.pay, curiosity=curiosity)
        total = float(sum(pay.values()))
        observation = {
            "ring": self._ring_by_kind(things) if self.tuned else self._ring(things),
            "eyes": SILENT_LOOK if thing is None else look_rows(thing["look"]),
            "gaze": self._gaze_tuned(thing, focused, head) if self.tuned else gaze,
            "rays": (rays_tuned(sensed.rays) if self.tuned else sensed.rays)[None],
            "touch": sensed.touch[None],
            "body": (body_tuned(sensed.body) if self.tuned else sensed.body)[None],
            "needs": sensed.needs[None], "since": sensed.since[None],
            "ear": np.zeros((1, EAR.width)) if self.heard is None else self.heard[0],
        }
        if self.saying is not None:
            observation["voice"] = self.saying
        asleep = any(e["e"] == "slept" for e in sensed.events) or (
            self.asleep_for > 0 and sensed.body[5] > 0.5)
        self.asleep_for = self.asleep_for + 1 if asleep else 0
        rest = True if asleep and self.asleep_for % self.gene["rest_every"] == 1 else None
        self.now = (observation, pay, total, rest, thing, at, heading)

    def decide(self, mode: str = "alone", shown=None, weight: float = 1.0) -> np.ndarray:
        """The second half: the brain lives the moment. `mode` is "alone" (the brain acts and
        learns from its pay), "watched" (the same, and the moment's lesson is `shown`, one
        answer a slot) or "shown" (`shown` moves the body and is the moment's lesson, at the
        weight `weight`; -1 leaves a slot to the brain)."""
        brain, room = self.brain, self.room
        observation, pay, total, rest, thing, at, heading = self.now
        if mode == "shown":
            labels = np.asarray(shown, dtype=int).reshape(1, len(SLOTS))
            if self.pending:
                brain.learn([total], [False], observation)
                self.pending = False
            if (labels >= 0).any():
                brain.lesson(observation, labels, weights=[float(weight)])
            own = np.asarray(brain.act(observation, greedy=True)).reshape(-1)
            answers = np.where(labels[0] >= 0, labels[0], own)
        elif mode == "watched":   # the outcome of its last act, the lesson, then its own act
            labels = np.asarray(shown, dtype=int).reshape(1, len(SLOTS))
            answers = np.asarray(brain.step(observation, reward=[total] if self.pending else None,
                                            teacher=labels, rest=rest)).reshape(-1)
            self.pending = True
        else:
            answers = np.asarray(brain.live(observation, reward=[total] if self.pending else None,
                                            rest=rest)).reshape(-1)
            self.pending = True
        said = None
        if int(answers[SLOT["voice"]]) == ANSWER["voice"]["speak"]:
            code = np.asarray(brain.say(observation), dtype=float).reshape(1, EAR.width)
            if code.any():
                said = code
        self.saying = said
        if self.heard is not None:
            self.heard[1] -= 1
            if self.heard[1] <= 0:
                self.heard = None
        room.act(answers)
        focus = brain.focus
        self.view = {
            "focus": None if focus is None else {"place": focus.place[:2].tolist(),
                                                 "held": int(focus.held), "sense": focus.sense,
                                                 "salience": float(focus.salience)},
            "attended": None if thing is None else int(thing["kind"]),
            "pay": pay, "total": total, "answers": answers.tolist(),
            "said": None if said is None else list(getattr(brain.bound, "said_from", [])),
            "resting": bool(rest), "mode": mode, "at": at, "heading": heading,
        }
        self.moments += 1
        return answers


def spec_check() -> None:
    assert sum(SENSES.values()) == int(SPEC["own_inputs"])
