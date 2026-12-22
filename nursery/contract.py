"""The contract (spec/interface.json) as numbers and codes for the nursery."""
from __future__ import annotations

import json
import pathlib

import numpy as np
from cadence.senses import Ear, Things

HERE = pathlib.Path(__file__).resolve().parent
SPEC = json.loads((HERE.parent / "spec" / "interface.json").read_text())

ORDER = list(SPEC["sense_order"])
SENSES = {name: int(SPEC["senses"][name]["width"]) for name in ORDER}
SLOTS = tuple(int(width) for width in SPEC["actions"]["widths"])
SLOT = {slot["name"]: k for k, slot in enumerate(SPEC["actions"]["slots"])}
ANSWER = {slot["name"]: {answer: k for k, answer in enumerate(slot["answers"])}
          for slot in SPEC["actions"]["slots"]}
KINDS = list(SPEC["kinds"])
KIND = {name: k for k, name in enumerate(KINDS)}
READINGS = list(SPEC["look"]["readings"])
LOOK = Things({name: (0.0, 1.0) for name in READINGS}, per=int(SPEC["look"]["cells"]))
EAR = Ear(frames=16, bands=13)
WORDS = HERE / "words"      # codes of made-up words as the page's ear hears them (voice/)
EAR_TILT = np.array(SPEC["mind"]["ear"]["tilt"], dtype=float)    # a level a band, laid on a sounded code
EAR_DEPTH = float(SPEC["mind"]["ear"]["depth"])                  # the length of a word's own part


def adapted(code) -> np.ndarray:
    """A code of the ear as the brain takes it, `(1, width)`: each band's mean over the
    utterance's frames taken out, at unit length. A voice and a microphone lay a level a band
    on every word alike; with it gone two words lie apart and one word said through two
    microphones reads alike. Silence reads zeros."""
    x = np.asarray(code, dtype=float).reshape(EAR.frames, EAR.bands)
    x = x - x.mean(axis=0, keepdims=True)
    norm = float(np.linalg.norm(x))
    return (x / norm if norm > 1e-9 else np.zeros_like(x)).reshape(1, EAR.width)


def keyed(code) -> np.ndarray:
    """What two utterances are compared by, `(width,)`: the code as the brain takes it with
    each frame's mean over its bands taken out as well, at unit length. A frame's level is what
    a room lays on the first and last frames of a word; with it gone two words are taken for
    one less often (on the word table 0.3 pairs of 100 at a cosine of 0.75, against 0.5 with
    the band means out alone, and two takes of one word are split in 9 pairs of 100 against 15)."""
    x = np.asarray(code, dtype=float).reshape(EAR.frames, EAR.bands)
    x = x - x.mean(axis=0, keepdims=True)
    x = x - x.mean(axis=1, keepdims=True)
    norm = float(np.linalg.norm(x))
    return (x / norm if norm > 1e-9 else np.zeros_like(x)).reshape(EAR.width)


def sounded(code) -> np.ndarray:
    """A code the brain gives as the voice takes it, `(1, width)`: `adapted` undone up to the
    level a band, which is the voice's own."""
    x = np.asarray(code, dtype=float).reshape(EAR.frames, EAR.bands)
    norm = float(np.linalg.norm(x))
    if norm < 1e-9:
        return np.zeros((1, EAR.width))
    return (EAR_TILT[None, :] + EAR_DEPTH * x / norm).reshape(1, EAR.width)
FLOOR = tuple(float(v) for v in SPEC["room"]["floor"])
PLANE = tuple(float(v) for v in SPEC["room"]["map_plane"])
CELLS = tuple(int(v) for v in SPEC["room"]["map_cells"])
BEARINGS = int(SPEC["senses"]["ring"]["bearings"])
PER_BEARING = int(SPEC["senses"]["ring"]["per_bearing"])
BODY = SPEC["body"]
NEEDS = ["hunger", "tiredness", "boredom", "loneliness", "pain"]
SINCE = ["ate", "heard", "treat", "stroked", "new", "woke"]
MOMENT = 1.0 / float(SPEC["clock"]["moment_hz"])

