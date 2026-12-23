"""The memory of heard words: what was done after a word and paid, and what a word names.

It is kept trace by trace with the repertoire (`repertoire.py`): a word here is any heard sound
the repertoire holds a trace of, whether or not Mochi says it. Three things are kept for a
trace, and the sense `recall` shows them while the word is on the ear.

  how well it is known   the trace's depth, as depth / (depth + 3)
  what was paid with it   a tape of 6 stretches of 4 moments: for each stretch and slot, the share
                         of the word's paid windows each answer was given in. A treat within 36
                         moments of the word binds the trick of the window (below). The first
                         paid window is taken as it was, a later one moves the tape toward it.
                         The binding's hold grows with every paid window and falls when the tape
                         was followed and nothing came; a word paid twelve times is kept for good.
                         A fright within those moments binds a stop in the same way: the
                         tape of a body at rest. A shouted word is a word and a fright in one,
                         so shouting a word makes it a stop, which a word said calmly then
                         shows for as long as its hold lasts.
  what it names          a tally a kind, moved at a hearing where the hand showed a thing of
                         it, then or a little before (the mind keeps what was shown for
                         `name_before` moments; the eyes rest on the thing or on the hand at
                         it). A word with a tally of 0.6 wants that kind: the sense shows the
                         kind until a thing of it is reached. A word that holds neither acts nor
                         a name wants the hand. A word wants nothing that lies within reach as
                         it is heard, and a treat after the wanted thing was reached binds no
                         tape: it paid the coming.

The trick of a window. A treat marks acts: a hop, a take, a let go and an utterance that took
place (the room's events tell), and lying down. Where the window holds marked acts, the trick is
those acts on a resting body, from the first of them to the last (its last 6 stretches where it
is longer). Where it holds none, the trick is the way the body moved over the last 6 stretches
before the treat: its drive and its turn, the other slots at rest. A stretch of the tape past
the end of a later paid trick loses of its shares, so a player who pays early shortens the
trick. Every tape starts at its first act, which is why an answer comes at once.

A player teaches a word in two ways. The word comes first and the act follows it: the window
since the word holds the act. Or the act comes first and the player names it: the word reaches
the mind when the act is over, since the player speaks on seeing it and the ear waits for the
word's end. So where a word that shows no acts was followed by no marked act, its window begins
`before` moments ahead of the word (1.6 s), and a hop named as it happens is in it. A word that
shows its tape is paid for what was done since it was heard.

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
RESTING = np.array([1, 1, 0, 1, 0, 0])  # stay, none, no hop, hold, quiet, up
MOVES = [SLOT["drive"], SLOT["turn"]]   # how the body moves
ACTS = [s for s in range(len(SLOTS)) if s not in MOVES]     # what a treat marks
EFFECT = {"hopped": (SLOT["hop"], 1), "took": (MOUTH, 2), "dropped": (MOUTH, 0)}   # an event's act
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


def trick(answers, marks) -> np.ndarray:
    """What a treat binds of a window, by stretch as `stretches` gives it. `answers` are the
    window's answers and `marks` the acts that took place in it, a moment each (-1 a slot with
    none). With marked acts: those acts on a resting body, from the first marked moment to the
    last. With none: the drive and the turn of the window, the other slots at rest. The last
    stretches before the treat where the window is longer than the tape."""
    given = np.asarray(answers, dtype=int).reshape(-1, len(SLOTS))
    marks = np.asarray(marks, dtype=int).reshape(-1, len(SLOTS))
    done = np.tile(RESTING, (len(given), 1))
    marked = np.flatnonzero((marks >= 0).any(axis=1))
    if len(marked):
        done = np.where(marks >= 0, marks, done)[marked[0]:marked[-1] + 1]
    else:
        done[:, MOVES] = given[:, MOVES]
    return stretches(done[-SPAN:])


def bind(tape: np.ndarray, done: np.ndarray, rate: float) -> None:
    """A paid window moves a tape (stretches by answers, changed in place). A stretch the tape
    holds nothing of takes the window's answers as they were, another moves toward them by
    `rate`, and a stretch past the end of the window's trick loses `rate` of what it holds."""
    for b in range(BINS):
        if done[b, 0] < 0:
            tape[b] -= rate * tape[b]
            continue
        row = np.zeros(sum(SLOTS))
        row[STARTS + done[b]] = 1.0
        tape[b] = row if not tape[b].any() else tape[b] + rate * (row - tape[b])


