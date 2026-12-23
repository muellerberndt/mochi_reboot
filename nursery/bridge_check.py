"""The bridge's adapter, proved on the room itself.

    python nursery/bridge.py --check        (the same: python nursery/bridge_check.py)

It needs the native library of the room: `cargo build --release` in `world/` (the environment
variable MOCHI_WORLD_LIB names another file). The library has the C ABI of the page's
WebAssembly module, and every room here is read as the room's worker of the page reads it:
`world_sense`, then the four buffers.

Each line of the table holds what the flat room gives (or what must hold) beside what the room
gives through the adapter of `bridge.py`:

  layout    the bridge's table of the buffers against the module's own `world_layout`
  frame     a thing ahead, to the left and to the right; the ray and the touch sector toward
            a wall; a left turn; the head's turn and the cells in view; and at poses drawn at
            random the whole of rays, touch, body, lit and a thing seen against `flat.py` with
            its body at the mirrored pose
  readings  the two readings the adapter gives as the flat room does, and the codes of the
            needs and the timers
  room      events by name, pay by part, kinds by number
  paw       a hop at a thing within reach in both rooms at mirrored poses: a ball in front leaves
            along the heading at the same speed, a ball beside, beyond reach or before a lying
            body stays, a radio switches on and off, a bell rings, a mouse runs along the
            heading, a lever drops food and a lamp switches
  mind     the reference mind with a small brain, a few moments over the room through the
            bridge's own `moment`: where it believes a ball is, and the pose it reads; the hand
            held up, moved slowly, moved fast beside the body and away from it, and moved
            fast at it (company, no fright, a fright); the hand picking Mochi up at a low
            trust and at a high one (a fright, none), and setting it down; a word that names
            the ball the hand showed a little before it, and one that comes too late; and the
            mother leading the body to food on either side, with her answers given to the room
            as the page gives them
"""
from __future__ import annotations

import ctypes
import json
import os
import pathlib
import sys
import types

import numpy as np

import bridge
from contract import (ANSWER, BODY, CELLS, FLOOR, KIND, KINDS, NEEDS, READINGS, SLOT, SPEC, TASTED,
                      born, needs_sense, since_sense, wrap)
from flat import FOV, Flat
from mind import Mind

# seed 7 by the spec's draw: its `bold`, its `sunny` and its last taste
PINNED_DRAW = (1.1218918795065198, 0.03353306676179635, 0.8647668300165491)

HERE = pathlib.Path(__file__).resolve().parent
R, TOP = float(BODY["radius"]), float(BODY["top_speed"])
MIDDLE = (FLOOR[0] / 2.0, FLOOR[1] / 2.0)
STEP = 1.0 / float(SPEC["clock"]["physics_hz"])

_f32, _u32, _size, _ptr = ctypes.c_float, ctypes.c_uint32, ctypes.c_size_t, ctypes.c_void_p
_floats, _bytes = ctypes.POINTER(ctypes.c_float), ctypes.POINTER(ctypes.c_uint8)
SIGNATURES = {
    "world_buffer_len": (_size, [_ptr]),
    "world_release": (None, [_ptr]),
    "world_layout": (_ptr, []),
    "world_new": (_ptr, [_u32]),
    "world_drop": (None, [_ptr]),
    "world_message": (_ptr, [_ptr, ctypes.c_char_p, _size]),
    "world_act": (None, [_ptr, _u32, _u32, _u32, _u32, _u32, _u32]),
    "world_set_head": (None, [_ptr, _f32]),
    "world_curiosity": (None, [_ptr, _f32]),
    "world_set_needs": (None, [_ptr, _f32, _f32, _f32, _f32, _f32]),
    "world_place": (None, [_ptr, _f32, _f32, _f32]),
    "world_step": (None, [_ptr]),
    "world_sense": (None, [_ptr]),
    "world_senses": (_size, [_ptr, _floats, _size]),
    "world_seen": (_size, [_ptr, _floats, _size]),
    "world_lit": (_size, [_ptr, _bytes, _size]),
    "world_events": (_size, [_ptr, _floats, _size]),
    "world_scene": (_ptr, [_ptr]),
}


def library() -> ctypes.CDLL:
    name = {"darwin": "libmochi_world.dylib", "win32": "mochi_world.dll"}.get(
        sys.platform, "libmochi_world.so")
    path = pathlib.Path(os.environ.get("MOCHI_WORLD_LIB")
                        or HERE.parent / "world" / "target" / "release" / name)
    if not path.exists():
        raise SystemExit(f"no native library of the room at {path}: run `cargo build --release` "
                         "in world/")
    lib = ctypes.CDLL(str(path))
    for function, (result, arguments) in SIGNATURES.items():
        getattr(lib, function).restype = result
        getattr(lib, function).argtypes = arguments
    return lib


def text(lib: ctypes.CDLL, ptr) -> str:
    """A text buffer the library gave, read and released."""
    try:
        return ctypes.string_at(ptr, lib.world_buffer_len(ptr)).decode("utf-8")
    finally:
        lib.world_release(ptr)


class Native:
    """An empty room of the native library, read as the page's worker reads its room."""

    def __init__(self, lib: ctypes.CDLL, layout: dict, at=MIDDLE, heading: float = 0.0) -> None:
        self.lib, self.w = lib, lib.world_new(1)
        self.per = int(layout["seen"]["floats_per_thing"])
        self.senses = (ctypes.c_float * int(layout["senses"]["floats"]))()
        self.seen = (ctypes.c_float * (int(layout["seen"]["most"]) * self.per))()
        self.lit = (ctypes.c_uint8 * int(layout["lit"]["bytes"]))()
        self.events = (ctypes.c_float * (64 * 3))()
        lib.world_place(self.w, at[0], at[1], heading)

    def __del__(self) -> None:
        self.lib.world_drop(self.w)

    def message(self, **message) -> dict:
        data = json.dumps(message).encode("utf-8")
        return json.loads(text(self.lib, self.lib.world_message(self.w, data, len(data))))

    def ball(self, distance: float, bearing: float, at=MIDDLE, heading: float = 0.0) -> list:
        """A ball at a distance and a bearing (to the left) from a pose; gives its place."""
        way = heading + bearing     # the room's own frame: a heading h points along (sin h, cos h)
        place = [at[0] + distance * np.sin(way), at[1] + distance * np.cos(way)]
        self.message(add={"kind": "ball", "pos": [place[0], 0.0, place[1]]})
        return place

    def act(self, drive=1, turn=1, hop=0, mouth=1, voice=0, lie=0) -> None:
        self.lib.world_act(self.w, drive, turn, hop, mouth, voice, lie)

    def things(self) -> dict:
        """The things of the scene by id: their place [x, y, z] and state."""
        scene = json.loads(text(self.lib, self.lib.world_scene(self.w)))
        return {thing["id"]: thing for thing in scene["things"]}

    def steps(self, count: int = 1) -> None:
        for _ in range(count):
            self.lib.world_step(self.w)

    def take(self, answer: dict) -> None:
        """The bridge's answer to a moment, given to the room as the page's worker gives it."""
        self.act(*answer["answers"])
        if np.isfinite(answer["head"]):
            self.lib.world_set_head(self.w, answer["head"])
        if answer["curiosity"] > 0.0:
            self.lib.world_curiosity(self.w, answer["curiosity"])

    def moment(self) -> dict:
        """The four buffers of this instant, as the worker posts them to the bridge."""
        lib, w = self.lib, self.w
        lib.world_sense(w)
        floats = lib.world_senses(w, self.senses, len(self.senses))
        things = lib.world_seen(w, self.seen, len(self.seen))
        lit = lib.world_lit(w, self.lit, len(self.lit))
        count = lib.world_events(w, self.events, len(self.events))
        return {"senses": list(self.senses[:floats]), "things": things,
                "seen": list(self.seen[:things * self.per]), "lit": list(self.lit[:lit]),
                "count": count, "events": list(self.events[:count * 3])}


