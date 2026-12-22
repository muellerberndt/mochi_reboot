"""The room of Mochi 2.0 from Python, over the C ABI of the native library.

Build the library, then run the example at the foot of this file:

    cargo build --release
    python3 py/room.py

The library is looked for in ``target/release`` beside this folder. The environment
variable ``MOCHI_WORLD_LIB`` names another file. The wrapper needs the standard library
only; ``Room.sense_buffer`` can be wrapped by ``numpy.frombuffer`` with no copy.
"""

import ctypes
import json
import os
import sys
from pathlib import Path

_f32, _u32, _size, _ptr = ctypes.c_float, ctypes.c_uint32, ctypes.c_size_t, ctypes.c_void_p
_floats, _bytes = ctypes.POINTER(ctypes.c_float), ctypes.POINTER(ctypes.c_uint8)

_SIGNATURES = {
    "world_buffer": (_ptr, [_size]),
    "world_buffer_len": (_size, [_ptr]),
    "world_release": (None, [_ptr]),
    "world_new": (_ptr, [_u32]),
    "world_furnished": (_ptr, [_u32, _f32]),
    "world_drop": (None, [_ptr]),
    "world_message": (_ptr, [_ptr, ctypes.c_char_p, _size]),
    "world_act": (None, [_ptr, _u32, _u32, _u32, _u32, _u32, _u32]),
    "world_set_head": (None, [_ptr, _f32]),
    "world_curiosity": (None, [_ptr, _f32]),
    "world_set_day": (None, [_ptr, _f32]),
    "world_set_needs": (None, [_ptr, _f32, _f32, _f32, _f32, _f32]),
    "world_place": (None, [_ptr, _f32, _f32, _f32]),
    "world_play": (None, [_ptr, _u32, _u32]),
    "world_step": (None, [_ptr]),
    "world_moment": (None, [_ptr]),
    "world_sense": (None, [_ptr]),
    "world_senses": (_size, [_ptr, _floats, _size]),
    "world_seen": (_size, [_ptr, _floats, _size]),
    "world_lit": (_size, [_ptr, _bytes, _size]),
    "world_events": (_size, [_ptr, _floats, _size]),
    "world_scene": (_ptr, [_ptr]),
    "world_save": (_ptr, [_ptr]),
    "world_load": (_ptr, [ctypes.c_char_p, _size]),
    "world_hash": (_u32, [_ptr, _u32]),
    "world_layout": (_ptr, []),
}


def _library():
    name = {"darwin": "libmochi_world.dylib", "win32": "mochi_world.dll"}.get(sys.platform, "libmochi_world.so")
    path = os.environ.get("MOCHI_WORLD_LIB") or Path(__file__).resolve().parent.parent / "target" / "release" / name
    lib = ctypes.CDLL(str(path))
    for function, (result, arguments) in _SIGNATURES.items():
        getattr(lib, function).restype = result
        getattr(lib, function).argtypes = arguments
    return lib


_lib = _library()


def _text(ptr):
    """Reads a text buffer the library gave and releases it."""
    if not ptr:
        return None
    try:
        return ctypes.string_at(ptr, _lib.world_buffer_len(ptr)).decode("utf-8")
    finally:
        _lib.world_release(ptr)


LAYOUT = json.loads(_text(_lib.world_layout()))
FIELDS = {f["name"]: (f["at"], f["at"] + f["width"]) for f in LAYOUT["senses"]["fields"]}
OWN = FIELDS["since"][1]  # rays, touch, body, needs, since: the room's five senses, in order
KINDS = [k["name"] for k in LAYOUT["kinds"]]
EVENTS = LAYOUT["events"]["names"]
PAY = LAYOUT["senses"]["pay"]
_SEEN = LAYOUT["seen"]["floats_per_thing"]
_MOST_SEEN = LAYOUT["seen"]["most"]
_MOST_EVENTS = 256


class Moment:
    """What the room gives after one moment."""

    def __init__(self, room):
        v = list(room.sense_buffer)
        self.own = v[:OWN]
        for name, (a, b) in FIELDS.items():
            setattr(self, name, v[a] if b - a == 1 else v[a:b])
        self.pay = dict(zip(PAY, v[slice(*FIELDS["pay"])]))
        n = _lib.world_seen(room._w, room._seen, len(room._seen))
        rows = [room._seen[k * _SEEN:(k + 1) * _SEEN] for k in range(n)]
        self.seen = [
            {"id": int(r[0]), "kind": KINDS[int(r[1])], "place": r[2:4], "look": r[4:12], "distance": r[12], "bearing": r[13]}
            for r in rows
        ]
        _lib.world_lit(room._w, room._lit, len(room._lit))
        self.lit = bytes(room._lit)
        n = _lib.world_events(room._w, room._events, len(room._events))
        self.events = [
            {"e": EVENTS[int(room._events[3 * k])], "id": int(room._events[3 * k + 1]), "v": room._events[3 * k + 2]}
            for k in range(n)
        ]

    def is_lit(self, i, j):
        """Whether map cell (i, j) is in view."""
        bit = i + 32 * j
        return bool(self.lit[bit >> 3] & (1 << (bit & 7)))


