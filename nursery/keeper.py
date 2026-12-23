"""The keeper and the trainer: scripted players for the nursery, and the words they say.

The keeper fills the bowl (sooner when the young one calls at the empty bowl), brings a toy from
time to time, moves the bowl on rare days, and comes and strokes the young one when it calls
while lonely. Its hand does one thing at a time, drawn by its temper:

  call    the hand shows somewhere in the room and the keeper calls; it strokes the young one
          when it comes, and a treat may follow
  name    the hand goes to a toy and stays at it; while the young one's eyes rest on that toy
          the keeper says the toy's word
  chase   the hand rushes at the young one, hits it where it catches it, draws back and
          comes again
  visit   the hand is in the room as a player's pointer is: it glides to a place by the young
          one or onto it, rests there, follows when the young one moves on, and strokes a
          young one that stays under it. A hand of a mixed or a rough keeper comes fast at
          times, which is a fright where it is seen
  await   the hand shows while the voice asks for a thing that can be carried, or before a
          young one that carries something; it strokes the young one when the thing is let
          go at the hand, and a treat may follow

A kind keeper visits, calls and names, a rough one mostly chases, a mixed one does all four.
The hand is in the room for more than half of a life, since a player's pointer is. Its
voice asks for what the young one knows: a word with a tape (a treat follows when the tape was
followed), a new word (a treat follows some windows, whatever was done, until the word shows
acts) and the word of a kind it named (a treat may follow when the thing is reached). The
keeper lays a few words into the memory as an earlier life would have left them (`lay`), so
every life holds words that show acts and words that name things from its first moment.

The trainer teaches tricks as a player does: it says a word, and a treat follows when the young
one does the trick within a few moments. Both move the room's things and never the young one.
A pet in the page has its player instead.
"""
from __future__ import annotations

import json

import numpy as np

from contract import BODY, FLOOR, KIND, KINDS, SLOTS, WORDS, adapted
from recall import BIN, BINS, STARTS

TOYS = ["ball", "block", "box", "bell", "mouse", "lamp", "ramp", "other", "lever", "radio"]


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


TEMPERS = {        # the chance of each thing the hand does, by the keeper's temper
    "kind": {"call": 0.2, "name": 0.2, "visit": 0.6, "chase": 0.0},
    "mixed": {"call": 0.15, "name": 0.2, "visit": 0.4, "chase": 0.25},
    "rough": {"call": 0.1, "name": 0.1, "visit": 0.25, "chase": 0.55},
}
RUSHES = {"kind": 0.0, "mixed": 0.15, "rough": 0.4}      # the chance a visiting hand comes fast
GENEROUS = {"kind": 0.8, "mixed": 0.5, "rough": 0.2}     # the chance a treat follows what earns one
RESTING = np.array([1, 1, 0, 1, 0, 0])                   # stay, none, no hop, hold, quiet, up
ACTS = ((0, 0), (0, 2), (1, 0), (1, 2), (2, 1), (3, 0), (3, 2), (4, 1), (5, 1))   # slot, answer


def tape_of(rng: np.random.Generator) -> np.ndarray:
    """A made-up tape, as a taught word would hold it. One tape of five is a stop, as a shout
    leaves it: a body at rest in all six stretches. The others hold, over one to six
    stretches, either one to three acts on a resting body (three of five) or any answers."""
    stretches = int(rng.integers(1, BINS + 1))
    answers = np.tile(RESTING, (stretches, 1))
    kind = rng.random()
    if kind < 0.2:
        answers = np.tile(RESTING, (BINS, 1))
        stretches = BINS
    elif kind < 0.68:
        for _ in range(int(rng.integers(1, 4))):
            slot, answer = ACTS[int(rng.integers(len(ACTS)))]
            first = int(rng.integers(stretches))
            answers[first:int(rng.integers(first, stretches)) + 1, slot] = answer
    else:
        for slot, width in enumerate(SLOTS):
            answers[:, slot] = rng.integers(width, size=stretches)
    tape = np.zeros((BINS, sum(SLOTS)))
    for b in range(stretches):
        tape[b, STARTS + answers[b]] = 1.0
    return tape


