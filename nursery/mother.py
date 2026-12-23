"""The mother: the answers a young Mochi is shown in the nursery.

She acts on what the young one's own mind holds (its map's things in its body's frame, the
thing its focus rests on, its needs, its mood and trust, what its memory of heard words shows,
its rays and touch) and knows the kinds, which the young one does not: it reads looks. Her
answer at a moment follows from those senses, so a brain can learn it from them. She shows:

  rest    tired (0.7): walk to the bed and lie down (with no bed known, where it stands);
          lying, stay down while tired at 0.5 or more. A body that lies down untired gets up.
  flee    the hand in view nearer than its trust allows (0.9 m at no trust, nothing from a
          trust of 0.5 on): back away from it, turned to it; with something close behind, stay.
          The turn is the turn to the hand, as in every habit with the hand, and the drive
          tells the fear: a young brain reads the drive from its trust and the hand's
          distance, and does not learn a turn whose side changes with its trust
  obey    the word on the ear shows acts (the sense `recall`), trust at 0.35 or more: give the
          answers it shows, slot by slot; the other slots rest
  eat     hungry, food known: walk to it and take it
  press   hungry, no food known, a lever known: walk to the lever and paw it (a hop at it)
  beg     hungry, no food known, the bowl known: walk to the bowl, stand before it and call
  seek    hungry and none of them known: move about
  come    a word wants the hand, trust at 0.65 or more: walk to the hand (with no hand
          known, turn on the spot and look for it)
  fetch   a word wants a kind, trust at 0.35 or more: walk to the nearest thing of it and take
          what can be carried (with none known, move about)
  bring   something in the mouth, the hand in view, trust at 0.5 or more: bring it to the hand
          and let go there
  carry   something in the mouth otherwise: bring it to the bed and let go there (with no bed
          known, move about with it)
  near    lonely (0.5), the hand known, trust at 0.5 or more: walk to the hand and stay by it
  watch   the hand in view, trust under 0.5: walk toward it as far as 15 cm outside the
          distance it flees at, and stay turned to it
  mope    a mood under 0.3: stay and call
  play    the focus rests on a toy or the light, or on the hand at a trust of 0.35 or more: go
          to it; hop at a box or a ramp; paw what a paw works or sends off (a hop at it within
          the paw's reach, straight ahead): a ball and a mouse always, a thing that can be
          carried in high spirits (a mood of 0.6 or more); take what can be carried otherwise,
          away from the bed and from a hand it brings things to. A radio, a lamp or a lever
          she has pawed she leaves be for 10 s: she stands before it and does not paw it again
  romp    a mood of 0.7 or more: straight ahead, hopping where the floor ahead is free
  roam    otherwise: straight ahead

and a call in answer to a stroke, and calls while it is lonely and up. A paw is the room's own
(`actions.note`): a radio and a lamp switch, a lever is pressed, a bell rings, a mouse runs, and
a light thing leaves along the heading. Where a kicked ball goes is the young one's to learn
from its pay: she aims at nothing. She walks the free way
nearest her goal: of the sixteen directions her rays read, one with free floor for a body's
width, on the side she turns to. She is used in the nursery alone. A pet in the page has no
mother.
"""
from __future__ import annotations

import numpy as np

from contract import ANSWER, BODY, KIND, SLOT, wrap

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
PAWED = tuple(KIND[k] for k in ("ball", "block", "bell", "mouse", "other", "radio", "lamp", "lever"))
KICKED = (KIND["ball"], KIND["mouse"])       # pawed whenever she plays with them
STILL = tuple(KIND[k] for k in ("radio", "lamp", "lever"))   # a paw works them where they stand
REACH, RADIUS = float(BODY["reach"]), float(BODY["radius"])
PAW_CONE = np.radians(float(BODY["paw_cone_deg"]))
# the paw's reach from her middle to a thing's middle: radius, reach and the thing's own radius
# as the nursery's room gives it (`flat.STOCK`), less 2 cm
SIZE = {"ball": 0.07, "block": 0.05, "bell": 0.05, "mouse": 0.04, "other": 0.08, "radio": 0.10,
        "lamp": 0.06, "lever": 0.06}
