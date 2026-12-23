"""``cadence.space.map.Map`` in the core: the map of things with its learned physics and its
surprise, the graph it settles on, and what a moment, the questions and the inventory read and
write.

The state holds the map's settings and the arrays its rules fix (codes, cell middles, the bump's
grid and shares), its carried state (``potential``, ``clock``, ``lost``, ``doubt``, ``reading``,
what each report sensed and what the camera saw around it, the last identity given, the work
counted), with physics its settings, lessons and motion records (``motion.at`` and
``motion.value``: each cell and unit that holds a record, and the record), and with surprise
the cells' surprise as its own part holds it (``surprise.``, ``parts.surprise``).

The graph crosses in one of two forms. A map whose synapses fit dense blocks settles in the
compiled kernel: ``graph.blocked`` and the plain graph's arrays as ``compiled._graph_arrays``
makes them, ``flat`` by its non-zero entries. A larger map settles synapse by synapse
(``Brain._run_numpy``): its wiring is the one ``Map.__init__`` lays (``held`` to the sheet cell
to cell, the sheet to ``where`` and to ``what``), which is checked here, so the state names the
one weight, the bias, the neuron rule, the apical compartment's numbers and the order the plain
graph's synapses are summed in (``graph.in_order``: SciPy's CSR product, in order from zero;
without SciPy NumPy's ``add.reduceat``).

``lit``, a function of places, crosses as the places it was asked about and its answers, call
by call (``calling`` records them): the core asks the same questions in the same order and is
refused where it asks another.
"""

from __future__ import annotations

from collections.abc import Callable
from typing import Any

import numpy as np

from cadence import compiled
from cadence.space.map import Map
from . import surprise as surprise_part

CLASS = Map
EMPTY = ("near", "clear", "keep")
SENSES = ("seen", "heard", "felt")
STATES = ("seen", "heard", "felt", "held", "near", "moving", "not known where")
GRAPH = ("flat", "pairs", "flat_apical", "apical_pairs", "starts", "pair_pre", "pair_post",
         "offset", "freezable", "bias", "dt", "slope", "threshold", "rest", "leak", "has_apical",
         "pool_of", "pool_index", "pool_starts", "pool_run", "fraction", "floor2", "tiny")
PHYSICS_REALS = ("noise", "surprise", "settled", "prior")
PHYSICS_COUNTS = ("line", "every", "horizon", "reports")


def _looked(held: Map) -> int:
    """The places the camera is asked about around one place (``Map._looks``)."""
    return 81 if held.margin else 1


def _records(motion: np.ndarray) -> dict[str, Any]:
    """The motion records by the cells and units that hold one: every record with an entry that
    is not +0.0, by its place in the sheet (cell times width plus unit), and the record."""
    rows = np.ascontiguousarray(motion, dtype=np.float64).reshape(-1, motion.shape[-1])
    at = np.flatnonzero(rows.view(np.uint64).any(axis=1))
    return {"motion.at": at.astype(np.int64), "motion.value": rows[at].copy()}


def _motion(state: dict[str, Any], shape: tuple[int, ...]) -> np.ndarray:
    """``_records`` back as the whole array."""
    out = np.zeros(shape)
    out.reshape(-1, shape[-1])[np.asarray(state["motion.at"], dtype=np.intp)] = np.asarray(
        state["motion.value"], dtype=np.float64).reshape(-1, shape[-1])
    return out


def _blocks(held: Map) -> dict[str, Any]:
    """A map that fits dense blocks: the plain graph's arrays for the compiled settle."""
    arrays = dict(zip(GRAPH, compiled._graph_arrays(held._plain), strict=True))
    flat = np.asarray(arrays.pop("flat"), dtype=np.float64)
    if arrays.pop("flat_apical") is not flat or arrays["has_apical"]:
        raise ValueError("the core settles a map's plain graph, with no apical compartment")
    # a plain graph's one pool fraction (the kernels take one a pool), as the number it is
    arrays["fraction"] = np.float64(np.asarray(arrays["fraction"], dtype=np.float64).reshape(-1)[0])
    at = np.flatnonzero(flat.view(np.uint64))  # every entry that is not +0.0
    out: dict[str, Any] = {"graph.blocked": np.bool_(True),
                           "graph.flat.size": np.int64(flat.size),
                           "graph.flat.at": at.astype(np.int64),
                           "graph.flat.value": flat[at].copy()}
    for name, value in arrays.items():
        held_value = np.asarray(value)
        out[f"graph.{name}"] = held_value.copy() if held_value.ndim else held_value[()]
    return out


