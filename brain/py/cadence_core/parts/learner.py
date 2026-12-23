"""``cadence.learning.Learner`` in the core: its graph (``graph.*``, as ``cadence.core.parts.graph``
crosses it), its configuration (``config.<field>``; ``config.cross_entropy`` names the nudge, a
tolerance of None is absent), its outputs and their slots, which synapses and neurons are plastic,
the reciprocal pairing, the tie groups and per-synapse rates where it has them, its counts, the
optimizer's running moments, the counts of its finite lessons (``finite_lessons``,
``exhausted_lessons``) and, with a credit window, the credit plan (``credit.hidden``,
``credit.motor_distance``, ``credit.regions.<name>``: the neurons of each region, in the plan's
order) and each region's run of low contrast (``credit.streaks.<name>``).

``step`` teaches one lesson (labels with open slots, an answer the caller read, a warm start,
weights or targets; the config as it stands at the call, so a lesson under a replaced config
crosses that config), ``free`` settles the net's own answer, ``targets``, ``_labels`` and
``soft_targets`` make and check a lesson's or an action's targets, ``apply`` takes a step
(``_compiled_apply`` where the compiled pass serves; about the ``usual`` activities where they
are given), ``_untaught`` is the lesson of no row and ``_scheduled_credit`` the calibration a
composed lesson may trigger. What a moment changes in place crosses as a copy."""

from __future__ import annotations

import warnings
from typing import Any

import numpy as np

from cadence.brain import BrainState
from cadence.learning import LearnedState, Learner, LearnerConfig
from . import graph as graph_part

CLASS = Learner
_MOMENTS = ("velocity", "velocity_bias", "second_moment", "second_moment_bias")
# The teaching options the core holds off (the drive budget, the credit transport, surprise
# lessons by slot): a learner with any of them on is refused. The credit calibration's interval
# crosses (``config.credit_calibration``): the core runs no calibration and faults at the
# lesson where the library would run one (``_scheduled_credit``).
_BESIDE = {"drive_budget": 0.0, "credit_transport": 0.0, "surprise_slots": False}


def _config(config: LearnerConfig) -> dict[str, Any]:
    out: dict[str, Any] = {}
    on = [name for name, off in _BESIDE.items() if getattr(config, name) != off]
    if on:
        raise ValueError(f"the core holds a learner without {', '.join(on)}")
    for name in LearnerConfig.__slots__:
        if name in _BESIDE:
            continue
        value = getattr(config, name)
        if name == "tolerance":
            if value is not None:
                out["config.tolerance"] = np.float64(value)
        elif name == "nudge":
            out["config.cross_entropy"] = np.bool_(value == "cross_entropy")
        elif isinstance(value, bool):
            out[f"config.{name}"] = np.bool_(value)
        elif isinstance(value, int):
            out[f"config.{name}"] = np.int64(value)
        else:
            out[f"config.{name}"] = np.float64(value)
    return out


def config_of(state: dict[str, Any]) -> LearnerConfig:
    fields: dict[str, Any] = {}
    for name in LearnerConfig.__slots__:
        if name in _BESIDE:
            continue  # off, as every learner the core holds
        if name == "tolerance":
            fields[name] = float(state["config.tolerance"]) if "config.tolerance" in state else None
        elif name == "nudge":
            fields[name] = "cross_entropy" if bool(state["config.cross_entropy"]) else "quadratic"
        elif name == "credit_calibration" and "config.credit_calibration" not in state:
            fields[name] = 0  # a state that names no interval holds none
        else:
            value = np.asarray(state[f"config.{name}"]).reshape(())
            fields[name] = value.item()
    with warnings.catch_warnings():  # the config was made once; its warnings were given then
        warnings.simplefilter("ignore")
        return LearnerConfig(**fields)


def state_of(learner: Learner) -> dict[str, Any]:
    out = {f"graph.{k}": v for k, v in graph_part.state_of(learner.brain).items()}
    out.update(_config(learner.config))
    out["outputs"] = np.array(learner.output_index, dtype=np.int64)
    out["slot_sizes"] = np.array(learner.slot_sizes, dtype=np.int64)
    out["plastic_synapses"] = np.array(learner.plastic_synapses, dtype=np.bool_)
    out["plastic_neurons"] = np.array(learner.plastic_neurons, dtype=np.bool_)
    out["reciprocal"] = np.bool_(learner.reciprocal)
    if learner.tie_groups is not None:
        out["tie_groups"] = np.array(learner.tie_groups, dtype=np.int64)
    if learner.synapse_rate is not None:
        out["synapse_rate"] = np.array(learner.synapse_rate, dtype=np.float64)
    out["updates"] = np.int64(learner.updates)
    out["contrast_updates"] = np.int64(learner.contrast_updates)
    for name in _MOMENTS:
        out[name] = np.array(getattr(learner, name), dtype=np.float64)
    out["finite_lessons"] = np.int64(learner.finite_lessons)
    out["exhausted_lessons"] = np.int64(learner.exhausted_lessons)
    if learner.config.credit_window:
        # the plan the credit report reads, built once per connectome (``_credit_plan``)
        plan = learner._credit_plan()
        out["credit.hidden"] = np.array(plan.hidden, dtype=np.bool_)
        out["credit.motor_distance"] = np.array(plan.motor_distance, dtype=np.int64)
        for name, index in plan.regions:
            out[f"credit.regions.{name}"] = np.array(index, dtype=np.int64)
    for name, run in learner.__dict__.get("_credit_streaks", {}).items():
        out[f"credit.streaks.{name}"] = np.int64(run)
    return out


