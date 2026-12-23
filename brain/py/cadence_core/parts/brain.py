"""A composed brain (``cadence.generic.Brain``) in the core: each part it holds under its
attribute's name (``arousal.level``, ``recall.keys``, ``brain.efficacy``, ...), as that part's
module crosses it, the senses it declares and the spine's own state, and the calls a caller
makes on the core's handle, by name.

The senses cross as ``senses.<name>`` = ``[start, stop]`` in their order; a sense with fields
is followed by each field's ``senses.<name>/<field>``. The map the brain reads as a sense is
the sense ``space`` (``spine.space``, its columns' count). The spine's settings and what a
moment leaves for the next cross under ``spine.``:

- ``spine.inputs``, ``spine.sensory`` and ``spine.observation`` (the neurons the code drives
  and those the observation itself drives, ``cortex_reads="both"``), ``spine.motor``,
  ``spine.population.<name>`` (each population of the connectome, its neurons' start and
  stop, in the connectome's order), ``spine.coded_cortex``, ``spine.coded_keys``,
  ``spine.surprise_private``, ``spine.hippocampus_maturity`` (whether the place records read
  the maturity's factor), ``spine.map_value.<group>`` (each value group of the map by its
  place) and ``spine.rng.*`` (the brain's own generator);
- ``spine.lived.*`` (the action ``live`` issued that awaits its outcome: observations, action,
  the value forecast, aroused, the brain's own best guess), present while that action's free
  state is the actor's; ``spine.moment.*`` (a sampled moment's observations and action),
  ``spine.quiet``, ``spine.heat``, ``spine.gave`` (the drive of that moment without the recall
  memory's read, how the act was drawn and the share of such acts that gave each slot its
  choice), ``spine.quiet_vote`` (the episodic vote that act was drawn under),
  ``spine.prepared``, ``spine.surprise_read.*``, ``spine.surprise_seen``;
- ``spine.given.*`` (the row the bound records completed last and the row they were given),
  ``spine.places`` (a place for each sensory neuron, where the focus reads them);
- ``spine.episode_told`` and ``spine.episode_moments`` (the moments told since the streams
  began, ``(moments, streams, inputs)``), and the rehearsal's reservoir:
  ``spine.rehearsal.moments`` (every kept episode's moments, one after another),
  ``spine.rehearsal.lengths`` (each episode's count), ``spine.rehearsal.labels``,
  ``spine.rehearsal.seen``, ``spine.rehearsal.draws``;
- ``spine.paid.*``, the journal of paid acts (``moments``, ``keys``, ``actions``, ``counts``,
  ``drives``, ``heats``, ``shares``, and with episodic records ``votes``, the vote each act
  was drawn under);
- ``spine.last_arousal.*``, ``spine.last_settlement.*``, ``spine.last_rest.*`` and
  ``spine.last_learning.*``, the reports of the latest moment, settle, rest and lesson.

One copy of what two parts share: the carried gains are the memories' own (``trace.hearing``,
``history.hearing``, ``recall``'s ``hearing``), so the hearing crosses without ``gains`` and
without its memories' traces, and names each memory's attribute (``hearing.memory_of``, places
in ``Memories.ORDER``); the place records cross without the maturity's factor, which is the
maturity's. The episodic records (``memory_choice``) cross as ``episodic.*``, as their part
crosses them, without their place records, which are the hippocampus's.

The learner crosses without its graph (the brain's, ``brain``), and the actor and critic
(``basal_ganglia``, with the maturity as ``basal_ganglia.maturity.*``) without the learner, the
recall memory and the hearing it reaches, which are the brain's own.

What is a cache of a solve crosses nowhere: the moment's code kept with its observations
(``_coded_moment``) and the settle a surprise lesson judged by (``_judged``) are functions of
what the state holds, and the core computes them where the library reads them back.

``state_of`` refuses a brain with a part the core does not hold (a learned code, fields,
ports, an efference copy, a message, long-term records beside the bound ones), and one that
stands between ``act`` or ``wait`` and what follows them."""

from __future__ import annotations

from collections.abc import Mapping
from types import MappingProxyType
from typing import Any

import numpy as np

from cadence.arousal import MODES
from cadence.generic import Brain
from cadence.memories import Memories
from .. import generator_state
from . import part
from .graph import brain_state

