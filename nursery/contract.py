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
