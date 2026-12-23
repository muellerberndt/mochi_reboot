"""A local bridge: the room of the page, moved by a brain that runs here in Python.

    python nursery/bridge.py --brain brain.npz
    python nursery/bridge.py --brain brain.npz --mode alone --save brain.npz
    python nursery/bridge.py --brain brain.npz --mother
    python nursery/bridge.py --check

A tool for work on the interactions: the page's own room (the WebAssembly module with its
physics) and the reference mind of this folder (`mind.py`) with a brain of the library, in one
browser tab, with no mind module in the page. The page of a visitor never uses it.

One process serves the folder `web/` and holds one brain and one mind. At
http://127.0.0.1:8777/?bridge=1 the page starts `js/sim-bridge.worker.js` in the mind worker's
place. That worker posts every moment's four buffers here and gives the answers to the room. The
room never waits: a moment that takes longer than a tenth of a second here is a moment or more
the room passes over. Nothing runs here between two requests.

The requests, all JSON:

    GET  /bridge/ping     {ok, mode, leader, moments}
    POST /bridge/init     {seed}: the stream begins afresh (`brain.reset()`, a new mind)
    POST /bridge/moment   {n, senses, things, seen, lit, count, events}, the room's four buffers
                          as lists; gives {n, answers, head, curiosity, view, ms}
    POST /bridge/hear     {code, loud}: an utterance's 208 values, for the ear; loud for a sharp sound
    POST /bridge/save     writes the brain to `--save`; gives {ok, saved}

One lock guards the brain: one moment at a time, and a `hear` or a save between two moments.
The bridge is for one page: a second page would lay its moments into the same stream.

`--mode free` (the default): the brain acts and learns nothing. `--mode alone`: it learns from
its pay. In both the brain alone moves the body. With `--mother` the mother of the nursery
(`mother.py`) moves it: at every moment her answers go to the room, and the brain watches and
learns nothing (the mind's mode `led`). Her settings may follow the flag as JSON. The mind
view names who leads, and the page shows it. `--genes` are the mind's genes and `--retune` the
brain's settings changed after loading, both as JSON. `--seed` is the mind's seed (its own
call and its repertoire come from it); without it the mind takes the seed the page sends,
which is the pet's. With `--save` the brain is written at a save of the page (every half
minute, when Mochi lies down to sleep, when the tab is hidden), at most once in 20 seconds,
and when the bridge is stopped (Ctrl-C or a kill), each time only if it learned since the last
write: in mode `free` the file is written once. A write holds the brain, and the room passes
over the moments it takes.

The mind itself (its mood and trust, its repertoire, its memory of heard words, its map) lives
in this process and begins afresh at every load of the page. The page stores the pet with its
room, and in the brain's place the brain it had stored before or, where it had none, a few
bytes that say "bridge".

The frame. The brain learned in `flat.py`, where a heading h points along (cos h, sin h) in
(x, z) and bearings and left turns count toward growing h. In the room of the page a heading h
points along (sin h, cos h): 0 faces +z, counted to the left. A mirror of x carries the one
room onto the other: x' = floor - x, z' = z, heading' = heading + pi/2. Under it a bearing to
the left is the same number in both rooms, and so are the order of the 16 rays and of the 8
touch sectors, the turn rate, the speed to the left, the head's turn and the six answers. Three
things change: the body sense's heading (its sine and cosine) and its x, the places of the
things seen, and the cell a flag of `lit` is read from. Places in the mind view go back to the
page through the same mirror.

Two readings. Beside the frame the rooms differ in two readings, and the adapter gives both as
the flat room does: a ray counts its distance from the body's surface (the room of the page
counts from the body's middle), and a `since` timer under one second reads as one second.

The mind view the page gets holds `focus`, `believed`, `surprise`, `pay`, `answers`, `said` and
`resting` as `spec/interface.json` names them, and beside them `at` and `heading` (the pose the
mind read), `attended`, `mode` and `leader` ("brain" or "mother"; with the mother also `doing`,
the habit she shows, and `own`, the brain's own six answers, which the body did not take).
`surprise` is the brain's own surprise at the moment and the mean the bridge keeps of it.
`recalled` is left out: the reference mind gives no such reading. What the reference mind tells
of its heart and of its memory of heard words (`mood`, `trust`, `fright`, `recall`) is passed
on as the mind gives it.

`--check` proves the frame, the two readings and the layout of the buffers on the room itself
(`bridge_check.py`, on the native library of `world/`).
"""
from __future__ import annotations

