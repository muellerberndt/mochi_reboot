"""``cadence.stream.Trace`` in the core: the working trace of a range, kept per stream, its decay,
amplitude and learned gain (``hearing``), and the neurons it reads (``hidden``) and stimulates
(``glow``). A trace resting on a device leaves it first (the host's arrays cross); a trace
before its first ``reset`` (its construction's) holds no streams, and so does one after
``Brain.reset``, which resets it to no stream (``trace`` and ``last`` of shape ``(0, hidden)``,
``cold`` empty): the next moment's batch begins it afresh. What a moment changes in place
crosses as a copy, so a kept state stays as it was taken.

A replay and a forecast hold the arrays aside (``arrays``, which ``Brain._held_traces`` copies)
and set them back afterwards (``cadence.generic._restore_traces``, a function of the module:
``_restore_traces`` here is its share for one trace, the arrays set back as they were held)."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any

import numpy as np

from cadence import generic
from cadence.stream import Trace, columns

CLASS = Trace


def _held(held: Any, name: str, cols: int, dtype: Any = np.float64) -> np.ndarray:
    """A copy of ``held.name``, or no streams before the first ``reset``."""
    value = held.__dict__.get(name)
    if value is None:
        return np.zeros((0, cols) if cols >= 0 else 0, dtype=dtype)
    return np.array(value, dtype=dtype)


def state_of(held: Trace) -> dict[str, Any]:
    held.leave_device()
    n = len(held.hidden)
    return {
        "config.decay": np.float64(held.decay),
        "config.amplitude": np.float64(held.amplitude),
        "hearing": np.float64(held.hearing),
        "glow": np.asarray(held.glow, dtype=np.int64),
        "hidden": np.asarray(held.hidden, dtype=np.int64),
        "trace": _held(held, "trace", n),
        "last": _held(held, "last", n),
        "cold": _held(held, "cold", -1, bool),
    }


def restore(held: Trace, state: dict[str, Any]) -> None:
    held.leave_device()
    held.decay = float(state["config.decay"])
    held.amplitude = float(state["config.amplitude"])
    held.hearing = float(state["hearing"])
    held.glow = np.array(state["glow"], dtype=np.int64)
    held.hidden = np.array(state["hidden"], dtype=np.int64)
    held._glow_columns = columns(held.glow)
    held._hidden_columns = columns(held.hidden)
    held.trace = np.array(state["trace"], dtype=np.float64)
    held.last = np.array(state["last"], dtype=np.float64)
    held.cold = np.array(state["cold"], dtype=bool)


def _reset(batch: int, rows: Any = None) -> dict[str, Any]:
    out: dict[str, Any] = {"batch": np.int64(batch)}
    if rows is not None:
        rows = np.array(rows)
        out["rows"] = rows if rows.dtype == bool else rows.astype(np.int64)
    return out


def _activation(state: Any) -> dict[str, Any]:
    return {"activation": np.atleast_2d(np.array(state.activation, dtype=np.float64))}


def _drive(drive: Any, moment: Any = None) -> dict[str, Any]:
    return {"drive": np.array(drive, dtype=np.float64)}


def _array(name: str) -> Any:
    return lambda value: {name: np.array(value, dtype=np.float64)}


def _arrays(value: Any) -> dict[str, Any]:
    """What ``arrays`` gives and ``_restore_traces`` takes: the arrays by name, as copies."""
    return {name: np.array(held, dtype=bool if name == "cold" else np.float64)
            for name, held in value.items()}


def _reside(kernel: Any) -> dict[str, Any]:
    return {"kernel": np.bool_(kernel is not None)}


def _restore_traces(held: Any, values: Any) -> None:
    """The share of ``cadence.generic._restore_traces`` that is one trace's: each array
    ``Brain._held_traces`` held, set back."""
    for name, value in values.items():
        setattr(held, name, value)


def outside(cls: type) -> tuple[Any, Any]:
    """The owner of ``_restore_traces`` for a harness, which wraps a function whose first
    argument is the part, and the ``recording`` hook that routes the brain's calls there: the
    library's ``_restore_traces`` then sets back each trace of class ``cls`` through the
    recorded function and every other as it does."""
    owner = SimpleNamespace(_restore_traces=_restore_traces)

    def recording() -> None:
        recorded = owner._restore_traces
        if recorded is _restore_traces:  # a check of other methods
            return
        library = generic._restore_traces

        def routed(held: Any) -> None:
            for trace, values in held:
                if type(trace) is cls:
                    recorded(trace, values)
                else:
                    library([(trace, values)])

        generic._restore_traces = routed

    return owner, recording


OUTSIDE, recording = outside(Trace)
OWNERS = {"_restore_traces": OUTSIDE}

METHODS = {
    "reset": (_reset, lambda value: {}),
    "update": (_activation, lambda value: {}),
    "_source_activation": (_activation, _array("activation")),
    "stimulate": (_drive, _array("drive")),
    "stimulus": (_drive, _array("drive")),
    "arrays": (lambda: {}, _arrays),
    "_restore_traces": (_arrays, lambda value: {}),
    "reside": (_reside, lambda value: {}),
}
