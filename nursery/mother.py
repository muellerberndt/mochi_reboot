"""The mother: the answers a young Mochi is shown in the nursery.

She acts on what the young one's own mind holds (its map's things in its body's frame, the
thing its focus rests on, its needs, its rays and touch) and knows the kinds, which the young
one does not: it reads looks. Her answer at a moment follows from those senses, so a brain can
learn it from them. She shows:

  rest    tired (0.7): walk to the bed and lie down (with no bed known, where it stands);
          lying, stay down while tired at 0.5 or more. A body that lies down untired gets up.
  eat     hungry, food known: walk to it and take it
  press   hungry, no food known, a lever known: walk into the lever
  beg     hungry, no food known, the bowl known: walk to the bowl, stand before it and call
  seek    hungry and none of them known: move about
  play    the focus rests on a toy, the hand or the light: go to it; hop at a box or a ramp;
          take what can be carried, away from the bed
  carry   something in the mouth: bring it to the bed and let go there (with no bed known,
          move about with it)
  roam    otherwise: straight ahead

and a call in answer to a stroke, and calls while it is lonely and up. She walks the free way
nearest her goal: of the sixteen directions her rays read, one with free floor for a body's
width, on the side she turns to. She is used in the nursery alone. A pet in the page has no
mother.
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
CLIMBED = (KIND["box"], KIND["ramp"])
REACH, RADIUS = float(BODY["reach"]), float(BODY["radius"])
RAYS = np.array([wrap(k * 2.0 * np.pi / 16.0) for k in range(16)])
AHEAD_OF = {"bearing": 0.0, "distance": 9.0}


class Mother:
    def __init__(self, seed: int = 0, hungry: float = 0.5, tired: float = 0.7,
                 rested: float = 0.5, lonely: float = 0.8) -> None:
        self.hungry, self.tired, self.rested, self.lonely = hungry, tired, rested, lonely
        self.doing = "roam"

    def _way(self, bearing: float, distance: float, sensed) -> float:
        """The direction to walk in for a goal at `bearing` and `distance`: the goal's own
        where the floor is free for the next step (0.35 m, less near the goal), else the free
        direction nearest it, on the side the body turns to where it turns."""
        free = -np.log(np.clip(sensed.rays, 1e-6, 1.0))
        need = float(np.clip(distance - 0.37, 0.0, 0.35))
        passable = (free >= need) & (np.roll(free, 1) >= 0.6 * need) & (
            np.roll(free, -1) >= 0.6 * need)
        if passable[int(round(bearing / (2.0 * np.pi / 16.0))) % 16] or not passable.any():
            return bearing
        off = (RAYS - bearing + np.pi) % (2.0 * np.pi) - np.pi
        turning = int(round(float(sensed.body[14]) * 2.0))
        side = 1.0 if turning == LEFT else -1.0 if turning == RIGHT else 0.0
        cost = np.where(passable, np.abs(off) - 0.4 * (np.sign(off) == side), np.inf)
        return float(RAYS[int(cost.argmin())])

    def _steer(self, thing: dict, sensed, stop: float = 0.0) -> tuple[int, int]:
        way = self._way(thing["bearing"], thing["distance"], sensed)
        turn = LEFT if way > 0.2 else RIGHT if way < -0.2 else NONE
        drive = AHEAD if abs(way) < 0.8 and thing["distance"] > stop else STAY
        if turn != NONE and sensed.rays[0] > np.exp(-0.25):
            drive = STAY            # she turns on the spot before what stands close ahead
        return drive, turn

    def _roam(self, sensed) -> tuple[int, int]:
        return self._steer(AHEAD_OF, sensed)

    def shown(self, mind, sensed) -> np.ndarray:
        """The six answers shown at this moment."""
        hunger, tiredness = float(sensed.raw_needs[0]), float(sensed.raw_needs[1])
        things = mind.things
        drive, turn, hop, mouth, voice, lie = STAY, NONE, 0, HOLD, QUIET, UP
        holding = sensed.body[7] > 0.5
        resting = tiredness >= self.tired or (sensed.body[5] > 0.5 and tiredness >= self.rested)
        nearest = lambda kinds: min((t for t in things if t["kind"] in kinds),
                                    key=lambda t: t["distance"], default=None)
        thing, focused = mind.attended
        toy = thing if focused and thing is not None and thing["kind"] in TOYS else None
        bed = nearest((KIND["bed"],))
        if resting:
            self.doing = "rest"
            if bed is None or bed["distance"] < 0.12 or tiredness > 0.95:
                lie = DOWN
            else:
                drive, turn = self._steer(bed, sensed)
            mouth = LET_GO if holding else HOLD
        elif hunger >= self.hungry:
            mouth = LET_GO if holding else HOLD
            meal, lever, bowl = nearest(EDIBLE), nearest((KIND["lever"],)), nearest((KIND["bowl"],))
            if meal is not None:
                self.doing = "eat"
                drive, turn = self._steer(meal, sensed, stop=RADIUS + 0.03)
                if (meal["distance"] <= REACH + 0.03 and abs(meal["bearing"]) < 0.5
                        and not holding):
                    mouth = TAKE
            elif lever is not None:
                self.doing = "press"
                drive, turn = self._steer(lever, sensed)
            elif bowl is not None:
                self.doing = "beg"
                drive, turn = self._steer(bowl, sensed, stop=0.3)
                if bowl["distance"] <= 0.35 and abs(bowl["bearing"]) < 0.8:
                    voice = SPEAK
            else:
                self.doing = "seek"
                drive, turn = self._roam(sensed)
        elif holding:
            self.doing = "carry"
            if bed is None:
                drive, turn = self._roam(sensed)
            elif bed["distance"] > 0.45:
                drive, turn = self._steer(bed, sensed)
            else:
                mouth = LET_GO
        elif toy is not None:
            self.doing = "play"
            drive, turn = self._steer(toy, sensed)
            ahead = abs(toy["bearing"]) < 0.5
            if (toy["kind"] in CARRIED and toy["distance"] <= REACH + 0.03 and ahead
                    and (bed is None or bed["distance"] > 0.8)):
                mouth = TAKE
            if (toy["kind"] in CLIMBED and toy["distance"] < 0.45 and ahead
                    and sensed.touch[8] > 0.5):
                hop = 1
        else:
            self.doing = "roam"
            drive, turn = self._roam(sensed)
        if lie == UP and (sensed.touch[10] > 0.5 or float(sensed.raw_needs[3]) >= self.lonely):
            voice = SPEAK
        return np.array([drive, turn, hop, mouth, voice, lie])