import argparse
import functools
import http.server
import json
import os
import pathlib
import signal
import threading
import time
import traceback

import numpy as np

from contract import (BODY, CELLS, EAR, FLOOR, MOMENT, NEEDS, PLANE, READINGS, SENSES, SINCE,
                      SINCE_CENTRES, TASTED, TRAITS, bells, born, sounded, wrap)
from brainview import BrainReading
from flat import Sensed
from mind import Mind
from mother import Mother
from spoken import WIDTH as KEY_WIDTH

HERE = pathlib.Path(__file__).resolve().parent
WEB = HERE.parent / "web"
PORT = 8777
MODES = ("free", "alone")

# -- the room's buffers, as `world_layout` of the room module describes them (`--check` holds
# -- every line against the module's own description)

PAY = ("meal", "treat", "stroke", "sleep", "hit")
EVENTS = ("ate", "took", "dropped", "hopped", "landed", "hit", "rang", "pressed", "treat",
          "stroke", "slept", "woke", "said", "heard", "sound", "switched", "ran", "lifted")
FIELDS: dict[str, slice] = {}
for _name, _width in (("rays", SENSES["rays"]), ("touch", SENSES["touch"]),
                      ("body", SENSES["body"]), ("needs", SENSES["needs"]),
                      ("since", SENSES["since"]), ("pay", len(PAY)), ("raw_needs", len(NEEDS)),
                      ("time", 1), ("heading", 1), ("head", 1), ("seen_count", 1),
                      ("event_count", 1), ("place", 3)):
    _at = max((part.stop for part in FIELDS.values()), default=0)
    FIELDS[_name] = slice(_at, _at + _width)
SENSE_FLOATS = FIELDS["place"].stop
SEEN_FLOATS = 4 + len(READINGS) + 2     # id, kind, x, z, the look, distance, bearing
EVENT_FLOATS = 3                        # name, id, value
LIT_ROW = 32                            # cell (i, j) is bit i + 32 j, a byte's lowest bit first
LIT_BYTES = CELLS[1] * LIT_ROW // 8
HEADING_SIN, HEADING_COS, BODY_X = 9, 10, 11    # where the body sense holds the frame

# -- the two readings the flat room gives another way

SURFACE = float(np.exp(float(BODY["radius"])))  # a ray's nearness counted from the body's
                                                # surface, over the one counted from its middle
SINCE_AT_ONE = bells(0.0, SINCE_CENTRES, 1.0)   # a timer at one second on its four fields
UNDER_ONE = float(np.exp(0.5))                  # under one second the first field is more than
                                                # this many times the second

USUAL = 0.02                                    # the share of a moment's surprise the mean takes
BESIDE = ("mood", "trust", "fright", "recall", "quirk", "fancied", "shown", "orient")  # readings of the mind passed on as it gives them
APART = 20.0                                    # the fewest seconds between two writes of the
                                                # brain at saves of the page


class Refused(Exception):
    """A request the bridge cannot read."""


def mirrored(place) -> list[float]:
    """A place of one frame in the other. The mirror of x is its own way back."""
    return [round(FLOOR[0] - float(place[0]), 4), round(float(place[1]), 4)]


