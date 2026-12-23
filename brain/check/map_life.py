"""The map alone on a life that teaches its physics, replayed in the core.

The synthetic life of ``check/life.py`` moves its things in circles: a line through their
reports ends before it teaches, so the map's physics stays untaught there and nothing out of
view moves. This life is the map's own (the composition's map, with no brain): things cross
the room on straight lines and turn at its walls, so lines fit and lessons are taken; the
camera's field turns, so things leave it while they move and the physics carries them on;
things vanish in view and out of it, one stops out of view, a bell is heard out of view, the
body's own place is felt, and every thing carries its look as codes. Each moment's reports go
to ``Map.moment``; every few moments the map is asked its questions.

Every call of the map's methods (``cadence_core.parts.map``) is made in the core on the state
before it and compared with what the library did, entry by entry, as ``check/replay.py`` does.

    python check/map_life.py [moments] [--lit flags|camera] [--seed 7] [--skip N]

``--lit camera`` gives the camera as a function of places (the core is asked the same places
in the same order), ``--lit flags`` as flags on cells. The summary counts what the life
reached: lessons, things the physics carried, the states of the inventory.
"""
from __future__ import annotations

import argparse
import os
import sys
import time
from pathlib import Path
from typing import Any

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent / "py"))
sys.path.insert(0, str(HERE))
os.environ.setdefault("NUMBA_NUM_THREADS", "1")

import compose as composition  # noqa: E402
import life  # noqa: E402
from cadence_core import Core, Refused  # noqa: E402
from cadence_core.parts import part as part_module  # noqa: E402

p = argparse.ArgumentParser()
p.add_argument("moments", type=int, nargs="?", default=300)
p.add_argument("--lit", default="flags", choices=("flags", "camera"))
p.add_argument("--seed", type=int, default=7)
p.add_argument("--skip", type=int, default=0, help="moments lived before the recording begins")
p.add_argument("--tolerance", type=float, default=1e-9)
p.add_argument("--methods", default="", help="the methods recorded, with commas (every one)")
p.add_argument("--show", type=int, default=5, help="the calls apart that are shown")
a = p.parse_args()

module = part_module("map")
from cadence.space.map import Map  # noqa: E402
from cadence.space.physics import HIDDEN, IDENT  # noqa: E402

contract = composition.spec()
script = life.Script(contract, composition.look_of(contract), seed=a.seed)
X0, X1, Y0, Y1 = script.plane
LOW, HIGH = np.array([X0 + 0.15, Y0 + 0.15]), np.array([X1 - 0.15, Y1 - 0.15])


class Room:
    """The things of this life: each a kind, a look, a start, a velocity (metres a moment; it
    turns at the walls), the moments it is there, and the moment it stops."""

    def __init__(self, seed: int) -> None:
        rng = np.random.default_rng([seed, 9])
        self.things = []
        for kind, speed, stops in ((3, 0.05, None), (8, 0.07, None), (7, 0.04, None),
                                   (9, 0.06, 150), (0, 0.0, None), (2, 0.0, None),
                                   (4, 0.0, None), (10, 0.09, None)):
            angle = float(rng.uniform(0.0, 2.0 * np.pi))
            self.things.append({
                "kind": kind,
                "look": np.round(rng.uniform(0.1, 0.9, len(script.readings)), 3),
                "start": rng.uniform(LOW + 0.3, HIGH - 0.3),
                "velocity": speed * np.array([np.cos(angle), np.sin(angle)]),
                "from": int(rng.integers(0, 12)),
                "every": int(rng.integers(110, 190)),
                "away": int(rng.integers(15, 40)),
                "stops": stops,
            })

    def place_of(self, thing: dict[str, Any], t: int) -> np.ndarray | None:
        """A thing's place at moment ``t``, folded back at the walls; None while it is away."""
        if t < thing["from"] or (t - thing["from"]) % thing["every"] >= (
                thing["every"] - thing["away"]):
            return None
        moved = min(t, thing["stops"]) if thing["stops"] is not None else t
        at = thing["start"] + moved * thing["velocity"] - LOW
        span = HIGH - LOW
        fold = np.mod(at, 2.0 * span)  # a straight line, turned at each wall
        return np.asarray(LOW + np.where(fold > span, 2.0 * span - fold, fold))


