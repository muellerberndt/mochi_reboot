"""The mother: the answers a young Mochi is shown in the nursery.

She acts on what the young one's own mind holds (its map's things in its body's frame, its
needs, its rays and touch) and knows the kinds, which the young one does not: it reads looks.
She shows four habits: walk to food and eat when hungry, walk to the bed and lie down when
tired, go to a thing and handle it, and move about the room otherwise. Which thing is the
setting `play_by`: "memory" is a thing she has not seen it play with for long, "focus" is the
thing its own focus rests on.
She is used in the nursery alone. A pet in the page has no mother.
"""
from __future__ import annotations

import numpy as np

from contract import ANSWER, BODY, KIND, wrap

BACK, STAY, AHEAD = (ANSWER["drive"][k] for k in ("back", "stay", "ahead"))
RIGHT, NONE, LEFT = (ANSWER["turn"][k] for k in ("right", "none", "left"))
LET_GO, HOLD, TAKE = (ANSWER["mouth"][k] for k in ("let go", "hold", "take"))
QUIET, SPEAK = ANSWER["voice"]["quiet"], ANSWER["voice"]["speak"]
UP, DOWN = ANSWER["lie"]["up"], ANSWER["lie"]["down"]
EDIBLE = (KIND["food"], KIND["treat"])
TOYS = tuple(KIND[k] for k in ("ball", "block", "box", "ramp", "bell", "mouse", "lamp",
                               "lever", "radio", "other", "light", "hand"))
CARRIED = tuple(KIND[k] for k in ("block", "bell", "other"))
REACH, RADIUS = float(BODY["reach"]), float(BODY["radius"])


class Mother:
    def __init__(self, seed: int = 0, echo: float = 0.15, play: int = 120,
                 hungry: float = 0.5, tired: float = 0.7, play_by: str = "memory") -> None:
        if play_by not in ("memory", "focus"):
            raise ValueError("play_by is 'memory' or 'focus'")
        self.rng = np.random.default_rng(seed)
        self.echo, self.play, self.hungry, self.tired = echo, play, hungry, tired
        self.play_by = play_by
        self.played: dict = {}        # a thing's key: the moments spent on it
        self.resting = False
        self.carrying = 0
        self.scan = (NONE, 0)
        self.doing = "roam"

    @staticmethod
    def _key(thing: dict) -> tuple:
        return (thing["kind"], *np.round(thing["look"][:3], 1))

    def _steer(self, thing: dict, stop: float = 0.0) -> tuple[int, int]:
        bearing, distance = thing["bearing"], thing["distance"]
        turn = LEFT if bearing > 0.2 else RIGHT if bearing < -0.2 else NONE
        drive = AHEAD if abs(bearing) < 0.8 and distance > stop else STAY
        return drive, turn

    def _roam(self, sensed) -> tuple[int, int]:
        rays = sensed.rays
        turn, left = self.scan
        if left > 0:
            self.scan = (turn, left - 1)
        elif rays[0] > np.exp(-0.4) or max(rays[1], rays[15]) > np.exp(-0.25):
            freer = LEFT if rays[1:5].sum() < rays[12:16].sum() else RIGHT
            self.scan = (freer, 4)
            turn = freer
        elif self.rng.random() < 0.04:
            self.scan = (int(self.rng.choice([LEFT, RIGHT])), int(self.rng.integers(3, 12)))
            turn = self.scan[0]
        else:
            turn = NONE
        blocked = rays[0] > np.exp(-0.12)
        return (STAY if blocked else AHEAD), turn

    def shown(self, mind, sensed) -> np.ndarray:
        """The six answers shown at this moment."""
        hunger, tiredness = float(sensed.raw_needs[0]), float(sensed.raw_needs[1])
        things = mind.things
        drive, turn, hop, mouth, voice, lie = STAY, NONE, 0, HOLD, QUIET, UP
        holding = sensed.body[7] > 0.5
        if tiredness >= self.tired:
            self.resting = True
        elif tiredness < 0.1:
            self.resting = False
        food = [t for t in things if t["kind"] in EDIBLE]
        beds = [t for t in things if t["kind"] == KIND["bed"]]
        if self.play_by == "focus":   # the thing its own focus rests on
            thing, focused = mind.attended
            fresh = [thing] if focused and thing is not None and thing["kind"] in TOYS else []
        else:                         # a thing she has not seen it play with for long
            fresh = [t for t in things if t["kind"] in TOYS
                     and self.played.get(self._key(t), 0) < self.play]
        if self.resting:
            self.doing = "rest"
            bed = min(beds, key=lambda t: t["distance"]) if beds else None
            if bed is None or bed["distance"] < 0.12 or tiredness > 0.95:
                lie = DOWN
            else:
                drive, turn = self._steer(bed)
            mouth = LET_GO if holding else HOLD
        elif hunger >= self.hungry and (food or any(
                t["kind"] in (KIND["bowl"], KIND["lever"]) for t in things)):
            self.doing = "eat"
            mouth = LET_GO if holding else HOLD
            if food:
                meal = min(food, key=lambda t: t["distance"])
                drive, turn = self._steer(meal, stop=RADIUS + 0.03)
                if meal["distance"] <= REACH and abs(meal["bearing"]) < 0.5 and not holding:
                    mouth = TAKE
            else:
                levers = [t for t in things if t["kind"] == KIND["lever"]]
                bowls = [t for t in things if t["kind"] == KIND["bowl"]]
                goal = min(levers or bowls, key=lambda t: t["distance"])
                if goal["distance"] < 0.3 and not levers:
                    drive, turn = self._roam(sensed)       # an empty bowl: look elsewhere
                else:
                    drive, turn = self._steer(goal)
        elif fresh or self.carrying:
            self.doing = "play"
            if self.carrying:
                self.carrying -= 1
                drive, turn = self._roam(sensed)
                mouth = HOLD if self.carrying else LET_GO
            else:
                toy = min(fresh, key=lambda t: t["distance"])
                key = self._key(toy)
                drive, turn = self._steer(toy)
                if toy["distance"] < 0.6:
                    self.played[key] = self.played.get(key, 0) + 1
                    if toy["kind"] in (KIND["box"], KIND["ramp"]) and self.rng.random() < 0.15:
                        hop = 1
                if (toy["kind"] in CARRIED and toy["distance"] <= REACH
                        and abs(toy["bearing"]) < 0.5 and not holding):
                    mouth, self.carrying = TAKE, int(self.rng.integers(10, 30))
        else:
            self.doing = "roam"
            drive, turn = self._roam(sensed)
            mouth = LET_GO if holding else HOLD
        if mind.heard is not None and self.rng.random() < self.echo / max(1, mind.gene["ear_hold"]):
            voice = SPEAK
        return np.array([drive, turn, hop, mouth, voice, lie])


def bearing_to(at: np.ndarray, heading: float, place: np.ndarray) -> float:
    to = np.asarray(place, dtype=float) - at
    return wrap(float(np.arctan2(to[1], to[0])) - heading)


def weight_of(shown: np.ndarray, rare: float) -> float:
    """A lesson's weight: `rare` where it shows an answer that is seldom the right one (a
    turn, a hop, taking or letting go, speaking, lying down), else 1. Without it a young brain
    settles on each slot's most frequent answer."""
    seldom = (shown[1] != NONE or shown[2] == 1 or shown[3] != HOLD or shown[4] == SPEAK
              or shown[5] == DOWN)
    return float(rare) if seldom else 1.0
