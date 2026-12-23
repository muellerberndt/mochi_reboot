"""``cadence.stream.Recall`` in the core: the recall memory with its heads, as a moment runs it
on the host. Its settings, the regions it reads and drives, every head's maps, each stream's
slots with their depths, the learned worth, the moment it addressed, the reads it held and the
reads an outcome pays.

The core holds the memory of a composed brain with a slot's strength: one event per slot
(``window`` 1), no command in a slot, no read of when, no gains on tokens, the cortex and the
keys as they are, no region of the read's match (``sense``), and the host's path (a memory
the compiled moment reads is refused). With ``strength`` it holds ``importance``,
``consolidation`` and ``match``. ``state_of`` refuses another.

The products a read reuses within an operation (``_contents``, ``_content_keys``) and the room
behind the slots (``_rooms``) change no number a method returns or leaves, and are no state
here: ``scope`` says whether an operation is in progress, which is what ``_enter`` answers on.
"""

from __future__ import annotations

import sys
from typing import Any

import numpy as np

from cadence import stream
from cadence.resident import _Moment
from cadence.stream import Recall

CLASS = Recall
FLOATS = ("amplitude", "temperature", "recency", "address", "address_reward", "position_reward",
          "position_rate", "slope", "again", "kept", "importance_most", "consolidation", "match")
INTEGERS = ("capacity", "heads", "position")
SWITCHES = ("next", "boundary", "anchor", "relative", "drive_gain", "strength", "importance")
KINDS = ("address", "position", "anchor", "relative", "slope", "grid")
PORTS = ("recall", "next")
MOMENT = _Moment._fields  # event, cortex, address, key, inputs
STREAMS = ("keys", "values", "nexts", "held", "previous", "ended", "past", "acted", "told",
           "focus")
# the two counts as the class defines them, read before a check wraps them (``recording``)
COUNTS = {name: Recall.__dict__[name] for name in ("slots", "streams")}
# the reads an outcome pays and releases (``importance``), each held or None
PAID = (("credit.read", "_read_credit"), ("credit.acted", "_acted_credit"),
        ("attention.read", "_read_attention"), ("attention.acted", "_acted_attention"))


def _held(memory: Recall) -> None:
    """The memory is one the core holds (the module's text), or ``ValueError``."""
    beside = [name for name, given in (
        ("window", memory.window != 1), ("action", memory.action), ("when", memory.when),
        ("gain", bool(memory.gain)), ("tokens", memory.tokens is not None),
        ("cortex_norm", memory.cortex_norm), ("key_norm", memory.key_norm),
        ("sense", bool(memory.sense)),
        ("reads routed to other regions", bool(memory.__dict__.get("_local_address_routes"))),
        ("a device", memory.__dict__.get("_device") is not None),
        ("maps on a device", not isinstance(memory.head_maps[0][0], np.ndarray)),
    ) if given]
    if memory.__dict__.get("compiled_moment", False) and memory.heads == 1 and not memory.strength:
        beside.append("the compiled moment")
    if beside:
        raise ValueError(f"the core holds the recall memory without {', '.join(beside)}")


def _maps(memory: Recall, kind: str) -> list[tuple[np.ndarray, np.ndarray, np.ndarray]]:
    return list(memory.head_maps if kind == "address" else getattr(memory, f"{kind}_maps"))


Synapses = tuple[np.ndarray, np.ndarray, np.ndarray]


def _ports(memory: Recall) -> list[tuple[str, np.ndarray, Synapses]]:
    """Every head's ports, head 0's first: their names, neurons and synapses into the
    association (indices, source and association coordinates)."""
    out: list[tuple[str, np.ndarray, Synapses]] = []
    for h, (neurons, synapses) in enumerate(zip(memory._heads, memory._head_synapses,
                                                strict=True)):
        for k, port in enumerate(PORTS[:2 if memory.next else 1]):
            out.append((f"{h}.{port}", neurons[k], synapses[k]))
    return out


def _moment(prefix: str, moment: _Moment | None) -> dict[str, Any]:
    if moment is None:
        return {}
    return {f"{prefix}.{name}": np.array(array, dtype=np.float64)
            for name, array in zip(MOMENT, moment, strict=True)}


def _reads(reads: tuple[Any, ...] | None) -> dict[str, Any]:
    """Every head's address and attention of a read, and the writes the bank had then."""
    if reads is None:
        return {}
    out: dict[str, Any] = {"reads.writes": np.int64(reads[2])}
    for h, address in enumerate(reads[0]):
        out[f"reads.address.{h}"] = np.array(address, dtype=np.float64)
    for h, attended in enumerate(reads[1]):
        if attended is not None:
            out[f"reads.attended.{h}"] = np.array(attended, dtype=np.float64)
    return out