def body(t: int) -> tuple[np.ndarray, float]:
    """Where the body is and where it looks: a slow loop, the gaze turning."""
    c = np.array([(X0 + X1) / 2, (Y0 + Y1) / 2])
    return c + np.array([0.9 * np.cos(t / 61.0), 0.6 * np.sin(t / 43.0)]), float(t / 23.0)


def sees(points: np.ndarray, t: int) -> np.ndarray:
    """Whether the camera sees each place: within its range and half-angle of the gaze."""
    at, heading = body(t)
    to = np.asarray(points, dtype=np.float64).reshape(-1, 2) - at
    far = np.hypot(to[:, 0], to[:, 1])
    turn = np.angle(np.exp(1j * (np.arctan2(to[:, 1], to[:, 0]) - heading)))
    return np.asarray((far <= 1.7) & (np.abs(turn) <= 1.1) | (far <= 0.2))


def moment(room: Room, t: int) -> tuple[list, list, list, Any]:
    """Moment ``t``'s reports by sense and what the camera sees."""
    rng = np.random.default_rng([a.seed, 10, t])
    seen, heard, felt = [], [], []
    for thing in room.things:
        place = room.place_of(thing, t)
        if place is None:
            continue
        if sees(place[None], t)[0]:
            seen.append((thing["kind"], place + rng.normal(0.0, 0.01, 2),
                         script.values(thing["look"])))
        elif thing["kind"] == 7 and t % 6 == 0:  # the bell rings out of view
            heard.append((thing["kind"], place.copy()))
    if t % 17 == 5:  # the body's own readings name where it is
        felt.append((12, body(t)[0]))
    if a.lit == "camera":
        return seen, heard, felt, lambda points: sees(points, t)
    return seen, heard, felt, sees(script.centers, t)


def ask(home: Map, t: int) -> None:
    """The map's questions of a moment."""
    origin = body(t)[0]
    things = home.things()
    for kind in (3, 7, 8):
        home.where_is(kind)
    home.what_is_at(origin, 0.6)
    home.where_is_value(list(home.values)[t % len(home.values)], t % 6)
    home.thing_at(origin, 1.0, body=origin, heading=body(t)[1])
    for thing in things[:3]:
        if thing["place"] is not None:
            cells = np.zeros(home.count, dtype=bool)
            cells[np.asarray(thing["cells"], dtype=np.intp)] = True
            home.thing_at(None, cells=cells)
            home.what_is_at(thing["place"])
    home.forecast(2)
    home.observation()


# -- the calls, recorded and replayed as check/replay.py does

REFUSED = {"refused": np.bool_(True)}
core = Core()
recording = {"on": False}
tally = {"calls": 0, "bitwise": 0, "close": 0, "apart": 0, "worst": 0.0, "shown": 0}
off: dict[str, list] = {}
methods: dict[str, int] = {}


def gap_of(x: np.ndarray, y: np.ndarray) -> float:
    """The largest gap of two float arrays of one shape. A NaN that both hold at one place
    (a thing with no place) and equal infinities are no gap; a NaN that one side holds alone
    is an infinite gap."""
    x, y = np.asarray(x, dtype=np.float64), np.asarray(y, dtype=np.float64)
    if not x.size:
        return 0.0
    with np.errstate(invalid="ignore"):
        same = (np.isnan(x) & np.isnan(y)) | (x == y)
        gap = float(np.max(np.where(same, 0.0, np.abs(x - y))))
    return np.inf if np.isnan(gap) else gap


def check(name: str, before: dict, args: dict, theirs_out: dict, theirs_after: dict) -> None:
    tally["calls"] += 1
    methods[name] = methods.get(name, 0) + 1
    try:
        after, out = core.call("map", name, before, args)
    except Refused:
        after, out = {}, REFUSED
    except (RuntimeError, ValueError) as error:
        after, out = {}, {"fault": np.asarray(len(str(error)), dtype=np.int64)}
    gaps = []
    for label, ours, theirs in (("out", out, theirs_out), ("state", after, theirs_after)):
        if set(ours) != set(theirs):
            gaps.append((f"{label} names", sorted(set(ours) ^ set(theirs))[:6], np.inf))
            continue
        for key, value in theirs.items():
            x, y = np.asarray(ours[key]), np.asarray(value)
            if x.shape != y.shape:
                gaps.append((f"{label}.{key} shape", (x.shape, y.shape), np.inf))
            elif x.tobytes() != y.astype(x.dtype).tobytes():
                gap = gap_of(x, y)
                gaps.append((f"{label}.{key}", gap, gap))
    for label, _, gap in gaps:
        held = off.setdefault(f"{name}: {label}", [0, 0.0])
        held[0] += 1
        held[1] = max(held[1], gap)
    if not gaps:
        tally["bitwise"] += 1
        return
    largest = max(g[2] for g in gaps)
    tally["worst"] = max(tally["worst"], largest)
    if largest <= a.tolerance:
        tally["close"] += 1
    else:
        tally["apart"] += 1
        if tally["shown"] < a.show:
            tally["shown"] += 1
            print(f"  call {tally['calls']} {name}: apart {gaps[:4]}")