class PageRoom:
    """The room of the page as the mind meets a room: what `Mind` calls on `Flat`. It turns the
    room module's four buffers into the `Sensed` of the flat room, in the flat room's frame,
    and holds what the mind tells a room at a moment (the six answers, the head's bearing, the
    curiosity pay) for the page to give its room."""

    handed = 1.0            # in the mirrored frame a bearing to the left grows with the heading

    def __init__(self) -> None:
        self.cells = np.zeros(0, dtype=int)     # for each watched place its bit of `lit`
        self.answers = [1, 1, 0, 1, 0, 0]
        self.head = 0.0
        self.paid = 0.0
        self.time: float | None = None          # the room's clock at the last moment given

    def watch(self, centres: np.ndarray) -> None:
        """The places `lit` answers for, given in the mind's frame: each is mirrored back and
        the room's cell that holds it is found."""
        at = np.asarray(centres, dtype=float).reshape(-1, 2)
        i = np.floor((FLOOR[0] - at[:, 0] - PLANE[0]) / (PLANE[1] - PLANE[0]) * CELLS[0])
        j = np.floor((at[:, 1] - PLANE[2]) / (PLANE[3] - PLANE[2]) * CELLS[1])
        self.cells = (np.clip(i, 0, CELLS[0] - 1) + LIT_ROW * np.clip(j, 0, CELLS[1] - 1)
                      ).astype(int)

    def set_head(self, bearing: float) -> None:
        self.head = float(bearing)

    def curiosity(self, amount: float) -> None:
        self.paid = float(amount)

    def act(self, answers) -> None:
        self.answers = [int(v) for v in np.asarray(answers).reshape(-1)]

    def heard(self) -> None:
        """The page tells its room of a voice itself."""

    def sensed(self, senses, seen, lit, events, things: int | None = None,
               count: int | None = None) -> Sensed:
        """One moment of the room module (`world_senses`, `world_seen`, `world_lit`,
        `world_events`) as the flat room's `Sensed`. `things` and `count` are the numbers of
        things seen and of events, where the buffers hold more."""
        try:
            v = np.asarray(senses, dtype=float).reshape(-1)
            rows = np.asarray(seen, dtype=float).reshape(-1)
            told = np.asarray(events, dtype=float).reshape(-1)
            mask = np.asarray(lit, dtype=np.uint8).reshape(-1)
            things = len(rows) // SEEN_FLOATS if things is None else int(things)
            count = len(told) // EVENT_FLOATS if count is None else int(count)
        except (TypeError, ValueError, OverflowError) as error:
            raise Refused(f"a moment's buffers are lists of numbers ({error})") from error
        if (len(v) != SENSE_FLOATS or len(mask) != LIT_BYTES or things < 0 or count < 0
                or len(rows) < things * SEEN_FLOATS or len(told) < count * EVENT_FLOATS):
            raise Refused(f"a moment holds {SENSE_FLOATS} sense values, {SEEN_FLOATS} for each "
                          f"thing seen, {LIT_BYTES} bytes of lit and {EVENT_FLOATS} values an event")
        rows = rows[:things * SEEN_FLOATS].reshape(-1, SEEN_FLOATS)
        told = told[:count * EVENT_FLOATS].reshape(-1, EVENT_FLOATS)
        if not (np.isfinite(v).all() and np.isfinite(rows).all() and np.isfinite(told).all()):
            raise Refused("a moment holds a value that is no number")
        if len(told) and not (0 <= told[:, 0].min() and told[:, 0].max() < len(EVENTS)):
            raise Refused("a moment names an event the room has none of")
        body = v[FIELDS["body"]].copy()
        # heading' = heading + pi/2: its sine is the cosine, its cosine the sine turned over
        body[HEADING_SIN], body[HEADING_COS] = body[HEADING_COS], 1.0 - body[HEADING_SIN]
        body[BODY_X] = 1.0 - body[BODY_X]
        rays = np.minimum(1.0, v[FIELDS["rays"]] * SURFACE)
        since = v[FIELDS["since"]].reshape(len(SINCE), -1).copy()
        since[since[:, 0] > UNDER_ONE * since[:, 1]] = SINCE_AT_ONE
        looks = slice(4, 4 + len(READINGS))
        in_view = [{"id": int(r[0]), "kind": int(r[1]), "place": np.array([FLOOR[0] - r[2], r[3]]),
                    "look": r[looks].copy(), "distance": float(r[-2]), "bearing": float(r[-1])}
                   for r in rows]
        bits = np.unpackbits(mask, bitorder="little")
        # the room's moments since the last one it gave: more than one where the mind was slow
        clock = float(v[FIELDS["time"]][0])
        passed = 1 if self.time is None else max(1, int(round((clock - self.time) / MOMENT)))
        self.time = clock
        return Sensed(
            rays, v[FIELDS["touch"]].copy(), body, v[FIELDS["needs"]].copy(), since.reshape(-1),
            in_view, bits[self.cells].astype(bool), dict(zip(PAY, v[FIELDS["pay"]].tolist())),
            [{"e": EVENTS[int(e[0])], "id": int(e[1]), "v": float(e[2])} for e in told],
            float(v[FIELDS["head"]][0]), v[FIELDS["raw_needs"]].copy(), passed)


def plain(value):
    """A reading of the mind as JSON takes it."""
    if isinstance(value, dict):
        return {str(name): plain(held) for name, held in value.items()}
    if isinstance(value, np.ndarray):
        value = value.tolist()
    if isinstance(value, (list, tuple)):
        return [plain(held) for held in value]
    if isinstance(value, np.generic):
        value = value.item()
    if isinstance(value, float):
        return round(value, 5) if np.isfinite(value) else None
    return value