CLASS = Brain
# attribute -> part module, in the order a state crosses
PARTS = {
    "arousal": "arousal", "sparse_code": "code", "working_memory": "trace",
    "history": "history", "recall": "recall",
    "hippocampus": "synaptic", "bound": "bound", "surprise": "surprise",
    "orienting": "orienting", "space": "map", "brain": "graph", "hearing": "hearing",
    "learner": "learner", "basal_ganglia": "actor",
}
MEMORIES = Memories.ORDER
OPERATIONS = ("act", "wait", "predict", "answer")
SPACE = "space"  # the sense a brain reads from its map
# what the core does not hold, by the attribute that holds it where it is present
UNHELD = ("learned_code", "fields", "message", "longterm", "efference", "_awaiting",
          "_forecast_read", "_acted", "_moment_code", "_code_settlement")
JOURNAL = ("moments", "keys", "actions", "counts", "drives", "heats", "shares")
# the settings of ``Brain.retune`` the core takes, by their public names
RETUNED = ("temperature", "actor_eta", "actor_eta_bias", "actor_eta_critic", "actor_entropy",
           "arousal_threshold", "arousal_heat", "memory_rate", "memory_amplitude",
           "recall_consolidation")


def _senses(brain: Brain) -> dict[str, Any]:
    held = brain._senses
    if held is None or not held["declared"]:
        raise ValueError("the core holds a brain that declares its senses by name")
    out: dict[str, Any] = {}
    for name, columns in held["named"].items():
        if isinstance(columns, Mapping):
            spans = list(columns.values())
            out[f"senses.{name}"] = np.array([spans[0][0], spans[-1][1]], dtype=np.int64)
            for field, (first, last) in columns.items():
                out[f"senses.{name}/{field}"] = np.array([first, last], dtype=np.int64)
        else:
            out[f"senses.{name}"] = np.array(columns, dtype=np.int64)
    return out


def _unheld(brain: Brain) -> None:
    for name in UNHELD:
        if getattr(brain, name, None) is not None:
            raise ValueError(f"the core holds no {name.lstrip('_')}")
    if brain.sparse_code is None:
        raise ValueError("the core holds a brain with a sparse code")
    if brain.ports:
        raise ValueError("the core holds no ports")
    if brain.learner.config.compiled_moment:
        raise ValueError("the core holds the moment of the host's parts")
    if brain.arousal is None:
        raise ValueError("the core holds a brain with arousal")


def _hearing(brain: Brain, state: dict[str, Any]) -> dict[str, Any]:
    """The hearing's state without what its memories hold: the gains and the traces."""
    out = {k: v for k, v in state.items() if k != "gains" and not k.startswith("memory.")}
    hearing = brain.hearing
    assert hearing is not None
    held: list[Any] = []
    for route in hearing.routes:
        if not any(route["memory"] is m for m in held):
            held.append(route["memory"])
    codes = []
    for memory in held:
        found = [k for k, name in enumerate(MEMORIES) if getattr(brain, name, None) is memory]
        if not found:
            raise ValueError("the core carries gains on the brain's own memories")
        codes.append(found[0])
    out["memory_of"] = np.array(codes, dtype=np.int64)
    return out


def _last_arousal(held: Mapping[str, Any]) -> dict[str, Any]:
    out: dict[str, Any] = {
        "mode": np.int64(MODES.index(held["mode"])),
        **{k: np.float64(held[k]) for k in ("level", "error", "surprise", "want")},
        "learned": np.bool_(held["learned"]), "recorded": np.bool_(held["recorded"]),
        "sweeps": np.int64(held["sweeps"]), "learning_sweeps": np.int64(held["learning_sweeps"]),
    }
    if held["temperature"] is not None:
        out["temperature"] = np.float64(held["temperature"])
    if held["temperatures"] is not None:
        out["temperatures"] = np.array(held["temperatures"], dtype=np.float64)
    if held["heated_slot"] is not None:
        out["heated_slot"] = np.int64(held["heated_slot"])
    return out


def _settlement(held: Mapping[str, Any]) -> dict[str, Any]:
    out: dict[str, Any] = {
        "operation": np.int64(OPERATIONS.index(held["operation"])),
        "qualified": np.array(held["row_qualified"], dtype=bool),
        "residual": np.array(held["residual"], dtype=np.float64),
        **{k: np.int64(held[k]) for k in ("steps", "budget", "residual_checks",
                                           "damping_halvings", "stagnation_checks")},
        "tolerance": np.float64(held["tolerance"]),
    }
    for name in ("rescue_steps", "row_sweeps"):
        if name in held:
            out[name] = np.int64(held[name])
    return out


def _report(held: Mapping[str, Any]) -> dict[str, Any]:
    """A report of readings by name (``last_rest``, ``last_learning``), each one number."""
    return {str(name): np.float64(value) for name, value in held.items()}


