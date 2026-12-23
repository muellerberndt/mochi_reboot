"""The synthetic lives of the checks: seeded scripts of moments for Mochi's brain.

Two lives. The pet's life (``Pet``, ``Mind``) is what the page lives: a brain that left the
nursery's school is loaded, reset and only lives, by the calls the mind makes at every moment,
in the mind's order. The schooled life (``Script``, ``python_moment``, ``core_moment``) is the
first life of this port: a brain taught by lessons with shown answers before its first act,
with a lesson offered in mid-life, the map's questions and the places of the sensory neurons.

A script is a function of the moment's number (the schooled one also of the action issued the
moment before). It gives each moment as plain arrays, so the Python reference and the Rust core
take the same numbers:

- things on the room's floor that appear, move and vanish, reported to the map where the
  camera sees them (``seen``), in the schooled life a bell that is heard at its place
  (``heard``), and the cells the camera sees (``lit``);
- the senses: the eyes carry a thing's look on tuned cells, the ear a word, the others smooth
  walks between 0 and 1;
- the pay of the preceding action, and the operation of the moment.

In the schooled life one word is spoken while the eyes rest on one thing, and later with the
eyes shut: the bound records then bring the look back and the focus is drawn to the thing on
the map by its name. ``python_moment`` plays one of its moments on the library's brain and
returns what the moment gave, as named arrays; ``core_moment`` plays the same moment on a brain
held in the core, by the handle's calls by name, and returns the same names.

The pet's life is written once (``Mind``) against the calls a brain answers, and lived on the
library's brain (``Library``) and on a brain held in the core (``Handle``).
"""
from __future__ import annotations

import copy
import os
from typing import Any

import numpy as np

from cadence_core import Refused
from cadence_core.parts.brain import CLASS, METHODS, OWNERS, SPACE
from cadence_core.parts.brain import Named as named
from cadence_core.parts.brain import sensed, state_of

OPEN = -1  # a lesson's label for a slot left open
FOCUS_SENSES = ("place", "senses", "map", "named")  # a focus's source, by its code
GAINS_EVERY = 37  # the gains are read at every such cell's center
LAYOUT_EVERY = 100  # the layout a caller reads is compared at every such moment
EAR_FRAMES, EAR_BANDS = 16, 13  # the ear's code: frames of bands
NEAR = 0.3  # metres within which a thing of the map is the focus's thing