def _wiring(held: Map) -> dict[str, Any]:
    """A map settled synapse by synapse: its wiring checked against the one the core lays, and
    the numbers the settle reads beside it."""
    from cadence import fused, sparse
    from cadence.brain import _APICAL_TINY

    plain, cued = held._plain, held.graph
    run, d, count = held._runs, held.width, held.count
    whole = held.connectome
    source = np.arange(run["held"].start, run["held"].stop, dtype=np.int64)
    sheet = np.arange(run["map"].start, run["map"].stop, dtype=np.int64)
    where = np.arange(run["where"].start, run["where"].stop, dtype=np.int64)
    what = np.arange(run["what"].start, run["what"].stop, dtype=np.int64)
    # the synapses in the connectome's order (by receiving neuron, then by sending neuron):
    # held to the sheet cell to cell, a cell's units to its ``where``, a unit's cells to its
    # ``what``
    pre = np.concatenate([source, sheet, sheet.reshape(count, d).T.ravel()])
    post = np.concatenate([sheet, np.repeat(where, d), np.repeat(what, count)])
    pools = np.full(whole.n, -1, dtype=np.int64)
    pools[run["reference"]] = np.arange(d)
    pools[run["map"]] = np.tile(np.arange(d), count)
    apical = cued.apical
    if (whole.n != held.neurons or not np.array_equal(whole.pre, pre)
            or not np.array_equal(whole.post, post) or plain.apical is not None
            or apical is None or not np.array_equal(apical.synapses, np.isin(post, sheet))
            or not np.array_equal(apical.groups, pools) or apical.pool_fractions is not None):
        raise ValueError("the core settles a map on the wiring Map lays: held to the sheet, the "
                         "sheet to where and to what, a pool a unit")
    weights = np.asarray(plain._weights, dtype=np.float64)
    weight = float(weights[0])
    if not ((weights == weight).all() and np.array_equal(weights, cued._weights)
            and weight > 0 and np.frexp(weight)[0] == 0.5):
        # a power of two: a synapse's product is exact, so a fused sum and a plain one agree
        raise ValueError("the core settles a map whose synapses share one weight, a power of two")
    if not np.array_equal(plain.bias, cued.bias):
        raise ValueError("the core settles a map whose two graphs share their bias")
    if held._model.adaptation is not None:
        raise ValueError("the core settles a map whose neurons hold no adaptation")
    dt, slope, threshold, rest, leak, _, _ = fused._rule(held._model)
    bias = np.ascontiguousarray(plain.bias, dtype=np.float64)
    at = np.flatnonzero(bias.view(np.uint64))  # every entry that is not +0.0
    return {"graph.blocked": np.bool_(False), "graph.neurons": np.int64(whole.n),
            "graph.weight": np.float64(weight),
            "graph.in_order": np.bool_(sparse._csr_type() is not None),
            "graph.bias.at": at.astype(np.int64), "graph.bias.value": bias[at].copy(),
            "graph.dt": np.float64(dt), "graph.slope": np.float64(slope),
            "graph.threshold": np.float64(threshold), "graph.rest": np.float64(rest),
            "graph.leak": np.float64(leak), "graph.fraction": np.float64(apical.fraction),
            "graph.floor": np.float64(apical.floor), "graph.tiny": np.float64(_APICAL_TINY)}


def _graph(held: Map) -> dict[str, Any]:
    if held._plain.backend != "cpu" or held.graph.backend != "cpu":
        raise ValueError("the core settles a map's graph on the CPU")
    blocked = held._plain._fused_blocks() is not None
    if blocked and not (compiled.available() and held._plain._solves_alone()):
        raise ValueError("the core settles a map of dense blocks in the compiled kernel")
    out = _blocks(held) if blocked else _wiring(held)
    out["graph.runs"] = compiled.runs_of(held._runs)
    return out