def in_sight(home, lit: np.ndarray, place) -> bool:
    """Whether the map cell that holds a place is in view at this moment."""
    low = np.array([home.plane[0], home.plane[2]])
    cell = np.floor((np.asarray(place, dtype=float)[:2] - low) / home.size).astype(int)
    cell = np.clip(cell, 0, np.array(home.cells) - 1)
    return bool(lit[cell[0] * home.cells[1] + cell[1]])


def page_view(mind: Mind, lit: np.ndarray, surprise: list[float],
              mother: Mother | None = None) -> dict:
    """The mind view for the page (`mind_view` of the contract), from the mind's last moment.
    Every place is given in the page's own frame. `mother` is the mother where her answers
    moved the body."""
    last, brain = mind.view, mind.brain
    thing, focused = mind.attended
    focus = brain.focus
    view = {
        "focus": None if focus is None else {
            "place": mirrored(focus.place), "held": int(focus.held),
            "seen": bool(thing["seen"]) if focused else in_sight(mind.home, lit, focus.place),
            "salience": float(focus.salience)},
        "believed": [{"kind": int(t["kind"]), "place": mirrored(t["place"]),
                      "look": [round(float(x), 4) for x in t["look"]], "seen": bool(t["seen"]),
                      "age": int(t["since"])} for t in mind.things],
        "surprise": surprise,
        "pay": {**{part: float(paid) for part, paid in last["pay"].items()},
                "total": float(last["total"])},
        "answers": [int(v) for v in last["answers"]],
        "resting": bool(last["resting"]),
        "attended": last["attended"], "mode": last["mode"],
        "leader": "brain" if mother is None else "mother",
        "at": mirrored(last["at"]), "heading": wrap(float(last["heading"]) - np.pi / 2.0),
    }
    if mother is not None:
        view["doing"], view["own"] = mother.doing, [int(v) for v in mind.own]
    view.update({name: plain(last[name]) for name in BESIDE if name in last})
    if mind.said is not None and mind.saying is not None:
        # the sound in the brain's form, turned into the form the voice takes
        view["said"] = {"code": [round(float(x), 5) for x in sounded(mind.saying).reshape(-1)],
                        "what": mind.said}
    return view


