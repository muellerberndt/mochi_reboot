"""``cadence.memories.EpisodicRecords`` in the core (``memory_choice=True``): the episodic
records whose vote joins the choice. The place records are the brain's associative store
(``hippocampus``) and cross with the records under ``place.*`` (as ``synaptic`` crosses them);
in a brain's state they are the hippocampus's, and the records cross without them. Beside
them: the settings (``config.share``, ``config.extinction``, ``config.steps``,
``config.demonstrations``), the place key's width and the motor slots' offsets, the trust in
each read where it is learned, the context records (``temporal.*``) and the direct payments
(``paid.*``), every stream's ``context``, ``decision``, ``trace`` and ``pending`` where it
holds one, and the paths as padded arrays with each stream's length (``path.*``).

The core holds the records of the school's composition: a temporal context, an extinction
threshold with its store, no hold, the place records keyed without a separator. Another is
refused with the reason."""

from __future__ import annotations

from typing import Any

import numpy as np

from cadence.memories import EpisodicRecords
from . import synaptic

CLASS = EpisodicRecords
STREAMS = ("context", "decision", "trace", "pending")
STORES = ("place", "temporal", "paid")  # a held read's store, by its place


def _refused(records: EpisodicRecords) -> None:
    if records.hold is not None:
        raise ValueError("the core holds no memory_context_hold")
    if records.temporal is None:
        raise ValueError("the core holds episodic records with a temporal context "
                         "(memory_context)")
    if records.paid is None or not records.extinction:
        raise ValueError("the core holds episodic records with an extinction threshold "
                         "(memory_extinction)")
    if any(store.separator is not None
           for store in (records.place, records.temporal, records.paid)):
        raise ValueError("the core holds episodic records keyed without a separator")
    if any(entry[0] is None for path in records.paths for entry in path):
        raise ValueError("the core holds a path whose decisions hold their context keys")


def _paths(records: EpisodicRecords) -> dict[str, Any]:
    width, motor = records.width, records.motor
    slots = len(records.offsets)
    streams = len(records.paths)
    longest = max((len(path) for path in records.paths), default=0)
    keys = np.zeros((streams, longest, width + motor))
    observations = np.zeros((streams, longest, width))
    actions = np.zeros((streams, longest, slots) if slots > 1 else (streams, longest),
                       dtype=np.int64)
    rewards = np.zeros((streams, longest))
    received = np.zeros((streams, longest), bool)
    guesses = np.zeros((streams, longest))
    for row, path in enumerate(records.paths):
        for index, (key, action, observation, reward, known, guess) in enumerate(path):
            keys[row, index] = key
            actions[row, index], observations[row, index] = action, observation
            rewards[row, index], received[row, index] = reward, known
            guesses[row, index] = guess
    return {"path.lengths": np.array([len(path) for path in records.paths], dtype=np.int64),
            "path.keys": keys, "path.actions": actions, "path.observations": observations,
            "path.rewards": rewards, "path.received": received, "path.guess": guesses}


def state_of(records: EpisodicRecords) -> dict[str, Any]:
    _refused(records)
    out: dict[str, Any] = {
        "config.share": np.float64(records.share),
        "config.extinction": np.float64(records.extinction),
        "config.steps": np.int64(records.steps),
        "config.demonstrations": np.float64(records.demonstrations),
        "width": np.int64(records.width),
        "offsets": np.asarray(records.offsets, dtype=np.int64),
    }
    if records.trust is not None:
        out["trust"] = np.array(records.trust, dtype=np.float64)
    for name in ("temporal", "paid"):
        for key, value in synaptic.state_of(getattr(records, name)).items():
            out[f"{name}.{key}"] = value
    for name in STREAMS:
        held = getattr(records, name)
        if held is not None:
            out[name] = np.array(held, dtype=np.float64)
    out.update(_paths(records))
    for key, value in synaptic.state_of(records.place).items():
        out[f"place.{key}"] = value
    return out


def _under(state: dict[str, Any], prefix: str) -> dict[str, Any]:
    lead = prefix + "."
    return {k[len(lead):]: v for k, v in state.items() if k.startswith(lead)}


def restore(records: EpisodicRecords, state: dict[str, Any]) -> None:
    """The trust, the stores, the streams and the paths onto records of the same settings;
    the place records where the state holds them."""
    _refused(records)
    for name in ("config.share", "config.extinction", "config.steps", "config.demonstrations",
                 "width", "offsets"):
        if not np.array_equal(np.asarray(state[name]), np.asarray(state_of(records)[name])):
            raise ValueError(f"{name}: episodic records of other settings")
    records.trust = np.array(state["trust"], dtype=np.float64) if "trust" in state else None
    synaptic.restore(records.temporal, _under(state, "temporal"))
    synaptic.restore(records.paid, _under(state, "paid"))
    place = _under(state, "place")
    if place:
        synaptic.restore(records.place, place)
    for name in STREAMS:
        setattr(records, name,
                np.array(state[name], dtype=np.float64) if name in state else None)
    lengths = np.asarray(state["path.lengths"], dtype=np.int64)
    keys, actions = state["path.keys"], state["path.actions"]
    observations, rewards = state["path.observations"], state["path.rewards"]
    received, guesses = state["path.received"], state["path.guess"]
    records.paths = [
        [(np.array(keys[row, k], dtype=float), np.array(actions[row, k], dtype=np.int64),
          np.array(observations[row, k], dtype=float), float(rewards[row, k]),
          bool(received[row, k]), float(guesses[row, k])) for k in range(int(length))]
        for row, length in enumerate(lengths)]


