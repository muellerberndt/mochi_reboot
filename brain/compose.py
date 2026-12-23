"""Mochi's brain, composed on the Cadence library (cadence-net 1.0.0rc1), and its state file.

The pet's brain is composed as the nursery composes it: the senses in the order and at the
widths of the contract's ``brain_senses`` (``spec/interface.json``), the eyes declared as the
fields of the look (each reading on tuned cells, ``cadence.senses.Things``), a map of the room
with one unit a kind and the look's fields as its value groups, and the nursery's options
(``PET``). Every width and every sense's name is read from the contract.

    python brain/compose.py --out mochi.cad1                    # the pet's brain, standard size
    python brain/compose.py --size large --seed 3 --out large.cad1
    python brain/compose.py --genes '{"learning_surprise": false}' \\
        --retune '{"learning_credit_calibration": 64}' --out school.cad1
    python brain/compose.py --schooled --out room.cad1          # the first composition

``--genes`` lays options of ``Brain.compose`` over the pet's (a null removes one) and
``--retune`` changes settings after composing (``Brain.retune``). ``--modules``, ``--code`` and
``--bound`` give the three widths of a size on their own.

``--schooled`` composes the first brain of this port, the one the schooled life of the checks
is lived with: the senses at the room's widths (the contract's ``senses``), lessons rehearsed
and the library's hold of the surprise's focus. ``--raised`` is that brain with four senses at
the pet's widths, the pet's hold and no rehearsal (``RAISED``); ``--widths``,
``--surprise-hold`` and ``--no-rehearsal`` give each of these on its own.

The state file holds the brain's whole state as named arrays (``cadence_core.pack``): what the
Rust core loads (``Animal::load``) and a page fetches. ``export.py`` writes the state file of a
brain the library saved. This script runs outside the page.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
SPEC = HERE.parent / "spec" / "interface.json"
# the three widths of a size: the cortex's modules, the code and the bound records
SIZES: dict[str, dict[str, Any]] = {
    "small": {"modules": (96, 48, 48), "code": 192, "bound": 192},
    "standard": {"modules": (128, 64, 64), "code": 256, "bound": 256},
    "large": {"modules": (256, 128, 128), "code": 512, "bound": 512},
}
# the pet's options beside its senses, its slots, its map and its size
PET: dict[str, Any] = {
    "cortex_reads": "both", "apical": 0.1, "returns": 1.0, "teaching": "deep",
    "surprise": {"hold": 0.95}, "voice": "ear", "recall_heads": 2, "recall_strength": True,
    "recall_importance": True, "recall_consolidation": 2.0, "recall_match": 0.75,
    "arousal": {"threshold": 0.0}, "temperature": 0.1, "actor_gamma": 0.98,
    "actor_entropy": 0.02, "actor_consolidation": 1.0, "maturity": True,
    "memory_fade": 1.2e-4, "learning_credit_window": 15,
}
# what the school composes with, and what its classroom retunes before the first lesson
SCHOOL: dict[str, Any] = {"learning_surprise": False}
CLASSROOM: dict[str, Any] = {"learning_credit_calibration": 64}
# the school's episodic records, laid over ``SCHOOL``: the place records vote on the choice under
# a temporal context, and a payment's own store extinguishes a vote that stopped paying
SCHOOL_MEMORY: dict[str, Any] = {"memory_choice": True, "memory_context": 0.8,
                                 "memory_extinction": 0.5}
# the first composition with the pet's widths of four senses, as ``compose_schooled``'s arguments
RAISED: dict[str, Any] = {"widths": {"ring": 336, "gaze": 25, "rays": 48, "body": 42},
                          "surprise_hold": 0.95, "rehearsal": 0.0}


def spec(path: str | Path | None = None) -> dict[str, Any]:
    with open(path or SPEC, encoding="utf-8") as held:
        return dict(json.load(held))


def look_of(contract: dict[str, Any]) -> Any:
    """The library's sense for things over the look's readings: each reading from 0 to 1 on
    the contract's count of tuned cells."""
    from cadence.senses import Things

    return Things({name: (0.0, 1.0) for name in contract["look"]["readings"]},
                  per=int(contract["look"]["cells"]))