PAW_AT = {KIND[k]: RADIUS + REACH + r - 0.02 for k, r in SIZE.items()}
RAYS = np.array([wrap(k * 2.0 * np.pi / 16.0) for k in range(16)])
AHEAD_OF = {"bearing": 0.0, "distance": 9.0}


class Mother:
    def __init__(self, seed: int = 0, hungry: float = 0.5, tired: float = 0.7,
                 rested: float = 0.5, lonely: float = 0.8, wary: float = 0.35,
                 fond: float = 0.5, close: float = 0.65, low: float = 0.3, high: float = 0.7,
                 flight: float = 0.9, lonesome: float = 0.5, kick: float = 0.6,
                 again: int = 100) -> None:
        self.hungry, self.tired, self.rested, self.lonely = hungry, tired, rested, lonely
        self.lonesome = lonesome                                 # it seeks the hand it trusts
        self.wary, self.fond, self.close = wary, fond, close     # trust: obeys, is touched, comes
        self.low, self.high, self.flight = low, high, flight     # mood: mopes, romps; metres fled
        self.kick, self.again = kick, again    # mood to kick what she could carry; moments
        self.pawed: dict = {}                  # she leaves a pawed radio, lamp or lever be
        self.t = 0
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

    def _paws(self, thing: dict, sensed) -> bool:
        """A hop now paws `thing`: it lies within the paw's reach straight ahead, her feet are
        on the floor, and a radio, a lamp or a lever was not pawed in the last `again` moments."""
        kind = thing["kind"]
        if kind not in PAWED or sensed.touch[8] <= 0.5 or sensed.body[5] > 0.5:
            return False
        if kind in STILL and self.t - self.pawed.get(kind, -10 ** 9) < self.again:
            return False
        return thing["distance"] <= PAW_AT[kind] and abs(thing["bearing"]) < 0.4 * PAW_CONE

    def _pawed(self, thing: dict) -> int:
        if thing["kind"] in STILL:
            self.pawed[thing["kind"]] = self.t
        return 1

    def _resting_from(self, thing: dict) -> bool:
        """A radio, a lamp or a lever she pawed in the last `again` moments."""
        return (thing["kind"] in STILL
                and self.t - self.pawed.get(thing["kind"], -10 ** 9) < self.again)

    def shown(self, mind, sensed) -> np.ndarray:
        """The six answers shown at this moment."""
        self.t += 1
        hunger, tiredness = float(sensed.raw_needs[0]), float(sensed.raw_needs[1])
        mood, trust = float(mind.mood), float(mind.trust)
        recalled = mind.recall.shown()
        things = mind.things
        drive, turn, hop, mouth, voice, lie = STAY, NONE, 0, HOLD, QUIET, UP
        holding = sensed.body[7] > 0.5
        resting = tiredness >= self.tired or (sensed.body[5] > 0.5 and tiredness >= self.rested)
        nearest = lambda kinds: min((t for t in things if t["kind"] in kinds),
                                    key=lambda t: t["distance"], default=None)
        thing, focused = mind.attended
        toy = thing if focused and thing is not None and thing["kind"] in TOYS else None
        if toy is not None and toy["kind"] == KIND["hand"] and trust < self.wary:
            toy = None
        bed, hand = nearest((KIND["bed"],)), nearest((KIND["hand"],))
        in_view = hand is not None and hand["seen"]
        wanted = recalled["wanted"]
        if wanted is not None and trust < (self.close if wanted == KIND["hand"] else self.wary):
            wanted = None
        flight = self.flight * max(0.0, 1.0 - trust / self.fond)    # the metres it flees the hand at
        if resting:
            self.doing = "rest"
            if bed is None or bed["distance"] < 0.12 or tiredness > 0.95:
                lie = DOWN
            else:
                drive, turn = self._steer(bed, sensed)
            mouth = LET_GO if holding else HOLD
        elif in_view and hand["distance"] < flight:
            self.doing = "flee"         # she backs away with her eyes on the hand
            bearing = float(hand["bearing"])
            turn = LEFT if bearing > 0.2 else RIGHT if bearing < -0.2 else NONE
            drive = STAY if sensed.rays[8] > np.exp(-0.25) else BACK    # cornered, she stays
        elif recalled["acts"] and trust >= self.wary:
            self.doing = "obey"
            acts = recalled["acts"]
            drive, turn = acts.get(SLOT["drive"], STAY), acts.get(SLOT["turn"], NONE)
            hop, mouth = acts.get(SLOT["hop"], 0), acts.get(SLOT["mouth"], HOLD)
            voice, lie = acts.get(SLOT["voice"], QUIET), acts.get(SLOT["lie"], UP)
            if drive == AHEAD and sensed.rays[0] > np.exp(-0.25):
                drive = STAY            # she walks into nothing that stands close ahead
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
                if self._paws(lever, sensed):
                    hop = self._pawed(lever)
                elif self._resting_from(lever):
                    drive, turn = self._steer(lever, sensed, stop=PAW_AT[lever["kind"]] + 0.05)
                else:
                    drive, turn = self._steer(lever, sensed)
            elif bowl is not None:
                self.doing = "beg"
                drive, turn = self._steer(bowl, sensed, stop=0.3)
                if bowl["distance"] <= 0.35 and abs(bowl["bearing"]) < 0.8:
                    voice = SPEAK
            else:
                self.doing = "seek"
                drive, turn = self._roam(sensed)
        elif wanted == KIND["hand"]:
            self.doing = "come"
            if hand is None:
                turn = LEFT
            else:
                drive, turn = self._steer(hand, sensed, stop=0.25)
        elif wanted is not None:
            self.doing = "fetch"
            goal = nearest((wanted,))
            if goal is None:
                drive, turn = self._roam(sensed)
            else:
                drive, turn = self._steer(goal, sensed)
                if (wanted in CARRIED and goal["distance"] <= REACH + 0.03
                        and abs(goal["bearing"]) < 0.5 and not holding):
                    mouth = TAKE
        elif holding and in_view and trust >= self.fond:
            self.doing = "bring"
            if hand["distance"] > 0.4:
                drive, turn = self._steer(hand, sensed, stop=0.3)
            else:
                mouth = LET_GO
        elif holding:
            self.doing = "carry"
            if bed is None:
                drive, turn = self._roam(sensed)
            elif bed["distance"] > 0.45:
                drive, turn = self._steer(bed, sensed)
            else:
                mouth = LET_GO
        elif (hand is not None and trust >= self.fond
              and float(sensed.raw_needs[3]) >= self.lonesome):
            self.doing = "near"
            drive, turn = self._steer(hand, sensed, stop=0.25)
        elif in_view and trust < self.fond:
            self.doing = "watch"
            drive, turn = self._steer(hand, sensed, stop=flight + 0.15)
        elif mood < self.low:
            self.doing = "mope"
            voice = SPEAK
        elif toy is not None:
            self.doing = "play"
            still = self._resting_from(toy)
            drive, turn = self._steer(toy, sensed,
                                      stop=PAW_AT[toy["kind"]] + 0.05 if still else 0.0)
            ahead = abs(toy["bearing"]) < 0.5
            given = (in_view and trust >= self.fond
                     and np.linalg.norm(toy["place"] - hand["place"]) < 0.6)
            kicks = toy["kind"] in KICKED or toy["kind"] in STILL or (
                toy["kind"] in CARRIED and mood >= self.kick)
            if kicks and not holding and self._paws(toy, sensed):
                hop = self._pawed(toy)
            elif (toy["kind"] in CARRIED and toy["distance"] <= REACH + 0.03 and ahead
                    and (bed is None or bed["distance"] > 0.8) and not given and not kicks):
                mouth = TAKE
            if (toy["kind"] in CLIMBED and toy["distance"] < 0.45 and ahead
                    and sensed.touch[8] > 0.5):
                hop = 1
        else:
            self.doing = "romp" if mood >= self.high else "roam"
            drive, turn = self._roam(sensed)
            if (mood >= self.high and drive == AHEAD and sensed.touch[8] > 0.5
                    and sensed.rays[0] < np.exp(-0.6)):
                hop = 1
        if lie == UP and (sensed.touch[10] > 0.5 or float(sensed.raw_needs[3]) >= self.lonely):
            voice = SPEAK
        return np.array([drive, turn, hop, mouth, voice, lie])
