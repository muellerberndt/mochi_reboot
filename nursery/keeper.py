"""The keeper and the trainer: scripted players for the nursery, and the words they say.

The keeper fills the bowl (sooner when the young one calls at the empty bowl), brings a toy from
time to time, moves the bowl on rare days, shows its hand and strokes the young one when it
comes to the hand, comes and strokes it when it calls while lonely, and names the thing its
eyes rest on.
The trainer teaches tricks as a player does: it says a word, and a treat follows when the young
one does the trick within a few moments. Both move the room's things and never the young one.
A pet in the page has its player instead.
"""
from __future__ import annotations

import json

import numpy as np

from contract import FLOOR, KIND, KINDS, WORDS

TOYS = ["ball", "block", "box", "bell", "mouse", "lamp", "ramp", "other", "lever"]


class Words:
    """The words a keeper says: one a kind and `extra` more (the words of tricks), drawn from
    the table of made-up words as the page's ear hears them (`words/`, written by the voice
    crate: 160 words, 8 takes each). A take is one of the word's takes, as the ear gives it."""

    def __init__(self, seed: int = 0, extra: int = 8) -> None:
        self.rng = np.random.default_rng(seed)
        about = json.loads((WORDS / "words.json").read_text())
        self.table = np.fromfile(WORDS / "words.bin", dtype="<f4").reshape(
            about["words"], about["takes"], about["width"]).astype(float)
        self.own = self.rng.choice(len(self.table), size=len(KINDS) + extra, replace=False)
        self.spelling = [about["spelling"][k] for k in self.own]

    def take(self, word: int) -> np.ndarray:
        takes = self.table[self.own[int(word)]]
        return takes[int(self.rng.integers(len(takes)))].reshape(1, -1).copy()

    def mean(self, word: int) -> np.ndarray:
        """The word's mean take."""
        return self.table[self.own[int(word)]].mean(axis=0)


class Keeper:
    def __init__(self, room, mind, seed: int = 0, refill=(150, 400), answer=(4, 12),
                 toy_every: int = 1500, most_toys: int = 6, bowl_every: int = 6000,
                 hand_every: int = 700, hand_for=(80, 160), comes=(5, 25),
                 naming: float = 0.03, words: Words | None = None) -> None:
        self.room, self.mind = room, mind
        self.rng = np.random.default_rng(seed)
        self.refill, self.answer = refill, answer
        self.toy_every, self.most_toys, self.bowl_every = toy_every, most_toys, bowl_every
        self.hand_every, self.hand_for, self.comes = hand_every, hand_for, comes
        self.coming = 0                         # moments until it comes to a lonely call
        self.naming = naming
        self.words = words or Words(seed)
        self.empty_for = 0
        self.fill_after = int(self.rng.integers(*refill))
        self.hand: np.ndarray | None = None     # where the hand is shown
        self.hand_left = 0
        self.stroking = 0
        self.named = self.answered = self.came = self.shown = self.comforted = 0

    def _bowl(self, at: np.ndarray) -> None:
        room, rng = self.room, self.rng
        if not room.of_kind("bowl"):
            return
        bowl = room.of_kind("bowl")[0]
        if any(np.linalg.norm(f.at - bowl.at) < bowl.radius for f in room.of_kind("food")):
            self.empty_for = 0
            return
        self.empty_for += 1
        if self.mind.said is not None and np.linalg.norm(at - bowl.at) < 0.6:
            sooner = self.empty_for + int(rng.integers(*self.answer))     # it called at the bowl
            if sooner < self.fill_after:
                self.fill_after = sooner
                self.answered += 1
        if self.empty_for >= self.fill_after:
            room.message("add", kind="food", pos=bowl.at + rng.normal(0.0, 0.01, 2),
                         taste=float(rng.choice([1.0, 1.0, 1.2])))
            self.empty_for, self.fill_after = 0, int(rng.integers(*self.refill))

    def _hand(self, at: np.ndarray, lying: bool) -> None:
        room, rng = self.room, self.rng
        if self.stroking:                       # a stroke lasts three moments
            self.stroking -= 1
            room.message("stroke")
            if not self.stroking:
                self.hand, self.hand_left = None, 0
                room.message("hand", pos=None)
            return
        if self.hand is None:
            if lying:
                self.coming = 0
                return
            if self.coming:                                 # on its way to a lonely call
                self.coming -= 1
                if self.coming:
                    return
                self.hand, self.hand_left, self.stroking = at.copy(), 3, 3
                self.comforted += 1
            elif self.mind.said is not None and room.need[3] >= 0.6:
                self.coming = int(rng.integers(*self.comes))
                return
            elif rng.random() < 1.0 / self.hand_every:      # the hand, somewhere in the room
                self.hand = rng.uniform([0.4, 0.4], [FLOOR[0] - 0.4, FLOOR[1] - 0.4])
                self.hand_left = int(rng.integers(*self.hand_for))
                self.shown += 1
                self.mind.hear(self.words.take(KIND["hand"]))
            else:
                return
        else:
            self.hand = np.clip(self.hand + rng.normal(0.0, 0.015, 2), 0.2, np.array(FLOOR) - 0.2)
            self.hand_left -= 1
            if np.linalg.norm(at - self.hand) < 0.35 and not lying:
                self.stroking = 3
                self.came += 1
            elif self.hand_left <= 0:
                self.hand = None
        room.message("hand", pos=self.hand)

    def moment(self, sensed) -> None:
        room, rng = self.room, self.rng
        at = np.array([sensed.body[11] * FLOOR[0], sensed.body[12] * FLOOR[1]])
        self._bowl(at)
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
        self._hand(at, bool(sensed.body[5] > 0.5))
        kind = self.mind.view.get("attended")
        if kind is not None and self.mind.heard is None and rng.random() < self.naming:
            self.mind.hear(self.words.take(kind))
            self.named += 1


