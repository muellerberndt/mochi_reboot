"""The memory of heard words: what was done after a word and paid, and what a word names.

It is kept trace by trace with the repertoire (`repertoire.py`): a word here is any heard sound
the repertoire holds a trace of, whether or not Mochi says it. Three things are kept for a
trace, and the sense `recall` shows them while the word is on the ear.

  how well it is known   the trace's depth, as depth / (depth + 3)
  what was paid after it a tape of 6 stretches of 4 moments: for each stretch and slot, the share
                         of the word's paid windows each answer was given in. A treat within 36
                         moments of the word binds what was done since the word. The first paid
                         window is taken as it was, a later one moves the tape toward it. The
                         binding's hold grows with every paid window and falls when the tape was
                         followed and nothing came; a word paid twelve times is kept for good.
  what it names          a tally a kind, moved at a hearing while the eyes rest on a thing the
                         hand is at. A word with a tally of 0.6 wants that kind: the sense shows
                         the kind until a thing of it is reached. A word that holds neither acts
                         nor a name wants the hand. A word wants nothing that lies within reach
                         as it is heard, and a treat after the wanted thing was reached binds
                         no tape: it paid the coming.

Nothing here chooses an action. The sense is a fixed read of the memory, and what a Mochi does
with it is learned: in the nursery the mother does what the tape shows and goes to what is
wanted (`mother.py`), and a brain taught from her rows does the same with words and treats it
meets in its life. A born structure with these constants (spec `mind.recall`); learned: every
tape, hold and name. The gene `recall=False` of the mind leaves the sense at "nothing recalled",
for a brain that has the pay of its treats alone to bind a word to an act.
"""
from __future__ import annotations

import numpy as np

from contract import KIND, KINDS, SLOT, SLOTS, SPEC, along

RULES = {k: v for k, v in SPEC["mind"]["recall"].items() if k != "about"}
BINS, BIN = int(RULES["bins"]), int(RULES["bin"])
SPAN = BINS * BIN                                       # moments the tape covers
STARTS = np.concatenate([[0], np.cumsum(SLOTS)[:-1]])   # where each slot's answers begin
ONCE = (SLOT["hop"], SLOT["voice"])     # given at one moment of a stretch, they count for it
MOUTH = SLOT["mouth"]                   # a take, else a let go, else hold
NAMELESS = (KIND["hand"], KIND["light"])
WIDTH = 4 + sum(SLOTS) + len(KINDS)
assert WIDTH == int(SPEC["brain_senses"]["recall"]["width"])


def stretches(answers) -> np.ndarray:
    """The answers of a window by stretch: for each begun stretch and slot the answer given,
    -1 for a stretch with no moment in it."""
    out = np.full((BINS, len(SLOTS)), -1)
    given = np.asarray(answers, dtype=int).reshape(-1, len(SLOTS))
    for b in range(BINS):
        part = given[b * BIN:(b + 1) * BIN]
        if not len(part):
            break
        for s, width in enumerate(SLOTS):
            column = part[:, s]
            if s in ONCE:
                out[b, s] = int(column.max())
            elif s == MOUTH:
                out[b, s] = 2 if (column == 2).any() else 0 if (column == 0).any() else 1
            else:       # the most frequent answer, the later one of two alike
                counts = np.bincount(column, minlength=width)
                most = np.flatnonzero(counts == counts.max())
                out[b, s] = int(max(most, key=lambda v: int(np.flatnonzero(column == v)[-1])))
    return out


