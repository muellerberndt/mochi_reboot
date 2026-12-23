"""The memory of quirks: what Mochi does at a kind of toy, and at the hand.

The memory of heard words (`recall.py`) keeps what was paid with a word. This one keeps the
same for the kinds of toys and for the player's hand: for each a tape of 6 stretches of 4
moments, a hold and a count of paid windows. A quirk at the hand is how this Mochi greets its
player. It reads the word memory's history of answers and marked acts, binds
with its rules and shows through its sense, so a brain that follows the tape of a word
follows the tape of a quirk with no lesson of its own.

  what binds   A treat with no word on the ear, while the eyes rest on a toy within `range`:
               the trick of the last moments (`mind.recall.before`) is bound to the kind of
               that toy, as a word's paid window is. Mochi's own delight binds as well, with
               the smaller gain `own_gain`: a moment whose curiosity pay is `delight` or more,
               which is a bell that rang or a mouse that ran. One delight leaves the tape under
               what shows. A second one at the same kind with the same trick makes the quirk,
               and with another trick it does not: a kind holds a quirk where its tape shows
               an answer in every slot of its first stretch. A fright with no word on the ear
               binds a stop.
  what shows   When the eyes come to rest on a toy within `range` whose kind holds a tape that
               shows, with no word on the ear and `again` moments or more after the last
               quirk: the tape shows for its 6 stretches, through the sense `recall`.
  what fades   A quirk that was followed, with no treat and no delight after it, loses of its
               hold as a followed word does. A fad lasts while it delights or is treated, and
               a quirk treated twelve times is kept for good.

Nothing here chooses an action. Which toy a Mochi takes a quirk at, and which trick, follows
from what it happened to do when a treat or its own delight came, so two Mochis of one brain
come to different quirks. A born structure with these constants (spec `mind.quirk`, and the
tape rules of `mind.recall`); learned: every tape and hold. The gene `quirks=False` of the
mind leaves the memory out, for a brain that has its own learning alone to repeat what paid.
"""
from __future__ import annotations

import numpy as np

from contract import KIND, KINDS, SLOTS, SPEC, TASTED
from recall import BIN, BINS, RESTING, SPAN, STARTS, acts_of, bind, faded, kept_to, trick

RULES = {k: v for k, v in SPEC["mind"]["quirk"].items() if k != "about"}
TOYS = frozenset(TASTED) | {KIND["hand"]}   # the kinds a quirk is kept for: the toys and the hand