def state_of(held: Map) -> dict[str, Any]:
    if held.read != "settled":
        raise ValueError("the core reads a map as its moment settled it (read='settled'): where "
                         "and what, side by side")
    nx, ny = held.cells
    looked = _looked(held)
    out: dict[str, Any] = {
        "plane": np.array(held.plane, dtype=np.float64),
        "cells": np.array([nx, ny], dtype=np.int64),
        "width": np.int64(held.width),
        "values": np.array([s.stop - s.start for s in held.values.values()], dtype=np.int64),
        "level": np.float64(held.level), "empty": np.int64(EMPTY.index(held.empty)),
        "reach": np.float64(held.reach), "step": np.float64(held.step),
        "stride": np.float64(held.stride), "margin": np.float64(held.margin),
        "floor": np.float64(held._floor), "trace": np.bool_(held.trace),
        "codes": held.codes.copy(), "centers": held.centers.copy(), "low": held._low.copy(),
        "size": held.size.copy(), "offsets": Map._OFFSETS.copy(),
        "density": Map._DENSITY.copy(),
        "potential": held.potential.copy(), "clock": held.clock.copy(),
        "lost": held.lost.copy(), "doubt": held.doubt.copy(), "reading": held.reading.copy(),
        "sensed.kind": np.array([k for k, _ in held._sensed], dtype=np.int64),
        "sensed.sense": np.array([SENSES.index(s) for _, s in held._sensed], dtype=np.int64),
        "views.place": np.array([p for p, _ in held._views], dtype=np.float64).reshape(-1, 2),
        "views.seen": np.array([f for _, f in held._views], dtype=bool).reshape(
            len(held._views), looked),
        "identity": np.float64(getattr(held, "_identity", 0.0)),
        "work": np.array([held.work["moments"], held.work["questions"]], dtype=np.int64),
    }
    ph = held.physics
    if ph is not None:
        out.update({f"physics.{k}": np.float64(getattr(ph, k)) for k in PHYSICS_REALS})
        out.update({f"physics.{k}": np.int64(getattr(ph, k)) for k in PHYSICS_COUNTS})
        out["physics.learning"] = np.bool_(ph.learning)
        out["physics.stats"] = ph.stats.copy()
        out["physics.estimate"] = ph.estimate.copy()
        out.update(_records(held.motion))
    if held.surprise is not None:  # as the surprise's own part holds it
        out.update({f"surprise.{k}": v for k, v in surprise_part.state_of(held.surprise).items()})
    out.update(_graph(held))
    return out


def restore(held: Map, state: dict[str, Any]) -> None:
    """The carried state onto ``held`` (a map of the same settings): its settings and the arrays
    they fix stay as they are."""
    for name in ("potential", "clock", "lost", "doubt", "reading"):
        value = np.array(state[name], dtype=np.float64)
        if value.shape != getattr(held, name).shape:
            raise ValueError(f"the map's {name!r} does not fit its cells")
        setattr(held, name, value)
    held._sensed = [(int(k), SENSES[int(s)])
                    for k, s in zip(state["sensed.kind"], state["sensed.sense"], strict=True)]
    held._views = [(np.array(p, dtype=np.float64), np.array(f, dtype=bool))
                   for p, f in zip(state["views.place"], state["views.seen"], strict=True)]
    held._identity = float(state["identity"])
    held.work = {"moments": int(state["work"][0]), "questions": int(state["work"][1])}
    ph = held.physics
    if ph is not None:
        ph.learning = bool(state["physics.learning"])
        ph.stats = np.array(state["physics.stats"], dtype=np.float64).reshape(10)
        ph.estimate = np.array(state["physics.estimate"], dtype=np.float64).reshape(4)
        ph.fit()
        held.motion = _motion(state, held.motion.shape)
    if held.surprise is not None:
        surprise_part.restore(held.surprise, {k[len("surprise."):]: v for k, v in state.items()
                                              if k.startswith("surprise.")})