def restore(learner: Learner, state: dict[str, Any]) -> None:
    """The graph's parameters, the configuration, the counts and the moments onto ``learner``,
    whose outputs, slots, masks, pairing, ties and rates are the state's (refused otherwise)."""
    same = (
        np.array_equal(learner.output_index, state["outputs"])
        and np.array_equal(learner.slot_sizes, state["slot_sizes"])
        and np.array_equal(np.asarray(learner.plastic_synapses), state["plastic_synapses"])
        and np.array_equal(np.asarray(learner.plastic_neurons), state["plastic_neurons"])
        and learner.reciprocal == bool(state["reciprocal"])
        and (learner.tie_groups is None) == ("tie_groups" not in state)
        and (learner.tie_groups is None
             or np.array_equal(np.asarray(learner.tie_groups), state["tie_groups"]))
        and (learner.synapse_rate is None) == ("synapse_rate" not in state)
    )
    if not same:
        raise ValueError("the state's outputs, masks and ties are not this learner's")
    graph = {k[6:]: v for k, v in state.items() if k.startswith("graph.")}
    graph_part.restore(learner.brain, graph)
    learner.config = config_of(state)
    if "synapse_rate" in state:
        learner.synapse_rate = np.array(state["synapse_rate"], dtype=np.float64)
    learner.updates = int(state["updates"])
    learner.contrast_updates = int(state["contrast_updates"])
    for name in _MOMENTS:
        setattr(learner, name, np.array(state[name], dtype=np.float64))
    learner.finite_lessons = int(state["finite_lessons"])
    learner.exhausted_lessons = int(state["exhausted_lessons"])
    runs = {k[len("credit.streaks."):]: int(v) for k, v in state.items()
            if k.startswith("credit.streaks.")}
    if runs or "_credit_streaks" in learner.__dict__:
        learner.__dict__["_credit_streaks"] = runs


def _free(drive: Any, warm: BrainState | None = None) -> dict[str, Any]:
    out: dict[str, Any] = {"drive": np.array(drive, dtype=np.float64)}
    if warm is not None:
        out.update(graph_part.brain_state(warm, "warm"))
    return out


def _targets(labels: Any) -> dict[str, Any]:
    labels = np.array(labels)
    if labels.dtype.kind not in "iuf":
        labels = labels.astype(np.float64)  # what the core refuses as the Python does
    return {"labels": labels.astype(np.int64) if labels.dtype.kind in "iu" else labels}


def _apply(delta_scale: Any, delta_bias: Any, usual: Any = None) -> dict[str, Any]:
    out = {"delta_scale": np.array(delta_scale, dtype=np.float64),
           "delta_bias": np.array(delta_bias, dtype=np.float64)}
    if usual is not None:
        out["usual"] = np.array(usual, dtype=np.float64)
    return out


def _step(drive: Any, labels: Any, warm: BrainState | None = None, weight: Any = None, *,
          answer: Any = None, targets: Any = None) -> dict[str, Any]:
    out: dict[str, Any] = {"drive": np.array(drive, dtype=np.float64)}
    if labels is not None:
        out.update(_targets(labels))
    if warm is not None:
        out.update(graph_part.brain_state(warm, "warm"))
    if weight is not None:
        out["weight"] = np.array(weight, dtype=np.float64)
    if answer is not None:
        read = np.array(answer)
        if read.dtype.kind not in "iub":
            raise ValueError("the core reads an answer of integer class indices")
        out["answer"] = read.astype(np.int64)
    if targets is not None:
        out["targets"] = np.array(targets, dtype=np.float64)
    return out


def report(value: dict[str, float]) -> dict[str, Any]:
    return {f"report.{k}": np.float64(v) for k, v in value.items()}


def stepped(value: tuple[LearnedState, dict[str, float]]) -> dict[str, Any]:
    """A lesson's result: each phase that ran (``free.*``, ``nudged.*``, ``opposite.*``), the
    rows taught where the lesson judged them (``taught``) and the report (``report.<key>``)."""
    learned, told = value
    out: dict[str, Any] = {}
    for name in ("free", "nudged", "opposite"):
        state = getattr(learned, name)
        if state is not None:
            out.update(graph_part.brain_state(state, name))
    if learned.taught is not None:
        out["taught"] = np.array(learned.taught, dtype=np.bool_)
    out.update(report(told))
    return out


def _labels(labels: Any, open: bool = False) -> dict[str, Any]:  # noqa: A002
    return {**_targets(labels), "open": np.bool_(open)}


def _no_kernel(value: Any) -> dict[str, Any]:
    if value is not None:
        raise ValueError("the core holds a learner of the cpu backend")
    return {}


METHODS = {
    "free": (_free, graph_part.brain_state),
    "targets": (_targets, lambda value: {"target": np.array(value, dtype=np.float64)}),
    "apply": (_apply, report),
    "step": (_step, stepped),
    "_untaught": (lambda taught: {"taught": np.array(taught, dtype=np.bool_)}, stepped),
    "_scheduled_credit": (lambda drive: {"drive": np.array(drive, dtype=np.float64)}, report),
    "_labels": (_labels, lambda value: {"labels": np.array(value, dtype=np.int64)}),
    "soft_targets": (lambda probabilities: {
        "probabilities": np.array(probabilities, dtype=np.float64)},
                     lambda value: {"target": np.array(value, dtype=np.float64)}),
    "_device_kernel": (lambda plus, minus: {}, _no_kernel),
}
