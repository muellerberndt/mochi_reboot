"""A flat stand-in for Mochi's room: bodies are discs on the floor, moved by simple rules.

It gives the mind the same senses, reports and pay as the physical room (`world/`) at a small
cost, for the mind's tests and for early lessons. The physical room is the one a pet lives in.
Plane coordinates are (x, z); a heading h points along (cos h, sin h), and a bearing is counted
from the heading, positive toward growing h.
"""
from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from contract import BODY, FLOOR, KIND, MOMENT, SPEC, look_of, needs_sense, since_sense, wrap

POKE_SPEED, POKE_PAIN, HAND_RADIUS = 0.5, 0.3, 0.08     # a fast hand on the body is a hard hit
HAND_NEAR, HAND_COMPANY = 0.5, 0.02     # within these metres the hand takes this loneliness a second

STEPS = int(SPEC["clock"]["physics_hz"] / SPEC["clock"]["moment_hz"])
DT = 1.0 / float(SPEC["clock"]["physics_hz"])
R = float(BODY["radius"])
TOP, TURN = float(BODY["top_speed"]), float(BODY["turn_rate"])
REACH, CARRY = float(BODY["reach"]), float(BODY["carry_mass"])
MASS = float(BODY["mass"])
PAW_SPEED, PAW_MASS = float(BODY["paw_speed"]), float(BODY["paw_mass"])
PAW_CONE = np.radians(float(BODY["paw_cone_deg"]))
FOV = np.radians(float(BODY["field_of_view_deg"]))
SIGHT = float(BODY["sight_range"])
HEAD = np.radians(float(BODY["head_turn_deg"]))
HOP = float(np.sqrt(2.0 * 9.81 * float(BODY["hop_height"])))
RATES = SPEC["needs"]

# kind: radius, mass (None: it stays where it is), hue (degrees), saturation, lightness,
# round, tall, hollow, corners, slide (the share of its speed a second of floor takes)
STOCK = {
    "food": (0.03, 0.02, 30, 0.7, 0.40, 0.8, 0.4, 0.0, 0.0, 6.0),
    "treat": (0.03, 0.02, 45, 0.9, 0.60, 0.9, 0.4, 0.0, 0.0, 6.0),
    "bowl": (0.10, None, 210, 0.5, 0.70, 0.9, 0.15, 0.8, 0.0, 0.0),
    "bed": (0.25, None, 280, 0.3, 0.80, 0.3, 0.10, 0.1, 0.5, 0.0),
    "ball": (0.07, 0.10, 0, 0.9, 0.55, 1.0, 0.5, 0.0, 0.0, 0.6),
    "block": (0.05, 0.15, 120, 0.8, 0.50, 0.0, 0.5, 0.0, 1.0, 5.0),
    "box": (0.20, None, 35, 0.5, 0.60, 0.0, 0.4, 0.7, 1.0, 0.0),
    "ramp": (0.22, None, 20, 0.3, 0.50, 0.0, 0.25, 0.0, 0.75, 0.0),
    "bell": (0.05, 0.20, 50, 0.9, 0.60, 0.7, 0.6, 0.5, 0.0, 4.0),
    "mouse": (0.04, 0.10, 0, 0.0, 0.50, 0.6, 0.35, 0.0, 0.2, 3.0),
    "lamp": (0.06, None, 55, 0.6, 0.30, 0.4, 1.0, 0.2, 0.3, 0.0),
    "lever": (0.06, None, 200, 0.7, 0.40, 0.1, 0.8, 0.0, 0.6, 0.0),
    "radio": (0.10, None, 0, 0.1, 0.30, 0.1, 0.4, 0.1, 1.0, 0.0),
    "hand": (0.08, None, 25, 0.5, 0.75, 0.5, 0.3, 0.0, 0.5, 0.0),
    "light": (0.03, None, 0, 1.0, 0.60, 1.0, 0.0, 0.0, 0.0, 0.0),
    "other": (0.08, 0.30, 300, 0.6, 0.50, 0.0, 0.5, 0.0, 1.0, 5.0),
}
FLAT = {"food", "treat", "light", "bed"}          # things a body passes over
SHADES = {"box", "ramp"}                         # things that hide what lies behind them
WORKED = {"radio", "lamp", "lever", "bell", "mouse"}                  # a paw works these at any mass
KICKED = {"ball", "block", "bell", "mouse", "box", "ramp", "other"}   # a paw sends these off where
                                                                     # they are no heavier than the body