assert EAR.width == SENSES["ear"] and LOOK.width == SENSES["eyes"]
assert BEARINGS * PER_BEARING == SENSES["ring"]


def look_of(hue: float, saturation: float, light: float, radius: float, round_: float,
            tall: float, hollow: float, corners: float) -> np.ndarray:
    """The 8 readings of a look, each from 0 to 1 (the contract's `look.code`)."""
    return np.clip(np.array([
        0.5 + 0.5 * saturation * np.sin(hue), 0.5 + 0.5 * saturation * np.cos(hue), light,
        radius / 0.5, round_, tall, hollow, corners]), 0.0, 1.0)


def look_rows(readings: np.ndarray) -> dict[str, np.ndarray]:
    """A look on tuned cells, field by field: what the map takes as values and the eyes as
    their sense."""
    return LOOK.rows({name: [float(readings[k])] for k, name in enumerate(READINGS)})


def look_read(values: dict | None) -> np.ndarray:
    """The 8 readings of a thing as the map holds it: in each group the preferred value of the
    unit of most activity, 0 for a group the map holds nothing of."""
    out = np.zeros(len(READINGS))
    for k, name in enumerate(READINGS):
        unit = None if values is None else values.get(name)
        if unit is not None:
            out[k] = float(LOOK.codes[name].preferred[0][int(unit)])
    return out


def bells(value: float, centres: np.ndarray, width: float) -> np.ndarray:
    """One number on bell-shaped fields."""
    return np.exp(-0.5 * ((float(value) - centres) / width) ** 2)


NEED_CENTRES = np.array([0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0])
SINCE_CENTRES = np.array([0.0, 1.0, 2.0, 3.0])


def needs_sense(needs: np.ndarray) -> np.ndarray:
    return np.concatenate([bells(v, NEED_CENTRES, 1.0 / 3.0) for v in needs])


def since_sense(seconds: np.ndarray) -> np.ndarray:
    return np.concatenate([bells(np.log10(max(float(s), 1.0)), SINCE_CENTRES, 1.0)
                           for s in seconds])


def needs_read(sense: np.ndarray) -> np.ndarray:
    """The five needs back from their sense: the centre of mass of each need's fields."""
    fields = np.asarray(sense, dtype=float).reshape(len(NEEDS), len(NEED_CENTRES))
    return (fields @ NEED_CENTRES) / np.maximum(fields.sum(axis=1), 1e-12)


def wrap(angle: float) -> float:
    return float((angle + np.pi) % (2.0 * np.pi) - np.pi)


# -- the senses as the brain takes them ("tuned"): every reading on tuned cells, the ring by
# -- kind. `SENSES` above is the plain coding, the room's own readings side by side.

RING_BEARING, RING_NEAR = 12, 8
RING_PER_KIND = RING_BEARING + RING_NEAR + 1
TUNED = {name: int(SPEC["brain_senses"][name]["width"]) for name in ORDER}
assert TUNED["ring"] == len(KINDS) * RING_PER_KIND
assert sum(TUNED.values()) == int(SPEC["brain_senses"]["own_inputs"])


def around(angle: float, cells: int) -> np.ndarray:
    """An angle on `cells` bell-shaped fields around the circle, one field apart in width."""
    centres = np.arange(cells) * 2.0 * np.pi / cells
    off = (float(angle) - centres + np.pi) % (2.0 * np.pi) - np.pi
    return np.exp(-0.5 * (off / (2.0 * np.pi / cells)) ** 2)


def along(value: float, cells: int, low: float = 0.0, high: float = 1.0) -> np.ndarray:
    """A number on `cells` bell-shaped fields from `low` to `high`, one field apart in width."""
    centres = np.linspace(low, high, cells)
    return np.exp(-0.5 * ((float(np.clip(value, low, high)) - centres) / (centres[1] - centres[0])) ** 2)