class Camera:
    """``lit`` as it was asked: each call's places and the answers, in order."""

    def __init__(self, lit: Callable[[np.ndarray], Any]) -> None:
        self.lit = lit
        self.asked: list[np.ndarray] = []
        self.answers: list[np.ndarray] = []

    def __call__(self, points: np.ndarray) -> Any:
        places = np.array(points, dtype=np.float64).reshape(-1, 2)
        answer = self.lit(points)
        self.asked.append(places)
        self.answers.append(np.asarray(answer, dtype=bool).reshape(len(places)).copy())
        return answer

    def named(self) -> dict[str, Any]:
        bounds = np.zeros(len(self.asked) + 1, dtype=np.int64)
        bounds[1:] = np.cumsum([len(p) for p in self.asked])
        return {"lit.kind": np.int64(2),
                "lit.points": (np.concatenate(self.asked) if self.asked
                               else np.zeros((0, 2))),
                "lit.bounds": bounds,
                "lit.seen": (np.concatenate(self.answers) if self.answers
                             else np.zeros(0, dtype=bool))}


def reports(held: Map, seen: Any = (), heard: Any = (), felt: Any = ()) -> dict[str, Any]:
    """A moment's reports as the core reads them, in the order ``Map.moment`` takes them: each
    one's kind, place, sense, and the amounts it names on the value units (``named`` flags
    them)."""
    valued = held.width - held.units
    kinds, places, senses, amounts, named = [], [], [], [], []
    for sense, given in zip(SENSES, (seen, heard, felt), strict=True):
        for report in given:
            kind, place, *_ = report
            kinds.append(int(kind))
            places.append(np.asarray(place, dtype=np.float64).reshape(2))
            senses.append(SENSES.index(sense))
            row, flags = np.zeros(valued), np.zeros(valued, dtype=bool)
            for group, code in held._said(report).items():
                run = held.values[group]
                row[run.start - held.units:run.stop - held.units] = code
                flags[run.start - held.units:run.stop - held.units] = True
            amounts.append(row)
            named.append(flags)
    count = len(kinds)
    return {"reports.kind": np.array(kinds, dtype=np.int64),
            "reports.place": np.array(places, dtype=np.float64).reshape(count, 2),
            "reports.sense": np.array(senses, dtype=np.int64),
            "reports.values": np.array(amounts, dtype=np.float64).reshape(count, valued),
            "reports.named": np.array(named, dtype=bool).reshape(count, valued)}


def calling(held: Map, method: str, args: tuple[Any, ...], kwargs: dict[str, Any]
            ) -> tuple[tuple[Any, ...], dict[str, Any], Callable[[], dict[str, Any]]]:
    """Before a call: ``lit`` wrapped so its questions and answers are kept, and what the call's
    arguments need of the map (its values' units, a group's place among its groups); after it,
    those as named arguments."""
    if method == "where_is_value":
        group = kwargs["group"] if "group" in kwargs else args[0]
        if group not in held.values:
            raise ValueError(f"no group {group!r} of values on this map")
        at = np.int64(list(held.values).index(group))
        return args, kwargs, lambda: {"group": at}
    if method != "moment":
        return args, kwargs, dict
    names = ("seen", "heard", "felt", "lit")
    given = {**dict(zip(names, args, strict=False)), **kwargs}
    told = reports(held, given.get("seen", ()), given.get("heard", ()), given.get("felt", ()))
    lit = given.get("lit")
    camera = Camera(lit) if callable(lit) else None
    if camera is not None:
        given["lit"] = camera
    if lit is None:
        told["lit.kind"] = np.int64(0)
    elif camera is None:
        told["lit.kind"] = np.int64(1)
        told["lit.flags"] = np.asarray(lit, dtype=bool).reshape(held.count).copy()

    def after() -> dict[str, Any]:
        return {**told, **(camera.named() if camera is not None else {})}

    return (), given, after


def _none(*args: Any, **kwargs: Any) -> dict[str, Any]:
    return {}


def _thing_at(place: Any = None, within: Any = None, *, cells: Any = None,
              body: Any = (0.0, 0.0), heading: float = 0.0) -> dict[str, Any]:
    out: dict[str, Any] = {"body": np.asarray(body, dtype=np.float64).reshape(2),
                           "heading": np.float64(heading)}
    if place is not None:
        out["place"] = np.asarray(place, dtype=np.float64).reshape(2)
    if within is not None:
        out["within"] = np.float64(within)
    if cells is not None:
        out["cells"] = np.asarray(cells, dtype=bool).ravel().copy()
    return out