def state_of(memory: Recall) -> dict[str, Any]:
    _held(memory)
    out: dict[str, Any] = {f"config.{name}": np.float64(getattr(memory, name)) for name in FLOATS}
    out.update({f"config.{name}": np.int64(getattr(memory, name)) for name in INTEGERS})
    out.update({f"config.{name}": np.bool_(getattr(memory, name)) for name in SWITCHES})
    out["config.grid"] = np.array(memory.grid, dtype=np.int64)
    out["hearing"] = np.float64(memory.hearing)
    out["association"] = np.asarray(memory.association, dtype=np.int64)
    for name, neurons, (index, rows, cols) in _ports(memory):
        out[f"ports.{name}"] = np.asarray(neurons, dtype=np.int64)
        out[f"synapses.{name}.index"] = np.asarray(index, dtype=np.int64)
        out[f"synapses.{name}.rows"] = np.asarray(rows, dtype=np.int64)
        out[f"synapses.{name}.cols"] = np.asarray(cols, dtype=np.int64)
    for kind in KINDS:
        for h, maps in enumerate(_maps(memory, kind)):
            for part, array in zip("xcb", maps, strict=True):
                out[f"maps.{kind}.{h}.{part}"] = np.asarray(array, dtype=np.float64)
    for name in STREAMS:
        out[name] = np.array(getattr(memory, name))  # a copy: a write moves slots in place
    if memory.depth is not None:
        out["depth"] = np.array(memory.depth, dtype=np.float64)
    if memory.importance:
        out["worth"] = np.array(memory.worth, dtype=np.float64)
        out["worth_stats"] = np.array(memory.worth_stats, dtype=np.float64)
    for name, attribute in PAID:
        held = getattr(memory, attribute)
        if held is not None:
            out[name] = np.array(held, dtype=np.float64)
    out["writes"] = np.int64(memory.writes)
    out["trace"] = np.array(memory.trace, dtype=np.float64)
    out["private"] = np.bool_(memory._private)
    out["address_held"] = np.bool_(memory._address_held)
    out["scope"] = np.bool_(memory._scope_token in stream._OPERATIONS)
    out.update(_moment("last", memory.last))
    if memory._attended is not None:
        out["attended"] = np.array(memory._attended, dtype=np.float64)
    out.update(_reads(memory._head_reads))
    return out


def _read_only(array: np.ndarray) -> np.ndarray:
    array.flags.writeable = False
    return array


def _taken_reads(memory: Recall, state: dict[str, Any]) -> tuple[Any, ...] | None:
    if "reads.writes" not in state:
        return None
    heads = memory.heads
    return (
        tuple(np.array(state[f"reads.address.{h}"], dtype=np.float64) for h in range(heads)),
        tuple(_read_only(np.array(state[f"reads.attended.{h}"], dtype=np.float64))
              if f"reads.attended.{h}" in state else None for h in range(heads)),
        int(state["reads.writes"]),
    )


def restore(memory: Recall, state: dict[str, Any]) -> None:
    """The state onto the memory. The regions and synapses are the memory's anatomy, which a
    state does not rewire: another is refused (``ValueError``). An operation in progress is the
    caller's, and stays as the memory has it."""
    _held(memory)
    if int(state["config.heads"]) != memory.heads or bool(state["config.next"]) != memory.next:
        raise ValueError("a recall state is restored onto the memory of its anatomy")
    for name in ("strength", "importance"):
        if bool(state[f"config.{name}"]) != getattr(memory, name):
            raise ValueError("a recall state is restored onto the memory of its options")
    for name, neurons, (index, rows, cols) in _ports(memory):
        for label, array in (("", neurons), (".index", index), (".rows", rows),
                             (".cols", cols)):
            given = state[f"ports.{name}" if not label else f"synapses.{name}{label}"]
            if not np.array_equal(given, array):
                raise ValueError("a recall state is restored onto the memory of its anatomy")
    if not np.array_equal(state["association"], memory.association):
        raise ValueError("a recall state is restored onto the memory of its anatomy")
    for name in FLOATS:
        setattr(memory, name, float(state[f"config.{name}"]))
    for name in INTEGERS:
        setattr(memory, name, int(state[f"config.{name}"]))
    for name in SWITCHES:
        setattr(memory, name, bool(state[f"config.{name}"]))
    memory.grid = tuple(int(m) for m in state["config.grid"])
    memory.hearing = float(state["hearing"])
    for kind in KINDS:
        maps = []
        h = 0
        while f"maps.{kind}.{h}.x" in state:
            maps.append(tuple(np.array(state[f"maps.{kind}.{h}.{part}"], dtype=np.float64)
                              for part in "xcb"))
            h += 1
        setattr(memory, "head_maps" if kind == "address" else f"{kind}_maps", maps)
    for name in STREAMS:
        setattr(memory, name, np.array(state[name]))
    memory.depth = np.array(state["depth"], dtype=np.float64) if "depth" in state else None
    if memory.importance:
        memory.worth = np.array(state["worth"], dtype=np.float64)
        memory.worth_stats = np.array(state["worth_stats"], dtype=np.float64)
    for name, attribute in PAID:
        setattr(memory, attribute,
                np.array(state[name], dtype=np.float64) if name in state else None)
    memory.writes = int(state["writes"])
    memory.trace = np.array(state["trace"], dtype=np.float64)
    memory._private = bool(state["private"])
    memory._address_held = bool(state["address_held"])
    memory.last = (
        _Moment(*(np.array(state[f"last.{name}"], dtype=np.float64) for name in MOMENT))
        if "last.event" in state else None
    )
    memory._attended = (
        _read_only(np.array(state["attended"], dtype=np.float64)) if "attended" in state
        else None
    )
    memory._head_reads = _taken_reads(memory, state)
    memory._rooms = {}
    memory._contents, memory._content_keys = [], None