class Script:
    """The life: ``moment(t, action)`` gives moment ``t`` after the action ``action``."""

    WORDS = 3
    HELD = 5  # moments a word stays on the ear

    def __init__(self, contract: dict[str, Any], look: Any, seed: int = 7,
                 school: int = 10, widths: dict[str, int] | None = None) -> None:
        self.contract, self.look = contract, look
        self.seed, self.school = int(seed), int(school)
        self.order = list(contract["sense_order"])
        self.widths = {n: int(contract["senses"][n]["width"]) for n in self.order}
        # a sense's width as the brain holds it, where it is another than the contract's
        self.widths.update({n: int(w) for n, w in (widths or {}).items() if n in self.widths})
        self.slots = [int(w) for w in contract["actions"]["widths"]]
        self.readings = list(contract["look"]["readings"])
        self.plane = [float(v) for v in contract["room"]["map_plane"]]
        self.cells = [int(v) for v in contract["room"]["map_cells"]]
        nx, ny = self.cells
        x0, x1, y0, y1 = self.plane
        xs = x0 + (np.arange(nx) + 0.5) * (x1 - x0) / nx
        ys = y0 + (np.arange(ny) + 0.5) * (y1 - y0) / ny
        self.centers = np.stack(np.meshgrid(xs, ys, indexing="ij"), axis=-1).reshape(-1, 2)
        rng = np.random.default_rng([self.seed, 0])
        # the things of the room: kind, look, when they are there, and how they move
        self.things = []
        kinds = [0, 3, 7, 8, 4, 2]  # food, ball, bell, mouse, block, bed
        for k, kind in enumerate(kinds):
            self.things.append({
                "kind": kind,
                "look": np.round(rng.uniform(0.1, 0.9, len(self.readings)), 3),
                "home": np.array([rng.uniform(x0 + 0.5, x1 - 0.5),
                                  rng.uniform(y0 + 0.5, y1 - 0.5)]),
                "radius": 0.0 if kind in (0, 2, 4) else float(rng.uniform(0.3, 0.7)),
                "period": float(rng.uniform(25.0, 60.0)),
                "from": int(rng.integers(0, 40)) if k else 0,
                "every": int(rng.integers(180, 420)),
                "away": int(rng.integers(30, 90)),
            })
        from cadence.senses import Ear

        ear = Ear(frames=16, bands=13)
        if ear.width != self.widths["ear"]:
            raise ValueError("the ear's width is 16 frames of 13 values")
        self.words = [ear.code(rng.normal(size=(24 + 6 * w, 13)))[0] for w in range(self.WORDS)]
        self.walk_seed = int(rng.integers(0, 2**31))

    # -- the room

    def body(self, t: int) -> tuple[np.ndarray, float]:
        """Where the body is and where it looks, a slow loop of the room."""
        x0, x1, y0, y1 = self.plane
        c = np.array([(x0 + x1) / 2, (y0 + y1) / 2])
        at = c + np.array([1.2 * np.cos(t / 37.0), 0.9 * np.sin(t / 53.0)])
        return at, float(t / 19.0)

    def place_of(self, thing: dict[str, Any], t: int) -> np.ndarray | None:
        """A thing's place at moment ``t``; None while it is away."""
        if t < thing["from"]:
            return None
        since = (t - thing["from"]) % thing["every"]
        if since >= thing["every"] - thing["away"]:
            return None
        angle = 2.0 * np.pi * t / thing["period"]
        at = thing["home"] + thing["radius"] * np.array([np.cos(angle), np.sin(angle)])
        x0, x1, y0, y1 = self.plane
        return np.clip(at, [x0 + 0.1, y0 + 0.1], [x1 - 0.1, y1 - 0.1])

    def lit(self, t: int) -> np.ndarray:
        """The cells the camera sees: those within its range and half-angle of the gaze."""
        at, heading = self.body(t)
        to = self.centers - at
        far = np.hypot(to[:, 0], to[:, 1])
        turn = np.angle(np.exp(1j * (np.arctan2(to[:, 1], to[:, 0]) - heading)))
        return np.asarray((far <= 1.6) & (np.abs(turn) <= 1.3) | (far <= 0.25))

    def values(self, readings: np.ndarray) -> dict[str, np.ndarray]:
        """A look on tuned cells, field by field (each a row of amounts from 0 to 1)."""
        rows = self.look.rows({name: [float(readings[k])]
                               for k, name in enumerate(self.readings)})
        return {name: np.asarray(row[0], dtype=np.float64) for name, row in rows.items()}

    # -- the moment

    def word_at(self, t: int) -> int | None:
        """The word on the ear at moment ``t``, or None."""
        if t >= self.school and (t - self.school) % 29 < self.HELD:
            return ((t - self.school) // 29) % self.WORDS
        return None

    def moment(self, t: int, action: Any = None) -> dict[str, Any]:
        rng = np.random.default_rng([self.seed, 1, t])
        at, heading = self.body(t)
        lit = self.lit(t)
        nx, ny = self.cells
        x0, x1, y0, y1 = self.plane
        seen, heard, in_view = [], [], []
        for thing in self.things:
            place = self.place_of(thing, t)
            if place is None:
                continue
            ix = min(int((place[0] - x0) / (x1 - x0) * nx), nx - 1)
            iy = min(int((place[1] - y0) / (y1 - y0) * ny), ny - 1)
            if lit[ix * ny + iy]:
                noisy = place + rng.normal(0.0, 0.01, 2)
                seen.append((thing["kind"], noisy, self.values(thing["look"])))
                in_view.append((float(np.hypot(*(place - at))), thing))
            elif thing["kind"] == 7 and t % 6 == 0:  # the bell rings out of view
                heard.append((thing["kind"], place.copy()))
        # the senses
        walk = np.random.default_rng([self.walk_seed, t // 8])
        nxt = np.random.default_rng([self.walk_seed, t // 8 + 1])
        mix = (t % 8) / 8.0
        senses: dict[str, Any] = {}
        for name in self.order:
            width = self.widths[name]
            a, b = walk.random(width), nxt.random(width)
            on_a, on_b = walk.random(width) < 0.3, nxt.random(width) < 0.3
            if name in ("eyes", "ear"):
                continue
            senses[name] = ((1.0 - mix) * a * on_a + mix * b * on_b).reshape(1, width)
        named = self.named_moment(t)
        if in_view and named != "heard alone":
            nearest = min(in_view, key=lambda pair: pair[0])[1]
            if named is not None:
                nearest = next((th for _, th in in_view if th is self.things[1]), nearest)
            senses["eyes"] = {name: row.reshape(1, -1)
                              for name, row in self.values(nearest["look"]).items()}
        word = self.word_at(t)
        if named is not None:
            word = 0
        if word is not None:
            senses["ear"] = self.words[word].reshape(1, -1)
        # the pay of the action before
        reward = None
        if t > self.school and action is not None:
            a = [int(v) for v in np.asarray(action).reshape(-1)]
            before = np.random.default_rng([self.seed, 2, t])
            reward = 0.0
            food = self.place_of(self.things[0], t - 1)
            body_before, _ = self.body(t - 1)
            if a[3] == 2 and food is not None and np.hypot(*(food - body_before)) < 1.2:
                reward += 1.0
            if a[4] == 1 and self.word_at(t - 1) is not None:
                reward += 2.0
            if a[2] == 1 and before.random() < 0.3:
                reward -= 0.6
            if (t // 40) % 3 == 1 and a[0] == 2:  # a stretch in which going ahead pays
                reward += 0.5
        # the operation
        if t < self.school:
            operation = "lesson"
        elif t > self.school and (t - self.school) % 97 == 0:
            operation = "rest"
        else:
            operation = "live"
        labels = None
        if operation == "lesson" or (t >= self.school and t % 61 == 30):
            teach = np.random.default_rng([self.seed, 3, t])
            labels = np.array([int(teach.integers(0, w)) for w in self.slots], dtype=np.int64)
            labels[teach.random(len(self.slots)) < 0.25] = OPEN
            if (labels == OPEN).all():
                labels[0] = 0
        places = None
        if t >= self.school and (t - self.school) % 150 == 0:
            places = "set"
        elif t >= self.school and (t - self.school) % 150 == 110:
            places = "none"
        return {
            "t": t, "seen": seen, "heard": heard, "lit": lit, "senses": senses,
            "reward": reward, "operation": operation, "labels": labels,
            "offered": operation != "lesson" and labels is not None,
            "say": t >= self.school and t % 23 == 7,
            "ask": t % 10 == 3, "origin": at, "places": places,
            "rest": (True if (t // 97) % 2 else 2) if operation == "rest" else None,
        }

    def named_moment(self, t: int) -> str | None:
        """The telling of a name: the first word with the ball in the eyes for a stretch
        ("told"), and later the word with the eyes shut ("heard alone")."""
        since = t - self.school
        if 60 <= since < 72 or 300 <= since < 312:
            return "told"
        if 120 <= since < 125 or 360 <= since < 365 or 700 <= since < 705:
            return "heard alone"
        return None

    def sensory_places(self, t: int, count: int) -> np.ndarray:
        """A place for each sensory neuron, in the map's plane, for the focus."""
        rng = np.random.default_rng([self.seed, 4, t])
        x0, x1, y0, y1 = self.plane
        return np.stack([rng.uniform(x0, x1, count), rng.uniform(y0, y1, count)], axis=1)


def whole_row(brain: Any, senses: dict[str, Any]) -> np.ndarray:
    """The senses given by name as one row of the brain's whole width, a silent sense zeros."""
    row = np.zeros((1, brain.inputs))
    for name, value in senses.items():
        at = brain.senses[name]
        if isinstance(value, dict):
            for field, given in value.items():
                row[0, at[field]] = np.asarray(given, dtype=np.float64).reshape(-1)
        else:
            row[0, at] = np.asarray(value, dtype=np.float64).reshape(-1)
    return row


def widths_of(brain: Any) -> dict[str, int]:
    """Each sense's width as the library's brain holds it (a sense with fields: their sum)."""
    out: dict[str, int] = {}
    for name, at in brain.senses.items():
        spans = list(at.values()) if isinstance(at, dict) else [at]
        out[name] = int(sum(span.stop - span.start for span in spans))
    return out


def _focus(focus: Any) -> dict[str, np.ndarray]:
    if focus is None:
        return {"focus.held": np.int64(0)}
    return {"focus.place": np.array(focus.place, dtype=np.float64),
            "focus.sense": np.int64(FOCUS_SENSES.index(focus.sense)),
            "focus.index": np.int64(focus.index), "focus.salience": np.float64(focus.salience),
            "focus.held": np.int64(focus.held), "focus.turned": np.bool_(focus.turned)}


def ask_map(brain: Any, event: dict[str, Any]) -> dict[str, np.ndarray]:
    """The questions of a moment to the brain's map, as named arrays."""
    out: dict[str, np.ndarray] = {}
    groups = list(brain.space.values)
    origin = np.asarray(event["origin"], dtype=np.float64)
    things = named.map_things(brain)
    out["things.count"] = np.int64(len(things))
    for k, thing in enumerate(things):
        out[f"things.{k}.kind"] = np.int64(-1 if thing.get("kind") is None else thing["kind"])
        place = thing.get("place")
        if place is not None:
            out[f"things.{k}.place"] = np.array(place, dtype=np.float64)
        out[f"things.{k}.cells"] = np.array(thing["cells"], dtype=np.int64)
    for kind in (0, 3, 7):
        out[f"where_is.{kind}"] = np.array(named.map_where_is(brain, kind), dtype=np.float64)
    kind = named.map_what_is_at(brain, origin, 0.6)
    out["what_is_at"] = np.int64(-1 if kind is None else kind)
    out["where_is_value"] = np.array(named.map_where_is_value(brain, groups[0], 2),
                                     dtype=np.float64)
    whole = named.map_thing_at(brain, origin, 1.0)
    out["thing_at.found"] = np.bool_(whole is not None)
    if whole is not None:
        out["thing_at.kind"] = np.int64(-1 if whole.get("kind") is None else whole["kind"])
        for name, code in whole["values"].items():
            out[f"thing_at.values.{name}"] = np.array(code, dtype=np.float64)
        if whole.get("place") is not None:
            out["thing_at.place"] = np.array(whole["place"], dtype=np.float64)
    ahead = named.map_forecast(brain, 2)
    out["forecast.potential"] = np.array(ahead.potential, dtype=np.float64)
    return out


def python_moment(brain: Any, script: Script, event: dict[str, Any]) -> dict[str, np.ndarray]:
    """One moment of the script on the library's brain: what it gave, as named arrays. A call
    the library refuses (``ValueError``, ``RuntimeError``) gives ``<call>.refused``. The calls
    that are no method of the brain go by the names the core's handle takes (``Named``)."""
    out: dict[str, np.ndarray] = {}
    t = event["t"]
    if t % LAYOUT_EVERY == 0:
        out.update({f"layout.{name}": value for name, value in named.layout(brain).items()})
    if event["places"] == "set":
        named.places(brain, script.sensory_places(t, len(brain.sensory_index)))
    elif event["places"] == "none":
        named.places(brain, None)
    named.map_moment(brain, seen=event["seen"], heard=event["heard"], lit=event["lit"])
    if event["ask"]:
        out.update(ask_map(brain, event))
    senses = dict(event["senses"])
    if event["say"]:
        try:
            said = brain.say(senses)
            out["said"] = np.array(said, dtype=np.float64)
            out.update(METHODS["bound.said_from"][1](named.bound_said_from(brain)))
            senses["voice"] = np.array(said, dtype=np.float64)
        except (ValueError, RuntimeError):
            out["said.refused"] = np.bool_(True)
    if event["labels"] is not None:
        try:
            brain.lesson(senses, event["labels"].reshape(1, -1))
            out["lesson.taught"] = np.bool_(True)
        except (ValueError, RuntimeError):
            out["lesson.refused"] = np.bool_(True)
    if event["operation"] in ("live", "rest"):
        options: dict[str, Any] = {}
        if event["reward"] is not None:
            options["reward"] = [event["reward"]]
        if event["rest"] is not None:
            options["rest"] = event["rest"]
        try:
            action = brain.live(senses, **options)
            out["action"] = np.array(action, dtype=np.int64).reshape(-1)
        except (ValueError, RuntimeError):
            out["live.refused"] = np.bool_(True)
        if event["rest"] is not None:
            for name, value in named.last_rest(brain).items():
                out[f"rest.{name}"] = np.float64(value)
    out["surprise"] = np.array(named.surprise_moment(brain), dtype=np.float64)
    out.update(_focus(named.focus(brain)))
    bearing = named.orienting_bearing(brain, event["origin"])
    if bearing is not None:
        out["bearing"] = np.float64(bearing)
    out["gains"] = np.array(named.orienting_gains(brain, script.centers[::GAINS_EVERY]),
                            dtype=np.float64)
    return out


# -- the same moment on a brain held in the core

class Held:
    """A brain held in the core, as ``core_moment`` reaches it: the library, the handle, and
    the layout its arrays are given by (read once)."""

    def __init__(self, core: Any, handle: int) -> None:
        self.core, self.handle = core, int(handle)
        self.layout = core.brain_call(handle, "layout", {})
        self.groups = {name[len("map.value."):]: (int(run[0]), int(run[1]))
                       for name, run in self.layout.items() if name.startswith("map.value.")}

    def call(self, method: str, **args: Any) -> dict[str, np.ndarray]:
        return dict(self.core.brain_call(self.handle, method, args))


def _reports(held: Held, event: dict[str, Any]) -> dict[str, Any]:
    """A moment's reports as the core's map reads them (``cadence_core.parts.map.reports``,
    from the layout in place of the library's map), and the cells the camera sees."""
    units, width = int(held.layout["map.units"]), int(held.layout["map.width"])
    valued = width - units
    kinds, places, senses, amounts, flags = [], [], [], [], []
    for sense, given in enumerate((event["seen"], event["heard"])):
        for report in given:
            kinds.append(int(report[0]))
            places.append(np.asarray(report[1], dtype=np.float64).reshape(2))
            senses.append(sense)
            row, told = np.zeros(valued), np.zeros(valued, dtype=bool)
            for group, code in dict(report[2] if len(report) > 2 else {}).items():
                first, last = held.groups[group]
                row[first - units:last - units] = np.asarray(code, dtype=np.float64)
                told[first - units:last - units] = True
            amounts.append(row)
            flags.append(told)
    count = len(kinds)
    return {"reports.kind": np.array(kinds, dtype=np.int64),
            "reports.place": np.array(places, dtype=np.float64).reshape(count, 2),
            "reports.sense": np.array(senses, dtype=np.int64),
            "reports.values": np.array(amounts, dtype=np.float64).reshape(count, valued),
            "reports.named": np.array(flags, dtype=bool).reshape(count, valued),
            "lit.kind": np.int64(1),
            "lit.flags": np.asarray(event["lit"], dtype=bool).reshape(-1).copy()}


def ask_core(held: Held, event: dict[str, Any]) -> dict[str, np.ndarray]:
    """``ask_map`` of a brain held in the core, under the same names."""
    out: dict[str, np.ndarray] = {}
    origin = np.asarray(event["origin"], dtype=np.float64)
    things = held.call("map.things")
    count = len(things["things.kind"])
    bounds = things["things.cell_bounds"]
    out["things.count"] = np.int64(count)
    for k in range(count):
        out[f"things.{k}.kind"] = np.int64(things["things.kind"][k])
        place = things["things.place"][k]
        if not np.isnan(place).any():
            out[f"things.{k}.place"] = np.array(place, dtype=np.float64)
        out[f"things.{k}.cells"] = np.array(things["things.cells"][bounds[k]:bounds[k + 1]],
                                            dtype=np.int64)
    for kind in (0, 3, 7):
        out[f"where_is.{kind}"] = held.call("map.where_is", kind=np.int64(kind))["places"]
    out["what_is_at"] = np.int64(held.call("map.what_is_at", place=origin,
                                           within=np.float64(0.6))["kind"])
    out["where_is_value"] = held.call("map.where_is_value", group=np.int64(0),
                                      value=np.int64(2))["places"]
    whole = held.call("map.thing_at", place=origin, within=np.float64(1.0),
                      body=np.zeros(2), heading=np.float64(0.0))
    out["thing_at.found"] = np.bool_(whole["found"])
    if bool(whole["found"]):
        out["thing_at.kind"] = np.int64(whole["kind"])
        at = 0
        for name, (first, last) in held.groups.items():
            out[f"thing_at.values.{name}"] = whole["values"][at:at + last - first]
            at += last - first
        out["thing_at.place"] = whole["place"]
    out["forecast.potential"] = held.call("map.forecast", moments=np.int64(2))["potential"]
    return out


def core_moment(core: Any, handle: Any, script: Script, event: dict[str, Any]
                ) -> dict[str, np.ndarray]:
    """One moment of the script on a brain held in the core (``handle``: its handle, or the
    ``Held`` of an earlier moment): what it gave, under the names ``python_moment`` returns. A
    call the core refuses gives ``<call>.refused``."""
    held = handle if isinstance(handle, Held) else Held(core, handle)
    out: dict[str, np.ndarray] = {}
    t = event["t"]
    if t % LAYOUT_EVERY == 0:
        out.update({f"layout.{name}": value for name, value in held.call("layout").items()})
    if event["places"] == "set":
        held.call("places", places=script.sensory_places(t, int(held.layout["sensory"])))
    elif event["places"] == "none":
        held.call("places")
    held.call("map.moment", **_reports(held, event))
    if event["ask"]:
        out.update(ask_core(held, event))
    senses = dict(event["senses"])
    if event["say"]:
        try:
            said = held.call("say", **sensed(senses))["said"]
            out["said"] = np.array(said, dtype=np.float64)
            out.update(held.call("bound.said_from"))
            senses["voice"] = np.array(said, dtype=np.float64)
        except Refused:
            out["said.refused"] = np.bool_(True)
    # a call's arguments cross as the handle's table of calls names them (``METHODS``)
    if event["labels"] is not None:
        try:
            held.call("lesson", **METHODS["lesson"][0](senses, event["labels"].reshape(1, -1)))
            out["lesson.taught"] = np.bool_(True)
        except Refused:
            out["lesson.refused"] = np.bool_(True)
    if event["operation"] in ("live", "rest"):
        options: dict[str, Any] = {}
        if event["reward"] is not None:
            options["reward"] = [event["reward"]]
        if event["rest"] is not None:
            options["rest"] = event["rest"]
        try:
            action = held.call("live", **METHODS["live"][0](senses, **options))["action"]
            out["action"] = np.array(action, dtype=np.int64).reshape(-1)
        except Refused:
            out["live.refused"] = np.bool_(True)
        if event["rest"] is not None:
            for name, value in held.call("last_rest").items():
                out[name] = np.float64(value)
    out["surprise"] = held.call("surprise.moment")["moment"]
    focus = held.call("focus")
    if bool(focus["focused"]):
        out.update({name: focus[name] for name in (
            "focus.place", "focus.sense", "focus.index", "focus.salience", "focus.held",
            "focus.turned")})
    else:
        out["focus.held"] = np.int64(0)
    bearing = held.call("orienting.bearing",
                        origin=np.asarray(event["origin"], dtype=np.float64).reshape(-1))
    if bool(bearing["found"]):
        out["bearing"] = np.float64(bearing["bearing"])
    out["gains"] = held.call("orienting.gains", places=script.centers[::GAINS_EVERY])["gains"]
    return out


def raise_python(brain: Any, seed: int = 7, lessons: int = 2, rows: int = 4) -> None:
    """A brain as it leaves its raising: taught ``lessons`` lessons of ``rows`` whole rows at
    once (seeded rows of the brain's whole width, each slot's label or open), then reset."""
    slots = [int(w) for w in brain.learner.slot_sizes]
    for k in range(lessons):
        rng = np.random.default_rng([int(seed), 5, k])
        given = rng.random((rows, brain.inputs)) * (rng.random((rows, brain.inputs)) < 0.3)
        labels = np.stack([rng.integers(0, w, rows) for w in slots], axis=1).astype(np.int64)
        labels[rng.random(labels.shape) < 0.25] = OPEN
        labels[(labels == OPEN).all(axis=1), 0] = 0
        brain.lesson(given, labels)
    brain.reset()


# -- the pet's life

def adapted(code: Any) -> np.ndarray:
    """A code of the ear as the pet's mind gives it to the brain, ``(1, width)``: each band's
    mean over the utterance's frames taken out, at unit length."""
    x = np.asarray(code, dtype=np.float64).reshape(EAR_FRAMES, EAR_BANDS)
    x = x - x.mean(axis=0, keepdims=True)
    norm = float(np.linalg.norm(x))
    return (x / norm if norm > 1e-9 else np.zeros_like(x)).reshape(1, -1)


def _one(value: Any) -> float:
    """One number of an answer, which crosses alone or as a row of one."""
    return float(np.asarray(value, dtype=np.float64).reshape(-1)[0])


class Pet(Script):
    """The pet's life: ``moment(t)`` gives what moment ``t`` brings, whatever the brain did.

    The room is the first script's (its things, its camera, its walks of the senses), at the
    widths the brain holds. Beside it a moment brings: an utterance that reaches the ear, with
    the heat of the choice and the arousal it holds the brain at while it is loud (drawn for
    each utterance; the contract's own are a heat of one and no arousal, which move nothing);
    the wish to say something, before the moment is lived or after; the pay of the act before
    (an ordinary good outcome near 1, a treat of exactly 2, a fright, what is new, or none);
    two settings of the brain retuned; another room (the map is emptied); the end of a
    session and the beginning of the next. Nothing is heard at a place. With ``lessons`` the
    first moment of a session and a moment every so often bring a lesson before the moment is
    lived: the moment's observations with an answer shown for every slot, drawn for the moment
    (a brain with episodic records keeps the shown action as a demonstration; every third
    lesson in its turn asks it to keep none, ``record_demo=False``). The brain takes
    a lesson where no sampled act awaits its outcome (at a session's first moment, after a
    calm act) and refuses it elsewhere, on both sides.

    A life takes a brain as the page does: it retunes the settings it changes in a brain it
    takes (``taken``), the mind sets the recall memory's consolidation to the contract's
    (``mind.sleep.consolidation``; 0 where the contract names none), and no moment is a rest.
    ``rests`` keeps the brain's own consolidation instead and makes a moment a rest every so
    often."""

    WORD_EVERY, WORD_FROM = 61, 40  # an utterance reaches the ear at every such moment
    AGAIN_EVERY, AGAIN_FROM = 244, 47  # and one more while the one before is on the ear
    HEATS = (3.0, 1.0, 2.0, 5.0)  # an utterance's heat of the choice, by its number
    ROUSES = (0.6, 0.0, 0.9, 0.3)  # and the arousal it holds the brain at
    WISH_EVERY = 58  # a wish to speak after the moment, and half as far on one before it
    REST_EVERY, REST_AT = 131, 77
    ROOM_EVERY, ROOM_AT = 700, (120, 260)
    SESSION_EVERY, SESSION_AT = 800, 200
    TUNE_EVERY, TUNE_AT = 67, 23  # two settings of the brain are retuned at every such moment
    LESSON_EVERY, LESSON_AT = 29, 0  # with lessons, a lesson at every such moment
    # the settings a life retunes in a brain it takes, each with the range it is drawn from
    TUNED = (("actor_eta", 0.05, 0.15), ("memory_rate", 0.1, 0.3), ("arousal_heat", 1.0, 3.0),
             ("actor_eta_bias", 0.004, 0.012), ("actor_entropy", 0.0, 0.04),
             ("memory_amplitude", 0.8, 1.2), ("actor_eta_critic", 0.2, 0.4),
             ("arousal_threshold", 0.05, 0.3))

    def __init__(self, contract: dict[str, Any], look: Any, widths: dict[str, int],
                 seed: int = 7, rests: bool = False, lessons: bool = False) -> None:
        super().__init__(contract, look, seed=seed, school=0, widths=widths)
        self.rests, self.lessons = bool(rests), bool(lessons)
        # the recall memory's consolidation the mind sets in a brain it takes; None keeps the
        # brain's own
        sleep = contract["mind"].get("sleep", {})
        self.consolidation = None if rests else float(sleep.get("consolidation", 0.0))
        # the senses the brain holds, without its own voice and its map's read
        self.order = [name for name in widths if name not in ("voice", SPACE)]
        self.widths = {name: int(widths[name]) for name in self.order}
        rules = contract["mind"]
        self.ear_hold, self.ear_echo = int(rules["ear"]["hold"]), int(rules["ear"]["echo"])
        self.ear_gain = float(rules["ear"]["gain"])
        self.voice_hold, self.voice_gap = int(rules["voice"]["hold"]), int(rules["voice"]["gap"])
        slots = contract["actions"]["slots"]
        self.voice_slot = next(k for k, slot in enumerate(slots) if slot["name"] == "voice")
        self.speak = list(slots[self.voice_slot]["answers"]).index("speak")
        self.answers = [len(slot["answers"]) for slot in slots]
        self.per = int(contract["look"]["cells"])
        self.words = [adapted(word) for word in self.words]
        from cadence.senses import Ear

        ear = Ear(frames=EAR_FRAMES, bands=EAR_BANDS)
        rng = np.random.default_rng([self.seed, 6])
        self.call = adapted(ear.code(rng.normal(size=(24, EAR_BANDS)))[0])

    def _setting(self, rng: np.random.Generator, name: str, low: float, high: float) -> Any:
        """One drawn setting: a number of its range; the bias step at two draws in five None
        (it follows the synapses' step); the arousal's threshold at every other draw zero, the
        pet's own (every moment leaves routine)."""
        share = float(rng.random())
        if name == "actor_eta_bias" and share < 0.4:
            return None
        if name == "arousal_threshold" and share < 0.5:
            return 0.0
        return round(float(rng.uniform(low, high)), 5)

    def taken(self, session: int) -> dict[str, Any]:
        """The settings the life retunes when it takes the brain for its session ``session``:
        every one of ``TUNED``, drawn for the session."""
        rng = np.random.default_rng([self.seed, 11, int(session)])
        return {name: self._setting(rng, name, low, high) for name, low, high in self.TUNED}

    def tune(self, t: int) -> dict[str, Any] | None:
        """The settings retuned at moment ``t``: two of ``TUNED`` in their turn, or None. At
        every fourth such moment the second is no number (the retune is refused, and the
        first setting stays as it was)."""
        if t % self.TUNE_EVERY != self.TUNE_AT:
            return None
        rng = np.random.default_rng([self.seed, 12, int(t)])
        k = t // self.TUNE_EVERY
        first, second = self.TUNED[k % len(self.TUNED)], self.TUNED[(k + 3) % len(self.TUNED)]
        settings = {name: self._setting(rng, name, low, high)
                    for name, low, high in (first, second)}
        if k % 4 == 2:
            settings[second[0]] = float("nan")
        return settings

    def moment(self, t: int, action: Any = None) -> dict[str, Any]:
        rng = np.random.default_rng([self.seed, 1, t])
        lit = self.lit(t)
        nx, ny = self.cells
        x0, x1, y0, y1 = self.plane
        seen = []
        for thing in self.things:
            place = self.place_of(thing, t)
            if place is None:
                continue
            ix = min(int((place[0] - x0) / (x1 - x0) * nx), nx - 1)
            iy = min(int((place[1] - y0) / (y1 - y0) * ny), ny - 1)
            if lit[ix * ny + iy]:
                seen.append((thing["kind"], place + rng.normal(0.0, 0.01, 2),
                             self.values(thing["look"])))
        walk = np.random.default_rng([self.walk_seed, t // 8])
        nxt = np.random.default_rng([self.walk_seed, t // 8 + 1])
        mix = (t % 8) / 8.0
        senses: dict[str, Any] = {}
        for name in self.order:
            width = self.widths[name]
            a, b = walk.random(width), nxt.random(width)
            on_a, on_b = walk.random(width) < 0.3, nxt.random(width) < 0.3
            if name in ("eyes", "ear"):  # the mind fills them
                continue
            senses[name] = ((1.0 - mix) * a * on_a + mix * b * on_b).reshape(1, width)
        hears = None
        for every, first in ((self.WORD_EVERY, self.WORD_FROM),
                             (self.AGAIN_EVERY, self.AGAIN_FROM)):
            if t >= first and (t - first) % every == 0:
                k = (t - first) // every + (2 if every == self.AGAIN_EVERY else 0)
                hears = (k % self.WORDS, self.HEATS[k % len(self.HEATS)],
                         self.ROUSES[k % len(self.ROUSES)])
        wish = {14: "after", 14 + self.WISH_EVERY // 2: "before"}.get(t % self.WISH_EVERY)
        drawn = np.random.default_rng([self.seed, 8, t])
        roll = float(drawn.random())
        if roll < 0.04:
            pay = 2.0  # a treat
        elif roll < 0.16:
            pay = round(float(drawn.uniform(0.7, 1.2)), 3)  # an ordinary good outcome
        elif roll < 0.20:
            pay = -0.3  # a fright
        elif roll < 0.60:
            pay = round(float(drawn.uniform(0.0, 0.2)), 4)  # what is new
        else:
            pay = 0.0
        rest = True if self.rests and t % self.REST_EVERY == self.REST_AT else None
        session = t > 0 and t % self.SESSION_EVERY == self.SESSION_AT
        shown = None
        if self.lessons and (t % self.LESSON_EVERY == self.LESSON_AT or session):
            taught = np.random.default_rng([self.seed, 13, t])
            shown = np.array([[taught.integers(0, n) for n in self.answers]], dtype=np.int64)
        kept = shown is None or (t // self.LESSON_EVERY) % 3 != 1
        return {
            "t": t, "seen": seen, "heard": [], "lit": lit, "senses": senses, "hears": hears,
            "wish": wish, "pay": pay, "rest": rest, "tune": self.tune(t), "shown": shown,
            "record_demo": kept,
            "room": t % self.ROOM_EVERY in self.ROOM_AT,
            "session": session,
            "operation": "rest" if rest else "live",
        }


class Library:
    """The calls of the pet's mind on the library's brain, each answered as the core's handle
    answers it: as named arrays."""

    refusal: tuple[type[Exception], ...] = (ValueError, RuntimeError)

    def __init__(self, brain: Any, slot_heat: Any = None) -> None:
        self.brain = brain
        self.lived: dict[str, int] = {}  # the moments lived, by the mode each was answered in
        self.slot_heat = None if slot_heat is None else np.asarray(slot_heat, dtype=float)

    def ask(self, name: str, *args: Any, **kwargs: Any) -> dict[str, Any]:
        if name == "live" and self.slot_heat is not None:
            heated(self.brain, self.slot_heat)
        owner = OWNERS.get(name, CLASS)
        value = getattr(owner, name.replace(".", "_"))(self.brain, *args, **kwargs)
        if name == "live":
            report = self.brain.last_arousal
            for kind in (report["mode"], *(("woken with a record",) if report["recorded"]
                                           else ())):
                self.lived[kind] = self.lived.get(kind, 0) + 1
        return dict(METHODS[name][1](value))

    def map_moment(self, event: dict[str, Any]) -> None:
        named.map_moment(self.brain, seen=event["seen"], lit=event["lit"])

    def session(self, directory: str, event: dict[str, Any]) -> None:
        """A session ends and the next begins: the brain is saved, loaded and reset. What the
        file left out of the brain's state is noted with the moment (``unsaved``)."""
        before = self.state()
        self.brain, _ = reloaded(self.brain, directory)
        event["unsaved"] = self.unsaved = unsaved(before, self.state())
        self.ask("reset")

    def state(self) -> dict[str, Any]:
        return dict(state_of(self.brain))


def heated(brain: Any, factors: np.ndarray) -> None:
    """The library's brain drawing slot ``k`` at ``factors[k]`` times the temperature it draws
    it at, as the pet's mind makes it (``nursery/mind.py``, ``Mind._posture``); the core takes
    the same factors as the ``slot_heat`` of ``live``."""
    if getattr(brain, "_slot_heat", None) is not None:
        return
    choose = brain._choose

    def chosen(x: Any, drive: Any, free: Any, *, greedy: bool, temperature: Any = None,
               **rest: Any) -> Any:
        if not greedy:
            base = brain.learner.config.temperature if temperature is None else temperature
            each = np.array(np.broadcast_to(np.asarray(base, dtype=float), factors.shape))
            temperature = each * factors
        return choose(x, drive, free, greedy=greedy, temperature=temperature, **rest)

    brain._choose, brain._slot_heat = chosen, factors


class Handle:
    """The same calls on a brain held in the core, by the handle's names."""

    refusal: tuple[type[Exception], ...] = (Refused,)

    def __init__(self, core: Any, handle: int, untouched: bool = False,
                 slot_heat: Any = None) -> None:
        self.core, self.held, self.untouched = core, Held(core, handle), untouched
        self.slot_heat = None if slot_heat is None else np.asarray(slot_heat, dtype=float)

    def ask(self, name: str, *args: Any, **kwargs: Any) -> dict[str, Any]:
        given = METHODS[name][0](*args, **kwargs)
        if name == "live" and self.slot_heat is not None:
            given["slot_heat"] = self.slot_heat
        return self.held.call(name, **given)

    def map_moment(self, event: dict[str, Any]) -> None:
        self.held.call("map.moment", **_reports(self.held, event))

    def session(self, directory: str, event: dict[str, Any]) -> None:
        """A session ends and the next begins: the state is exported, the handle dropped, a
        brain made again from that state, and reset. The core's state holds more than the
        library's file keeps (what a moment leaves for a report, what is computed again when
        it is read, counts of work). The library's side lived the session first and noted
        what its file left out (``unsaved``); the same is left out of the core's state here,
        so the two sides compare in every entry. ``untouched`` makes the brain again from the
        state as exported: the entries the file leaves out then stand apart until each is
        written again."""
        state = self.core.brain_state(self.held.handle)
        self.core.brain_drop(self.held.handle)
        if not self.untouched:
            gone, fresh = event["unsaved"]
            for name in gone:
                state.pop(name, None)
            state.update(fresh)
        self.held = Held(self.core, self.core.brain(state))
        self.ask("reset")

    def state(self) -> dict[str, Any]:
        return dict(self.core.brain_state(self.held.handle))


class Mind:
    """The pet's mind as its life needs it: what it holds between moments, and the calls it
    makes on the brain in one moment, in its order. ``port`` answers the calls (``Library``,
    ``Handle``); ``moment`` returns what the moment gave, as named arrays."""

    KEPT = ("cool", "heated", "pending", "records", "heard", "saying", "uttering", "quiet",
            "wish", "sessions")

    def __init__(self, port: Any, script: Pet, kept: dict[str, Any] | None = None) -> None:
        self.port, self.script = port, script
        self.told: dict[str, Any] = {}
        self.counts: dict[str, int] = {}  # what the moments of this run held, by its kind
        self.sessions = 0  # the sessions begun
        if kept is None:
            self.begin()
        else:
            for name in self.KEPT:
                setattr(self, name, copy.deepcopy(kept[name]))

    def kept(self) -> dict[str, Any]:
        """What the mind holds between two moments, for a life checked in several runs."""
        return {name: copy.deepcopy(getattr(self, name)) for name in self.KEPT}

    def _count(self, kind: str) -> None:
        self.counts[kind] = self.counts.get(kind, 0) + 1

    def begin(self) -> None:
        """A session's beginning on a brain loaded and reset: the life retunes the settings
        it changes in a brain it takes, the mind sets the recall memory's consolidation where
        the brain's own is another, reads what it reads of the brain once, holds nothing, and
        empties the map. What was read is told with the next moment."""
        port, script = self.port, self.script
        port.ask("retune", **script.taken(self.sessions))
        self._count("retunes of a brain taken")
        self.sessions += 1
        status = port.ask("status")
        held = status.get("recall.consolidation")
        if (script.consolidation is not None and held is not None
                and _one(held) != script.consolidation):
            port.ask("retune", recall_consolidation=script.consolidation)
            self._count("retunes of the recall memory's consolidation")
            status = port.ask("status")
        self.cool, self.heated = _one(status["temperature"]), 1.0
        self.pending = bool(np.asarray(status["pending"]).reshape(-1)[0])
        self.records = bool(np.asarray(status["records"]).reshape(-1)[0])
        self.heard: list[Any] | None = None  # an utterance on the ear, its age, heat and rouse
        self.saying: np.ndarray | None = None  # its own utterance on the voice
        self.uttering = self.quiet = 0  # moments left of its utterance, and of the silence
        self.wish: str | None = None
        self.told = {f"begin.{name}": value for name, value in status.items()}
        self.told.update({f"layout.{name}": value for name, value in port.ask("layout").items()})
        port.ask("map.reset")

    def calm(self) -> None:
        """The choice back at the brain's own temperature (before the brain is saved)."""
        if self.heated != 1.0:
            self.port.ask("retune", temperature=self.cool)
            self.heated = 1.0
            self._count("retunes at a session's end")

    def _ear(self) -> np.ndarray:
        """What the ear holds: an utterance at full strength for the hold's moments, then its
        echo, which falls in equal steps to zero; zeros with nothing heard."""
        script = self.script
        if self.heard is None:
            return np.zeros((1, script.widths["ear"]))
        code, age = self.heard[0], int(self.heard[1])
        over = age - script.ear_hold + 1
        return code if over <= 0 else code * (1.0 - over / (script.ear_echo + 1.0))

    def _eyes(self, things: dict[str, Any], held: list[int], focus: dict[str, Any]
              ) -> dict[str, np.ndarray]:
        """The eyes by field: the look of the map's thing nearest the focus and within
        ``NEAR`` of it, read from the map's values (each group's unit of most activity, at its
        cell's centre); zeros with no focus or no thing there."""
        script = self.script
        if bool(np.asarray(focus["focused"]).reshape(-1)[0]) and held:
            to = things["things.place"][held] - np.asarray(focus["focus.place"])[:2]
            far = np.hypot(to[:, 0], to[:, 1])
            nearest = int(np.argmin(far))
            if far[nearest] <= NEAR:
                self._count("moments with a thing in the eyes")
                units = np.asarray(things["things.values"][held[nearest]])
                readings = np.where(units >= 0, (units + 0.5) / script.per, 0.0)
                return {name: row.reshape(1, -1)
                        for name, row in script.values(readings).items()}
        return {name: np.zeros((1, script.per)) for name in script.readings}

    def _heat(self) -> None:
        """A word on the ear excites: while the utterance or the louder half of its echo is on
        the ear, the arousal is held at the utterance's rouse or more and the choice is drawn at
        its heat times the brain's own temperature."""
        script, port = self.script, self.port
        on = (self.heard is not None
              and self.heard[1] < script.ear_hold + script.ear_echo // 2)
        if on and self.heard[3] > 0.0:
            status = port.ask("status")
            if "arousal.level" in status:
                port.ask("arousal.set", max(_one(status["arousal.level"]), self.heard[3]))
                self._count("arousal levels set")
        heat = self.heard[2] if on else 1.0
        if heat != self.heated:
            port.ask("retune", temperature=self.cool * heat)
            self._count("retunes to a hotter choice" if heat > 1.0 else "retunes back")
            self.heated = heat

    def _utter(self, observation: dict[str, Any], out: dict[str, Any], when: str) -> None:
        """An utterance begins: what the bound records say at a moment like this one and where
        the sound came from. The voice carries the sound where it has any, else the pet's own
        call."""
        port, script = self.port, self.script
        self.wish = None
        try:
            sound = np.array(port.ask("say", observation)["said"], dtype=np.float64)
        except port.refusal:
            out["said.refused"] = np.bool_(True)
            return
        out["said"] = sound
        out.update(port.ask("bound.said_from"))
        self._count(f"says {when} the moment is lived")
        self._count("said sounds on the voice" if sound.any() else "own calls on the voice")
        self.saying = sound.reshape(1, -1) if sound.any() else script.call
        self.uttering = script.voice_hold

    def moment(self, event: dict[str, Any], directory: str = "") -> dict[str, Any]:
        port, script = self.port, self.script
        if event["session"]:
            self.calm()
            port.session(directory, event)
            self.begin()
            self._count("sessions ended and begun")
        elif event["room"]:  # another room: the map is emptied, what was heard is gone
            port.ask("map.reset")
            self.heard = None
            self._count("rooms changed")
        out, self.told = self.told, {}
        if event["tune"]:
            try:
                port.ask("retune", **event["tune"])
                self._count("retunes of two settings in mid-life")
            except port.refusal:
                out["tune.refused"] = np.bool_(True)
                self._count("retunes refused")
        if event["hears"] is not None:
            word, heat, rouse = event["hears"]
            self._count("utterances heard" if self.heard is None
                        else "utterances heard over another")
            self.heard = [script.ear_gain * script.words[word], 0, float(heat), float(rouse)]
        if event["wish"] is not None:
            self.wish = event["wish"]
        # the eye's reports reach the map; the map's things, the gains at their places, the
        # focus and the map's surprise are read
        port.map_moment(event)
        things = port.ask("map.things")
        out.update(things)
        bounds = things["things.cell_bounds"]
        held = [k for k in range(len(things["things.kind"]))
                if not np.isnan(things["things.place"][k]).any() and bounds[k + 1] > bounds[k]]
        if held:
            out["gains"] = port.ask("orienting.gains", things["things.place"][held])["gains"]
        focus = port.ask("focus")
        out.update({f"before.{name}": value for name, value in focus.items()})
        out.update({f"before.map.surprise.{name}": value
                    for name, value in port.ask("map.surprise").items()})
        observation = dict(event["senses"])
        observation["eyes"] = self._eyes(things, held, focus)
        observation["ear"] = self._ear()
        if self.heard is not None:
            self._count("moments with an utterance at full strength"
                        if self.heard[1] < script.ear_hold else "moments with its echo")
        if self.saying is not None:
            observation["voice"] = self.saying
        self._heat()
        out.update({f"status.{name}": value for name, value in port.ask("status").items()})
        free = not self.uttering and not self.quiet
        if self.wish == "before" and self.records and free:
            self._utter(observation, out, "before")
            if self.saying is not None:
                observation["voice"] = self.saying
        if "voice" in observation:
            self._count("moments with its own voice")
        if event.get("shown") is not None:  # a lesson on the moment's observations
            try:
                kept = {} if event.get("record_demo", True) else {"record_demo": False}
                out.update({f"lesson.{name}": value for name, value in
                            port.ask("lesson", observation, event["shown"], **kept).items()})
                self._count("lessons")
            except port.refusal:
                out["lesson.refused"] = np.bool_(True)
                self._count("lessons refused")
        if event["rest"]:
            self._count("rests")
        if not self.pending:
            self._count("moments with no pay pending")
        elif event["pay"] == 2.0:
            self._count("treats of exactly 2")
        elif 0.7 <= event["pay"] <= 1.2:
            self._count("pays near 1")
        # the brain lives the moment: the pay of the act before where one awaits it, a rest
        answer = None
        try:
            given = port.ask("live", observation,
                             reward=[event["pay"]] if self.pending else None, rest=event["rest"])
            answer = out["action"] = np.array(given["action"], dtype=np.int64).reshape(-1)
            self.pending = True
        except port.refusal:
            out["live.refused"] = np.bool_(True)
        # its own voice: an utterance of the hold's moments, then the gap's moments of silence
        if self.uttering > 0:
            self.uttering -= 1
            if self.uttering == 0:
                self.saying, self.quiet = None, script.voice_gap
        elif self.quiet > 0:
            self.quiet -= 1
        elif self.records and (self.wish == "after" or (
                answer is not None and int(answer[script.voice_slot]) == script.speak)):
            self._utter(observation, out, "after")
        if self.heard is not None:
            self.heard[1] += 1
            if self.heard[1] >= script.ear_hold + script.ear_echo:
                self.heard = None
        out.update(port.ask("focus"))
        out.update({f"map.surprise.{name}": value
                    for name, value in port.ask("map.surprise").items()})
        out["surprise"] = port.ask("surprise.moment")["moment"]
        return out


def school_python(brain: Any, classroom: dict[str, Any], seed: int = 7, lessons: int = 3,
                  rows: int = 32, eta: float = 0.001) -> None:
    """A brain as the school leaves it: retuned as its classroom retunes it (``classroom``,
    then the lesson's step ``eta`` and a tenth of it for the biases), taught ``lessons``
    lessons of ``rows`` seeded whole rows (each slot's label or open), and reset."""
    import dataclasses

    brain.retune(**classroom)
    brain.retune(learning=dataclasses.replace(brain.learner.config, eta=eta, eta_bias=eta / 10.0))
    slots = [int(w) for w in brain.learner.slot_sizes]
    for k in range(lessons):
        rng = np.random.default_rng([int(seed), 9, k])
        given = rng.random((rows, brain.inputs)) * (rng.random((rows, brain.inputs)) < 0.3)
        labels = np.stack([rng.integers(0, w, rows) for w in slots], axis=1).astype(np.int64)
        labels[rng.random(labels.shape) < 0.25] = OPEN
        labels[(labels == OPEN).all(axis=1), 0] = 0
        brain.lesson(given, labels, record_demo=False)
    brain.reset()


def unsaved(before: dict[str, Any], after: dict[str, Any]
            ) -> tuple[list[str], dict[str, Any]]:
    """What the library's save and load leave out of a brain's state as its module names it
    (``before`` the save, ``after`` the load): the names a loaded brain holds nothing under,
    and the entries it starts afresh, each as the loaded brain holds it (a count at zero, a
    stream's rows gone, a flag down). An entry the file gives back changed and other than
    empty or zero is no such start, and the check ends there."""
    gone = sorted(set(before) - set(after))
    fresh: dict[str, Any] = {}
    for name, value in after.items():
        y = np.asarray(value)
        if name in before:
            x = np.asarray(before[name])
            if x.shape == y.shape and x.dtype == y.dtype and x.tobytes() == y.tobytes():
                continue
        if y.size and np.any(y != 0):
            raise AssertionError(f"the library's saved brain gives {name} back changed")
        fresh[name] = y
    return gone, fresh


def reloaded(brain: Any, directory: str) -> tuple[Any, str]:
    """The brain saved by the library (``Brain.save``) and loaded (``Brain.load``): the loaded
    brain and the file."""
    path = str(brain.save(os.path.join(directory, "pet.npz")))
    return type(brain).load(path), path


def begin_python(brain: Any, directory: str) -> tuple[Any, str]:
    """The beginning of a session on the library's side: the brain saved, loaded and reset.
    Gives the loaded brain and the file."""
    born, path = reloaded(brain, directory)
    born.reset()
    return born, path


# -- the reference brain kept between runs of the check

def _proxy(held: dict[str, Any]) -> Any:
    from types import MappingProxyType

    return MappingProxyType(held)


def keep_python(brain: Any, action: Any, path: str, beside: Any = None) -> None:
    """The library's brain as it stands and the action it issued last, written whole (pickle),
    so a long life is checked in several runs: the next run reads them back and lives on. The
    brain's state as its module names it is written with them: a pickled brain leaves out what
    a settled state keeps of the kernels (its published record). ``beside`` is what the life
    holds outside the brain (the pet's life: what each side's mind holds)."""
    import copyreg
    import pickle
    from types import MappingProxyType

    from cadence_core.parts.brain import state_of

    copyreg.pickle(MappingProxyType, lambda held: (_proxy, (dict(held),)))
    with open(path, "wb") as out:
        pickle.dump((brain, action, dict(state_of(brain)), beside), out,
                    protocol=pickle.HIGHEST_PROTOCOL)


def kept_whole(path: str) -> tuple[Any, Any, Any]:
    """The brain, the last action and what the life held beside them, as ``keep_python``
    wrote them, the brain with the state it was kept in (a brain kept without its state stands
    as the pickle holds it)."""
    import pickle

    from cadence_core.parts.brain import restore

    with open(path, "rb") as held:
        kept = pickle.load(held)
    brain, action = kept[0], kept[1]
    if len(kept) > 2:
        restore(brain, kept[2])
    return brain, action, kept[3] if len(kept) > 3 else None


def kept_python(path: str) -> tuple[Any, Any]:
    """The brain and the last action ``keep_python`` wrote (``kept_whole``)."""
    brain, action, _ = kept_whole(path)
    return brain, action