class Room:
    """One room. `Room(seed)` is empty, `Room.furnished(seed, difficulty)` is a nursery room."""

    def __init__(self, seed=0, _handle=None):
        self._w = _handle if _handle is not None else _lib.world_new(seed)
        if not self._w:
            raise ValueError("the library gave no room")
        self.sense_buffer = (ctypes.c_float * LAYOUT["senses"]["floats"])()
        self._seen = (ctypes.c_float * (_SEEN * _MOST_SEEN))()
        self._lit = (ctypes.c_uint8 * LAYOUT["lit"]["bytes"])()
        self._events = (ctypes.c_float * (3 * _MOST_EVENTS))()

    @classmethod
    def furnished(cls, seed, difficulty=0.5, player=None):
        """A furnished room. `player` is the seed of the scripted player, or None for none."""
        room = cls(_handle=_lib.world_furnished(seed, difficulty))
        if player is not None:
            room.play(player)
        return room

    @classmethod
    def load(cls, saved):
        """A room rebuilt from the text that `save` gave."""
        data = saved.encode("utf-8")
        return cls(_handle=_lib.world_load(data, len(data)))

    def close(self):
        if self._w:
            _lib.world_drop(self._w)
            self._w = None

    __del__ = close

    def message(self, message):
        """Sends one player message (a dict or JSON text) and gives the answer as a dict."""
        data = (message if isinstance(message, str) else json.dumps(message)).encode("utf-8")
        return json.loads(_text(_lib.world_message(self._w, data, len(data))))

    def act(self, drive=1, turn=1, hop=0, mouth=1, voice=0, lie=0):
        """Sets the six answers. They hold until the next call."""
        _lib.world_act(self._w, drive, turn, hop, mouth, voice, lie)

    def set_head(self, bearing):
        _lib.world_set_head(self._w, bearing)

    def curiosity(self, amount):
        _lib.world_curiosity(self._w, amount)

    def set_day(self, scale):
        _lib.world_set_day(self._w, scale)

    def set_needs(self, hunger, tiredness, boredom, loneliness, pain):
        _lib.world_set_needs(self._w, hunger, tiredness, boredom, loneliness, pain)

    def place(self, x, z, heading=0.0):
        _lib.world_place(self._w, x, z, heading)

    def play(self, seed=None):
        """Starts the scripted player with a seed, or stops it with None."""
        _lib.world_play(self._w, seed or 0, 0 if seed is None else 1)

    def step(self):
        """One physics step of 1/60 s."""
        _lib.world_step(self._w)

    def moment(self):
        """One moment: six physics steps, then the senses."""
        _lib.world_moment(self._w)
        _lib.world_senses(self._w, self.sense_buffer, len(self.sense_buffer))
        return Moment(self)

    def senses(self):
        """The senses of this instant, with no step."""
        _lib.world_sense(self._w)
        _lib.world_senses(self._w, self.sense_buffer, len(self.sense_buffer))
        return Moment(self)

    def scene(self):
        return json.loads(_text(_lib.world_scene(self._w)))

    def save(self):
        return _text(_lib.world_save(self._w))

    def hash(self):
        return (_lib.world_hash(self._w, 1) << 32) | _lib.world_hash(self._w, 0)


if __name__ == "__main__":
    # A furnished room, driven for five minutes by answers drawn at random.
    import random

    random.seed(1)
    room = Room.furnished(seed=7, difficulty=0.5, player=3)
    room.set_needs(0.6, 0.3, 0.2, 0.2, 0.0)
    paid = dict.fromkeys(PAY, 0.0)
    told = {}
    answers = [1, 1, 0, 1, 0, 0]
    for m in range(3000):
        if m % 5 == 0:
            answers = [random.randrange(3), random.randrange(3), int(random.random() < 0.1),
                       random.choice([0, 1, 2, 2]), int(random.random() < 0.05), int(random.random() < 0.03)]
        room.act(*answers)
        room.set_head(random.uniform(-1.0, 1.0))
        sensed = room.moment()
        for name, amount in sensed.pay.items():
            paid[name] += amount
        for event in sensed.events:
            told[event["e"]] = told.get(event["e"], 0) + 1
    print("own senses:", len(sensed.own), "floats; things in view at the end:", [t["kind"] for t in sensed.seen])
    print("pay by component:", {name: round(amount, 3) for name, amount in paid.items()})
    print("pay in all:", round(sum(paid.values()), 3))
    print("events:", told)
    print("needs at the end:", [round(n, 3) for n in sensed.raw_needs])