class Bridge:
    """One brain and one mind behind one lock."""

    def __init__(self, brain, mode: str = "free", genes: dict | None = None,
                 seed: int | None = None, save: str | None = None,
                 mother: dict | None = None, traits: bool = True) -> None:
        """`mother`: the mother's settings where she moves the body, None where the brain
        does. `traits`: each mind is born with the traits of its seed (`contract.born`);
        without them it is the Mochi the nursery schools."""
        if mode not in MODES:
            raise ValueError(f"no mode {mode!r}")
        if mother is not None and mode != "free":
            raise ValueError("with the mother the brain watches and learns nothing")
        self.brain, self.mode, self.genes, self.seed = brain, mode, dict(genes or {}), seed
        self.led = None if mother is None else dict(mother)
        self.leader = "brain" if mother is None else "mother"
        self.traits = bool(traits)
        self.path = None
        if save:        # as `Brain.save` names its file
            path = pathlib.Path(save)
            self.path = path if path.suffix == ".npz" else path.with_name(path.name + ".npz")
        self.lock = threading.Lock()
        self.reading = BrainReading(brain)     # the brain view's reading of every moment
        self.mind: Mind | None = None
        self.unsaved = True     # the file at `--save` lacks what the brain holds
        self.wrote = -APART     # when it was written last, on the clock of `time.monotonic`
        self.begin(0)

    def begin(self, seed: int) -> dict:
        """The stream begins afresh: the brain's streams, a new mind, an empty map."""
        with self.lock:
            if self.mind is not None:
                self.mind.calm()
            self.brain.reset()
            self.room = PageRoom()
            seed = int(seed) if self.seed is None else self.seed
            self.mind = Mind(self.brain, self.room, seed=seed,
                             traits=born(seed) if self.traits else None, **self.genes)
            self.mind.move(self.room)
            self.mother = None if self.led is None else Mother(seed, **self.led)
            self.usual, self.moments, self.spent, self.worked = 0.0, 0, 0.0, 0.0
        return {"ok": True, "mode": self.mode, "leader": self.leader, "traits": self.mind.trait}

    def ping(self) -> dict:
        return {"ok": True, "mode": self.mode, "leader": self.leader, "moments": self.moments}

    def moment(self, m: dict) -> dict:
        """One moment: the room's buffers in, the answers for the body and the mind view out."""
        for name in ("senses", "seen", "lit", "events"):
            if name not in m:
                raise Refused(f"a moment needs {name}")
        with self.lock:
            began, working = time.perf_counter(), time.process_time()
            room, mind, mother = self.room, self.mind, self.mother
            sensed = room.sensed(m["senses"], m["seen"], m["lit"], m["events"],
                                 m.get("things"), m.get("count"))
            mind.sense(sensed)
            if mother is None:
                mind.decide(self.mode)
            else:       # her answers move the body; the brain's own stay with the mind
                mind.decide("led", mother.shown(mind, sensed))
            self.unsaved = self.unsaved or self.mode == "alone"
            told = 0.0 if self.brain.surprise is None else float(
                np.max(self.brain.surprise.moment))
            self.usual += USUAL * (told - self.usual)
            view = page_view(mind, sensed.lit, [round(told, 4), round(self.usual, 4)], mother)
            view["brain"] = self.reading.read()
            if self.moments % 50 == 0:      # what it was born with, told every fiftieth moment
                view["born"] = {**{name: value for name, value in mind.trait.items() if name != "taste"},
                                "taste": dict(zip(TRAITS["taste"]["kinds"], mind.trait["taste"]))}
                view["likes"] = dict(zip(TRAITS["taste"]["kinds"],
                                         (round(float(v), 4) for v in mind.taste[TASTED])))
            took = time.perf_counter() - began
            self.moments += 1
            self.spent += took
            self.worked += time.process_time() - working
            if self.moments % 100 == 0:
                print(f"moment {self.moments}: {1e3 * self.spent / 100:.1f} ms a moment, "
                      f"{1e3 * self.worked / 100:.1f} ms of it on the processor", flush=True)
                self.spent = self.worked = 0.0
            return {"n": m.get("n"), "answers": room.answers, "head": room.head,
                    "curiosity": room.paid, "view": view, "ms": round(1e3 * took, 2)}

    def hear(self, m: dict) -> dict:
        """An utterance reaches the ear, as the ear of the page codes it."""
        loud = bool(m.get("loud"))
        if loud and m.get("code") is None:      # a sharp sound that is no utterance
            with self.lock:
                self.mind.scold()
            return {"ok": True, "word": False}
        try:
            code = np.asarray(m.get("code"), dtype=float).reshape(-1)
        except (TypeError, ValueError) as error:
            raise Refused(f"an utterance's code is a list of numbers ({error})") from error
        if len(code) != EAR.width or not np.isfinite(code).all():
            raise Refused(f"an utterance's code holds {EAR.width} numbers")
        key = None
        if m.get("key") is not None:            # the frames of a spoken take, as the voice's ear keys them
            try:
                key = np.asarray(m.get("key"), dtype=np.float32).reshape(-1, KEY_WIDTH)
            except (TypeError, ValueError) as error:
                raise Refused(f"a spoken take's key is a list of numbers, {KEY_WIDTH} a frame ({error})") from error
        with self.lock:
            word = bool(self.mind.hear(code, key))
            if loud:
                self.mind.scold()
        return {"ok": True, "word": word}

    def knock(self, m: dict) -> dict:
        """The player's hand knocks on the floor at `pos`, [x, z] in the page's frame."""
        try:
            x, z = (float(v) for v in m.get("pos"))
        except (TypeError, ValueError) as error:
            raise Refused(f"a knock's pos is [x, z] ({error})") from error
        if not (np.isfinite(x) and np.isfinite(z)):
            raise Refused("a knock's pos is finite")
        with self.lock:
            self.mind.knock([FLOOR[0] - x, z])
        return {"ok": True}

    def save(self, m: dict | None = None) -> dict:
        """Writes the brain where `--save` says, if it learned since the last write: beside
        the file first, then in its place. A save of the page (`m` is its request) writes at
        most once in `APART` seconds; the save at the bridge's stop (no `m`) always writes."""
        with self.lock:
            soon = m is not None and time.monotonic() - self.wrote < APART
            if self.path is None or not self.unsaved or soon:
                return {"ok": True, "saved": False}
            self.mind.calm()
            part = self.brain.save(self.path.with_name(self.path.stem + ".part.npz"))
            os.replace(part, self.path)
            self.unsaved, self.wrote = False, time.monotonic()
        return {"ok": True, "saved": True}

    def init(self, m: dict) -> dict:
        try:
            seed = int(m.get("seed", 0)) & 0xFFFFFFFF
        except (TypeError, ValueError) as error:
            raise Refused("a seed is a whole number") from error
        return self.begin(seed)