def _spine(brain: Brain) -> dict[str, Any]:
    """What the spine itself holds between moments, without the ``spine.`` of its names."""
    out: dict[str, Any] = {}
    agent = brain.basal_ganglia
    lived = brain._lived
    if lived is not None and lived[4] is agent.state:
        x, action, value, aroused, _, own, place = lived
        if place is not None:
            raise ValueError("the core holds no learned code")
        out.update({"lived.x": np.array(x, dtype=np.float64),
                    "lived.action": np.array(action, dtype=np.int64),
                    "lived.value": np.float64(value),
                    "lived.aroused": np.bool_(aroused), "lived.own": np.bool_(own)})
    if brain._moment is not None:
        out["moment.x"] = np.array(brain._moment[0], dtype=np.float64)
        out["moment.action"] = np.array(brain._moment[1], dtype=np.int64)
    for name in ("quiet", "heat", "gave", "quiet_vote", "prepared", "surprise_seen", "places"):
        held = getattr(brain, "_" + name)
        if held is not None:
            out[name] = np.array(held, dtype=np.float64)
    read = brain._surprise_read
    if read is not None:
        out["surprise_read.x"] = np.array(read[0], dtype=np.float64)
        out["surprise_read.sizes"] = np.array(read[1], dtype=np.float64)
        out["surprise_read.rows"] = np.array(read[2], dtype=bool)
    given = brain._bound_given
    if given is not None:
        out["given.filled"] = np.array(given[0], dtype=np.float64)
        out["given.row"] = np.array(given[1], dtype=np.float64)
    out["episode_told"] = np.array(brain._episode_told, dtype=np.int64)
    told = [np.asarray(m, dtype=np.float64) for m in brain._episode_moments]
    if told:
        out["episode_moments"] = np.stack(told)
    kept = [np.asarray(m, dtype=np.float64).reshape(len(m), -1) for m in brain.rehearsal_moments]
    out["rehearsal.moments"] = (np.concatenate(kept) if kept
                                else np.zeros((0, brain.inputs)))
    out["rehearsal.lengths"] = np.array([len(m) for m in kept], dtype=np.int64)
    out["rehearsal.labels"] = np.array(brain.rehearsal_labels, dtype=np.int64)
    out["rehearsal.seen"] = np.int64(brain.rehearsal_seen)
    out["rehearsal.draws"] = np.int64(brain.rehearsal_draws)
    for name in JOURNAL:
        whole = name in ("actions", "counts")
        out[f"paid.{name}"] = np.array(getattr(brain, "paid_" + name),
                                       dtype=np.int64 if whole else np.float64)
    if brain._paid_votes is not None:
        out["paid.votes"] = np.array(brain._paid_votes, dtype=np.float64)
    if brain._last_arousal is not None:
        out.update({f"last_arousal.{k}": v
                    for k, v in _last_arousal(brain._last_arousal).items()})
    if brain._last_settlement is not None:
        out.update({f"last_settlement.{k}": v
                    for k, v in _settlement(brain._last_settlement).items()})
    out.update({f"last_rest.{k}": v for k, v in _report(brain.last_rest).items()})
    out.update({f"last_learning.{k}": v for k, v in _report(brain.last_learning).items()})
    return out


def state_of(brain: Brain) -> dict[str, Any]:
    _unheld(brain)
    out: dict[str, Any] = _senses(brain)
    out["spine.space"] = np.int64(brain._senses["space"])
    out["spine.inputs"] = np.int64(brain.inputs)
    out["spine.sensory"] = np.asarray(brain.sensory_index, dtype=np.int64)
    out["spine.observation"] = np.asarray(brain.observation_index, dtype=np.int64)
    out["spine.motor"] = np.asarray(brain.motor_index, dtype=np.int64)
    for name, neurons in brain.connectome.populations.items():  # what a view of the brain reads
        held = np.asarray(neurons, dtype=np.int64)
        start = int(held[0]) if len(held) else 0
        if not np.array_equal(held, np.arange(start, start + len(held))):
            raise ValueError("the core holds populations of consecutive neurons")
        out[f"spine.population.{name}"] = np.array([start, start + len(held)], dtype=np.int64)
    out["spine.coded_cortex"] = np.bool_(brain.coded_cortex)
    out["spine.coded_keys"] = np.bool_(brain._coded_keys)
    out["spine.surprise_private"] = np.bool_(brain._surprise_private)
    memory = brain.hippocampus
    out["spine.hippocampus_maturity"] = np.bool_(
        memory is not None and memory.maturity is not None)
    if memory is not None and memory.maturity is not None \
            and memory.maturity is not brain.basal_ganglia.maturity:
        raise ValueError("the place records read the actor's maturity")
    space = getattr(brain, "space", None)
    if space is not None:
        for k, name in enumerate(space.values):
            out[f"spine.map_value.{name}"] = np.int64(k)
    out.update({f"spine.rng.{k}": v for k, v in generator_state(brain.rng).items()})
    for attribute, name in PARTS.items():
        held = getattr(brain, attribute, None)
        if held is None:
            continue
        state = part(name).state_of(held)
        if attribute == "hearing":
            state = _hearing(brain, state)
        elif attribute == "hippocampus":
            state.pop("maturity", None)
        elif attribute == "learner":  # its graph is the brain's (``brain``)
            state = {k: v for k, v in state.items() if not k.startswith("graph.")}
        elif attribute == "basal_ganglia":  # its learner, memory and routes are the brain's
            if held.learner is not brain.learner or held.memory is not brain.recall \
                    or held.hearing is not brain.hearing:
                raise ValueError("the actor reaches the brain's own learner, recall and hearing")
            state = {k: v for k, v in state.items() if k != "hearing_routes"
                     and not k.startswith(("learner.", "memory.", "hearing."))}
        for key, value in state.items():
            out[f"{attribute}.{key}"] = value
        records = brain._episodic
        if attribute == "hippocampus" and records is not None:
            # the episodic records follow their place records, which are the hippocampus's
            if records.place is not held:
                raise ValueError("the episodic records vote with the brain's place records")
            for key, value in part("episodic").state_of(records).items():
                if not key.startswith("place."):
                    out[f"episodic.{key}"] = value
    if brain._episodic is not None and brain.hippocampus is None:
        raise ValueError("the episodic records vote with the brain's place records")
    out.update({f"spine.{k}": v for k, v in _spine(brain).items()})
    return out


