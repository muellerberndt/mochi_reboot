"""The page's view of the brain, read from the core beside the library's reading.

The pet's life of ``check/life_check.py`` (the same options: ``--brain FILE``, ``--school``,
``--lessons``, ``--wasm``) runs on the library's brain and in the core. After every moment the
page's reading (``nursery/brainview.py``, ``BrainReading``, without its rounding) reads the
library's brain, and a second reading of the same class reads what the core gives: the
settled activation and the dopamine of the call ``view`` (a dopamine that ``dopamine.set``
counts as set since the view before stands as a new one), and the populations and the senses'
columns of ``layout``. The two readings agree within 1e-9 in every number, and exactly in
their regions, their samples and whether a dopamine is given; the core's activation agrees
with the library's. A session of the life makes both readers afresh, as a page does with a
brain it loads.

    python check/brain_view.py 120 --brain school.npz --lessons
"""
from __future__ import annotations

import argparse
import importlib.util
import sys
import tempfile
from pathlib import Path
from types import SimpleNamespace
from typing import Any

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent / "py"))
sys.path.insert(0, str(HERE))

import compose as composition  # noqa: E402
import life_check  # noqa: E402
from wasm_core import core_of  # noqa: E402

TOLERANCE = 1e-9
READING = HERE.parent.parent / "nursery" / "brainview.py"


def reading_module() -> Any:
    """The page's reading, its rounding left out (each number as it is computed)."""
    spec = importlib.util.spec_from_file_location("brainview", READING)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.round = lambda value, places=None: value  # the module's own name, before builtins
    return module


class CoreBrain:
    """What the reading reads of a brain, from the core: the connectome's populations and the
    senses from ``layout``, the actor's settled state and dopamine from ``view``."""

    def __init__(self, layout: dict[str, Any]) -> None:
        populations = {k[len("population."):]: np.arange(int(v[0]), int(v[1]))
                       for k, v in layout.items() if k.startswith("population.")}
        n = max(int(v[1]) for k, v in layout.items() if k.startswith("population."))
        self.connectome = SimpleNamespace(populations=populations, n=n)
        self.senses: dict[str, Any] = {}
        for name, span in layout.items():
            if not name.startswith("senses."):
                continue
            sense, _, field = name[len("senses."):].partition("/")
            run = slice(int(span[0]), int(span[1]))
            if field:
                held = self.senses.get(sense)
                self.senses[sense] = {**(held if isinstance(held, dict) else {}), field: run}
            elif sense not in self.senses:
                self.senses[sense] = run
        self.basal_ganglia = SimpleNamespace(state=None, dopamine=None)
        self.seen: int | None = None

    def viewed(self, out: dict[str, Any]) -> None:
        held = self.basal_ganglia
        held.state = (None if "activation" not in out
                      else SimpleNamespace(activation=np.asarray(out["activation"])))
        count = int(np.asarray(out["dopamine.set"]).reshape(()))
        if "dopamine" not in out:
            held.dopamine = None
        elif held.dopamine is None or count != self.seen:  # a dopamine set since: a new one
            held.dopamine = np.array(out["dopamine"], dtype=float)
        self.seen = count


def apart(ours: Any, theirs: Any, path: str = "") -> tuple[list[str], float]:
    """What parts two readings, and the largest gap of their numbers."""
    if isinstance(theirs, dict):
        if not isinstance(ours, dict) or list(ours) != list(theirs):
            return [f"{path or 'the reading'}: other entries"], 0.0
        told, gap = [], 0.0
        for key in theirs:
            more, most = apart(ours[key], theirs[key], f"{path}.{key}" if path else key)
            told += more
            gap = max(gap, most)
        return told, gap
    if (ours is None) != (theirs is None):
        return [f"{path}: {ours} against {theirs}"], 0.0
    if theirs is None:
        return [], 0.0
    x, y = np.asarray(ours, dtype=float), np.asarray(theirs, dtype=float)
    if x.shape != y.shape:
        return [f"{path}: shape {x.shape} against {y.shape}"], 0.0
    gap = float(np.max(np.abs(x - y))) if x.size else 0.0
    return ([f"{path}: {gap:.3e}"] if gap > TOLERANCE else []), gap


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("moments", type=int, nargs="?", default=120)
    p.add_argument("--brain", default="", help="a brain the library saved (Brain.save)")
    p.add_argument("--school", action="store_true", help="the school's episodic records")
    p.add_argument("--lessons", action="store_true", help="lessons within the life")
    p.add_argument("--size", default="standard", choices=sorted(composition.SIZES))
    p.add_argument("--seed", type=int, default=7)
    p.add_argument("--wasm", default="", help="the WebAssembly module (both: for the two)")
    a = p.parse_args()
    lived = argparse.Namespace(kept="", at=0, core="", size=a.size, genes="{}", school=a.school,
                               brain=a.brain, lessons=a.lessons, rests=False, seed=a.seed,
                               side="core", untouched=False)
    module = reading_module()
    core = core_of(a.wasm)
    readings = given = 0
    largest = 0.0
    with tempfile.TemporaryDirectory() as directory:
        pets = life_check.Pets(lived, composition.spec(), core, directory)

        def readers() -> tuple[Any, Any, CoreBrain]:
            shadow = CoreBrain(pets.other.held.layout)
            return module.BrainReading(pets.python.brain), module.BrainReading(shadow), shadow

        theirs_reader, ours_reader, shadow = readers()
        for t in range(a.moments):
            pets.moment(t)
            if theirs_reader.brain is not pets.python.brain:  # a session: both read afresh
                theirs_reader, ours_reader, shadow = readers()
            out = pets.other.held.call("view")
            shadow.viewed(out)
            theirs, ours = theirs_reader.read(), ours_reader.read()
            told, gap = apart(ours, theirs)
            state = pets.python.brain.basal_ganglia.state
            if state is not None and "activation" in out:
                n = pets.python.brain.connectome.n
                more, most = apart(out["activation"],
                                   np.asarray(state.activation, dtype=float).reshape(-1)[:n],
                                   "activation")
                told, gap = told + more, max(gap, most)
            largest = max(largest, gap)
            readings += 1
            given += theirs is not None and theirs.get("dopamine") is not None
            if told:
                print(f"VIEW apart at moment {t}: " + "; ".join(told[:8]))
                return 1
        print(f"  regions read: {', '.join(theirs_reader.regions)}")
    print(f"VIEW {readings} readings, {given} with a dopamine set since the reading before, "
          f"largest gap {largest:.1e} (within {TOLERANCE:g}), 0 apart")
    return 0


if __name__ == "__main__":
    sys.exit(main())