class Keeper:
    def __init__(self, room, mind, seed: int = 0, refill=(150, 400), answer=(4, 12),
                 toy_every: int = 1500, most_toys: int = 6, bowl_every: int = 6000,
                 hand_every: int = 150, hand_for=(80, 160), comes=(5, 25),
                 temper: str = "kind", ask_every=(150, 400), tricks: int = 2, names: int = 3,
                 words: Words | None = None) -> None:
        self.room, self.mind = room, mind
        self.rng = np.random.default_rng(seed)
        self.refill, self.answer = refill, answer
        self.toy_every, self.most_toys, self.bowl_every = toy_every, most_toys, bowl_every
        self.hand_every, self.hand_for, self.comes = hand_every, hand_for, comes
        self.temper, self.ask_every = temper, ask_every
        self.coming = 0                         # moments until it comes to a lonely call
        self.words = words or Words(seed)
        self.empty_for = 0
        self.fill_after = int(self.rng.integers(*refill))
        self.hand: np.ndarray | None = None     # where the hand is
        self.hand_left = 0
        self.doing: str | None = None           # what the hand does: call, name, chase
        self.toy: int | None = None             # the thing a naming hand is at
        self.said_at = -1000
        self.speed = 0.0
        self.back = 0                           # moments a chasing hand draws back for
        self.beside = np.zeros(2)               # where a visiting hand goes, from the young one
        self.pause = self.pause_left = 0        # moments a visiting hand rests where it came to
        self.events: set = set()
        self.stroking = 0
        self.ask_in = int(self.rng.integers(*ask_every))
        self.asked: dict | None = None          # what the voice asked for and awaits
        self.t = 0
        self.taught: list = []                  # the words with a tape
        self.fresh = len(KINDS) + tricks        # a word it teaches in this life
        self.named = self.answered = self.came = self.shown = self.comforted = 0
        self.count = dict.fromkeys(("call", "name", "chase", "visit", "await", "asked", "followed",
                                    "treats", "bound", "requested", "reached", "brought"), 0)
        if mind.gene["recall"] and mind.gene["repertoire"]:
            self.lay(tricks, names)

    def _trace(self, word: int) -> int | None:
        """The trace the memory holds of `word`, None where it holds none."""
        return self.mind.repertoire._like(adapted(self.words.mean(word)).reshape(-1))

    def lay(self, tricks: int, names: int) -> None:
        """Words as an earlier life would have left them: `tricks` words with a tape and a
        hold, and `names` kinds of toys named."""
        mind, rng = self.mind, self.rng
        for word in range(len(KINDS), len(KINDS) + tricks):
            mind.repertoire.hear(adapted(self.words.mean(word)).reshape(-1))
            mind.recall.teach(mind.repertoire.last, tape_of(rng), float(rng.uniform(0.52, 1.0)),
                              int(rng.integers(1, 16)))
            self.taught.append(word)
        here = [KIND[t.kind] for t in self.room.things.values() if t.kind in TOYS]
        rest = [KIND[k] for k in TOYS if KIND[k] not in here]
        order = list(rng.permutation(here)) + list(rng.permutation(rest))   # the toys of its room first
        for kind in order[:names]:
            mind.repertoire.hear(adapted(self.words.mean(int(kind))).reshape(-1))
            mind.recall.call(mind.repertoire.last, int(kind), float(rng.uniform(0.7, 1.0)))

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

    def _say(self, word: int) -> bool:
        """Say a word where the ear is free."""
        if self.mind.heard is not None:
            return False
        self.mind.hear(self.words.take(word))
        self.said_at = self.t
        return True

    def _treat(self) -> None:
        if self.rng.random() < GENEROUS[self.temper]:
            self.room.message("treat")
            self.count["treats"] += 1

    def _leave(self) -> None:
        self.hand, self.hand_left, self.doing, self.toy = None, 0, None, None
        self.room.message("hand", pos=None)

    def _begin(self, at: np.ndarray) -> None:
        """The hand begins one of the things it does."""
        room, rng = self.room, self.rng
        chances = TEMPERS[self.temper]
        self.doing = str(rng.choice(list(chances), p=list(chances.values())))
        self.hand_left = int(rng.integers(*self.hand_for))
        low, high = np.array([0.4, 0.4]), np.array(FLOOR) - 0.4
        if self.doing == "name":
            toys = [t for t in room.things.values() if t.kind in TOYS and not t.held]
            if not toys:
                self.doing = "call"
            else:
                toy = toys[int(rng.integers(len(toys)))]
                self.toy, self.hand = toy.id, toy.at + rng.normal(0.0, 0.03, 2)
        if self.doing == "call":
            self.hand = rng.uniform(low, high)
            self._say(KIND["hand"])
        elif self.doing == "chase":
            away = rng.normal(size=2)
            self.hand = np.clip(at + 1.5 * away / np.linalg.norm(away), low, high)
            self.speed = float(rng.uniform(0.22, 0.35))     # metres a moment: a fright where seen
            self.hand_left = int(rng.integers(30, 80))
        elif self.doing == "visit":
            self.hand = rng.uniform(low, high)
            self.hand_left = int(rng.integers(150, 400))
            self._aim()
        self.count[self.doing] += 1
        self.shown += 1

    def _aim(self) -> None:
        """A visiting hand picks where it goes next: a place by the young one, or onto it, and
        how fast."""
        rng = self.rng
        far = 0.0 if rng.random() < 0.3 else float(rng.uniform(0.25, 0.9))
        angle = float(rng.uniform(-np.pi, np.pi))
        self.beside = far * np.array([np.cos(angle), np.sin(angle)])
        fast = rng.random() < RUSHES[self.temper]
        self.speed = float(rng.uniform(0.22, 0.35) if fast else rng.uniform(0.02, 0.08))
        self.pause, self.pause_left = int(rng.integers(20, 90)), 0

    def _hand(self, at: np.ndarray, lying: bool, heading: float, holding: bool) -> None:
        room, rng = self.room, self.rng
        if self.stroking:                       # a stroke lasts three moments
            self.stroking -= 1
            room.message("stroke")
            if not self.stroking:
                self._treat()
                self._leave()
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
            elif (self.mind.said is not None and room.need[3] >= 0.6
                  and self.temper != "rough"):
                self.coming = int(rng.integers(*self.comes))
                return
            elif holding and self.temper != "rough" and rng.random() < 0.03:
                angle = heading + float(rng.uniform(-0.5, 0.5))     # before it, where it sees
                self.hand = np.clip(at + float(rng.uniform(0.8, 1.3)) * np.array(
                    [np.cos(angle), np.sin(angle)]), 0.2, np.array(FLOOR) - 0.2)
                self.doing, self.hand_left = "await", int(rng.integers(*self.hand_for))
                self.count["await"] += 1
            elif rng.random() < 1.0 / self.hand_every:
                self._begin(at)
            else:
                return
        else:
            self.hand_left -= 1
            to = at - self.hand
            far = float(np.linalg.norm(to))
            if self.doing == "chase":
                if self.back:                   # it draws back after a hit, and comes again
                    self.back -= 1
                    if far < 0.9:
                        self.hand = np.clip(self.hand - 0.1 * to / max(far, 1e-9), 0.1,
                                            np.array(FLOOR) - 0.1)
                else:
                    self.hand = self.hand + min(self.speed, far) * to / max(far, 1e-9)
                    if far - self.speed < float(BODY["radius"]) + 0.06:
                        self.back = int(rng.integers(10, 25))
            elif self.doing == "visit":
                goal = np.clip(at + self.beside, 0.1, np.array(FLOOR) - 0.1)
                gap = goal - self.hand
                off = float(np.linalg.norm(gap))
                if self.pause_left > 0:         # it rests where it came to, and strokes what is under it
                    self.pause_left -= 1
                    self.hand = self.hand + rng.normal(0.0, 0.004, 2)
                    if far < float(BODY["radius"]) + 0.05 and self.t % 4 == 0:
                        room.message("stroke")
                    if not self.pause_left:
                        self._aim()
                elif off > 0.05:                # a careful hand slows down by the body
                    careful = self.speed < 0.1 and far < 0.4
                    self.hand = self.hand + min(0.03 if careful else self.speed, off) * gap / off
                else:
                    self.pause_left = self.pause
            elif self.doing == "await":
                if "dropped" in self.events and far < 0.6 and not lying:
                    self.stroking = 3
                    self.count["brought"] += 1
            elif self.doing == "name":
                toy = room.things.get(self.toy)
                thing = self.mind.attended[0]
                if toy is None or toy.held:
                    self.hand_left = 0
                else:                           # the hand stays at the toy, moving slowly
                    step = toy.at + rng.normal(0.0, 0.03, 2) - self.hand
                    self.hand = self.hand + step * min(1.0, 0.02 / max(np.linalg.norm(step), 1e-9))
                    if (thing is not None and thing["kind"] == KIND[toy.kind]
                            and np.linalg.norm(thing["place"] - toy.at) < 0.3
                            and self.t - self.said_at >= 30 and self._say(KIND[toy.kind])):
                        self.named += 1
            else:                               # a call: the hand waits where it shows
                self.hand = np.clip(self.hand + rng.normal(0.0, 0.008, 2), 0.2,
                                    np.array(FLOOR) - 0.2)
                if far < 0.35 and not lying:
                    self.stroking = 3
                    self.came += 1
            if self.hand_left <= 0 and not self.stroking:
                self._leave()
                return
        room.message("hand", pos=self.hand)

    def _voice(self, lying: bool) -> None:
        """What the voice asks for, and the treat that follows."""
        mind, rng, recall = self.mind, self.rng, self.mind.recall
        asked = self.asked
        if asked is not None:
            window = recall.window
            age = None if window is None else len(window["answers"])
            if asked["what"] == "tape":
                if age is None or age > asked["at"] + 6:
                    self.asked = None
                elif age >= asked["at"]:
                    followed = recall.followed()
                    if followed is not None and followed >= 0.8:
                        self.count["followed"] += 1
                        self._treat()
                    self.asked = None
            elif asked["what"] == "fresh":
                if age is None or age > asked["at"] + 6:
                    self.asked = None
                elif age >= asked["at"]:
                    if rng.random() < 0.5:
                        self.room.message("treat")
                        self.count["bound"] += 1
                    self.asked = None
            elif asked["what"] == "thing":
                asked["left"] -= 1
                if mind.reached:
                    self.count["reached"] += 1
                    self._treat()
                    self.asked = None
                elif asked["left"] <= 0 or recall.wanted is None:
                    self.asked = None
            return
        self.ask_in -= 1
        if self.ask_in > 0 or lying or mind.heard is not None or not mind.gene["recall"]:
            return
        self.ask_in = int(rng.integers(*self.ask_every))
        named = [k for k in range(len(KINDS))
                 if (trace := self._trace(k)) is not None and recall.named(trace) == k
                 and any(t.kind == KINDS[k] and not t.held for t in self.room.things.values())]
        what = str(rng.choice(["tape", "fresh", "thing"], p=[0.45, 0.2, 0.35]))
        if what == "thing" and not named:
            what = "tape"
        carried = [k for k in named if KINDS[k] in ("block", "bell", "other")]
        if what == "tape" and not self.taught:
            what = "fresh"
        if what == "thing":
            kind = int(rng.choice(carried if carried and rng.random() < 0.6 else named))
            if self._say(kind):
                self.count["requested"] += 1
                self.asked = {"what": "thing", "left": int(recall.rule["want"])}
                if (self.hand is None and not self.coming and rng.random() < 0.6
                        and KINDS[kind] in ("block", "bell", "other")):
                    self.hand = rng.uniform([0.4, 0.4], np.array(FLOOR) - 0.4)
                    self.doing, self.hand_left = "await", 2 * int(recall.rule["want"])
                    self.count["await"] += 1
                    self.room.message("hand", pos=self.hand)
            return
        word = int(rng.choice(self.taught)) if what == "tape" else self.fresh
        trace = self._trace(word)
        bound = trace is not None and recall.bound(trace)
        if not self._say(word):
            return
        self.count["asked"] += 1
        trace = mind.repertoire.last
        if bound:       # a treat where the tape was followed, after its last stretch
            known = int(recall.tape[trace].any(axis=1).sum())
            self.asked = {"what": "tape", "at": min(known * BIN + 2, int(recall.rule["pay_window"]) - 4)}
        else:           # a word that shows nothing: a treat some windows, whatever was done
            self.asked = {"what": "fresh", "at": int(rng.integers(6, 19))}
            if word == self.fresh and self.fresh not in self.taught:
                self.taught.append(self.fresh)

    def moment(self, sensed) -> None:
        room, rng = self.room, self.rng
        self.t += 1
        self.events = {event["e"] for event in sensed.events}
        at = np.array([sensed.body[11] * FLOOR[0], sensed.body[12] * FLOOR[1]])
        lying = bool(sensed.body[5] > 0.5)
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
        self._voice(lying)
        heading = float(np.arctan2(sensed.body[9] - 0.5, sensed.body[10] - 0.5))
        self._hand(at, lying, heading, bool(sensed.touch[9] > 0.5))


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