def _heard(brain: Brain, inner: dict[str, Any]) -> dict[str, Any]:
    """The hearing's state as its part restores it: the gains as the memories, restored
    before, hold them."""
    hearing = brain.hearing
    assert hearing is not None
    out = {k: v for k, v in inner.items() if k != "memory_of"}
    out["gains"] = np.array([part("hearing")._gain(r) for r in hearing.routes],
                            dtype=np.float64)
    return out


def _under(state: Mapping[str, Any], prefix: str) -> dict[str, Any]:
    lead = prefix + "."
    return {k[len(lead):]: v for k, v in state.items() if k.startswith(lead)}


def _row(state: Mapping[str, Any], name: str, kind: Any = np.float64) -> Any:
    return np.array(state[name], dtype=kind) if name in state else None


def restore(brain: Brain, state: dict[str, Any]) -> None:
    """Every part onto the brain's own, then the spine's state."""
    for attribute, name in PARTS.items():
        held = getattr(brain, attribute, None)
        inner = _under(state, attribute)
        if held is None or not inner:
            continue
        if attribute == "hearing":
            inner = _heard(brain, inner)
        elif attribute == "learner":
            inner = {**{f"graph.{k}": v for k, v in _under(state, "brain").items()}, **inner}
        elif attribute == "basal_ganglia":  # what the actor reaches, as the brain holds it
            reached = {f"learner.graph.{k}": v for k, v in _under(state, "brain").items()}
            reached.update({f"learner.{k}": v for k, v in _under(state, "learner").items()})
            reached.update({f"memory.{k}": v for k, v in _under(state, "recall").items()})
            if brain.hearing is not None:
                reached.update({f"hearing.{k}": v
                                for k, v in _heard(brain, _under(state, "hearing")).items()})
            inner = {**reached, **inner}
        part(name).restore(held, inner)
    if brain._episodic is not None:  # its place records, restored above, are the hippocampus's
        part("episodic").restore(brain._episodic, _under(state, "episodic"))
    spine = _under(state, "spine")
    words = dict(brain.rng.bit_generator.state)
    s, inc = (np.asarray(spine[f"rng.{k}"], dtype=np.uint64) for k in ("state", "inc"))
    words["state"] = {"state": (int(s[0]) << 64) | int(s[1]),
                      "inc": (int(inc[0]) << 64) | int(inc[1])}
    words["has_uint32"] = int(np.asarray(spine["rng.has_uint32"]).reshape(()))
    words["uinteger"] = int(np.asarray(spine["rng.uinteger"]).reshape(()))
    brain.rng.bit_generator.state = words
    agent = brain.basal_ganglia
    if "lived.x" in spine:
        assert agent.state is not None  # a lived action's free state is the actor's
        brain._lived = (np.array(spine["lived.x"], dtype=np.float64),
                        np.array(spine["lived.action"], dtype=np.int64),
                        float(spine["lived.value"]), bool(spine["lived.aroused"]),
                        agent.state, bool(spine["lived.own"]), None)
    else:
        brain._lived = None
    brain._moment = None if "moment.x" not in spine else (
        np.array(spine["moment.x"], dtype=np.float64),
        np.array(spine["moment.action"], dtype=np.int64))
    for name in ("quiet", "heat", "gave", "quiet_vote", "prepared", "surprise_seen", "places"):
        setattr(brain, "_" + name, _row(spine, name))
    brain._paid_votes = _row(spine, "paid.votes")
    brain._surprise_read = None if "surprise_read.x" not in spine else (
        np.array(spine["surprise_read.x"], dtype=np.float64),
        np.array(spine["surprise_read.sizes"], dtype=np.float64),
        np.array(spine["surprise_read.rows"], dtype=bool))
    brain._bound_given = None if "given.filled" not in spine else (
        np.array(spine["given.filled"], dtype=np.float64),
        np.array(spine["given.row"], dtype=np.float64))
    brain._episode_told = np.array(spine["episode_told"], dtype=np.int64)
    brain._episode_moments = [np.array(m, dtype=np.float64)
                              for m in spine.get("episode_moments", ())]
    moments = np.array(spine["rehearsal.moments"], dtype=np.float64)
    bounds = np.concatenate([[0], np.cumsum(spine["rehearsal.lengths"])]).astype(int)
    brain.rehearsal_moments = [moments[a:b].copy() for a, b in zip(bounds[:-1], bounds[1:])]
    brain.rehearsal_labels = np.array(spine["rehearsal.labels"], dtype=np.int64)
    brain.rehearsal_seen = int(spine["rehearsal.seen"])
    brain.rehearsal_draws = int(spine["rehearsal.draws"])
    for name in JOURNAL:
        whole = name in ("actions", "counts")
        setattr(brain, "paid_" + name,
                np.array(spine[f"paid.{name}"], dtype=np.int64 if whole else np.float64))
    held = _under(spine, "last_arousal")
    brain._last_arousal = None if not held else MappingProxyType({
        "mode": MODES[int(held["mode"])],
        **{k: float(held[k]) for k in ("level", "error", "surprise", "want")},
        "temperature": float(held["temperature"]) if "temperature" in held else None,
        "temperatures": tuple(float(t) for t in held["temperatures"])
        if "temperatures" in held else None,
        "heated_slot": int(held["heated_slot"]) if "heated_slot" in held else None,
        "learned": bool(held["learned"]), "recorded": bool(held["recorded"]),
        "sweeps": int(held["sweeps"]), "learning_sweeps": int(held["learning_sweeps"]),
    })
    held = _under(spine, "last_settlement")
    if not held:
        brain._last_settlement = None
    else:
        residual = tuple(float(r) for r in held["residual"])
        rows = tuple(bool(q) for q in held["qualified"])
        report: dict[str, Any] = {
            "operation": OPERATIONS[int(held["operation"])], "qualified": all(rows),
            "row_qualified": rows, "residual": residual, "max_residual": max(residual),
            "steps": int(held["steps"]), "budget": int(held["budget"]),
            "tolerance": float(held["tolerance"]),
            **{k: int(held[k]) for k in ("residual_checks", "damping_halvings",
                                         "stagnation_checks")},
        }
        for name in ("rescue_steps", "row_sweeps"):
            if name in held:
                report[name] = int(held[name])
        brain._last_settlement = MappingProxyType(report)
    brain.last_rest = {k: float(v) for k, v in _under(spine, "last_rest").items()}
    brain.last_learning = {k: float(v) for k, v in _under(spine, "last_learning").items()}
    brain._judged = None
    brain._coded_moment = None