def _rows(activation: Any) -> np.ndarray:
    return np.atleast_2d(np.asarray(activation, dtype=np.float64))


def _nothing(value: Any = None) -> dict[str, Any]:
    return {}


def _none(*args: Any, **kwargs: Any) -> dict[str, Any]:
    return {}


def _stimulate(drive: np.ndarray, observations: np.ndarray) -> dict[str, Any]:
    return {"drive": np.asarray(drive, dtype=np.float64),
            "observations": np.asarray(observations, dtype=np.float64)}


def _drive(value: np.ndarray) -> dict[str, Any]:
    return {"drive": np.asarray(value, dtype=np.float64)}


def _witness(observations: np.ndarray, state: Any, command: Any = None,
             surprise: Any = None) -> dict[str, Any]:
    if command is not None:
        raise ValueError("the core's recall memory keeps no command in a slot")
    out = {"observations": np.asarray(observations, dtype=np.float64),
           "activation": _rows(state.activation)}
    if surprise is not None:  # the moment's surprise per stream, in tellings
        out["surprise"] = np.asarray(surprise, dtype=np.float64)
    return out


def _mark(awaits: bool) -> dict[str, Any]:
    return {"awaits": np.bool_(awaits)}


def _paid(salience: np.ndarray, released: np.ndarray | None = None) -> dict[str, Any]:
    out: dict[str, Any] = {"salience": np.asarray(salience, dtype=np.float64)}
    if released is not None:
        out["released"] = np.asarray(released, dtype=np.bool_)
    return out


def _observations(observations: np.ndarray) -> dict[str, Any]:
    return {"observations": np.asarray(observations, dtype=np.float64)}


def _attention(value: np.ndarray | None) -> dict[str, Any]:
    return {} if value is None else {"attention": np.asarray(value, dtype=np.float64)}


def _release(attention: np.ndarray, rows: np.ndarray | None = None) -> dict[str, Any]:
    out: dict[str, Any] = {"attention": np.asarray(attention, dtype=np.float64)}
    if rows is not None:
        out["rows"] = np.asarray(rows, dtype=np.bool_)
    return out


def _phases(learned: Any) -> dict[str, Any]:
    """A lesson's two nudged phases as a memory's lesson reads them: the nudged one, and the
    opposite one where the lesson ran it, else the free one; nothing for a lesson without a
    nudged phase. ``taught`` marks the lesson's rows where it names them."""
    out: dict[str, Any] = {}
    if (learned.free is not None and learned.nudged is not None
            and learned.nudged is not learned.free):
        reference = learned.free if learned.opposite is None else learned.opposite
        out["plus"] = _rows(learned.nudged.activation)
        out["minus"] = _rows(reference.activation)
    if learned.taught is not None:
        out["taught"] = np.asarray(learned.taught, dtype=np.bool_)
    return out


def _learn(graph: Any, learned: Any, content: Any = None) -> dict[str, Any]:
    if graph._mlx is not None or graph.layout.parallel_synapses:
        raise ValueError("the core reads a lesson back through one synapse per entry, on the host")
    out = {"weights": np.asarray(graph._weights, dtype=np.float64), **_phases(learned)}
    if content is not None:
        out["content"] = np.asarray(content, dtype=np.bool_)
    return out


def _report(value: dict[str, float]) -> dict[str, Any]:
    return {name: np.float64(number) for name, number in value.items()}


def _contrast_rows(graph: Any, plus: Any, minus: Any) -> dict[str, Any]:
    return {"weights": np.asarray(graph._weights, dtype=np.float64),
            "plus": _rows(plus.activation), "minus": _rows(minus.activation)}


def _eligibility(value: np.ndarray | None) -> dict[str, Any]:
    return {} if value is None else {"rows": np.asarray(value, dtype=np.float64)}