def _thing(value: dict[str, Any] | None) -> dict[str, Any]:
    if value is None:
        return {"found": np.bool_(False)}
    values = [np.asarray(v, dtype=np.float64) for v in value["values"].values()]
    return {"found": np.bool_(True), "kind": np.int64(value["kind"]),
            "values": np.concatenate(values) if values else np.zeros(0),
            "place": np.asarray(value["place"], dtype=np.float64),
            "bearing": np.float64(value["bearing"]), "distance": np.float64(value["distance"])}


def _things(value: list[dict[str, Any]]) -> dict[str, Any]:
    n = len(value)
    cells = [np.asarray(t["cells"], dtype=np.int64) for t in value]
    pieces = [len(p) for t in value for p in t["pieces"]]
    groups = max((len(t.get("values", {})) for t in value), default=0)
    out: dict[str, Any] = {
        "things.kind": np.array([t["kind"] for t in value], dtype=np.int64),
        "things.state": np.array([STATES.index(t["state"]) for t in value], dtype=np.int64),
        "things.since": np.array([-1 if t["since"] is None else t["since"] for t in value],
                                 dtype=np.int64),
        "things.place": np.array([np.full(2, np.nan) if t["place"] is None else t["place"]
                                  for t in value], dtype=np.float64).reshape(n, 2),
        "things.cells": np.concatenate(cells) if cells else np.zeros(0, dtype=np.int64),
        "things.cell_bounds": np.concatenate([[0], np.cumsum([len(c) for c in cells])]).astype(
            np.int64),
        "things.pieces": np.array([len(t["pieces"]) for t in value], dtype=np.int64),
        "things.piece_sizes": np.array(pieces, dtype=np.int64),
        "things.moving": np.array(["velocity" in t for t in value], dtype=bool),
        "things.velocity": np.array([t.get("velocity", np.zeros(2)) for t in value],
                                    dtype=np.float64).reshape(n, 2),
        "things.values": np.array([[-1 if v is None else v for v in t.get("values", {}).values()]
                                   for t in value], dtype=np.int64).reshape(n, groups),
    }
    return out


def _forecast(value: Map) -> dict[str, Any]:
    out = {name: getattr(value, name).copy()
           for name in ("potential", "clock", "lost", "doubt", "reading")}
    if value.physics is not None:
        out.update(_records(value.motion))
    return out


def _places(value: Any) -> dict[str, Any]:
    return {"places": np.array(value, dtype=np.float64).reshape(-1, 2)}


def _what_is_at(place: Any = None, within: Any = None, *, cells: Any = None) -> dict[str, Any]:
    out: dict[str, Any] = {}
    if place is not None:
        out["place"] = np.asarray(place, dtype=np.float64).reshape(2)
    if within is not None:
        out["within"] = np.float64(within)
    if cells is not None:
        out["cells"] = np.asarray(cells, dtype=bool).ravel().copy()
    return out


METHODS = {
    "moment": (_none, lambda value: {}),
    "observation": (_none, lambda value: {"observation": np.array(value, dtype=np.float64)}),
    "things": (_none, _things),
    "where_is": (lambda kind: {"kind": np.int64(kind)}, _places),
    "what_is_at": (_what_is_at, lambda value: {"kind": np.int64(-1 if value is None else value)}),
    # the group crosses as its place among the map's groups (``calling``)
    "where_is_value": (lambda group, value: {"value": np.int64(value)}, _places),
    "thing_at": (_thing_at, _thing),
    "sheet": (lambda kind=None: {} if kind is None else {"kind": np.int64(kind)},
              lambda value: {"sheet": np.asarray(value, dtype=np.float64)}),
    "forecast": (lambda moments=1: {"moments": np.int64(moments)}, _forecast),
    "moves": (lambda expected: {"expected": np.asarray(expected, dtype=np.float64).copy()},
              lambda value: {"moves": np.asarray(value, dtype=np.float64)}),
}