# -- the calls of the handle by name, on the library's brain

def _given(value: Any) -> Any:
    """A call's numbers as they cross, float64 in the shape given. What is no array of numbers
    crosses as a flag, a kind the core refuses where the library refuses the value; so does
    one number without a shape, which crosses like a row of one and which the library takes
    nowhere."""
    try:
        given = np.asarray(value, dtype=np.float64)
    except (TypeError, ValueError):
        return np.bool_(False)
    return given if given.ndim else np.bool_(False)


def _flags(value: Any) -> Any:
    """A call's flags or labels as they cross, in the kind and shape given; one value without
    a shape, which the library takes nowhere, crosses as a number the core refuses."""
    given = np.asarray(value)
    if given.ndim == 0:
        return np.float64(0.0)
    return given.astype(np.int64) if given.dtype.kind in "iu" else given


def _whole(value: Any) -> Any:
    """A call's count as it crosses, an int64; what is no integer crosses as a flag, a kind
    the core refuses where the library refuses the value."""
    if isinstance(value, (bool, np.bool_)) or not isinstance(value, (int, np.integer)):
        return np.bool_(False)
    return np.int64(value)


def sensed(observations: Any) -> dict[str, Any]:
    """The observations of a call as they cross, in the shape given: the senses by name as
    ``senses.<name>``, a sense given by its fields as ``senses.<name>/`` (the sense is named,
    with no field) followed by each ``senses.<name>/<field>``, a silent sense left out; rows
    given whole as ``observations``."""
    if not isinstance(observations, Mapping):
        return {"observations": _given(observations)}
    out: dict[str, Any] = {}
    for name, value in observations.items():
        if isinstance(value, Mapping):
            out[f"senses.{name}/"] = np.zeros(0)
            for field, given in value.items():
                out[f"senses.{name}/{field}"] = _given(given)
        else:
            out[f"senses.{name}"] = _given(value)
    return out