def read(native: Native, room: bridge.PageRoom):
    """One moment of a native room through the adapter: the flat room's `Sensed`, and the raw
    sense values beside it."""
    m = native.moment()
    return (room.sensed(m["senses"], m["seen"], m["lit"], m["events"], m["things"], m["count"]),
            np.array(m["senses"]))


def twin(at, heading: float, head: float = 0.0) -> Flat:
    """The flat room with its body at the mirror of a pose of the room of the page."""
    flat = Flat(0)
    flat.at = np.array([FLOOR[0] - at[0], at[1]])
    flat.heading, flat.head = wrap(heading + np.pi / 2.0), head
    return flat


def flat_ball(flat: Flat, place) -> None:
    flat.add("ball", [FLOOR[0] - place[0], place[1]])


def own_bearing(sensed, thing: dict) -> float:
    """A thing's bearing as the mind works it out (`Mind._read_map`): from the place of the
    thing and the pose the body sense holds, both in the mind's frame."""
    at, heading = Mind._pose(None, sensed.body)
    to = thing["place"] - at
    return wrap(np.arctan2(to[1], to[0]) - heading)


class Table:
    def __init__(self) -> None:
        self.rows: list[tuple] = []

    def part(self, name: str, flat: str = "the flat room", room: str = "the room, through the adapter"
             ) -> None:
        self.rows.append((name, flat, room))

    def row(self, what: str, flat, room, ok) -> None:
        self.rows.append((what, str(flat), str(room), bool(ok)))

    def show(self) -> int:
        lines = [r for r in self.rows if len(r) == 4]
        wide = [max(len(r[k]) for r in self.rows) for k in range(3)]
        for r in self.rows:
            if len(r) == 3:
                print(f"\n{r[0].upper():<{wide[0]}}  {r[1]:<{wide[1]}}  {r[2]}")
            else:
                print(f"{r[0]:<{wide[0]}}  {r[1]:<{wide[1]}}  {r[2]:<{wide[2]}}  "
                      f"{'ok' if r[3] else 'FAILS'}")
        failed = [r[0] for r in lines if not r[3]]
        print(f"\n{len(lines) - len(failed)} of {len(lines)} lines hold"
              + ("" if not failed else ": " + "; ".join(failed) + " FAILS"))
        return len(failed)


def num(value: float, places: int = 3) -> str:
    return f"{value:+.{places}f}"


def fields(values) -> str:
    return " ".join(f"{v:.3f}" for v in values)


# -- layout

def layout_part(t: Table, layout: dict) -> None:
    t.part("layout", "the bridge", "the room module")
    s, seen, lit, events = layout["senses"], layout["seen"], layout["lit"], layout["events"]
    mine = [(name, part.start, part.stop - part.start) for name, part in bridge.FIELDS.items()]
    theirs = [(f["name"], f["at"], f["width"]) for f in s["fields"]]
    t.row("the sense values and their fields", f"{bridge.SENSE_FLOATS} in {len(mine)} fields",
          f"{s['floats']} in {len(theirs)} fields",
          mine == theirs and bridge.SENSE_FLOATS == s["floats"])
    t.row("pay by part", " ".join(bridge.PAY), " ".join(s["pay"]), list(bridge.PAY) == s["pay"])
    t.row("needs in order", " ".join(NEEDS), " ".join(s["needs"]), NEEDS == s["needs"])
    frame = {bridge.HEADING_SIN: "heading_sin", bridge.HEADING_COS: "heading_cos",
             bridge.BODY_X: "x", 1: "left", 2: "turn"}
    t.row("body: the channels of the frame", ", ".join(f"{k} {v}" for k, v in frame.items()),
          ", ".join(f"{k} {s['body'][k]}" for k in frame),
          all(s["body"][k] == v for k, v in frame.items()))
    row = ["id", "kind", "x", "z", *READINGS, "distance", "bearing"]
    t.row("a thing seen", f"{bridge.SEEN_FLOATS} values, the place at 2 and 3",
          f"{seen['floats_per_thing']} values, x at {seen['fields'].index('x')}, "
          f"z at {seen['fields'].index('z')}",
          bridge.SEEN_FLOATS == seen["floats_per_thing"] and row == seen["fields"])
    t.row("lit", f"{bridge.LIT_BYTES} bytes, {CELLS[0]} x {CELLS[1]} cells",
          f"{lit['bytes']} bytes, {lit['cells'][0]} x {lit['cells'][1]} cells",
          bridge.LIT_BYTES == lit["bytes"] and list(CELLS) == lit["cells"])
    t.row("events by number", f"{len(bridge.EVENTS)} names, {bridge.EVENT_FLOATS} values each",
          f"{len(events['names'])} names, {events['floats_per_event']} values each",
          list(bridge.EVENTS) == events["names"]
          and bridge.EVENT_FLOATS == events["floats_per_event"])
    names = [kind["name"] for kind in layout["kinds"]]
    t.row("kinds by number", f"{len(KINDS)} of the contract", f"{len(names)} of the module",
          KINDS == names)


# -- frame