class Recall:
    def __init__(self, repertoire, **rules) -> None:
        unknown = set(rules) - set(RULES)
        if unknown:
            raise ValueError(f"no rule {sorted(unknown)[0]!r}")
        self.rule = {**RULES, **rules}
        self.repertoire = repertoire
        repertoire.follow.append(self)
        n = len(repertoire.codes)
        self.tape = np.zeros((n, BINS, sum(SLOTS)))
        self.hold = np.zeros(n)
        self.paid = np.zeros(n, dtype=int)
        self.name = np.zeros((n, len(KINDS)))
        self.window: dict | None = None     # the word on the ear: its trace and the answers since
        self.wanted: list | None = None     # the kind a word wants, moments left, how strongly
        self.event: str | None = None       # what the last call did: "bound", "faded", "named"

    # -- kept trace by trace with the repertoire

    def new(self) -> None:
        self.tape = np.concatenate([self.tape, np.zeros((1, BINS, sum(SLOTS)))])
        self.hold = np.append(self.hold, 0.0)
        self.paid = np.append(self.paid, 0)
        self.name = np.concatenate([self.name, np.zeros((1, len(KINDS)))])

    def gone(self, k: int) -> None:
        keep = np.arange(len(self.hold)) != k
        self.tape, self.hold, self.paid, self.name = (self.tape[keep], self.hold[keep],
                                                      self.paid[keep], self.name[keep])
        if self.window is not None:
            if self.window["k"] == k:
                self.window = None
            elif self.window["k"] > k:
                self.window["k"] -= 1

    # -- what a trace holds

    def bound(self, k: int) -> bool:
        """Whether the word shows acts."""
        return bool(self.hold[k] * self.tape[k].max() >= self.rule["show"])

    def named(self, k: int) -> int | None:
        """The kind the word names, None where it names none."""
        kind = int(self.name[k].argmax())
        return kind if self.name[k, kind] >= self.rule["name_show"] else None

    def known(self, k: int) -> float:
        depth = float(self.repertoire.depth[k])
        return depth / (depth + float(self.rule["familiar"]))

    # -- the life

    def heard(self, shown: int | None = None, near=()) -> None:
        """A word reached the ear, and the repertoire holds its trace as `last`. `shown` is the
        kind of the thing the eyes rest on where the hand is at it, None otherwise; `near` are
        the kinds of the things within reach."""
        self._close()
        self.wanted = None
        k = self.repertoire.last
        if k is None:
            return
        if shown is not None and shown not in NAMELESS and not self.bound(k):
            target = np.zeros(len(KINDS))
            target[int(shown)] = 1.0
            self.name[k] += self.rule["name_rate"] * (target - self.name[k])
            self.event = "named"
        self.window = {"k": k, "answers": [], "shown": self.bound(k), "paid": False,
                       "reached": False}
        if not self.bound(k):
            kind = self.named(k)
            wanted = ([KIND["hand"], int(self.rule["want"]), 1.0] if kind is None else
                      [kind, int(self.rule["want"]), float(self.name[k, kind])])
            self.wanted = None if wanted[0] in near else wanted

    def treat(self) -> None:
        """A treat. Within the pay window of the word on the ear it binds what was done since
        the word; a word that names a kind takes no acts."""
        w = self.window
        if w is None or w["paid"] or not w["answers"] or len(w["answers"]) > self.rule["pay_window"]:
            return
        k = w["k"]
        if self.named(k) is not None or w["reached"]:
            return
        done = stretches(w["answers"])
        if not self.bound(k):
            self.tape[k] = 0.0          # what it held has faded: the window is taken as it was
        for b in range(BINS):
            if done[b, 0] < 0:
                break
            row = np.zeros(sum(SLOTS))
            row[STARTS + done[b]] = 1.0
            self.tape[k, b] = row if not self.tape[k, b].any() else (
                self.tape[k, b] + self.rule["rate"] * (row - self.tape[k, b]))
        self.hold[k] += self.rule["gain"] * (1.0 - self.hold[k])
        self.paid[k] += 1
        self.name[k] = 0.0
        self.wanted = None
        w["paid"], w["shown"] = True, True
        self.event = "bound"

    def moment(self, answers, reached: bool = False) -> None:
        """The answers of a moment, and whether a thing of the wanted kind was reached at it."""
        w = self.window
        if w is not None:
            w["answers"].append(np.asarray(answers, dtype=int).reshape(-1).copy())
            if len(w["answers"]) > max(int(self.rule["pay_window"]), SPAN):
                self._close()
        if self.wanted is not None:
            if reached:
                self.wanted[1] = min(self.wanted[1], 10)
                if w is not None:
                    w["reached"] = True
            self.wanted[1] -= 1
            if self.wanted[1] <= 0:
                self.wanted = None

    def followed(self) -> float | None:
        """The share of the tape's shown answers the window gave so far, None where the tape
        showed none in the stretches lived."""
        w = self.window
        if w is None or not w["answers"]:
            return None
        k = w["k"]
        done, tape = stretches(w["answers"]), self.tape[k] * self.hold[k]
        same = shown = 0
        for b in range(BINS):
            if done[b, 0] < 0:
                break
            for s, (start, width) in enumerate(zip(STARTS, SLOTS)):
                part = tape[b, start:start + width]
                if part.max() >= self.rule["show"]:
                    shown += 1
                    same += int(part.argmax() == done[b, s])
        return same / shown if shown else None

    def _close(self) -> None:
        """The window ends. A tape that was followed and not paid loses of its hold."""
        w = self.window
        if w is not None and w["shown"] and not w["paid"] and (self.followed() or 0.0) >= 0.5:
            k = w["k"]
            floor = min(float(self.rule["floor_most"]),
                        float(self.rule["floor_per_paid"]) * float(self.paid[k]))
            self.hold[k] = max(min(floor, self.hold[k]), self.hold[k] * self.rule["fade"])
            self.event = "faded"
        self.window = None

    def forget(self) -> None:
        """Another room, or a silence: no word is on the ear."""
        self._close()
        self.wanted = None

    # -- the sense and what the mother reads

    def _on(self) -> bool:
        return self.window is not None and len(self.window["answers"]) < SPAN

    def read(self) -> np.ndarray:
        """The sense `recall`, `(1, 35)`."""
        out = np.zeros((1, WIDTH))
        if self._on():
            k, age = self.window["k"], len(self.window["answers"])
            out[0, 1:4] = along(self.known(k), 3)
            out[0, 4:4 + sum(SLOTS)] = self.tape[k, age // BIN] * self.hold[k]
        if self.wanted is not None:
            out[0, 4 + sum(SLOTS) + self.wanted[0]] = self.wanted[2]
        out[0, 0] = float(not self._on() and self.wanted is None)
        return out

    def shown(self) -> dict:
        """What the sense shows at this moment, as the mother reads it: the answer of each slot
        the tape shows, the wanted kind, and whether a word is on."""
        acts = {}
        if self._on():
            k, age = self.window["k"], len(self.window["answers"])
            row = self.tape[k, age // BIN] * self.hold[k]
            for s, (start, width) in enumerate(zip(STARTS, SLOTS)):
                part = row[start:start + width]
                if part.max() >= self.rule["show"]:
                    acts[s] = int(part.argmax())
        return {"acts": acts, "wanted": None if self.wanted is None else int(self.wanted[0]),
                "word": self._on()}

    # -- what a keeper of the nursery lays into it, as an earlier life would have

    def teach(self, k: int, tape: np.ndarray, hold: float, paid: int) -> None:
        self.tape[k] = np.asarray(tape, dtype=float).reshape(BINS, sum(SLOTS))
        self.hold[k], self.paid[k] = float(hold), int(paid)
        self.name[k] = 0.0

    def call(self, k: int, kind: int, tally: float = 1.0) -> None:
        self.name[k] = 0.0
        self.name[k, int(kind)] = float(tally)

    # -- what a saved Mochi keeps

    def arrays(self) -> dict:
        return {"tape": self.tape, "hold": self.hold, "paid": self.paid, "name": self.name}

    def restore(self, arrays: dict) -> None:
        self.tape = np.asarray(arrays["tape"], dtype=float).reshape(-1, BINS, sum(SLOTS))
        self.hold = np.asarray(arrays["hold"], dtype=float)
        self.paid = np.asarray(arrays["paid"], dtype=int)
        self.name = np.asarray(arrays["name"], dtype=float).reshape(-1, len(KINDS))
        self.window = self.wanted = None