def _lessons(lessons: Any) -> dict[str, Any]:
    """``rest``'s ``lessons=``: nothing for no bound, else the count."""
    return {} if lessons is None else {"rest.lessons": _whole(lessons)}


def _resting(rest: Any) -> dict[str, Any]:
    """``live``'s ``rest=`` as ``_rest_arguments`` reads it: None or False for no rest, True
    for a rest, a mapping of ``rest``'s arguments, anything else the bound of its lessons."""
    if rest is None or rest is False:
        return {}
    if rest is True:
        return {"rest": np.bool_(True)}
    if isinstance(rest, Mapping):
        return {"rest": np.bool_(True), **_lessons(**rest)}
    return {"rest": np.bool_(True), **_lessons(rest)}


def _live(observations: Any, *, reward: Any = None, done: Any = None, salience: Any = None,
          decision_id: Any = None, lesson: Any = None, rest: Any = None) -> dict[str, Any]:
    out = sensed(observations)
    if reward is not None:
        out["reward"] = _given(reward)
    if done is not None:
        out["done"] = _flags(done)
    if salience is not None:
        out["salience"] = _given(salience)
    if decision_id is not None:
        out["decision_id"] = _whole(decision_id)
    if lesson is not None:  # the moment's lesson, which the core holds for no brain
        out["lesson"] = np.bool_(True)
    out.update(_resting(rest))
    return out


def _lesson(observations: Any, labels: Any = None, *, targets: Any = None,
            weights: Any = None, record_demo: Any = True) -> dict[str, Any]:
    out = sensed(observations)
    if labels is not None:
        out["labels"] = _flags(labels)
    if targets is not None:
        out["targets"] = _given(targets)
    if weights is not None:
        out["weights"] = _given(weights)
    if isinstance(record_demo, (bool, np.bool_)):
        out["record_demo"] = np.bool_(record_demo)
    else:  # a flag for each row
        out["record_demo.rows"] = _flags(record_demo)
    return out


def _learn(reward: Any, done: Any, next_observations: Any, *, bootstrap: Any = None,
           salience: Any = None) -> dict[str, Any]:
    out = {**sensed(next_observations), "reward": _given(reward), "done": _flags(done)}
    if bootstrap is not None:
        out["bootstrap"] = _given(bootstrap)
    if salience is not None:
        out["salience"] = _given(salience)
    return out


def _keeping(*, keep: Any = ("arousal",)) -> dict[str, Any]:
    """``reset``'s ``keep=``: what carries over, a flag each; names the library refuses
    cross as ``keep.invalid``."""
    names = (keep,) if isinstance(keep, str) else keep
    try:
        names = tuple(names)
    except TypeError:
        return {"keep.invalid": np.bool_(True)}
    if any(not isinstance(name, str) or name not in ("slots", "arousal") for name in names):
        return {"keep.invalid": np.bool_(True)}
    return {"keep.slots": np.bool_("slots" in names), "keep.arousal": np.bool_("arousal" in names)}


def _setting(value: Any) -> Any:
    """One of ``retune``'s settings as it crosses: a real number as a float64; None (a bias
    step that follows the synapses' step) as a float64 array of no entry; what the library
    takes for no real scalar (a flag, an array, a text) as a flag, which the core refuses."""
    if value is None:
        return np.zeros(0, dtype=np.float64)
    real = (int, float, np.integer, np.floating)
    if isinstance(value, (bool, np.bool_)) or not isinstance(value, real):
        return np.bool_(False)
    try:
        return np.float64(value)
    except OverflowError:
        return np.bool_(False)


def _retune(**genes: Any) -> dict[str, Any]:
    """``retune``'s settings as they cross, each under its public name (``RETUNED`` names
    those the core takes; another is a fault there). An ``arousal`` mapping crosses as the
    named settings it patches. A whole configuration (``learning=``, ``reward=``,
    ``arousal=`` with a configuration) and a teaching point have no crossing."""
    given = dict(genes)
    patch = given.pop("arousal", None)
    if isinstance(patch, Mapping):
        given.update({f"arousal_{name}": value for name, value in patch.items()})
    elif patch is not None:
        raise ValueError("the core takes the arousal's settings by name")
    for whole in ("learning", "reward", "teaching"):
        if whole in given:
            raise ValueError(f"the core takes retune's settings by name ({whole}= is none)")
    return {name: _setting(value) for name, value in given.items()}