def _propose(step: np.ndarray) -> dict[str, Any]:
    return {"step": np.asarray(step, dtype=np.float64)}


def _proposal(value: tuple[Any, ...] | None) -> dict[str, Any]:
    """A proposal as named arrays: every head's address maps, the step's norm, and with the
    position step every head's position maps (and anchored maps); empty for none."""
    if value is None:
        return {}
    if len(value) > 6:
        raise ValueError("the core's recall memory steps no gains")
    w_x, w_c, b, norm, position, anchor = value
    if isinstance(w_x, np.ndarray):  # one head
        w_x, w_c, b = (w_x,), (w_c,), (b,)
    out: dict[str, Any] = {}
    for h, maps in enumerate(zip(w_x, w_c, b, strict=True)):
        for part, array in zip("xcb", maps, strict=True):
            out[f"address.{h}.{part}"] = np.asarray(array, dtype=np.float64)
    out["norm"] = np.float64(norm)
    for kind, held in (("position", position), ("anchor", anchor)):
        for h, maps in enumerate(held or ()):
            for part, array in zip("xcb", maps, strict=True):
                out[f"{kind}.{h}.{part}"] = np.asarray(array, dtype=np.float64)
    return out


def _accept(proposal: tuple[Any, ...]) -> dict[str, Any]:
    return _proposal(proposal)


def _reset(batch: int, rows: Any = None) -> dict[str, Any]:
    out: dict[str, Any] = {"batch": np.int64(batch)}
    if rows is not None:
        chosen = np.asarray(rows)
        if chosen.dtype.kind == "b":
            out["mask"] = chosen
        else:
            out["rows"] = np.asarray(chosen, dtype=np.int64)
    return out


def _snapshot(snapshot: dict[str, Any]) -> dict[str, Any]:
    """What ``snapshot`` holds, under the state's names: every stream's state and, with
    ``importance``, the worth and the read an awaited outcome pays."""
    names = {"_acted_credit": "credit.acted", "_acted_attention": "attention.acted"}
    return {names.get(name, name): np.array(value) for name, value in snapshot.items()
            if value is not None}


def _reading(reading: tuple[Any, ...]) -> dict[str, Any]:
    """What ``reading`` holds, under the state's names: the moment the read addressed, head
    0's attention, every head's read and, with ``importance``, what an outcome would credit."""
    if len(reading) != 6 or reading[3] is not None:
        raise ValueError("the core's recall memory reads with importance and without sense")
    last, attended, reads, _, credit, attention = reading
    out = _moment("last", last)
    if attended is not None:
        out["attended"] = np.array(attended, dtype=np.float64)
    out.update(_reads(reads))
    if credit is not None:
        out["credit.read"] = np.array(credit, dtype=np.float64)
    if attention is not None:
        out["attention.read"] = np.array(attention, dtype=np.float64)
    return out


def _count(name: str) -> Any:
    return lambda value: {name: np.int64(value)}


# every method of the class a life enters from outside it. ``stimulus`` (the memories'
# contract) is ``stimulate`` with the moment's code, which is the call kept here; ``place``
# and ``reside`` move nothing of a memory the core holds, which rests on the host
METHODS = {
    "_enter": (_none, lambda token: {"began": np.bool_(token is not None)}),
    "_leave": (_none, _nothing),
    "place": (_none, _nothing),
    "reside": (_none, _nothing),
    "stimulate": (_stimulate, _drive),
    "silenced": (_drive, _drive),
    "witness": (_witness, _nothing),
    "mark": (_mark, _nothing),
    "paid": (_paid, _nothing),
    "learn": (_learn, _report),
    "learn_gain": (_none, _report),
    "contrast_rows": (_contrast_rows, _eligibility),
    "propose": (_propose, _proposal),
    "accept": (_accept, _nothing),
    "attention_of": (_observations, _attention),
    "release": (_release, _nothing),
    "reset": (_reset, _nothing),
    "snapshot": (_none, _snapshot),
    "restore": (_snapshot, _nothing),
    "reading": (_none, _reading),
    "hold": (_reading, _nothing),
    "slots": (_none, _count("slots")),
    "streams": (_none, _count("streams")),
}


def recording() -> None:
    """After the harness wraps the methods: the two counts (``slots``, ``streams``) are
    recorded where the brain reads them, from outside the class. The class's own methods read
    them at every step, and those reads run unrecorded."""
    for name, plain in COUNTS.items():
        wrapped = Recall.__dict__[name]
        if wrapped is plain:  # a check of other methods
            continue

        def read(self: Recall, _recorded: Any = wrapped.fget, _plain: Any = plain.fget) -> Any:
            inside = sys._getframe(1).f_code.co_filename == stream.__file__
            return _plain(self) if inside else _recorded(self)

        setattr(Recall, name, property(read))