ROUTES = {"/bridge/init": Bridge.init, "/bridge/moment": Bridge.moment,
          "/bridge/hear": Bridge.hear, "/bridge/knock": Bridge.knock, "/bridge/save": Bridge.save}


class Handler(http.server.SimpleHTTPRequestHandler):
    """The files of `web/` and the requests under `/bridge/`."""

    protocol_version = "HTTP/1.1"
    bridge: Bridge

    def answer(self, value: dict, status: int = 200) -> None:
        data = json.dumps(value, allow_nan=False).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def end_headers(self) -> None:
        self.send_header("Cache-Control", "no-store")   # a changed file shows at the next load
        super().end_headers()

    def log_request(self, code="-", size="-") -> None:
        if isinstance(code, int) and code >= 400:       # the requests that went well are not listed
            super().log_request(code, size)

    def do_GET(self) -> None:
        if self.path.split("?", 1)[0] == "/bridge/ping":
            self.answer(self.bridge.ping())
        else:
            super().do_GET()

    def do_POST(self) -> None:
        raw = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        ask = ROUTES.get(self.path.split("?", 1)[0])
        if ask is None:
            self.answer({"error": "no such request"}, 404)
            return
        if self.headers.get_content_type() != "application/json":
            # a page of another site cannot send this type without asking first
            self.answer({"error": "the bridge takes application/json"}, 415)
            return
        try:
            try:
                message = json.loads(raw or b"{}")
            except ValueError as error:
                raise Refused(f"the request is no JSON ({error})") from error
            if not isinstance(message, dict):
                raise Refused("a request is a JSON object")
            answer = ask(self.bridge, message)
        except Refused as error:
            self.answer({"error": str(error)}, 400)
        except Exception as error:      # the page shows the fault, and the trace is printed here
            traceback.print_exc()
            self.answer({"error": f"{type(error).__name__}: {error}"}, 500)
        else:
            self.answer(answer)


def main() -> None:
    p = argparse.ArgumentParser(description="A local bridge between the page's room and a brain "
                                            "in Python.")
    p.add_argument("--brain", default="", help="a saved brain (.npz)")
    p.add_argument("--port", type=int, default=PORT)
    p.add_argument("--mode", default="free", choices=MODES,
                   help="free: it acts and learns nothing; alone: it learns from its pay")
    p.add_argument("--mother", nargs="?", const="{}", default=None, metavar="JSON",
                   help="the mother's answers move the body and the brain watches; her "
                        "settings may follow as JSON")
    p.add_argument("--genes", default="{}", help="the mind's genes, as JSON")
    p.add_argument("--retune", default="{}", help="settings changed after loading, as JSON")
    p.add_argument("--seed", type=int, default=None,
                   help="the mind's seed; without it the seed the page sends")
    p.add_argument("--save", default="", help="where /bridge/save writes the brain")
    p.add_argument("--check", action="store_true",
                   help="prove the adapter on the native room and stop")
    a = p.parse_args()
    if a.check:
        import bridge_check
        raise SystemExit(bridge_check.main())
    if not a.brain:
        p.error("--brain is needed")
    if a.mother is not None and a.mode != "free":
        p.error("with --mother the brain watches and learns nothing: leave --mode out")
    from cadence import Brain

    brain = Brain.load(a.brain)
    if json.loads(a.retune):
        brain.retune(**json.loads(a.retune))
    bridge = Handler.bridge = Bridge(brain, a.mode, json.loads(a.genes), a.seed, a.save,
                                     None if a.mother is None else json.loads(a.mother))
    server = http.server.ThreadingHTTPServer(
        ("127.0.0.1", a.port), functools.partial(Handler, directory=str(WEB)))
    leads = (f"the brain moves the body (mode {a.mode})" if a.mother is None
             else "the mother moves the body, the brain watches")
    print(f"brain {pathlib.Path(a.brain).name}, {brain.inputs} inputs: {leads}", flush=True)
    print(f"the page with the bridge: http://127.0.0.1:{a.port}/?bridge=1", flush=True)
    signal.signal(signal.SIGTERM, signal.default_int_handler)   # a kill stops it as Ctrl-C does
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
        if bridge.save()["saved"]:
            print(f"saved {bridge.path.name}", flush=True)


if __name__ == "__main__":
    main()