# -- the calls as they cross

def _rows(value: Any) -> np.ndarray:
    return np.array(value, dtype=np.float64)


def _reads(reads: Any) -> dict[str, Any]:
    return {f"reads.{k}": _rows(read) for k, read in enumerate(reads)}


def _keyed(code: Any, key: Any = None, name: str = "key") -> dict[str, Any]:
    out = {"code": _rows(code)}
    if key is not None:
        out[name] = _rows(key)
    return out


def _chose(reads: Any, action: Any, p: Any, weight: Any = None) -> dict[str, Any]:
    out = {**_reads(reads), "action": np.asarray(action, dtype=np.int64)}
    if p is not None:
        out["p"] = _rows(p)
    if weight is not None:
        out["weight"] = _rows(weight).reshape(-1)
    return out


def _decide(place: Any, key: Any, action: Any, guess: Any = None,
            code: Any = None) -> dict[str, Any]:
    out = {"place": _rows(place), "action": np.asarray(action, dtype=np.int64)}
    if key is not None:
        out["key"] = _rows(key)
    if guess is not None:
        out["guess"] = _rows(guess).reshape(-1)
    return out


def _outcome(observations: Any, action: Any, reward: Any, done: Any, learned: Any, *,
             gamma: float, woken: bool = False, salience: Any = None) -> dict[str, Any]:
    out = {"observations": _rows(observations), "action": np.asarray(action, dtype=np.int64),
           "reward": _rows(reward).reshape(-1), "done": np.asarray(done, dtype=bool),
           "learned": np.asarray(learned, dtype=bool), "gamma": np.float64(gamma),
           "woken": np.bool_(woken)}
    if salience is not None:
        out["salience"] = _rows(salience).reshape(-1)
    return out


def _held(observations: Any, keys: Any, action: Any, memory: Any = None) -> dict[str, Any]:
    out = {"observations": _rows(observations), "action": np.asarray(action, dtype=np.int64)}
    if keys is not None:
        out["keys"] = _rows(keys)
    return out


def _remember(observations: Any, keys: Any, action: Any, value: Any, streams: Any,
              salience: Any = None) -> dict[str, Any]:
    out = {"observations": _rows(observations), "action": np.asarray(action, dtype=np.int64),
           "value": _rows(value).reshape(-1), "streams": np.asarray(streams, dtype=bool)}
    if keys is not None:
        out["keys"] = _rows(keys)
    if salience is not None:
        out["salience"] = _rows(salience).reshape(-1)
    return out


def _reset(batch: int, rows: Any = None) -> dict[str, Any]:
    out: dict[str, Any] = {"batch": np.int64(batch)}
    if rows is not None:
        given = np.asarray(rows)
        out["rows"] = (np.flatnonzero(given) if given.dtype == bool else given).astype(np.int64)
    return out


def _learn_trust(delta: Any, done: Any, *, rate: float, decay: float) -> dict[str, Any]:
    return {"delta": _rows(delta).reshape(-1), "done": np.asarray(done, dtype=bool),
            "rate": np.float64(rate), "decay": np.float64(decay)}


def calling(records: EpisodicRecords, method: str, args: tuple[Any, ...],
            kwargs: dict[str, Any]) -> tuple[tuple[Any, ...], dict[str, Any], Any]:
    """``held``'s store crosses by its place among the records' stores (none for the
    records' expectation)."""
    if method != "held":
        return args, kwargs, dict
    memory = args[3] if len(args) > 3 else kwargs.get("memory")
    if memory is None:
        return args, kwargs, dict
    found = [k for k, name in enumerate(STORES) if getattr(records, name) is memory]
    return args, kwargs, lambda: {"store": np.int64(found[0])}


def _none(value: Any) -> dict[str, Any]:
    return {}


METHODS: dict[str, tuple[Any, Any]] = {
    "key": (lambda code: {"code": _rows(code)}, lambda value: {"key": _rows(value)}),
    "keyed": (lambda code, context: _keyed(code, context, "context"),
              lambda value: {"key": _rows(value)}),
    "reads": (_keyed, lambda value: {f"read.{k}": _rows(v) for k, v in enumerate(value)}),
    "vote": (_keyed, lambda value: {"vote": _rows(value)}),
    "weigh": (_reads, lambda value: {"vote": _rows(value)}),
    "expected": (_reads, lambda value: {"expected": _rows(value)}),
    "chose": (_chose, _none),
    "learn_trust": (_learn_trust, _none),
    "fade": (lambda decay, done: {"decay": np.float64(decay),
                                  "done": np.asarray(done, dtype=bool)}, _none),
    "decide": (_decide, _none),
    "received": (lambda reward: {"reward": _rows(reward).reshape(-1)}, _none),
    "outcome": (_outcome, _none),
    "held": (_held, lambda value: {"held": _rows(value).reshape(-1)}),
    "remember": (_remember, _none),
    "reset": (_reset, _none),
}