def acts_of(row: np.ndarray, show: float) -> dict:
    """The answer of each slot a stretch of a tape shows (the tape times its hold)."""
    acts = {}
    for s, (start, width) in enumerate(zip(STARTS, SLOTS)):
        part = row[start:start + width]
        if part.max() >= show:
            acts[s] = int(part.argmax())
    return acts


def kept_to(answers, tape: np.ndarray, show: float) -> float | None:
    """The share of a shown tape's acts that the answers of a window gave, None where the
    tape (times its hold) showed none in the stretches lived. The acts of a tape are its
    answers that are no rest (a hop, a take, a turn); a tape of rest alone counts every
    answer."""
    done = stretches(answers)
    cells = []
    for b in range(BINS):
        if done[b, 0] < 0:
            break
        for s, answer in acts_of(tape[b], show).items():
            cells.append((answer != RESTING[s], answer == done[b, s]))
    acts = [same for act, same in cells if act]
    counted = acts or [same for _, same in cells]
    return sum(counted) / len(counted) if counted else None


def faded(hold: float, paid: int, rule: dict) -> float:
    """The hold of a tape that was followed with nothing after it: `fade` times itself, and
    never under `floor_per_paid` times its paid windows, at most `floor_most`."""
    floor = min(float(rule["floor_most"]), float(rule["floor_per_paid"]) * float(paid))
    return max(min(floor, hold), hold * float(rule["fade"]))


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
        self.past: list = []                # the last `before` moments: answers and marked acts
        self.wanted: list | None = None     # the kind a word wants, moments left, how strongly
        self.event: str | None = None       # what the last call did: "bound", "stopped", "faded", "named"
        self.quirk = None                   # the memory of quirks (`quirk.py`), which shows through this sense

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
        kind of the thing the hand showed, at this moment or within `name_before` moments
        before it, None otherwise; `near` are the kinds of the things within reach."""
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
        self.window = {"k": k, "answers": [], "marks": [], "before": list(self.past),
                       "shown": self.bound(k), "paid": False, "reached": False}
        if not self.bound(k):
            kind = self.named(k)
            wanted = ([KIND["hand"], int(self.rule["want"]), 1.0] if kind is None else
                      [kind, int(self.rule["want"]), float(self.name[k, kind])])
            self.wanted = None if wanted[0] in near else wanted

    def happened(self, events) -> None:
        """The room's events of the moment after an answer: a hop, a take or a let go that
        took place is a marked act of that answer's moment."""
        if not self.past:
            return
        for event in events:
            if event in EFFECT:
                slot, answer = EFFECT[event]
                self.past[-1][1][slot] = answer     # the window's last moment is this same row

    def treat(self) -> None:
        """A treat. Within the pay window of the word on the ear it binds the trick of the
        window: of what was done since the word, and from `before` moments ahead of the word
        where the word showed no tape and no marked act followed it. A word that names a kind
        takes no acts."""
        w = self.window
        if w is None or w["paid"] or not w["answers"] or len(w["answers"]) > self.rule["pay_window"]:
            return
        k = w["k"]
        if self.named(k) is not None or w["reached"]:
            return
        lived = list(zip(w["answers"], w["marks"]))
        if not w["shown"] and not any((marks >= 0).any() for _, marks in lived):
            lived = w["before"] + lived
        done = trick([a for a, _ in lived], [m for _, m in lived])
        if not self.bound(k):
            self.tape[k] = 0.0          # what it held has faded: the window is taken as it was
        bind(self.tape[k], done, self.rule["rate"])
        self.hold[k] += self.rule["gain"] * (1.0 - self.hold[k])
        self.paid[k] += 1
        self.name[k] = 0.0
        self.wanted = None
        w["paid"], w["shown"] = True, True
        self.event = "bound"

    def fright(self) -> None:
        """A fright. Within the pay window of the word on the ear it binds a stop to the word:
        the tape of a body at rest in every stretch, bound as a paid window binds its trick. A
        shouted word is a word and a fright in one, so it holds a stop from its first shout
        on. A word that names a kind takes no stop."""
        w = self.window
        if w is None or w["paid"] or len(w["answers"]) > self.rule["pay_window"]:
            return
        k = w["k"]
        if self.named(k) is not None:
            return
        if not self.bound(k):
            self.tape[k] = 0.0          # what it held has faded: the stop is taken as it is
        bind(self.tape[k], np.tile(RESTING, (BINS, 1)), self.rule["rate"])
        self.hold[k] += self.rule["gain"] * (1.0 - self.hold[k])
        self.paid[k] += 1
        self.name[k] = 0.0
        self.wanted = None
        w["paid"], w["shown"] = True, True
        self.event = "stopped"

    def moment(self, answers, reached: bool = False, spoke: bool = False) -> None:
        """The answers of a moment, whether a thing of the wanted kind was reached at it, and
        whether an utterance of its own began at it."""
        answers = np.asarray(answers, dtype=int).reshape(-1).copy()
        marks = np.full(len(SLOTS), -1)
        if spoke:
            marks[SLOT["voice"]] = 1
        if answers[SLOT["lie"]] == 1:
            marks[SLOT["lie"]] = 1
        self.past.append((answers, marks))
        del self.past[:-int(self.rule["before"])]
        w = self.window
        if w is not None:
            w["answers"].append(answers)
            w["marks"].append(marks)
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
        """The share of the tape's shown acts the window gave so far, None where the tape
        showed none in the stretches lived. The acts of a tape are its answers that are no
        rest (a hop, a take, a turn); a tape of rest alone counts every answer."""
        w = self.window
        if w is None or not w["answers"]:
            return None
        k = w["k"]
        return kept_to(w["answers"], self.tape[k] * self.hold[k], self.rule["show"])

    def _close(self) -> None:
        """The window ends. A tape that was followed and not paid loses of its hold."""
        w = self.window
        if w is not None and w["shown"] and not w["paid"] and (self.followed() or 0.0) >= 0.5:
            k = w["k"]
            self.hold[k] = faded(float(self.hold[k]), int(self.paid[k]), self.rule)
            self.event = "faded"
        self.window = None

    def forget(self) -> None:
        """Another room, or a silence: no word is on the ear."""
        self._close()
        self.wanted = None
        self.past = []

    # -- the sense and what the mother reads

    def _on(self) -> bool:
        return self.window is not None and len(self.window["answers"]) < SPAN

    def read(self) -> np.ndarray:
        """The sense `recall`, `(1, 35)`."""
        out = np.zeros((1, WIDTH))
        quirk = self.quirk is not None and not self._on() and self.quirk.on()
        if self._on():
            k, age = self.window["k"], len(self.window["answers"])
            out[0, 1:4] = along(self.known(k), 3)
            out[0, 4:4 + sum(SLOTS)] = self.tape[k, age // BIN] * self.hold[k]
        elif quirk:         # no word on the ear: the quirk of the toy the eyes rest on
            out[0, 1:4] = along(self.quirk.known(), 3)
            out[0, 4:4 + sum(SLOTS)] = self.quirk.row()
        if self.wanted is not None:
            out[0, 4 + sum(SLOTS) + self.wanted[0]] = self.wanted[2]
        out[0, 0] = float(not self._on() and not quirk and self.wanted is None)
        return out

    def shown(self) -> dict:
        """What the sense shows at this moment, as the mother reads it: the answer of each slot
        the tape shows, the wanted kind, and whether a word is on."""
        acts = {}
        if self._on():
            k, age = self.window["k"], len(self.window["answers"])
            acts = acts_of(self.tape[k, age // BIN] * self.hold[k], self.rule["show"])
        elif self.quirk is not None and self.quirk.on():
            acts = acts_of(self.quirk.row(), self.rule["show"])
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
        self.past = []