def _settled(x: Any) -> dict[str, Any]:
    return {"x": np.array(x, dtype=np.float64)}


def _choose(x: Any, drive: Any, free: Any, *, greedy: bool, temperature: Any = None,
            learn_code: bool = True) -> dict[str, Any]:
    out: dict[str, Any] = {"x": np.array(x, dtype=np.float64),
                           "drive": np.array(drive, dtype=np.float64), **brain_state(free, "free"),
                           "greedy": np.bool_(greedy), "learn_code": np.bool_(learn_code)}
    if temperature is not None:  # one number for every slot, or a number each
        out["temperature"] = np.asarray(temperature, dtype=np.float64)
    return out


def _action(value: Any) -> dict[str, Any]:
    return {"action": np.asarray(value, dtype=np.int64)}


def _pair(value: Any) -> dict[str, Any]:
    drive, free = value
    return {"drive": np.array(drive, dtype=np.float64), **brain_state(free, "free")}


def _said(value: Any) -> dict[str, Any]:
    return {"said": np.array(value, dtype=np.float64)}


def _places(value: Any = None) -> dict[str, Any]:
    """The places of the sensory neurons as the setter reads them: nothing for None, and what
    is no array of numbers as an empty array, which it refuses."""
    if value is None:
        return {}
    try:
        return {"places": np.array(value, dtype=np.float64)}
    except (TypeError, ValueError):
        return {"places": np.zeros(0)}


def _observed(observations: Any, *, memory: bool = True) -> dict[str, Any]:
    """``_observations``'s arguments: the observations, and ``memory`` where the bound records
    complete nothing."""
    out = sensed(observations)
    if not memory:
        out["memory"] = np.bool_(False)
    return out


def layout_of(brain: Brain) -> dict[str, Any]:
    """What a caller reads once to give a moment its arrays: the senses' columns, the widths,
    the motor slots, the populations of the connectome (each its neurons' start and stop),
    and of the map its cells, its value groups and its cells' centers."""
    out = _senses(brain)
    out["inputs"] = np.int64(brain.inputs)
    out["sensory"] = np.int64(len(brain.sensory_index))
    out["slots"] = np.array(brain.learner.slot_sizes, dtype=np.int64)
    for name, neurons in brain.connectome.populations.items():
        held = np.asarray(neurons, dtype=np.int64)
        start = int(held[0]) if len(held) else 0
        out[f"population.{name}"] = np.array([start, start + len(held)], dtype=np.int64)
    space = brain.space
    if space is not None:
        out["map.cells"] = np.array(space.cells, dtype=np.int64)
        out["map.units"] = np.int64(space.units)
        out["map.width"] = np.int64(space.width)
        for name, run in space.values.items():
            out[f"map.value.{name}"] = np.array([run.start, run.stop], dtype=np.int64)
        out["map.centers"] = np.array(space.centers, dtype=np.float64)
    return out