TRICKS = ("hop", "lie", "speak")


class Trainer:
    """A player who teaches tricks. Every `every` moments it says one of its words; when the
    young one does that word's trick within `window` moments, a treat follows `delay` moments
    later. A word with the trick None is said as often and never paid. `asked` holds, for each asking, the
    word, the moment and the tricks done in its window; `outside` counts the tricks done at
    moments no word was asked at."""

    def __init__(self, room, mind, words: Words, tricks: dict, seed: int = 0,
                 every=(60, 140), window: int = 25, delay: int = 4,
                 treats: bool = True) -> None:
        unknown = [t for t in tricks.values() if t is not None and t not in TRICKS]
        if unknown:
            raise ValueError(f"no trick {unknown[0]!r}: one of {TRICKS}")
        self.room, self.mind, self.words, self.tricks = room, mind, words, dict(tricks)
        self.rng = np.random.default_rng((seed, 31))
        self.every, self.window, self.delay, self.treats = every, window, delay, treats
        self.wait = int(self.rng.integers(*every))
        self.word: int | None = None
        self.left = 0
        self.due: list = []                 # the moments treats are due at
        self.lying = False
        self.asked: list = []
        self.outside = dict.fromkeys(TRICKS, 0)
        self.quiet = 0
        self.t = 0

    def did(self, sensed) -> set:
        """The tricks done at this moment."""
        done = set()
        if any(e["e"] == "hopped" for e in sensed.events):
            done.add("hop")
        lying = bool(sensed.body[5] > 0.5)
        if lying and not self.lying:
            done.add("lie")
        self.lying = lying
        if self.mind.said is not None:
            done.add("speak")
        return done

    def moment(self, sensed) -> None:
        done = self.did(sensed)
        self.t += 1
        while self.due and self.due[0] <= self.t:
            self.due.pop(0)
            self.room.message("treat")
        if self.word is not None:
            self.asked[-1][2] |= done
            trick = self.tricks[self.word]
            self.left -= 1
            if trick is not None and trick in done:
                if self.treats:
                    self.due.append(self.t + self.delay)
                self.word = None
            elif self.left <= 0:
                self.word = None
            return
        self.quiet += 1
        for trick in done:
            self.outside[trick] += 1
        self.wait -= 1
        if self.tricks and self.wait <= 0 and not self.lying and self.mind.heard is None:
            self.word = int(self.rng.choice(list(self.tricks)))
            self.left = self.window
            self.wait = int(self.rng.integers(*self.every))
            self.mind.hear(self.words.take(self.word))
            self.asked.append([self.word, self.t, set()])

    def rates(self, trick: str, parts: int = 4) -> dict:
        """How often `trick` followed each word within its window, in `parts` stretches of that
        word's askings in order, and how often it falls into a window of moments with no word."""
        out = {}
        for word, own in self.tricks.items():
            asked = [a for a in self.asked if a[0] == word]
            cut = np.array_split(np.arange(len(asked)), parts)
            out[f"word {word} ({own})"] = [None if not len(c) else round(
                float(np.mean([trick in asked[k][2] for k in c])), 2) for c in cut] + [len(asked)]
        each = self.outside[trick] / max(1, self.quiet)
        out["no word"] = round(1.0 - (1.0 - each) ** self.window, 3)
        return out