def _named(contract: dict[str, Any], order: list[str], widths: dict[str, int]) -> dict[str, Any]:
    """The senses in ``order`` at ``widths``, the eyes as the look's fields."""
    look = look_of(contract)
    out: dict[str, Any] = {}
    for name in order:
        if name == "eyes":
            if sum(look.widths.values()) != widths[name]:
                raise ValueError("the eyes' width is the look's readings times their cells")
            out[name] = dict(look.widths)
        else:
            out[name] = widths[name]
    return out


def brain_senses(contract: dict[str, Any]) -> dict[str, Any]:
    """The senses as the pet's brain takes them: the order and the widths of the contract's
    ``brain_senses``."""
    held = contract["brain_senses"]
    order = [str(name) for name in held["order"]]
    return _named(contract, order, {name: int(held[name]["width"]) for name in order})


def senses_of(contract: dict[str, Any], widths: dict[str, int] | None = None) -> dict[str, Any]:
    """The senses as the room gives them, in the contract's order: each width of the
    contract's ``senses`` (``widths`` gives a sense another)."""
    given = dict(widths or {})
    order = [str(name) for name in contract["sense_order"]]
    unknown = sorted(set(given) - set(order))
    if unknown:
        raise ValueError(f"no sense {unknown[0]!r} in the contract")
    return _named(contract, order, {
        name: int(given.get(name, contract["senses"][name]["width"])) for name in order})


def compose(*, seed: int = 0, size: str = "standard", modules: tuple[int, ...] | None = None,
            code: int | None = None, bound: int | None = None,
            contract: dict[str, Any] | None = None, genes: dict[str, Any] | None = None) -> Any:
    """The pet's brain as the nursery composes it: the senses of the contract's
    ``brain_senses`` by name, six action slots, a deep cortex taught through its apical side,
    the map of the room with learned physics and surprise, the brain's own surprise and focus,
    records of bound moments with a voice in the ear's format, a recall memory of two heads
    with consolidation at rest, arousal, maturity and fading place records. ``size`` names the
    three widths, each of which ``modules``, ``code`` and ``bound`` give on its own. ``genes``
    are options of ``Brain.compose`` laid over these; one given as None is left out."""
    from cadence import Brain
    from cadence.space.map import Map

    contract = contract or spec()
    if size not in SIZES:
        raise ValueError(f"a size is one of {', '.join(SIZES)}")
    shape = SIZES[size]
    look = look_of(contract)
    slots = tuple(int(w) for w in contract["actions"]["widths"])
    home = Map(tuple(contract["room"]["map_plane"]), tuple(contract["room"]["map_cells"]),
               units=len(contract["kinds"]), values=dict(look.widths), physics=True,
               surprise=True, empty="near")
    options: dict[str, Any] = {
        "senses": brain_senses(contract), "actions": sum(slots), "slots": slots,
        "code": int(shape["code"] if code is None else code),
        "modules": tuple(shape["modules"] if modules is None else modules),
        "bound": int(shape["bound"] if bound is None else bound),
        "trained": [home], **PET, "seed": seed}
    options.update(genes or {})
    return Brain.compose(**{name: value for name, value in options.items()
                            if value is not None})