@dataclass
class Thing:
    id: int
    kind: str
    at: np.ndarray
    radius: float
    mass: float | None
    look: np.ndarray
    slide: float
    speed: np.ndarray = field(default_factory=lambda: np.zeros(2))
    taste: float = 1.0
    held: bool = False
    touching: bool = False
    timer: float = 0.0
    on: bool = False


@dataclass
class Sensed:
    rays: np.ndarray
    touch: np.ndarray
    body: np.ndarray
    needs: np.ndarray
    since: np.ndarray
    seen: list
    lit: np.ndarray
    pay: dict
    events: list
    head: float
    raw_needs: np.ndarray
    passed: int = 1         # moments of the room since the last one the mind was given


class Flat:
    handed = 1.0

    def __init__(self, seed: int = 0, day: float = 1.0) -> None:
        self.rng = np.random.default_rng(seed)
        self.day = float(day)
        self.things: dict[int, Thing] = {}
        self.next = 1
        self.at = np.array([FLOOR[0] / 2.0, FLOOR[1] / 2.0])
        self.heading = float(self.rng.uniform(-np.pi, np.pi))
        self.speed = self.turning = self.height = self.rise = 0.0
        self.head = self.head_to = 0.0
        self.mouth = 0
        self.carried: int | None = None
        self.pawed: int | None = None       # the thing this hop pawed, until the body is down again
        self.lying = self.asleep = False
        self.answers = np.array([1, 1, 0, 1, 0, 0])
        self.need = np.array([0.3, 0.2, 0.3, 0.3, 0.0])
        self.since = np.full(6, 1000.0)
        self.known: set[int] = set()
        self.centres = np.zeros((0, 2))
        self.t = 0.0
        self.light: np.ndarray | None = None
        self.hand: np.ndarray | None = None
        self._hand_was: np.ndarray | None = None
        self._pay = dict.fromkeys(("meal", "treat", "stroke", "sleep", "hit"), 0.0)
        self._events: list = []
        self._stroke = self._hit = False

    # -- furnishing and the player

    def free(self, radius: float, tries: int = 200) -> np.ndarray:
        """A place where a disc of `radius` touches nothing."""
        for _ in range(tries):
            p = self.rng.uniform([radius + 0.1, radius + 0.1],
                                 [FLOOR[0] - radius - 0.1, FLOOR[1] - radius - 0.1])
            if np.linalg.norm(p - self.at) < R + radius + 0.15:
                continue
            if all(np.linalg.norm(p - t.at) > t.radius + radius + 0.1
                   for t in self.things.values()):
                return p
        return p

    def add(self, kind: str, at=None, hue: float | None = None, taste: float = 1.0) -> int:
        radius, mass, h, s, light, round_, tall, hollow, corners, slide = STOCK[kind]
        h = np.radians(h) if hue is None else float(hue)
        place = self.free(radius) if at is None else np.asarray(at, dtype=float).copy()
        thing = Thing(self.next, kind, place, radius, mass,
                      look_of(h, s, light, radius, round_, tall, hollow, corners), slide,
                      taste=taste)
        self.things[thing.id] = thing
        self.next += 1
        return thing.id

    def furnish(self, toys: int = 3) -> None:
        bowl = self.add("bowl")
        self.add("food", self.things[bowl].at + self.rng.normal(0.0, 0.01, 2))
        self.add("bed")
        kinds = ["ball", "block", "box", "bell", "mouse", "lamp", "ramp", "other"]
        for kind in self.rng.choice(kinds, size=min(toys, len(kinds)), replace=False):
            hue = self.rng.uniform(0.0, 2.0 * np.pi) if kind in ("ball", "block", "other") else None
            self.add(str(kind), hue=hue)
        self.at = self.free(R)

    def of_kind(self, kind: str) -> list[Thing]:
        return [t for t in self.things.values() if t.kind == kind]

    def message(self, name: str, **m) -> int | None:
        if name == "add":
            return self.add(m["kind"], m.get("pos"), m.get("hue"), m.get("taste", 1.0))
        if name == "move" and m["id"] in self.things:
            thing = self.things[m["id"]]
            thing.at = np.asarray(m["pos"], dtype=float).copy()
            thing.speed[:] = 0.0
        elif name == "remove":
            if self.carried == m["id"]:
                self.carried, self.mouth = None, 0
            self.things.pop(m["id"], None)
        elif name == "treat":
            self._pay["treat"] += float(SPEC["pay"]["treat"])
            self.since[2] = 0.0
            self._events.append({"e": "treat"})
        elif name == "stroke":
            # a stroke is paid by the loneliness it takes away, as a meal is by hunger
            fall = min(self.need[3], -float(RATES["loneliness"]["stroke"]))
            self.need[3] -= fall
            self._pay["stroke"] += 4.0 * fall
            self.since[3] = 0.0
            self._stroke = True
            self._events.append({"e": "stroke"})
        elif name == "light":
            self.light = None if m.get("at") is None else np.asarray(m["at"], dtype=float)
        elif name == "hand":
            self.hand = None if m.get("pos") is None else np.asarray(m["pos"], dtype=float)
        return None

    def act(self, answers) -> None:
        self.answers = np.asarray(answers, dtype=int).reshape(6)

    def set_head(self, bearing: float) -> None:
        self.head_to = float(np.clip(bearing, -HEAD, HEAD))

    def curiosity(self, amount: float) -> None:
        """The curiosity pay of a moment: boredom falls by a quarter of it."""
        self.need[2] = max(0.0, self.need[2] - 0.25 * float(amount))

    def heard(self) -> None:
        self.since[1] = 0.0
        self.need[3] = max(0.0, self.need[3] - 0.02)

    def watch(self, centres: np.ndarray) -> None:
        """The places `lit` answers for: the centres of the map's cells."""
        self.centres = np.asarray(centres, dtype=float).reshape(-1, 2)

    # -- one moment

    def ahead(self) -> np.ndarray:
        return np.array([np.cos(self.heading), np.sin(self.heading)])

    def mouth_at(self, radius: float = 0.0) -> np.ndarray:
        return self.at + (R + radius) * self.ahead()

    def _mouth(self) -> None:
        answer = int(self.answers[3])
        if self.mouth == 2:
            self.mouth = 0
        if answer == 2 and self.carried is None:
            best, near = None, 1e9
            for thing in self.things.values():
                to = thing.at - self.at
                d = float(np.linalg.norm(to))
                bearing = wrap(np.arctan2(to[1], to[0]) - self.heading) if d > 1e-9 else 0.0
                if d - thing.radius <= REACH and abs(bearing) < 0.6 and d < near and (
                        thing.kind in ("food", "treat") or (
                            thing.mass is not None and thing.mass <= CARRY)):
                    best, near = thing, d
            if best is not None and best.kind in ("food", "treat"):
                fall = min(self.need[0], -float(RATES["hunger"]["meal"]) * best.taste)
                self.need[0] -= fall
                self._pay["meal"] += 4.0 * fall
                self.since[0] = 0.0
                self.mouth = 2
                self._events.append({"e": "ate", "id": best.id, "v": fall})
                del self.things[best.id]
            elif best is not None:
                self.carried, self.mouth, best.held = best.id, 1, True
                self._events.append({"e": "took", "id": best.id})
        elif answer == 0 and self.carried is not None:
            thing = self.things[self.carried]
            thing.held = False
            thing.at = self.mouth_at(thing.radius + 0.02)
            thing.speed = self.speed * self.ahead()
            self._events.append({"e": "dropped", "id": thing.id})
            self.carried, self.mouth = None, 0

    def _step(self) -> None:
        drive, turn, hop, _, _, lie = (int(v) for v in self.answers)
        ground = self.height <= 0.0
        self.lying = lie == 1 and ground
        want = 0.0 if self.lying else (-0.5, 0.0, 1.0)[drive] * TOP
        self.speed += float(np.clip(want - self.speed, -4.0 * DT, 4.0 * DT))
        self.turning = 0.0 if self.lying else (-1.0, 0.0, 1.0)[turn] * TURN
        self.heading = wrap(self.heading + self.turning * DT)
        self.head += float(np.clip(self.head_to - self.head, -4.0 * DT, 4.0 * DT))
        if hop == 1 and ground and not self.lying:
            self.rise = HOP
            self._events.append({"e": "hopped"})
            self._paw()
        if self.rise != 0.0 or self.height > 0.0:
            self.height += self.rise * DT
            self.rise -= 9.81 * DT
            if self.height <= 0.0:
                self.height = self.rise = 0.0
                self._events.append({"e": "landed"})
        self.at = self.at + self.speed * self.ahead() * DT
        low, high = np.array([R, R]), np.array([FLOOR[0] - R, FLOOR[1] - R])
        if (self.at < low).any() or (self.at > high).any():
            if abs(self.speed) > 0.6:
                self._hit = True
                self.need[4] = min(1.0, self.need[4] + 0.5 * (abs(self.speed) - 0.6))
                self._pay["hit"] -= 1.0 * (abs(self.speed) - 0.6)
                self._events.append({"e": "hit"})
            self.at = np.clip(self.at, low, high)
            self.speed *= 0.2
        for thing in list(self.things.values()):
            if thing.held:
                thing.at = self.mouth_at(thing.radius)
                thing.speed[:] = 0.0
                continue
            if thing.kind == "mouse" and thing.timer > 0.0:
                thing.timer -= DT
                wobble = 4.0 * np.sin(9.0 * thing.timer)
                angle = np.arctan2(thing.speed[1], thing.speed[0]) + wobble * DT
                thing.speed = 0.8 * np.array([np.cos(angle), np.sin(angle)])
            if thing.mass is not None:
                thing.at = thing.at + thing.speed * DT
                if not (thing.kind == "mouse" and thing.timer > 0.0):
                    thing.speed *= max(0.0, 1.0 - thing.slide * DT)
                for axis in (0, 1):
                    edge = FLOOR[axis] - thing.radius
                    if thing.at[axis] < thing.radius or thing.at[axis] > edge:
                        thing.at[axis] = float(np.clip(thing.at[axis], thing.radius, edge))
                        thing.speed[axis] *= -0.6
            if thing.timer > 0.0 and thing.kind != "mouse":
                thing.timer -= DT
            to = thing.at - self.at
            d = float(np.linalg.norm(to))
            gap = d - R - thing.radius
            touching = gap < 0.0 and self.height < 0.1 and thing.kind not in FLAT
            if touching:
                normal = to / max(d, 1e-9)
                if thing.mass is None:
                    self.at = self.at + gap * normal
                    self.speed *= 0.9
                else:
                    thing.at = thing.at - gap * normal
                    push = max(0.0, float(self.speed * self.ahead() @ normal))
                    lively = 1.3 if thing.kind == "ball" else 1.0
                    along = float(thing.speed @ normal)
                    if lively * push > along:
                        thing.speed = thing.speed + (lively * push - along) * normal
                    self.speed *= 1.0 - min(0.5, thing.mass)
                if not thing.touching and thing.id != self.pawed:
                    self._bumped(thing, to / max(d, 1e-9))
            thing.touching = touching
        if self.height <= 0.0:
            self.pawed = None
        clock = DT * self.day
        self.need[0] += float(RATES["hunger"]["rise_per_hour"]) / 3600.0 * clock
        self.need[2] += float(RATES["boredom"]["rise_per_hour"]) / 3600.0 * clock
        self.need[3] += float(RATES["loneliness"]["rise_per_hour"]) / 3600.0 * clock
        if self.lying:
            on_bed = any(np.linalg.norm(b.at - self.at) < b.radius for b in self.of_kind("bed"))
            rate = -float(RATES["tiredness"]["sleep_per_hour"]) * (1.0 if on_bed else 0.5)
            fall = min(self.need[1], rate / 3600.0 * clock)
            self.need[1] -= fall
            self._pay["sleep"] += 4.0 * fall
            if not self.asleep and self.need[1] > 0.1:
                self.asleep = True
                self._events.append({"e": "slept"})
        else:
            self.need[1] += float(RATES["tiredness"]["rise_per_hour"]) / 3600.0 * clock
            if self.asleep:
                self.asleep = False
                self.since[5] = 0.0
                self._events.append({"e": "woke"})
        if self.hand is not None and np.linalg.norm(self.hand - self.at) <= HAND_NEAR:
            self.need[3] -= HAND_COMPANY * DT
        self.need[4] = max(0.0, self.need[4] - float(RATES["pain"]["decay_per_minute"]) / 60.0 * DT)
        self.need = np.clip(self.need, 0.0, 1.0)
        self.since += DT
        self.t += DT

    def _paw(self) -> None:
        """A hop at a thing within reach is a paw, by the rule of the contract's `actions.note`
        and with the body's numbers `reach`, `paw_cone_deg`, `paw_speed`, `paw_mass` and `mass`.
        As the hop leaves the floor, the nearest thing in front that a paw works or moves takes
        it: its middle lies nearer to the body's middle than the body's radius plus its own
        radius plus `reach`, within `paw_cone_deg` of the heading, and of two such things the
        one whose rim lies nearer takes it. A radio and a lamp switch, a lever is pressed, a
        bell rings, a mouse runs along the heading, and a thing of `KICKED` no heavier than the
        body leaves along the heading at `paw_speed` times the smaller of 1 and `paw_mass` over
        its mass. The body's touch of the pawed thing works nothing more until it is down."""
        best, nearest = None, np.inf
        for thing in self.things.values():
            movable = thing.kind in KICKED and thing.mass is not None and thing.mass <= MASS
            if thing.held or not (thing.kind in WORKED or movable):
                continue
            to = thing.at - self.at
            d = float(np.linalg.norm(to))
            if d >= R + thing.radius + REACH:
                continue
            if d > 0.02 and abs(wrap(np.arctan2(to[1], to[0]) - self.heading)) > PAW_CONE:
                continue
            if d - thing.radius < nearest:
                best, nearest = thing, d - thing.radius
        if best is None:
            return
        movable = best.kind in KICKED and best.mass is not None and best.mass <= MASS
        speed = PAW_SPEED * min(1.0, PAW_MASS / best.mass) if best.mass else 0.0
        if best.kind == "radio":
            best.on = not best.on
            self._events.append({"e": "switched", "id": best.id, "v": float(best.on)})
        elif best.kind in ("lamp", "lever"):
            self._bumped(best, self.ahead())        # a paw works them as a bump of the body does
        else:
            if movable:
                best.speed = speed * self.ahead()
            if best.kind == "bell":
                self._events.append({"e": "rang", "id": best.id, "v": speed})
            elif best.kind == "mouse" and best.timer <= 0.0:
                best.timer = 3.0
                self._events.append({"e": "ran", "id": best.id, "v": best.timer})
        self.pawed = best.id

    def _bumped(self, thing: Thing, away: np.ndarray) -> None:
        if thing.kind == "bell":
            self._events.append({"e": "rang", "id": thing.id})
        elif thing.kind == "mouse":
            thing.timer = 3.0
            thing.speed = 0.8 * away
        elif thing.kind == "lamp":
            thing.on = not thing.on
            thing.look[2] = 0.9 if thing.on else 0.3
            self._events.append({"e": "pressed", "id": thing.id})
        elif thing.kind == "lever" and thing.timer <= 0.0:
            thing.timer = 10.0
            self.add("food", thing.at + np.array([0.0, thing.radius + 0.12]))
            self._events.append({"e": "pressed", "id": thing.id})

    def visible(self, points: np.ndarray) -> np.ndarray:
        """Which of `points` the eye sees: inside the field of view around the head's
        direction, within sight, and not in the shadow of a box or a ramp."""
        to = np.asarray(points, dtype=float).reshape(-1, 2) - self.at
        d = np.linalg.norm(to, axis=1)
        angle = np.arctan2(to[:, 1], to[:, 0])
        off = (angle - (self.heading + self.head) + np.pi) % (2.0 * np.pi) - np.pi
        seen = (np.abs(off) <= FOV / 2.0) & (d <= SIGHT)
        for shade in self.things.values():
            if shade.kind not in SHADES or shade.held:
                continue
            away = shade.at - self.at
            far = float(np.linalg.norm(away))
            if far <= shade.radius + R:
                continue
            half = np.arcsin(min(1.0, 0.9 * shade.radius / far))
            beside = (angle - np.arctan2(away[1], away[0]) + np.pi) % (2.0 * np.pi) - np.pi
            seen &= ~((np.abs(beside) < half) & (d > far + shade.radius))
        return seen

    def _rays(self) -> np.ndarray:
        out = np.zeros(16)
        solid = [t for t in self.things.values() if t.kind not in FLAT and not t.held]
        for k in range(16):
            angle = self.heading + k * 2.0 * np.pi / 16.0
            way = np.array([np.cos(angle), np.sin(angle)])
            best = 1e9
            for axis in (0, 1):
                if way[axis] > 1e-9:
                    best = min(best, (FLOOR[axis] - self.at[axis]) / way[axis])
                elif way[axis] < -1e-9:
                    best = min(best, -self.at[axis] / way[axis])
            for thing in solid:
                to = thing.at - self.at
                along = float(to @ way)
                aside = float(to @ to) - along * along
                if along > 0.0 and aside < thing.radius ** 2:
                    best = min(best, along - float(np.sqrt(thing.radius ** 2 - aside)))
            out[k] = np.exp(-max(0.0, best - R))
        return out

    def _touch(self) -> np.ndarray:
        out = np.zeros(12)
        for thing in self.things.values():
            if thing.held or thing.kind in FLAT:
                continue
            to = thing.at - self.at
            d = float(np.linalg.norm(to))
            if d - R - thing.radius < 0.03:
                bearing = wrap(np.arctan2(to[1], to[0]) - self.heading)
                out[int(round(bearing / (np.pi / 4.0))) % 8] = 1.0
        walls = ((self.at[0] - R, np.pi), (FLOOR[0] - R - self.at[0], 0.0),
                 (self.at[1] - R, -np.pi / 2.0), (FLOOR[1] - R - self.at[1], np.pi / 2.0))
        for gap, angle in walls:
            if gap < 0.03:
                out[int(round(wrap(angle - self.heading) / (np.pi / 4.0))) % 8] = 1.0
        out[8] = float(self.height <= 0.0)
        out[9] = float(self.carried is not None)
        out[10] = float(self._stroke)
        out[11] = float(self._hit)
        return out

    def _body(self) -> np.ndarray:
        drive, turn, _, _, voice, _ = (int(v) for v in self.answers)
        mouth = np.zeros(3)
        mouth[self.mouth] = 1.0
        return np.array([
            0.5 + 0.5 * np.clip(self.speed / TOP, -1, 1), 0.5,
            0.5 + 0.5 * np.clip(self.turning / TURN, -1, 1),
            0.5 + 0.5 * np.clip(self.rise / 3.0, -1, 1),
            float(self.height > 0.0), float(self.lying), *mouth,
            0.5 + 0.5 * np.sin(self.heading), 0.5 + 0.5 * np.cos(self.heading),
            self.at[0] / FLOOR[0], self.at[1] / FLOOR[1],
            drive / 2.0, turn / 2.0, float(voice)])

    def _seen(self) -> list:
        shown = [(t.id, t.kind, t.at, t.look) for t in self.things.values()]
        if self.hand is not None:
            shown.append((-1, "hand", self.hand, look_of(np.radians(25), 0.5, 0.75, 0.08, 0.5,
                                                         0.3, 0.0, 0.5)))
        if self.light is not None:
            shown.append((-2, "light", self.light, look_of(0.0, 1.0, 0.6, 0.03, 1.0, 0.0, 0.0,
                                                           0.0)))
        if not shown:
            return []
        sight = self.visible(np.array([at for _, _, at, _ in shown]))
        out = []
        for (ident, kind, at, look), in_view in zip(shown, sight):
            if not in_view:
                continue
            to = at - self.at
            d = float(np.linalg.norm(to))
            out.append({"id": ident, "kind": KIND[kind], "place": at.copy(), "look": look.copy(),
                        "distance": d,
                        "bearing": wrap(np.arctan2(to[1], to[0]) - self.heading) if d > 1e-9
                        else 0.0})
            if ident not in self.known:
                self.known.add(ident)
                self.since[4] = 0.0
        return out

    def _poke(self) -> None:
        """The hand, moving faster than half a metre a second onto the body, hits it."""
        if self.hand is not None and self._hand_was is not None:
            speed = float(np.linalg.norm(self.hand - self._hand_was)) / MOMENT
            if speed > POKE_SPEED and np.linalg.norm(self.hand - self.at) < R + HAND_RADIUS:
                self._hit = True
                added = min(1.0, self.need[4] + POKE_PAIN) - self.need[4]
                self.need[4] += added
                self._pay["hit"] -= 2.0 * added
                self._events.append({"e": "hit"})
        self._hand_was = None if self.hand is None else self.hand.copy()

    def moment(self) -> Sensed:
        self._mouth()
        self._poke()
        for _ in range(STEPS):
            self._step()
        seen = self._seen()
        lit = self.visible(self.centres) if len(self.centres) else np.zeros(0, dtype=bool)
        sensed = Sensed(self._rays(), self._touch(), self._body(), needs_sense(self.need),
                        since_sense(self.since), seen, lit, dict(self._pay), self._events,
                        self.head, self.need.copy())
        self._pay = dict.fromkeys(self._pay, 0.0)
        self._events = []
        self._stroke = self._hit = False
        return sensed


assert abs(MOMENT - STEPS * DT) < 1e-12