class Quirks:
    def __init__(self, recall, **rules) -> None:
        unknown = set(rules) - set(RULES)
        if unknown:
            raise ValueError(f"no rule {sorted(unknown)[0]!r}")
        self.rule = {**RULES, **rules}
        self.recall = recall                # the word memory: its history and its tape rules
        self.tape = np.zeros((len(KINDS), BINS, sum(SLOTS)))
        self.hold = np.zeros(len(KINDS))
        self.paid = np.zeros(len(KINDS), dtype=int)
        self.window: dict | None = None     # the quirk that shows: its kind and the answers since
        self.since = int(self.rule["again"])    # moments since a quirk began to show
        self.delighted = int(self.rule["again"])    # moments since its own delight bound one
        self.event: str | None = None       # what the last call did: "bound", "own", "stopped", "faded"
        self.at: int | None = None          # and the kind it did it to

    # -- what a kind holds

    def bound(self, k: int) -> bool:
        """Whether the kind holds a quirk: its tape shows an answer in every slot of its first
        stretch. Two tricks bound in turn leave the slots they differ in under what shows,
        and no quirk until one of them is bound again."""
        first = self.tape[k, 0]
        least = min(float(first[start:start + width].max()) for start, width in zip(STARTS, SLOTS))
        return bool(self.hold[k] * least >= self.recall.rule["show"])

    def on(self) -> bool:
        return self.window is not None and len(self.window["answers"]) < SPAN

    def known(self) -> float:
        """How well the quirk that shows is known: its paid windows, as the depth of a word."""
        paid = float(self.paid[self.window["k"]])
        return paid / (paid + float(self.recall.rule["familiar"]))

    def row(self) -> np.ndarray:
        """The stretch of the tape that shows at this moment, times its hold."""
        k, age = self.window["k"], len(self.window["answers"])
        return self.tape[k, age // BIN] * self.hold[k]

    def _at(self, kind, distance) -> bool:
        return kind is not None and int(kind) in TOYS and float(distance) <= self.rule["range"]

    # -- the life

    def see(self, kind, distance: float, word: bool) -> None:
        """Once a moment: the kind of the thing the eyes rest on (None for none), how far it
        lies, and whether a word is on the ear."""
        self.since += 1
        self.delighted += 1
        if (self.window is None and not word and self._at(kind, distance)
                and self.since >= self.rule["again"] and self.bound(int(kind))):
            self.window = {"k": int(kind), "answers": [], "marks": [], "paid": False}
            self.since = 0

    def _take(self, kind, distance, gain: float, stop: bool = False) -> bool:
        """A window is bound with `gain`: the window of the quirk that shows, paid for what
        was done since it showed, else the last moments at the toy the eyes rest on."""
        w = self.window
        if w is not None:
            if w["paid"] or not w["answers"] or len(w["answers"]) > self.recall.rule["pay_window"]:
                return False
            k, lived = w["k"], list(zip(w["answers"], w["marks"]))
            w["paid"] = True
        elif self._at(kind, distance) and self.recall.past:
            k, lived = int(kind), list(self.recall.past)
        else:
            return False
        done = (np.tile(RESTING, (BINS, 1)) if stop else
                trick([a for a, _ in lived], [m for _, m in lived]))
        if not self.bound(k) and (stop or gain >= self.recall.rule["show"]):
            self.tape[k] = 0.0          # what it held has faded: the window is taken as it was
        bind(self.tape[k], done, self.recall.rule["rate"])
        self.hold[k] += gain * (1.0 - self.hold[k])
        self.paid[k] += 1
        self.at = k
        return True

    def treat(self, kind, distance: float) -> None:
        """A treat with no word on the ear."""
        if self._take(kind, distance, float(self.recall.rule["gain"])):
            self.event = "bound"

    def delight(self, kind, distance: float) -> None:
        """A moment of its own delight with no word on the ear. A delight lasts some moments
        and binds once: the next binds `again` moments later or more, or pays the quirk that
        shows."""
        if self.window is None and self.delighted < self.rule["again"]:
            return
        if self._take(kind, distance, float(self.rule["own_gain"])):
            self.delighted = 0
            self.event = "own"

    def fright(self, kind, distance: float) -> None:
        """A fright with no word on the ear: the toy the eyes rest on holds a stop."""
        if self._take(kind, distance, float(self.recall.rule["gain"]), stop=True):
            self.event = "stopped"

    def moment(self, answers, marks) -> None:
        """The answers and the marked acts of a moment, as the word memory keeps them."""
        w = self.window
        if w is None:
            return
        w["answers"].append(answers)
        w["marks"].append(marks)
        if len(w["answers"]) > max(int(self.recall.rule["pay_window"]), SPAN):
            self._close()

    def followed(self) -> float | None:
        w = self.window
        if w is None or not w["answers"]:
            return None
        return kept_to(w["answers"], self.tape[w["k"]] * self.hold[w["k"]], self.recall.rule["show"])

    def _close(self) -> None:
        """The window ends. A tape that was followed and not paid loses of its hold."""
        w = self.window
        if w is not None and not w["paid"] and (self.followed() or 0.0) >= 0.5:
            k = w["k"]
            self.hold[k] = faded(float(self.hold[k]), int(self.paid[k]), self.recall.rule)
            self.event, self.at = "faded", k
        self.window = None

    def forget(self) -> None:
        """Another room: no quirk shows."""
        self._close()

    def shown(self) -> dict:
        """What shows at this moment: the kind whose quirk is on, and the answers it shows."""
        if not self.on():
            return {"kind": None, "acts": {}}
        return {"kind": int(self.window["k"]), "acts": acts_of(self.row(), self.recall.rule["show"])}

    # -- what a keeper of the nursery lays into it, as an earlier life would have

    def teach(self, kind: int, tape: np.ndarray, hold: float, paid: int) -> None:
        self.tape[int(kind)] = np.asarray(tape, dtype=float).reshape(BINS, sum(SLOTS))
        self.hold[int(kind)], self.paid[int(kind)] = float(hold), int(paid)

    # -- what a saved Mochi keeps

    def arrays(self) -> dict:
        return {"tape": self.tape, "hold": self.hold, "paid": self.paid}

    def restore(self, arrays: dict) -> None:
        self.tape = np.asarray(arrays["tape"], dtype=float).reshape(len(KINDS), BINS, sum(SLOTS))
        self.hold = np.asarray(arrays["hold"], dtype=float)
        self.paid = np.asarray(arrays["paid"], dtype=int)
        self.window = None