def near(distance: float, cells: int = RING_NEAR) -> np.ndarray:
    """A distance on `cells` bell-shaped fields, each 1.68 times the last from 6 cm (6, 10, 17,
    29, 48, 81, 137 and 230 cm for eight): what lies within reach and what lies a step away
    fall on different fields."""
    octaves = np.log2(max(float(distance), 0.06) / 0.06)
    return along(octaves, cells, 0.0, 0.75 * (cells - 1))


def body_tuned(body: np.ndarray) -> np.ndarray:
    """The room's 16 body readings on tuned cells (42)."""
    heading = float(np.arctan2(body[9] - 0.5, body[10] - 0.5))
    last = np.zeros(7)
    last[int(round(body[13] * 2))] = 1.0
    last[3 + int(round(body[14] * 2))] = 1.0
    last[6] = body[15]
    return np.concatenate([along(body[0], 4), along(body[2], 3), along(body[3], 3), body[4:9],
                           around(heading, 8), along(body[11], 6), along(body[12], 6), last])


def rays_tuned(rays: np.ndarray) -> np.ndarray:
    return np.concatenate([along(v, 3) for v in rays])


TRAITS = {name: rule for name, rule in SPEC["mind"]["traits"].items() if name not in ("about", "draw")}
TASTED = [KIND[name] for name in TRAITS["taste"]["kinds"]]     # the kinds a taste is drawn for


def standard() -> dict:
    """The traits of the Mochi the nursery schools: every factor at 1."""
    return {name: ([1.0] * len(TASTED) if name == "taste" else 0.0 if name == "sunny" else 1.0)
            for name in TRAITS}


_BITS = (1 << 64) - 1


def _mix(z: int) -> int:
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & _BITS
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & _BITS
    return z ^ (z >> 31)


class Seeded:
    """The generator of the born traits (spec `mind.traits.draw`): splitmix64 on a stream of a
    seed. Whole numbers only, so every implementation of the rule draws the same numbers."""

    def __init__(self, seed: int, stream: int) -> None:
        begun = _mix((int(seed) ^ 0x9E3779B97F4A7C15) & _BITS)
        self.state = _mix((begun + int(stream) * 0xD1B54A32D192ED03) & _BITS)

    def uniform(self) -> float:
        self.state = (self.state + 0x9E3779B97F4A7C15) & _BITS
        return (_mix(self.state) >> 11) / float(1 << 53)


def born(seed: int) -> dict:
    """The traits a Mochi of this seed is born with (spec `mind.traits`): a factor drawn evenly
    on the logarithm between its bounds, `sunny` evenly between its bounds, a taste for each
    kind of toy. The draw is the spec's (`mind.traits.draw`): one number a trait in the order
    of the table, then one a kind of toy."""
    chance = Seeded(seed, int(SPEC["mind"]["traits"]["draw"]["stream"]))
    out = {}
    for name, rule in TRAITS.items():
        low, high = float(rule["low"]), float(rule["high"])
        if name == "sunny":
            out[name] = low + chance.uniform() * (high - low)
        elif name == "taste":
            out[name] = [float(np.exp(np.log(low) + chance.uniform() * (np.log(high) - np.log(low))))
                         for _ in TASTED]
        else:
            out[name] = float(np.exp(np.log(low) + chance.uniform() * (np.log(high) - np.log(low))))
    return out


def made_up(rng: np.random.Generator, bands: int = 13, frames: int = 24) -> np.ndarray:
    """A made-up sound: a smooth pattern of `bands` bands over `frames` frames."""
    rough = rng.normal(size=(6, bands))
    at = np.linspace(0.0, 5.0, frames)
    low = np.floor(at).astype(int).clip(0, 4)
    w = (at - low)[:, None]
    return 3.0 * (rough[low] * (1 - w) + rough[low + 1] * w)