for name in [m for m in a.methods.split(",") if m] or list(module.METHODS):
    arguments, result = module.METHODS[name]
    method = getattr(Map, name)

    def recorded(self: Map, *args: Any, _m: Any = method, _n: str = name, _a: Any = arguments,
                 _r: Any = result, **kwargs: Any) -> Any:
        if not recording["on"]:
            return _m(self, *args, **kwargs)
        before = module.state_of(self)
        args, kwargs, after = module.calling(self, _n, args, kwargs)
        try:
            value = _m(self, *args, **kwargs)
        except (RuntimeError, ValueError):
            check(_n, before, {**_a(*args, **kwargs), **after()}, REFUSED, {})
            raise
        check(_n, before, {**_a(*args, **kwargs), **after()}, _r(value), module.state_of(self))
        return value
    setattr(Map, name, recorded)

# what the life reached: the things the physics carried, by the moments they were out of view
carried = {"moments": 0, "things": 0, "longest": 0}
predict = Map._predict


def counted(self: Map, *args: Any, **kwargs: Any) -> Any:
    held = predict(self, *args, **kwargs)
    if self.surprise is not None and recording["on"]:  # the map's own moment, no forecast's
        pending = args[-1]
        moving = [rec for _, now, _, rec in pending if len(now) and rec[HIDDEN] > 0]
        carried["moments"] += bool(moving)
        carried["things"] += len(moving)
        carried["longest"] = max([carried["longest"], *(int(rec[HIDDEN]) for rec in moving)])
    return held


Map._predict = counted  # type: ignore[method-assign]

look = composition.look_of(contract)
home = Map(tuple(contract["room"]["map_plane"]), tuple(contract["room"]["map_cells"]),
           values=dict(look.widths), physics=True, surprise=True, empty="near")
room = Room(a.seed)
states: dict[str, int] = {}
taught_at = None
began = time.perf_counter()
for t in range(a.skip + a.moments):
    recording["on"] = t >= a.skip
    seen, heard, felt, lit = moment(room, t)
    home.moment(seen=seen, heard=heard, felt=felt, lit=lit)
    if taught_at is None and home.physics.taught:
        taught_at = t
    if t % 7 == 3:
        ask(home, t)
    recording["on"] = False
    for thing in home.things():
        states[thing["state"]] = states.get(thing["state"], 0) + 1
records = home.motion[:, :, IDENT] > 0
print(f"map alone ({a.lit}): {tally['calls']} calls over {a.moments} moments "
      f"({time.perf_counter() - began:.0f} s)")
print(f"  physics: taught from moment {taught_at}, {home.physics.lessons} lessons, "
      f"{home.physics.describe()}")
print(f"  out of view: the physics carried things in {carried['moments']} moments "
      f"({carried['things']} thing-moments, the longest {carried['longest']} moments); "
      f"{int(records.sum())} records held at the end")
print(f"  inventory, thing-moments by state: {dict(sorted(states.items()))}")
print("  calls: " + ", ".join(f"{n} {k}" for k, n in sorted(methods.items())))
for key, (calls, gap) in sorted(off.items()):
    print(f"  not to the bit: {key} in {calls} calls, largest {gap:.1e}")
print(f"REPLAY map alone: {tally['calls']} calls, {tally['bitwise']} bitwise, {tally['close']} "
      f"within {a.tolerance:g} (largest {tally['worst']:.1e}), {tally['apart']} apart")
sys.exit(1 if tally["apart"] or not tally["calls"] else 0)