def compose_schooled(*, seed: int = 0, modules: tuple[int, ...] = (128, 64, 64),
                     code: int = 256, bound: int = 256,
                     contract: dict[str, Any] | None = None,
                     widths: dict[str, int] | None = None,
                     surprise_hold: float | None = None, rehearsal: float = 1.0) -> Any:
    """The first brain of this port: the senses at the room's widths (the contract's
    ``senses``), a map whose units the library counts, lessons rehearsed. ``widths`` gives a
    sense another width, ``surprise_hold`` the hold of the surprise's focus (the library's
    without it), and ``rehearsal`` the share of a lesson's rows rehearsed (0: none)."""
    from cadence import Brain
    from cadence.space.map import Map

    contract = contract or spec()
    look = look_of(contract)
    slots = tuple(int(w) for w in contract["actions"]["widths"])
    home = Map(tuple(contract["room"]["map_plane"]), tuple(contract["room"]["map_cells"]),
               values=dict(look.widths), physics=True, surprise=True, empty="near")
    learning: dict[str, Any] = {"learning_rehearsal": float(rehearsal)} if rehearsal else {}
    return Brain.compose(
        senses=senses_of(contract, widths), actions=sum(slots), slots=slots, code=code,
        cortex_reads="both", modules=tuple(modules), apical=0.1, returns=1.0, teaching="deep",
        trained=[home],
        surprise=True if surprise_hold is None else {"hold": float(surprise_hold)},
        bound=bound, voice="ear",
        recall_heads=2, recall_strength=True, recall_importance=True,
        recall_consolidation=2.0, recall_match=0.75, **learning,
        arousal={"threshold": 0.0}, temperature=0.1,
        actor_gamma=0.98, actor_entropy=0.02, actor_consolidation=1.0,
        maturity=True, memory_fade=1.2e-4, learning_credit_window=15, seed=seed)


def state_file(brain: Any) -> bytes:
    """The brain's whole state as the core reads it."""
    sys.path.insert(0, str(HERE / "py"))
    from cadence_core import pack
    from cadence_core.parts import brain as brain_part

    return pack(brain_part.state_of(brain))


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--size", default="standard", choices=sorted(SIZES))
    p.add_argument("--modules", default="", help="the three module widths, with commas")
    p.add_argument("--code", type=int, default=None)
    p.add_argument("--bound", type=int, default=None)
    p.add_argument("--genes", default="{}",
                   help="options of Brain.compose laid over the pet's, as JSON; a null "
                        "removes one")
    p.add_argument("--retune", default="{}",
                   help="settings changed after composing (Brain.retune), as JSON")
    p.add_argument("--spec", default=str(SPEC))
    p.add_argument("--schooled", action="store_true",
                   help="the first composition, the one the schooled life is lived with")
    p.add_argument("--raised", action="store_true",
                   help="the first composition with four senses at the pet's widths (RAISED)")
    p.add_argument("--widths", default="",
                   help="with --schooled: senses' widths other than the room's, as name=width "
                        "with commas")
    p.add_argument("--surprise-hold", type=float, default=None,
                   help="with --schooled: the hold of the surprise's focus")
    p.add_argument("--no-rehearsal", action="store_true",
                   help="with --schooled: rehearse no lessons")
    p.add_argument("--out", default="mochi.cad1", help="the state file to write")
    a = p.parse_args()
    contract = spec(a.spec)
    modules = tuple(int(w) for w in a.modules.split(",")) if a.modules else None
    first = a.schooled or a.raised or a.widths or a.surprise_hold is not None or a.no_rehearsal
    if first:
        if json.loads(a.genes):
            p.error("--genes lays options over the pet's composition")
        other: dict[str, Any] = {**RAISED, "widths": dict(RAISED["widths"])} if a.raised else {}
        for pair in filter(None, a.widths.split(",")):
            name, width = pair.split("=")
            other.setdefault("widths", {})[name.strip()] = int(width)
        if a.surprise_hold is not None:
            other["surprise_hold"] = a.surprise_hold
        if a.no_rehearsal:
            other["rehearsal"] = 0.0
        shape = SIZES[a.size]
        brain = compose_schooled(
            seed=a.seed, modules=modules or shape["modules"],
            code=shape["code"] if a.code is None else a.code,
            bound=shape["bound"] if a.bound is None else a.bound, contract=contract, **other)
    else:
        brain = compose(seed=a.seed, size=a.size, modules=modules, code=a.code, bound=a.bound,
                        contract=contract, genes=json.loads(a.genes))
    if json.loads(a.retune):
        brain.retune(**json.loads(a.retune))
    try:
        data = state_file(brain)
    except ValueError as refused:  # a part the core holds no port of
        sys.exit(f"compose.py: {refused}")
    Path(a.out).write_bytes(data)
    print(f"{a.out}: {len(data)} bytes, inputs {brain.inputs}, neurons {brain.connectome.n}, "
          f"synapses {len(brain.connectome.pre)}")


if __name__ == "__main__":
    main()