class Named:
    """The handle's calls that are no method of ``Brain``, each as a function of the library's
    brain: the map's calls on the brain's own map (``map.<call>``), the readings and the
    places of the sensory neurons."""

    @staticmethod
    def places(brain: Brain, value: Any = None) -> None:
        brain.places = value

    @staticmethod
    def focus(brain: Brain) -> Any:
        return brain.focus

    @staticmethod
    def surprise_moment(brain: Brain) -> Any:
        return brain.surprise.moment

    @staticmethod
    def orienting_gains(brain: Brain, places: Any) -> Any:
        return brain.orienting.gains(places)

    @staticmethod
    def orienting_bearing(brain: Brain, origin: Any) -> Any:
        return brain.orienting.bearing(origin)

    @staticmethod
    def last_rest(brain: Brain) -> Any:
        return dict(brain.last_rest)

    @staticmethod
    def status(brain: Brain) -> Any:
        """What a caller reads of the brain between moments: whether an action ``live``
        issued awaits its outcome, the choice's own temperature, the arousal's level and
        threshold, whether the brain holds records of bound moments and the recall memory's
        consolidation."""
        out: dict[str, Any] = {
            "pending": np.bool_(brain.decision_id is not None),
            "temperature": np.float64(brain.learner.config.temperature)}
        if brain.arousal is not None:
            out["arousal.level"] = np.float64(brain.arousal.level)
            out["arousal.threshold"] = np.float64(brain.arousal.config.threshold)
        out["records"] = np.bool_(brain.bound is not None)
        if brain.recall is not None:
            out["recall.consolidation"] = np.float64(brain.recall.consolidation)
        return out

    @staticmethod
    def arousal_set(brain: Brain, level: Any) -> None:
        """The arousal's level as given; a brain with no arousal takes no notice."""
        if brain.arousal is not None:
            brain.arousal.level = level

    @staticmethod
    def map_surprise(brain: Brain) -> Any:
        """The map's surprise at each cell for the first stream, None with no surprise."""
        surprise = getattr(brain.space, "surprise", None)
        return None if surprise is None else surprise.last[0]

    @staticmethod
    def bound_said_from(brain: Brain) -> Any:
        return list(brain.bound.said_from)

    @staticmethod
    def layout(brain: Brain) -> Any:
        return layout_of(brain)

    @staticmethod
    def map_moment(brain: Brain, *args: Any, **kwargs: Any) -> Any:
        return brain.space.moment(*args, **kwargs)

    @staticmethod
    def map_things(brain: Brain) -> Any:
        return brain.space.things()

    @staticmethod
    def map_where_is(brain: Brain, kind: Any) -> Any:
        return brain.space.where_is(kind)

    @staticmethod
    def map_what_is_at(brain: Brain, *args: Any, **kwargs: Any) -> Any:
        return brain.space.what_is_at(*args, **kwargs)

    @staticmethod
    def map_where_is_value(brain: Brain, group: Any, value: Any) -> Any:
        return brain.space.where_is_value(group, value)

    @staticmethod
    def map_thing_at(brain: Brain, *args: Any, **kwargs: Any) -> Any:
        return brain.space.thing_at(*args, **kwargs)

    @staticmethod
    def map_forecast(brain: Brain, moments: int = 1) -> Any:
        return brain.space.forecast(moments)

    @staticmethod
    def map_reset(brain: Brain) -> None:
        brain.space.reset()


_map = part("map")
_orienting = part("orienting")
_bound = part("bound")
MAP_CALLS = ("moment", "things", "where_is", "what_is_at", "where_is_value", "thing_at",
             "forecast")

METHODS = {
    **{f"map.{name}": _map.METHODS[name] for name in MAP_CALLS},
    "places": (_places, lambda value: {}),
    "surprise.moment": (lambda: {}, lambda value: {"moment": np.array(value, dtype=np.float64)}),
    "focus": (lambda: {}, _orienting._focus),
    "orienting.bearing": _orienting.METHODS["bearing"],
    "orienting.gains": _orienting.METHODS["gains"],
    "last_rest": (lambda: {}, lambda value: {f"rest.{k}": v for k, v in _report(value).items()}),
    "layout": (lambda: {}, lambda value: value),
    "status": (lambda: {}, lambda value: value),
    "retune": (_retune, lambda value: {}),
    "arousal.set": (lambda level: {"level": np.float64(level)}, lambda value: {}),
    "map.surprise": (lambda: {}, lambda value: {} if value is None else {
        "last": np.array(value, dtype=np.float64)}),
    "map.reset": (lambda: {}, lambda value: {}),
    "say": (sensed, _said),
    "bound.said_from": (lambda: {}, lambda value: {
        "said_from": np.array([_bound.FROM[source] for source in value], dtype=np.int64)}),
    "lesson": (_lesson, lambda value: _report(value)),
    "live": (_live, _action),
    "learn": (_learn, lambda value: _report(value)),
    "rest": (lambda *, lessons=None: _lessons(lessons),
             lambda value: {f"rest.{k}": v for k, v in _report(value).items()}),
    "reset": (_keeping, lambda value: {}),
    "_observations": (_observed, lambda value: {"x": np.array(value, dtype=np.float64)}),
    "_settled": (_settled, _pair),
    "_surprised": (_settled, lambda value: {}),
    "_choose": (_choose, _action),
}
# the calls that are functions of the brain (``Named``), by the handle's name of each
OWNERS = {name: Named for name in METHODS
          if hasattr(Named, name.replace(".", "_"))}


def calling(brain: Brain, method: str, args: tuple[Any, ...], kwargs: dict[str, Any]
            ) -> tuple[tuple[Any, ...], dict[str, Any], Any]:
    """A call's arguments as the Python takes them, and what the core reads besides: for a
    call of the map, what the map's own module names (``map.calling``); for a ``learn`` made
    within a moment of life, ``inside`` (the moment's end is that moment's)."""
    if method.startswith("map.") and method[len("map."):] in MAP_CALLS:
        return _map.calling(brain.space, method[len("map."):], args, kwargs)
    if method == "learn" and brain._life_depth:
        return args, kwargs, lambda: {"inside": np.bool_(True)}
    return args, kwargs, dict