def frame_part(t: Table, lib, layout) -> None:
    t.part("frame")
    room = bridge.PageRoom()
    watched = centres()
    room.watch(watched)

    def new(at=MIDDLE, heading: float = 0.0, steps: int = 0) -> Native:
        native = Native(lib, layout, at, heading)
        native.steps(steps)             # the room's rays find the walls from its first step on
        return native

    def pose(sensed):
        return Mind._pose(None, sensed.body)

    # a thing ahead, to the left, to the right: the room's number, and the mind's own
    for name, bearing in (("straight ahead", 0.0), ("45 degrees left", np.pi / 4.0),
                          ("45 degrees right", -np.pi / 4.0)):
        native = new()
        place = native.ball(0.9, bearing)
        sensed, _ = read(native, room)
        flat = twin(MIDDLE, 0.0)
        flat_ball(flat, place)
        want = flat._seen()[0]["bearing"]
        got = sensed.seen[0]["bearing"] if sensed.seen else np.nan
        own = own_bearing(sensed, sensed.seen[0]) if sensed.seen else np.nan
        t.row(f"a ball {name}: its bearing", num(want),
              f"{num(got)} told, {num(own)} by the mind's rule",
              abs(got - want) < 1e-4 and abs(own - want) < 1e-4 and abs(want - bearing) < 1e-4)

    # the ray toward a wall
    for name, at, ray in (("ahead", (MIDDLE[0], FLOOR[1] - 0.5), 0),
                          ("to the left", (FLOOR[0] - 0.5, MIDDLE[1]), 4),
                          ("to the right", (0.5, MIDDLE[1]), 12)):
        sensed, _ = read(new(at, steps=1), room)
        want = twin(at, 0.0)._rays()
        t.row(f"a wall 0.5 m {name}: the nearest ray",
              f"ray {int(np.argmax(want))} at {want.max():.3f}",
              f"ray {int(np.argmax(sensed.rays))} at {sensed.rays.max():.3f}",
              int(np.argmax(want)) == ray == int(np.argmax(sensed.rays))
              and np.abs(sensed.rays - want).max() < 1e-4)

    # the touch sector toward a wall: the body stands against it
    for name, at, sector in (("ahead", (MIDDLE[0], FLOOR[1] - R), 0),
                             ("to the left", (FLOOR[0] - R, MIDDLE[1]), 2),
                             ("to the right", (R, MIDDLE[1]), 6)):
        native = new(at)
        native.act(drive=2 if sector == 0 else 1)
        native.steps(6)
        sensed, _ = read(native, room)
        want = twin(at, 0.0)._touch()[:8]
        t.row(f"a wall touched {name}: the 8 sectors", " ".join(f"{v:.0f}" for v in want),
              " ".join(f"{v:.0f}" for v in sensed.touch[:8]),
              list(np.flatnonzero(want)) == [sector] == list(np.flatnonzero(sensed.touch[:8])))

    # a left turn while it drives: the heading, the turn rate, the speed to the left
    native, flat = new(), twin(MIDDLE, 0.0)
    before, raw_before = read(native, room)
    native.act(drive=2, turn=2)
    flat.act([2, 2, 0, 1, 0, 0])
    native.steps(11)
    earlier, _ = read(native, room)
    native.steps(1)
    after, raw = read(native, room)
    for _ in range(12):
        flat._step()
    turned = wrap(pose(after)[1] - pose(before)[1])
    own = bridge.FIELDS["heading"]
    in_room = wrap(float(raw[own][0] - raw_before[own][0]))
    t.row("0.2 s of a left turn: the heading the mind reads",
          f"{num(wrap(flat.heading - np.pi / 2.0))} (it grows)",
          f"{num(turned)} (the room's own: {num(in_room)})",
          turned > 0.1 and flat.heading > np.pi / 2.0 and abs(turned - in_room) < 1e-4)
    t.row("the same: the turn rate (0.5 is none)", f"{flat._body()[2]:.3f}", f"{after.body[2]:.3f}",
          after.body[2] > 0.9 and flat._body()[2] > 0.9 and after.body[14] == 1.0)
    # the body's speed from two places a step apart, split along and across the heading read
    # after the step: across is counted toward growing heading, which is the left
    speed = (pose(after)[0] - pose(earlier)[0]) / STEP
    heading = pose(after)[1]
    ahead = 0.5 + 0.5 * float(speed @ np.array([np.cos(heading), np.sin(heading)])) / TOP
    left = 0.5 + 0.5 * float(speed @ np.array([-np.sin(heading), np.cos(heading)])) / TOP
    t.row("the same: speed ahead, speed to the left", f"{ahead:.3f}, {left:.3f} (from two places)",
          f"{after.body[0]:.3f}, {after.body[1]:.3f} (the nose leads)",
          abs(ahead - after.body[0]) < 2e-3 and abs(left - after.body[1]) < 2e-3
          and after.body[1] < 0.49)

    # the head's turn: what comes into view, and the cells in view
    native, flat = new(), twin(MIDDLE, 0.0)
    balls = {}
    for name, bearing in (("left", np.radians(100.0)), ("right", -np.radians(100.0))):
        place = native.ball(0.8, bearing)
        flat_ball(flat, place)
        balls[name] = (np.array([FLOOR[0] - place[0], place[1]]), flat.next - 1)

    def in_view(sensed) -> tuple[list, list]:
        return (sorted(name for name, (_, ident) in balls.items()
                       if any(s["id"] == ident for s in flat._seen())),
                sorted(name for name, (place, _) in balls.items()
                       if any(np.linalg.norm(s["place"] - place) < 1e-3 for s in sensed.seen)))

    sensed, _ = read(native, room)
    by_flat, by_room = in_view(sensed)
    t.row("balls 100 degrees left and right: seen", " ".join(by_flat) or "none",
          " ".join(by_room) or "none", by_flat == by_room == [])
    native.lib.world_set_head(native.w, 0.9)
    native.steps(24)
    sensed, _ = read(native, room)
    flat.head = sensed.head
    by_flat, by_room = in_view(sensed)
    t.row("the same, the head 0.9 to the left: seen", " ".join(by_flat) or "none",
          " ".join(by_room) or "none",
          by_flat == by_room == ["left"] and abs(sensed.head - 0.9) < 1e-3)
    native, flat = new(), twin(MIDDLE, 0.0)
    native.lib.world_set_head(native.w, 0.9)
    native.steps(24)
    sensed, _ = read(native, room)
    flat.head = sensed.head
    at, heading = pose(sensed)
    lit = flat.visible(watched)
    to = watched - at
    bearings = (np.arctan2(to[:, 1], to[:, 0]) - heading + np.pi) % (2.0 * np.pi) - np.pi

    def span(flags) -> str:
        return f"{flags.sum()} cells, bearings {bearings[flags].min():+.2f} to {bearings[flags].max():+.2f}"

    t.row("the head 0.9 to the left: the cells in view", span(lit), span(sensed.lit),
          int((lit != sensed.lit).sum()) == 0
          and np.abs(bearings[sensed.lit] - sensed.head).max() <= FOV / 2.0 + 1e-3)

    # poses drawn at random: the whole of the senses against the flat room at the mirrored pose
    rng = np.random.default_rng(1)
    worst = {"rays": 0.0, "touch": 0.0, "body": 0.0}
    cells = differ = 0
    for _ in range(200):
        at = (rng.uniform(R + 0.05, FLOOR[0] - R - 0.05), rng.uniform(R + 0.05, FLOOR[1] - R - 0.05))
        heading = rng.uniform(-np.pi, np.pi)
        sensed, _ = read(new(at, heading, steps=1), room)
        flat = twin(at, heading)
        for name, want in (("rays", flat._rays()), ("touch", flat._touch()), ("body", flat._body())):
            worst[name] = max(worst[name], float(np.abs(getattr(sensed, name) - want).max()))
        differ += int((flat.visible(watched) != sensed.lit).sum())
        cells += len(watched)
    t.row("200 poses at random: rays, touch, body", "the largest difference",
          ", ".join(f"{worst[name]:.1e}" for name in worst), max(worst.values()) < 1e-4)
    t.row("the same: the cells in view", f"{cells} flags", f"{differ} differ", differ <= cells // 1000)
    worst, agree, drawn = 0.0, 0, 0
    while drawn < 100:
        at = (rng.uniform(1.0, FLOOR[0] - 1.0), rng.uniform(1.0, FLOOR[1] - 1.0))
        heading, bearing = rng.uniform(-np.pi, np.pi), rng.uniform(-np.pi, np.pi)
        if abs(abs(bearing) - FOV / 2.0) < 0.02:
            continue                    # a ball on the rim of the field of view decides nothing
        drawn += 1
        native = new(at, heading)
        place = native.ball(rng.uniform(0.3, 0.9), bearing, at, heading)
        sensed, _ = read(native, room)
        flat = twin(at, heading)
        flat_ball(flat, place)
        want = flat._seen()
        agree += len(want) == len(sensed.seen) == int(abs(bearing) < FOV / 2.0)
        if want and sensed.seen:
            got, own = sensed.seen[0], own_bearing(sensed, sensed.seen[0])
            worst = max(worst, float(np.abs(got["place"] - want[0]["place"]).max()),
                        abs(got["distance"] - want[0]["distance"]),
                        abs(wrap(got["bearing"] - want[0]["bearing"])),
                        abs(wrap(own - want[0]["bearing"])), float(got["kind"] != want[0]["kind"]))
    t.row("100 balls at random: in view or not", "100 answers", f"{agree} the same", agree == 100)
    t.row("the same: place, distance, bearing, kind", "the largest difference", f"{worst:.1e}",
          worst < 1e-4)


def centres() -> np.ndarray:
    """The places the mind watches: the cell centres of the map a brain is composed with."""
    from cadence.space.map import Map

    from contract import PLANE
    return Map(PLANE, CELLS).centers


# -- readings

def readings_part(t: Table, lib, layout) -> None:
    t.part("readings")
    room = bridge.PageRoom()
    at = (FLOOR[0] - 0.5, MIDDLE[1])
    native = Native(lib, layout, at)
    native.steps(1)
    sensed, raw = read(native, room)
    want = twin(at, 0.0)._rays()
    t.row("a ray to a wall 0.5 m from the body's middle", f"{want[4]:.3f} (from the surface)",
          f"{sensed.rays[4]:.3f} ({raw[bridge.FIELDS['rays']][4]:.3f} as the room counts)",
          abs(sensed.rays[4] - want[4]) < 1e-4 and abs(want[4] - np.exp(-(0.5 - R))) < 1e-9
          and abs(raw[bridge.FIELDS["rays"]][4] - np.exp(-0.5)) < 1e-4)
    native = Native(lib, layout)
    native.steps(90)
    native.message(treat={})
    native.steps(6)
    sensed, raw = read(native, room)
    seconds = np.array([1000.0 + 96 * STEP] * 5 + [96 * STEP])
    seconds[2] = 6 * STEP
    treat = slice(8, 12)
    t.row("the treat timer 0.1 s after a treat", fields(since_sense(seconds)[treat]),
          f"{fields(sensed.since[treat])} ({fields(raw[bridge.FIELDS['since']][treat])})",
          np.abs(sensed.since - since_sense(seconds)).max() < 1e-4)
    t.row("the needs on their fields", "the largest difference",
          f"{np.abs(sensed.needs - needs_sense(sensed.raw_needs)).max():.1e}",
          np.abs(sensed.needs - needs_sense(sensed.raw_needs)).max() < 1e-5)


# -- room

def room_part(t: Table, lib, layout) -> None:
    t.part("room", "what must hold")
    room = bridge.PageRoom()
    native = Native(lib, layout)
    native.lib.world_set_needs(native.w, 0.8, 0.5, 0.2, 0.2, 0.0)
    names, pay, told = [], {}, {}

    def take(part=None):
        sensed, _ = read(native, room)
        names.extend(e["e"] for e in sensed.events)
        told.update({e["e"]: e["v"] for e in sensed.events})
        if part:
            pay[part] = sensed.pay
        return sensed

    take()
    native.message(treat={})
    take("treat")
    native.message(stroke={})
    stroked = take("stroke")
    native.message(heard={"code": []})
    native.act(voice=1)
    native.steps(1)
    native.act(hop=1)
    native.steps(1)
    native.act()
    native.steps(60)
    take()
    native.message(add={"kind": "food", "pos": [MIDDLE[0], 0.0, MIDDLE[1] + 0.18]})
    native.act(mouth=2)
    native.steps(3)
    take("meal")
    native.act(lie=1)
    native.steps(30)
    lying = take("sleep")
    native.act()
    native.steps(2)
    take()
    want = ["treat", "stroke", "heard", "said", "hopped", "landed", "ate", "slept", "woke"]
    t.row("events by name", " ".join(want), " ".join(n for n in want if n in names),
          all(n in names for n in want))
    spec = SPEC["pay"]
    others = lambda part: sum(abs(v) for k, v in pay[part].items() if k != part)
    stroke = -4.0 * float(SPEC["needs"]["loneliness"]["stroke"])    # at a loneliness of 0.2
    t.row("pay by part: treat, stroke",
          f"{spec['treat']} and {stroke:.1f} (4 times the fall of loneliness), nothing beside",
          f"{pay['treat']['treat']:.1f} and {pay['stroke']['stroke']:.1f}",
          abs(pay["treat"]["treat"] - spec["treat"]) < 1e-6 and others("treat") == 0.0
          and abs(pay["stroke"]["stroke"] - stroke) < 1e-3 and others("stroke") == 0.0
          and stroked.touch[10] == 1.0)
    t.row("pay by part: meal, sleep",
          f"4 times the fall of hunger ({4 * told.get('ate', 0):.3f}), sleep above 0",
          f"{pay['meal']['meal']:.3f}, {pay['sleep']['sleep']:.6f}",
          abs(pay["meal"]["meal"] - 4.0 * told.get("ate", -1.0)) < 1e-5
          and pay["sleep"]["sleep"] > 0.0 and lying.body[5] == 1.0)
    got = {}
    for name in KINDS:
        native = Native(lib, layout)
        if name == "hand":
            native.message(hand={"pos": [MIDDLE[0], 0.2, MIDDLE[1] + 0.8], "down": False})
            ident = layout["ids"]["hand"]
        elif name == "light":
            native.message(light={"at": [MIDDLE[0], MIDDLE[1] + 0.8]})
            ident = layout["ids"]["light"]
        else:
            ident = native.message(add={"kind": name, "pos": [MIDDLE[0], 0.0, MIDDLE[1] + 0.8]})["id"]
        sensed, _ = read(native, room)
        got[name] = next((s["kind"] for s in sensed.seen if s["id"] == ident), None)
    t.row("kinds by number: one of each kind in view", f"{len(KINDS)} of the contract's numbers",
          f"{sum(got[name] == KIND[name] for name in KINDS)} the same",
          all(got[name] == KIND[name] for name in KINDS))


# -- paw

PAW_HEADING = 0.4       # the body's heading in the room for the lines of the paw


def paw_part(t: Table, lib, layout) -> None:
    t.part("paw")
    names = layout["events"]["names"]

    def pair(kind: str, distance: float, bearing: float, lie: int = 0):
        """A thing of `kind` at a distance and a bearing (to the left) from the body in the native
        room and in the flat room at the mirrored pose, after both stood for 12 steps."""
        native = Native(lib, layout, MIDDLE, PAW_HEADING)
        way = PAW_HEADING + bearing
        place = [MIDDLE[0] + distance * np.sin(way), MIDDLE[1] + distance * np.cos(way)]
        ident = native.message(add={"kind": kind, "pos": [place[0], 0.0, place[1]]})["id"]
        flat = twin(MIDDLE, PAW_HEADING)
        mine = flat.add(kind, [FLOOR[0] - place[0], place[1]])
        native.act(lie=lie)
        native.steps(12)
        flat.act([1, 1, 0, 1, 0, lie])
        for _ in range(12):
            flat._step()
        native.moment()
        return native, ident, flat, mine

    def hop(native, ident, flat, mine, steps: int = 40, lie: int = 0):
        """A hop answered for one step in both rooms, then a body at rest for the other steps.
        Gives for the flat room and the room: the events as (name, id, value), and how far the
        thing went and the bearing of its way from the heading, each in its room's own frame."""
        before_room = np.array(native.things()[ident]["pos"])
        before_flat = flat.things[mine].at.copy()
        flat._events = []
        native.act(hop=1, lie=lie)
        native.steps(1)
        native.act(lie=lie)
        native.steps(steps - 1)
        flat.act([1, 1, 1, 1, 0, lie])
        flat._step()
        flat.act([1, 1, 0, 1, 0, lie])
        for _ in range(steps - 1):
            flat._step()
        e = native.moment()["events"]
        told = [(names[int(e[k])], int(e[k + 1]), e[k + 2]) for k in range(0, len(e), 3)]
        own = [(x["e"], x.get("id"), x.get("v")) for x in flat._events]
        d = np.array(native.things()[ident]["pos"]) - before_room
        f = flat.things[mine].at - before_flat
        return ((own, float(np.hypot(f[0], f[1])), wrap(np.arctan2(f[1], f[0]) - flat.heading)),
                (told, float(np.hypot(d[0], d[2])), wrap(np.arctan2(d[0], d[2]) - PAW_HEADING)))

    def said(events, name):
        return [(i, None if v is None else round(float(v), 3)) for e, i, v in events if e == name]

    def way(m) -> str:
        return f"{m[1]:.2f} m at {num(m[2], 2)}"

    by_flat, by_room = hop(*pair("ball", 0.3, 0.5), steps=30)
    t.row("a ball 0.3 m in front, 0.5 left of the heading: 0.5 s after a hop", way(by_flat),
          way(by_room), abs(by_flat[2]) < 0.05 and abs(by_room[2]) < 0.05 and by_flat[1] > 0.5
          and abs(by_flat[1] - by_room[1]) < 0.15)
    for what, kind, distance, bearing, lie in (
            ("a ball 0.3 m at 60 degrees left", "ball", 0.3, np.radians(60.0), 0),
            ("a ball 0.45 m ahead, beyond reach", "ball", 0.45, 0.0, 0),
            ("a ball 0.3 m ahead of a lying body", "ball", 0.3, 0.0, 1),
            ("a box 0.4 m ahead, heavier than the body", "box", 0.4, 0.0, 0)):
        by_flat, by_room = hop(*pair(kind, distance, bearing, lie), steps=30, lie=lie)
        hops = (len(said(by_flat[0], "hopped")), len(said(by_room[0], "hopped")))
        t.row(f"{what}: a hop moves it", f"{by_flat[1]:.3f} m, {hops[0]} hop",
              f"{by_room[1]:.3f} m, {hops[1]} hop",
              by_flat[1] < 0.01 and by_room[1] < 0.01 and hops == ((0, 0) if lie else (1, 1)))
    native, ident, flat, mine = pair("radio", 0.3, 0.0)
    first = hop(native, ident, flat, mine)
    second = hop(native, ident, flat, mine)
    got = [[said(x[k][0], "switched") for x in (first, second)] for k in (0, 1)]
    t.row("a radio 0.3 m ahead: two hops, `switched` on, then off", got[0], got[1],
          got == [[[(mine, 1.0)], [(mine, 0.0)]], [[(ident, 1.0)], [(ident, 0.0)]]])
    by_flat, by_room = hop(*pair("bell", 0.3, 0.0))
    rang = said(by_flat[0], "rang"), said(by_room[0], "rang")
    t.row("a bell 0.3 m ahead: a hop rings it, and it moves", f"{rang[0]}, {way(by_flat)}",
          f"{rang[1]}, {way(by_room)}", len(rang[0]) == len(rang[1]) == 1
          and abs(rang[0][0][1] - rang[1][0][1]) < 1e-3 and by_flat[1] > 0.02 and by_room[1] > 0.02)
    by_flat, by_room = hop(*pair("mouse", 0.3, 0.5), steps=30)
    ran = len(said(by_flat[0], "ran")), len(said(by_room[0], "ran"))
    t.row("a mouse 0.3 m in front, 0.5 left: `ran`, its way 0.5 s after a hop",
          f"{ran[0]} ran, {way(by_flat)}", f"{ran[1]} ran, {way(by_room)}",
          ran == (1, 1) and abs(by_flat[2]) < np.pi / 4.0 and abs(by_room[2]) < np.pi / 4.0
          and by_flat[1] > 0.2 and by_room[1] > 0.2)
    native, ident, flat, mine = pair("lever", 0.3, 0.0)
    food = (len(flat.of_kind("food")), sum(x["kind"] == "food" for x in native.things().values()))
    by_flat, by_room = hop(native, ident, flat, mine)
    food = (len(flat.of_kind("food")) - food[0],
            sum(x["kind"] == "food" for x in native.things().values()) - food[1])
    pressed = said(by_flat[0], "pressed"), said(by_room[0], "pressed")
    t.row("a lever 0.3 m ahead: a hop presses it", f"{pressed[0]}, {food[0]} piece of food",
          f"{pressed[1]}, {food[1]} piece of food",
          len(pressed[0]) == len(pressed[1]) == 1 and food == (1, 1))
    native, ident, flat, mine = pair("lamp", 0.3, 0.0)
    by_flat, by_room = hop(native, ident, flat, mine)
    state = flat.things[mine].on, native.things()[ident]["state"]
    pressed, switched = said(by_flat[0], "pressed"), said(by_room[0], "switched")
    t.row("a lamp 0.3 m ahead: a hop switches it",
          f"on {state[0]}, {pressed} pressed (a bump's name for it here)",
          f"state {state[1]:.0f}, {switched} switched",
          state[0] is True and state[1] == 1.0 and len(pressed) == 1 and switched == [(ident, 1.0)])


# -- mind

def mind_part(t: Table, lib, layout) -> None:
    from compose import compose

    t.part("mind", "the room's own frame", "the bridge's answer")
    held = bridge.Bridge(compose(0, "small"), "free", traits=False)     # the rules as the contract states them
    for side, bearing in (("left", np.radians(40.0)), ("right", -np.radians(40.0))):
        held.init({"seed": 7})
        heading = 0.4
        native = Native(lib, layout, MIDDLE, heading)
        place = native.ball(0.9, bearing, MIDDLE, heading)
        for n in range(4):
            native.steps(6)
            out = held.moment({"n": n, **native.moment()})
        json.dumps(out, allow_nan=False)
        view = out["view"]
        ball = [thing for thing in held.mind.things if thing["kind"] == KIND["ball"]]
        believed = [b for b in view["believed"] if b["kind"] == KIND["ball"]]
        own = ball[0]["bearing"] if ball else np.nan
        there = believed[0]["place"] if believed else [np.nan, np.nan]
        t.row(f"a ball 40 degrees {side}: the mind's bearing", num(bearing),
              num(own), len(ball) == 1 and abs(own - bearing) < 0.15)
        t.row("the same: where the page is told it is", f"{place[0]:.2f}, {place[1]:.2f}",
              f"{there[0]:.2f}, {there[1]:.2f}",
              len(believed) == 1 and np.hypot(there[0] - place[0], there[1] - place[1]) < 0.15)
    t.row("the pose in the mind view", f"{MIDDLE[0]:.3f}, {MIDDLE[1]:.3f}, heading {num(heading)}",
          f"{view['at'][0]:.3f}, {view['at'][1]:.3f}, heading {num(view['heading'])}",
          abs(view["at"][0] - MIDDLE[0]) < 2e-3 and abs(view["at"][1] - MIDDLE[1]) < 2e-3
          and abs(view["heading"] - heading) < 1e-3)
    answers, widths = out["answers"], SPEC["actions"]["widths"]
    t.row("the answer for the body", "six answers in their slots, a bearing, a pay",
          f"{answers}, head {num(out['head'])}, curiosity {out['curiosity']:.3f}",
          len(answers) == 6 and all(0 <= a < w for a, w in zip(answers, widths))
          and np.isfinite(out["head"]) and out["curiosity"] >= 0.0)
    held.hear({"code": list(np.sin(np.arange(208.0)))})
    t.row("an utterance for the ear", "on the mind's ear", "taken" if held.mind.heard else "lost",
          held.mind.heard is not None)

    # the hand, held up and not pressed: the eyes report it at every moment it is in view, and
    # the mind reads its speed from two places a moment apart
    rules = SPEC["mind"]["heart"]
    held.init({"seed": 7})
    native = Native(lib, layout)
    ahead, hover = MIDDLE[1] + 0.5, 0.3

    def hand(x: float, z: float = ahead) -> dict:
        native.message(hand={"pos": [x, hover, z], "down": False})
        native.steps(6)
        return held.moment(native.moment())["view"]

    def seen_hand(view) -> list:
        return [b for b in view["believed"] if b["kind"] == KIND["hand"] and b["seen"]]

    for _ in range(3):
        view = hand(MIDDLE[0])
    there = seen_hand(view)
    place = there[0]["place"] if there else [np.nan, np.nan]
    t.row("the hand held up 0.5 m ahead, not pressed", f"seen at {MIDDLE[0]:.2f}, {ahead:.2f}",
          f"{'seen' if there else 'not seen'} at {place[0]:.2f}, {place[1]:.2f}",
          len(there) == 1 and np.hypot(place[0] - MIDDLE[0], place[1] - ahead) < 0.05)
    before, frights = view["trust"], 0
    for k in range(12):                     # 0.02 m a moment: 0.2 m a second
        view = hand(MIDDLE[0] + 0.02 * (k + 1))
        frights += bool(view["fright"])
    calm = view["trust"]
    t.row("the hand moved at 0.2 m a second, 12 moments", "no fright, and trust grows",
          f"{frights} frights, trust {before:.4f} to {calm:.4f}", frights == 0 and calm > before)
    frights = 0
    for k in range(4):                      # 0.3 m a moment, to and fro beside the body
        view = hand(MIDDLE[0] + (0.15 if k % 2 == 0 else -0.15))
        frights += bool(view["fright"])
    view = hand(MIDDLE[0], ahead + 0.6)     # and away from the body, 0.6 m in a moment
    frights += bool(view["fright"])
    beside = view["trust"]
    t.row("the hand moved 0.3 m a moment beside the body, then left it at 6 m a second",
          "no fright", f"{frights} frights", frights == 0)
    frights, paid = 0, 0.0
    for z in (ahead + 0.3, ahead):          # 0.3 m a moment at the body, to 0.5 m from it
        view = hand(MIDDLE[0], z)
        frights += bool(view["fright"])
        paid += view["pay"].get("fright", 0.0)
    t.row("the hand came at the body 0.3 m a moment, to 0.5 m from it",
          f"a fright (nearing over {rules['fright']['speed']} m a second within "
          f"{rules['fright']['range']} m), pay {rules['fright']['pay']}",
          f"{frights} fright, pay {paid:.1f}, trust {beside:.4f} to {view['trust']:.4f}",
          frights == 1 and abs(paid - rules["fright"]["pay"]) < 1e-9 and view["trust"] < beside)

    # the hand picks Mochi up: a fright while it trusts the hand little, none where it trusts
    # it; let go, the body stands on the floor again
    lift_at, place_at, carry = float(rules["fright"]["lift_trust"]), bridge.FIELDS["place"], 0.46
    for trust in (lift_at - 0.2, lift_at + 0.2):
        held.init({"seed": 7})
        native = Native(lib, layout)
        for _ in range(3):
            native.steps(6)
            held.moment(native.moment())
        held.mind.trust = trust
        frights, paid, names = 0, 0.0, []
        for _ in range(8):
            native.message(lift={"pos": [MIDDLE[0] + 0.5, carry, MIDDLE[1]]})
            native.steps(6)
            m = native.moment()
            view = held.moment(m)["view"]
            frights += bool(view["fright"])
            paid += view["pay"].get("fright", 0.0)
            names += [bridge.EVENTS[int(e)] for e in m["events"][::3]]
        up = [float(v) for v in m["senses"][place_at]]
        native.message(lift={"pos": None})
        native.steps(60)
        m = native.moment()
        view = held.moment(m)["view"]
        down = [float(v) for v in m["senses"][place_at]]
        carried = (abs(up[1] - carry) < 0.03 and abs(up[0] - MIDDLE[0] - 0.5) < 0.03
                   and names.count("lifted") == 1)
        stands = abs(down[1] - float(BODY["radius"])) < 0.01 and abs(down[0] - up[0]) < 0.03
        told = (f"{frights} fright, pay {paid:.1f}, trust {trust:.2f} to {view['trust']:.4f}; "
                f"carried at {up[1]:.2f} m, set down at {down[1]:.2f} m")
        if trust < lift_at:
            t.row(f"the hand picks Mochi up at a trust of {trust:.1f} and sets it down",
                  f"a fright (trust under {lift_at}), pay {rules['fright']['pay']}", told,
                  frights == 1 and abs(paid - rules["fright"]["pay"]) < 1e-9
                  and view["trust"] < trust and carried and stands)
        else:
            t.row(f"the same at a trust of {trust:.1f}", "no fright, the trust as it was", told,
                  frights == 0 and paid == 0.0 and view["trust"] == trust and carried and stands)

    # a sharp sound: a fright with no hand in it, and the body's start
    held.init({"seed": 7})
    native = Native(lib, layout)
    for _ in range(3):
        native.steps(6)
        held.moment(native.moment())
    held.mind.trust = 0.6
    startle = int(rules["fright"]["startle"])
    held.hear({"loud": True})
    frights, paid, stopped = 0, 0.0, 0
    for _ in range(startle + 2):
        native.steps(6)
        view = held.moment(native.moment())["view"]
        frights += bool(view["fright"])
        paid += view["pay"].get("fright", 0.0)
        stopped += (view["answers"][SLOT["drive"]] == ANSWER["drive"]["stay"]
                    and view["answers"][SLOT["mouth"]] == ANSWER["mouth"]["let go"]
                    and view["answers"][SLOT["hop"]] == 0)
    t.row("a sharp sound with no hand in the room, at a trust of 0.6",
          f"a fright, pay {rules['fright']['pay']}, and the body stays and lets go for {startle} moments",
          f"{frights} fright, pay {paid:.1f}, stopped for {stopped} moments, trust 0.60 to {view['trust']:.4f}",
          frights == 1 and abs(paid - rules["fright"]["pay"]) < 1e-9 and stopped >= startle
          and view["trust"] < 0.6)

    # what a Mochi is born with: drawn from its seed, and each trait moves its rule
    one, other = born(7), born(8)
    bounds = SPEC["mind"]["traits"]
    within = all(bounds[name]["low"] <= value <= bounds[name]["high"]
                 for traits in (one, other) for name, values in traits.items()
                 for value in (values if name == "taste" else [values]))
    t.row("the traits of two seeds", "each within its bounds, and no two alike",
          f"bold {one['bold']:.2f} and {other['bold']:.2f}, warm {one['warm']:.2f} and {other['warm']:.2f}",
          within and all(one[name] != other[name] for name in one))
    drawn = (one["bold"], one["sunny"], one["taste"][-1])     # the first draw, the fifth and the last
    t.row("the draw of seed 7 (spec `mind.traits.draw`)", "bold 1.121892, sunny 0.033533, its last taste 0.864767",
          f"bold {drawn[0]:.6f}, sunny {drawn[1]:.6f}, its last taste {drawn[2]:.6f}",
          all(abs(a - b) < 1e-9 for a, b in zip(drawn, PINNED_DRAW)))
    own = bridge.Bridge(held.brain, "free")
    told = own.init({"seed": 7})
    t.row("a mind of the served page, seed 7", "born with the traits of its seed, its trust at 0.3 times `bold`",
          f"trust {own.mind.trust:.4f}", told["traits"] == one
          and abs(own.mind.trust - rules["trust"]["start"] * one["bold"]) < 1e-12)
    for jumpy in (1.4, 1.0):
        held.init({"seed": 7})
        native = Native(lib, layout)
        held.mind.trait["jumpy"] = jumpy
        for _ in range(3):
            view = hand(MIDDLE[0], ahead + 0.18)
        view = hand(MIDDLE[0], ahead)       # 0.18 m in a moment, at the body, to 0.5 m from it
        t.row(f"the hand at 1.8 m a second toward the body, `jumpy` at {jumpy}",
              "a fright" if jumpy > 1.0 else "no fright",
              "a fright" if view["fright"] else "no fright", bool(view["fright"]) == (jumpy > 1.0))
    held.init({"seed": 7})
    native = Native(lib, layout)
    for _ in range(3):
        native.steps(6)
        held.moment(native.moment())
    held.mind.trait.update(jumpy=1.4, touchy=1.5)
    held.mind.trust = 0.6
    held.hear({"loud": True})
    stopped = 0
    for _ in range(14):
        native.steps(6)
        view = held.moment(native.moment())["view"]
        stopped += (view["answers"][SLOT["drive"]] == ANSWER["drive"]["stay"]
                    and view["answers"][SLOT["mouth"]] == ANSWER["mouth"]["let go"])
    least = int(round(1.4 * rules["fright"]["startle"]))
    t.row("a sharp sound, `jumpy` at 1.4 and `touchy` at 1.5, at a trust of 0.6",
          f"stopped for {least} moments or more, trust at {0.6 * (1.0 - 1.5 * rules['trust']['fright']):.3f}",
          f"stopped for {stopped}, trust {view['trust']:.3f}", stopped >= least
          and abs(view["trust"] - 0.6 * (1.0 - 1.5 * rules["trust"]["fright"])) < 1e-9)
    mind = held.mind
    home, cells = mind.home, int(np.prod(CELLS))
    things = [{"kind": KIND["ball"], "cells": [3]}, {"kind": KIND["bell"], "cells": [5]}]
    try:
        mind.home = types.SimpleNamespace(surprise=types.SimpleNamespace(last=np.full((1, cells), 1.5)))
        plain = mind._curiosity(things)
        mind.taste[KIND["ball"]] = 1.8
        liked = mind._curiosity(things)
    finally:
        mind.home = home
        mind.taste[KIND["ball"]] = 1.0
    t.row("the curiosity of a ball and a bell, the taste for balls at 1.8",
          f"{mind.gene['curiosity'] * (0.5 + 0.5 * 1.8):.3f}, and {mind.gene['curiosity']:.3f} at a taste of 1",
          f"{liked:.3f}, and {plain:.3f}", abs(liked - mind.gene["curiosity"] * 1.4) < 1e-9
          and abs(plain - mind.gene["curiosity"]) < 1e-9)

    # a shouted word holds a stop: said calmly afterwards, the sense shows a body at rest
    recall = SPEC["mind"]["recall"]
    held.init({"seed": 7})
    native = Native(lib, layout)
    word = list(np.sin(1.7 * np.arange(208.0)))

    def some(moments: int) -> list:
        told = []
        for _ in range(moments):
            native.steps(6)
            told.append(held.moment(native.moment())["view"]["recall"]["event"])
        return told

    some(3)
    held.mind.trust = 0.6
    held.hear({"code": word, "loud": True})
    told = some(int(recall["pay_window"]) + 10)
    k = held.mind.repertoire.last
    hold = float(held.mind.recall.hold[k])
    held.hear({"code": word})
    shown = held.mind.recall.shown()["acts"]
    resting = [ANSWER["drive"]["stay"], ANSWER["turn"]["none"], 0, ANSWER["mouth"]["hold"],
               ANSWER["voice"]["quiet"], ANSWER["lie"]["up"]]
    t.row("a word shouted, then said calmly 4.6 s later",
          f"a stop bound at a hold of {recall['gain']}; the calm word shows a body at rest",
          f"{told.count('stopped')} stop bound, hold {hold:.2f}, shows {[shown.get(s) for s in range(6)]}",
          told.count("stopped") == 1 and abs(hold - recall["gain"]) < 1e-9
          and [shown.get(s) for s in range(6)] == resting)

    # a name: a word names the thing the hand showed, also where it arrives a little after
    held.init({"seed": 7})
    native = Native(lib, layout)
    place = native.ball(0.5, 0.0)

    def lived(moments: int, hand_at_ball: bool) -> None:
        for _ in range(moments):
            native.message(hand={"pos": [place[0], hover, place[1]], "down": False}
                           if hand_at_ball else None)
            native.steps(6)
            held.moment(native.moment())

    lived(8, True)
    shown = held.mind.pointed is not None and held.mind.pointed[0] == KIND["ball"]
    lived(6, False)
    held.hear({"code": list(np.sin(np.arange(208.0)))})
    soon = float(held.mind.recall.name[held.mind.repertoire.last, KIND["ball"]])
    lived(int(recall["name_before"]) + 4, False)
    held.hear({"code": list(np.cos(0.37 * np.arange(208.0) ** 1.1))})
    late = float(held.mind.recall.name[held.mind.repertoire.last, KIND["ball"]])
    t.row("a word 0.6 s after the hand showed a ball the eyes rested on",
          f"names the ball: its tally at {recall['name_rate']}",
          f"{'shown' if shown else 'not shown'}, tally {soon:.2f}",
          shown and abs(soon - recall["name_rate"]) < 1e-9)
    t.row(f"another word {(int(recall['name_before']) + 4) / 10:.1f} s after it", "names nothing",
          f"tally {late:.2f}", late == 0.0)

    # a spoken take: a key beside the code, which the repertoire compares by the warped likeness
    from spoken_check import A, A_CUT, code_of
    from spoken import key_of
    for keyed_takes in (True, False):
        held.init({"seed": 7})
        for frames in (A, A_CUT):
            message = {"code": list(code_of(frames))}
            if keyed_takes:
                message["key"] = key_of(frames).tolist()
            held.hear(message)
        traces = len(held.mind.repertoire.codes)
        if keyed_takes:
            t.row("a word and the word cut at its start, each with its key", "one trace",
                  f"{traces} trace{'s' if traces != 1 else ''}", traces == 1)
        else:
            t.row("the same two takes with no key", "two traces: their codes lie apart",
                  f"{traces} trace{'s' if traces != 1 else ''}", traces == 2)

    # likes: what a toy brought moves the taste for its kind
    liking, delight = SPEC["mind"]["liking"], float(SPEC["mind"]["quirk"]["delight"])
    held.init({"seed": 7})
    native = Native(lib, layout)
    native.ball(0.5, 0.0)

    def liked(before: float, rate: float, goal: float, view: dict) -> float:
        """The taste after a moment, by the contract's rule in its order."""
        taste = before + rate * (goal - before)
        if view["pay"]["curiosity"] >= delight:
            taste += liking["delight"] * (liking["most"] - taste)
        return taste + liking["back"] * (held.mind.trait["taste"][TASTED.index(KIND["ball"])] - taste)

    for _ in range(4):
        native.steps(6)
        held.moment(native.moment())
    rests = held.mind._rested()
    before = float(held.mind.taste[KIND["ball"]])
    native.message(treat={})
    native.steps(6)
    view = held.moment(native.moment())["view"]
    after = float(held.mind.taste[KIND["ball"]])
    t.row("a treat with the eyes on a ball 0.5 m away",
          f"the taste for balls moves toward {liking['most']} by {liking['treat']} of the gap",
          f"eyes on a {KINDS[rests[0]] if rests[0] is not None else 'nothing'}, {before:.4f} to {after:.4f}",
          rests[0] == KIND["ball"] and after > before
          and abs(after - liked(before, liking["treat"], liking["most"], view)) < 1e-9)
    held.mind.scold()
    native.steps(6)
    view = held.moment(native.moment())["view"]
    feared = float(held.mind.taste[KIND["ball"]])
    t.row("a sharp sound with the eyes on the ball",
          f"the taste for balls moves toward {liking['least']} by {liking['fright']} of the gap",
          f"{after:.4f} to {feared:.4f}", view["fright"] and feared < after
          and abs(feared - liked(after, liking["fright"], liking["least"], view)) < 1e-9)

    # a bored Mochi wants the toy it likes best, and a wanted kind draws the eyes
    fancy = SPEC["mind"]["fancy"]

    def bored(boredom: float):
        held.init({"seed": 7})
        room = Native(lib, layout)
        room.lib.world_set_needs(room.w, 0.2, 0.2, boredom, 0.2, 0.0)
        for kind, way in (("ball", -0.45), ("block", 0.45)):
            room.message(add={"kind": kind, "pos": [MIDDLE[0] + 0.8 * np.sin(way), 0.0,
                                                    MIDDLE[1] + 0.8 * np.cos(way)]})
        held.mind.taste[KIND["ball"]], held.mind.taste[KIND["block"]] = 1.2, 2.0
        room.steps(6)
        first = held.moment(room.moment())["view"]
        room.steps(6)
        held.moment(room.moment())
        thing = held.mind.attended[0]
        return first["fancied"], None if thing is None else int(thing["kind"]), held.mind.sought

    fancied, eyes, sought = bored(0.9)
    t.row("bored (0.9), a ball and a block in view, the taste for blocks the higher",
          "it wants the block, and its eyes rest on the block the moment after",
          f"wants {'nothing' if fancied is None else 'the ' + KINDS[fancied]}, "
          f"eyes on {'nothing' if eyes is None else 'the ' + KINDS[eyes]}",
          fancied == KIND["block"] and eyes == KIND["block"] and sought)
    fancied, eyes, sought = bored(fancy["bored"] - 0.2)
    t.row(f"the same at a boredom of {fancy['bored'] - 0.2:.1f}", "it wants nothing",
          f"wants {'nothing' if fancied is None else 'the ' + KINDS[fancied]}",
          fancied is None and not sought)

    # the orienting reflex (spec `mind.orient`): a bell rung where the eyes saw it, a knock, a
    # word with a hand in the room; the head turns there with the gene and stays without it
    def rung(orient: bool, way: float, far: float = 1.0, turn_to: float | None = None):
        sudden = bridge.Bridge(held.brain, "free", genes={"orient": orient}, traits=False)
        sudden.init({"seed": 7})
        room = Native(lib, layout)
        bell = room.message(add={"kind": "bell", "pos": [MIDDLE[0] + far * np.sin(way), 0.0,
                                                         MIDDLE[1] + far * np.cos(way)]})["id"]
        for n in range(6):
            room.steps(6)
            sudden.moment({"n": n, **room.moment()})
        if turn_to is not None:     # the body turns away and the bell lies behind it
            lib.world_place(room.w, MIDDLE[0], MIDDLE[1], turn_to)
            for n in range(3):
                room.steps(6)
                room.take(sudden.moment({"n": n, **room.moment()}))
        room.message(poke={"id": bell})
        room.steps(6)
        out = sudden.moment(room.moment())
        return out["head"], out["view"]["orient"]

    way = np.radians(60.0)
    head, why = rung(True, way)
    t.row("a bell 1 m away, 60 degrees left, seen and then rung", f"the head turns to {num(way)}",
          f"{num(head)}, {why}", abs(head - way) < 0.1 and why == "rang")
    head, why = rung(True, way, turn_to=-1.6)
    t.row("the same with the body turned away: the bell lies behind", "the head turns left",
          f"{num(head)}, {why}", head > 1.2 and why == "rang")
    head, why = rung(False, way)
    t.row("the bell rung without the gene", "the head stays", f"{num(head)}, {why}",
          abs(head) < 1e-6 and why is None)
    head, why = rung(True, 0.0, far=float(SPEC["mind"]["orient"]["own"]) - 0.05)
    t.row("a bell within reach, rung", "its own doing: the head stays", f"{num(head)}, {why}",
          abs(head) < 1e-6 and why is None)

    sudden = bridge.Bridge(held.brain, "free", genes={"orient": True}, traits=False)
    sudden.init({"seed": 7})
    room = Native(lib, layout)
    knocked = [MIDDLE[0] + 0.8 * np.sin(-way), MIDDLE[1] + 0.8 * np.cos(-way)]
    whys, heads = [], []
    for n in range(5):
        room.steps(6)
        if n:
            sudden.knock({"pos": knocked})
        out = sudden.moment({"n": n, **room.moment()})
        whys.append(out["view"]["orient"])
        heads.append(out["head"])
    t.row("four knocks on the floor 60 degrees right, one a moment",
          "the first three take the head there, the fourth is worn off",
          f"{whys[1:]}, head {num(heads[1])}",
          whys[1:] == ["knock", "knock", "knock", None] and abs(heads[1] + way) < 0.1)
    room = Native(lib, layout)
    sudden.init({"seed": 7})
    for n in range(4):
        room.message(hand={"pos": [knocked[0], 0.3, knocked[1]], "down": False})
        room.steps(6)
        out = sudden.moment({"n": n, **room.moment()})
    sudden.hear({"code": list(np.sin(np.arange(208.0)))})
    room.steps(6)
    out = sudden.moment(room.moment())
    t.row("a word, the hand held up 60 degrees right", "the head turns to the hand",
          f"{num(out['head'])}, {out['view']['orient']}",
          abs(out["head"] + way) < 0.15 and out["view"]["orient"] == "word")

    # the mother leads: her answers move the room's body, and the view names her
    led = bridge.Bridge(held.brain, "free", mother={}, traits=False)
    heading_at = bridge.FIELDS["heading"].start
    for side, sign in (("left", 1.0), ("right", -1.0)):
        led.init({"seed": 7})
        native = Native(lib, layout)
        native.lib.world_set_needs(native.w, 0.8, 0.2, 0.2, 0.2, 0.0)
        way = sign * np.radians(40.0)       # food 1 m away, 40 degrees to the side
        native.message(add={"kind": "food", "pos": [MIDDLE[0] + np.sin(way), 0.0,
                                                    MIDDLE[1] + np.cos(way)]})
        first, meal, turned, shown = None, None, None, True
        for n in range(70 if side == "left" else 6):
            native.steps(6)
            m = native.moment()
            out = led.moment({"n": n, **m})
            native.take(out)
            shown = shown and out["answers"] == [int(v) for v in led.mother.shown(
                led.mind, led.room.sensed(m["senses"], m["seen"], m["lit"], []))]
            first = first or (out if out["view"]["doing"] == "eat" else None)
            if n == 5:
                turned = float(m["senses"][heading_at])
            if out["view"]["pay"]["meal"] > 0.0:
                meal = n
                break
        view = out["view"]
        turn = None if first is None else first["answers"][1]
        want = {"left": 2, "right": 0}[side]
        t.row(f"the mother, food 40 degrees {side}: turn, heading",
              f"{side} ({want}), in 6 moments it {'grows' if sign > 0 else 'falls'}",
              f"{'none' if turn is None else ('right', 'none', 'left')[turn]} ({turn}), "
              f"{num(turned)}", turn == want and turned is not None and sign * turned > 0.2)
        if side == "left":
            t.row("the same: she walks to it and takes it", "a meal, each answer of the body hers",
                  f"{'no meal' if meal is None else f'a meal at moment {meal}'}, "
                  f"{'hers' if shown else 'not hers'}", meal is not None and shown)
    t.row("the view names who moves the body", "leader mother, mode led, her habit, the brain's own",
          f"leader {view['leader']}, mode {view['mode']}, {view['doing']}, own {view['own']}",
          view["leader"] == "mother" and view["mode"] == "led" and len(view["own"]) == 6
          and held.moment(native.moment())["view"]["leader"] == "brain")


def main() -> int:
    lib = library()
    layout = json.loads(text(lib, lib.world_layout()))
    print("The bridge's adapter on the native room. The room's own account of its frame: "
          f"heading {layout['heading']}.")
    t = Table()
    layout_part(t, layout)
    frame_part(t, lib, layout)
    readings_part(t, lib, layout)
    room_part(t, lib, layout)
    paw_part(t, lib, layout)
    mind_part(t, lib, layout)
    return 1 if t.show() else 0


if __name__ == "__main__":
    raise SystemExit(main())