DEEDS = {"hopped": "hop", "rang": "ring", "pressed": "press", "took": "take", "dropped": "drop"}


def deeds(sensed, mind, lying_before: bool) -> set:
    """What the young one did at this moment that a player can see: a hop, a bell rung, a lever
    pressed, a thing taken or let go, lying down, an utterance (`speak`), and an utterance that
    is no answer to a pay (`call`: a treat makes it chirp, and a chirp is no deed of its own)."""
    done = {DEEDS[e["e"]] for e in sensed.events if e["e"] in DEEDS}
    if bool(sensed.body[5] > 0.5) and not lying_before:
        done.add("lie")
    if mind.said is not None:
        done.add("speak")
        if mind.said != "paid":
            done.add("call")
    return done


class Shaper:
    """A player who answers one thing the young one does of itself, with no word: `delay`
    moments after each time it does `deed` the answer follows, at most one in `gap` moments.
    The answer is a treat, or with `answer` "scold" a sharp sound that frightens
    (`Mind.scold`). With `yoked` the answer falls a drawn 40 to 200 moments later, so
    as many answers fall and none follows from what was done: the control a shaping is read
    against. With `until` the player answers what is done in the first `until` moments and
    watches afterwards: a brain that learned the deed keeps doing it there, and one that a
    treat merely lifts does not. `count` holds how often each deed was done and `answers` how
    many were given."""

    def __init__(self, room, mind, deed: str, seed: int = 0, answer: str = "treat",
                 delay: int = 2, gap: int = 15, yoked: bool = False, until: int = 0) -> None:
        if answer not in ("treat", "scold"):
            raise ValueError("answer is treat or scold")
        self.room, self.mind, self.deed, self.answer = room, mind, deed, answer
        self.delay, self.gap, self.yoked, self.until = delay, gap, yoked, until
        self.rng = np.random.default_rng((seed, 37))
        self.due: list = []
        self.lying = False
        self.last = -10 ** 9
        self.t = 0
        self.count: dict = {}
        self.answers = 0

    def moment(self, sensed) -> None:
        done = deeds(sensed, self.mind, self.lying)
        self.lying = bool(sensed.body[5] > 0.5)
        self.t += 1
        for deed in done:
            self.count[deed] = self.count.get(deed, 0) + 1
        while self.due and self.due[0] <= self.t:
            self.due.pop(0)
            self.answers += 1
            if self.answer == "treat":
                self.room.message("treat")
            else:
                self.mind.scold()
        watching = 0 < self.until < self.t
        if self.deed in done and self.t - self.last >= self.gap and not watching:
            self.last = self.t
            lag = int(self.rng.integers(40, 200)) if self.yoked else 0
            self.due.append(self.t + self.delay + lag)
            self.due.sort()

    def tally(self) -> dict:
        """The deeds counted since the last tally, and the answers given."""
        out = {"did": dict(self.count), "answers": self.answers}
        self.count, self.answers = {}, 0
        return out
