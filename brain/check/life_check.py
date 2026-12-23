"""The life side by side: the library's brain and the core over the same moments.

Two lives of ``check/life.py``. The pet's life (the default) is what the page lives: a brain
composed as the pet's is (``compose.compose``, the school's genes), retuned and taught three
lessons of 32 rows as its classroom does, reset, saved by the library, loaded and reset; its
state crosses to the core as ``export.py`` writes it. From there both sides only live: at every
moment the calls the pet's mind makes, in its order (``life.Mind``), on the library's brain
(``life.Library``) and on a brain held in the core, by the handle's calls by name
(``life.Handle``). The life takes the brain as the page does: it retunes the settings it
changes (``life.Pet.taken``: the actor's steps and entropy, the place records' rate and
amplitude, the arousal's threshold and heat), sets the recall memory's consolidation to the
contract's (0 where the contract names none) and rests at no moment. In mid-life two settings
are retuned every so often, and one such retune is refused on both sides. With the arousal's
threshold above zero the brain lives calm moments by its routine and wakes with a record.
``--rests`` keeps the brain's own consolidation and makes a moment a rest every so often.
``--schooled`` lives the first life of this port instead: the first composition
(``compose.compose_schooled``), taught by lessons within the life (``life.python_moment``,
``life.core_moment``). Compared are

- at every moment what the moment gave, name by name (the slot answers, what was said, the
  map's things, the gains, the focus, the surprise, what a caller reads of the brain, the
  refusals; in the schooled life also the map's answers, the bearing and a rest's counts):
  integers and flags identical, floats to the bit or within 1e-9; the first moment with an
  entry apart ends the run and names the entries;
- every ``--every`` moments and at the end the whole state: the library's brain as its module
  names it (``cadence_core.parts.brain.state_of``) against the core's exported state, entry by
  entry: to the bit, within 1e-9, or apart (named; the run fails).

In the pet's life a session ends and the next begins in mid-life: the library's brain is saved,
loaded and reset; the core's state is exported, its handle dropped, and a brain made again
from the exported state and reset. The library's file leaves some entries of the state out
(readings of the moment before, the learner's streaks, the actor's ``consolidated`` entries and
its dopamine) and gives others back at their start; the handle leaves the same out of the
exported state, and the run's account names them. ``--untouched`` makes the core's brain again
from the exported state whole: the state then stands apart at the session in what the file
leaves out.

A long life is checked in runs. A run starts at the life's beginning, or from a brain kept
by the run before (``--from kept.pickle --at T``) and the core's own state kept with it
(``--core state.cad1``), and writes both at its end (``--keep-python``, ``--keep-core``): the
core lives on from its own state through the whole life. Without ``--core`` the core starts
from the library's brain as it stands at the run's start.

    python check/life_check.py 300 --keep-python a.pickle --keep-core a.cad1
    python check/life_check.py 300 --from a.pickle --at 300 --core a.cad1 \\
        --keep-python b.pickle --keep-core b.cad1
    python check/life_check.py 300 --size large
    python check/life_check.py 300 --rests       # with rests and the brain's own consolidation
    python check/life_check.py 300 --schooled    # the first life, with its lessons
    python check/life_check.py 300 --raised      # the first composition at the pet's widths
    python check/life_check.py 300 --slot-heat 1,1,1,1,1,0.3   # the lie slot as mind.posture draws it

``--size`` and ``--genes`` give the pet's brain its size and options of ``Brain.compose`` laid
over the pet's (as ``compose.py`` takes them; the school's ``learning_surprise`` off is the
default). ``--school`` composes the school's episodic records too (``compose.SCHOOL_MEMORY``:
the place records' vote on the choice, its temporal context and its extinction), under
``--genes``. ``--brain FILE`` takes a brain the library saved (``Brain.save``) in the place of
the composed and taught one: loaded and reset on the library's side, exported as
``export.py`` writes it and reset in the core. ``--lessons`` gives a lesson on the moment's
observations at a session's first moment and every so often (``life.Pet``). ``--raised``
composes the first composition with four senses at the pet's widths (``compose.RAISED``),
teaches it two lessons of four rows at once and resets it; its scripted life begins with
``live``. A run that lives a life on (``--from``) names the life as the run
before did. ``--side python`` puts a second library brain in the core's place, restored from
the first one's state (``cadence_core.parts.brain.restore``): the check of ``state_of`` and
``restore`` themselves.

``--trail N`` names the N largest gaps at each comparison of the state. ``--drift`` lives on
after a state apart, and after an answer whose floats alone are apart, and keeps both sides at
the end, to show how the gaps grow over a life: the run fails all the same, at the first
entry apart, and an answer apart in an integer, a flag or a shape ends it.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent / "py"))
sys.path.insert(0, str(HERE))
os.environ.setdefault("NUMBA_NUM_THREADS", "1")

import compose as composition  # noqa: E402
import export  # noqa: E402
import life  # noqa: E402
from cadence_core import pack, unpack  # noqa: E402
from cadence_core.parts import brain as twin  # noqa: E402
from wasm_core import core_of  # noqa: E402

TOLERANCE = 1e-9  # floats apart by more are apart


def gap_of(x: np.ndarray, y: np.ndarray) -> float:
    """The largest gap of two float arrays of one shape. A NaN that both hold at one place
    (a thing with no place) and equal infinities are no gap; a NaN that one side holds alone
    is an infinite gap."""
    x, y = np.asarray(x, dtype=np.float64), np.asarray(y, dtype=np.float64)
    if not x.size:
        return 0.0
    with np.errstate(invalid="ignore"):
        same = (np.isnan(x) & np.isnan(y)) | (x == y)
        gap = float(np.max(np.where(same, 0.0, np.abs(x - y))))
    return np.inf if np.isnan(gap) else gap


def compared(ours: dict[str, Any], theirs: dict[str, Any]
             ) -> tuple[int, list[tuple[str, float]], list[tuple[str, Any]]]:
    """Two sets of named arrays, entry by entry: the count to the bit, the entries within the
    tolerance with their gaps, and the entries apart with what parts them (a name one side
    lacks, a shape, a kind, or the gap)."""
    bitwise, close, apart = 0, [], []
    for name in sorted(set(ours) ^ set(theirs)):
        apart.append((name, "only in the core" if name in ours else "only in the library"))
    for name, value in theirs.items():
        if name not in ours:
            continue
        x, y = np.asarray(ours[name]), np.asarray(value)
        if x.shape != y.shape:
            apart.append((name, f"shape {x.shape} against {y.shape}"))
        elif x.dtype.kind != y.dtype.kind:
            apart.append((name, f"kind {x.dtype} against {y.dtype}"))
        elif x.dtype.kind != "f":  # integers and flags: identical
            if np.array_equal(x, y):
                bitwise += 1
            else:
                apart.append((name, f"{int(np.sum(x != y))} of {x.size} differ"))
        elif x.tobytes() == y.astype(x.dtype).tobytes():
            bitwise += 1
        else:
            gap = gap_of(x, y)
            if gap <= TOLERANCE:
                close.append((name, gap))
            else:
                apart.append((name, gap))
    return bitwise, close, apart


class Tally:
    """The counts of a run for one kind of comparison (the answers, the state)."""

    def __init__(self) -> None:
        self.entries = self.bitwise = self.within = self.apart = self.checks = 0
        self.gaps: dict[str, float] = {}  # each entry within the tolerance: its largest gap

    def add(self, found: tuple[int, list[tuple[str, float]], list[tuple[str, Any]]]) -> None:
        bitwise, close, apart = found
        self.checks += 1
        self.bitwise += bitwise
        self.within += len(close)
        self.apart += len(apart)
        self.entries += bitwise + len(close) + len(apart)
        for name, gap in close:
            self.gaps[name] = max(self.gaps.get(name, 0.0), gap)

    def told(self) -> str:
        worst = max(self.gaps.items(), key=lambda pair: pair[1], default=None)
        within = f"{self.within} within {TOLERANCE:g}"
        if worst is not None:
            within += f" (largest {worst[1]:.1e} at {worst[0]})"
        return f"{self.entries} entries, {self.bitwise} to the bit, {within}, {self.apart} apart"


def gathered(names: list[str]) -> list[str]:
    """Names with those of one parent gathered as ``parent.*`` where it has three or more."""
    parents: dict[str, list[str]] = {}
    for name in names:
        parents.setdefault(name.rpartition(".")[0], []).append(name)
    out: list[str] = []
    for parent, held in parents.items():
        out.extend([f"{parent}.*"] if len(held) >= 3 and parent else held)
    return out


def shown(apart: list[tuple[str, Any]], most: int) -> str:
    told = [f"{name}: {why:.3e}" if isinstance(why, float) else f"{name}: {why}"
            for name, why in apart[:most]]
    return "; ".join(told) + (f"; and {len(apart) - most} more" if len(apart) > most else "")


def _kept_state(path: str, named: dict[str, Any]) -> dict[str, Any]:
    """The core's kept state as a library brain restores it: a number crosses a file as a row
    of one, and stands alone where ``named`` (the library's own state) holds it so."""
    kept = unpack(Path(path).read_bytes())
    return {name: np.asarray(value).reshape(np.shape(named[name]))
            if name in named and np.ndim(named[name]) == 0 else value
            for name, value in kept.items()}


class Schooled:
    """The first life: the first composition, its lessons within the life, the map's
    questions. ``moment`` plays one moment on both sides and gives what each gave."""

    def __init__(self, a: argparse.Namespace, contract: dict[str, Any], core: Any) -> None:
        self.side, self.core = a.side, core
        options = dict(composition.RAISED) if a.raised else {}
        if a.kept:
            self.brain, self.action = life.kept_python(a.kept)
            self.first = a.at
        else:
            self.brain, self.action, self.first = composition.compose_schooled(**options), None, 0
            if a.raised:
                life.raise_python(self.brain, seed=a.seed)
        self.script = life.Script(contract, composition.look_of(contract), seed=a.seed,
                                  school=0 if a.raised else 10,
                                  widths=life.widths_of(self.brain))
        self.other: Any = None
        self.held: Any = None
        if a.side == "python":
            self.other = composition.compose_schooled(**options)
            named = twin.state_of(self.brain)
            twin.restore(self.other, _kept_state(a.core, named) if a.core else named)
        else:
            state = unpack(Path(a.core).read_bytes()) if a.core else twin.state_of(self.brain)
            self.held = life.Held(core, core.brain(state))
        self.told = " (raised)" if a.raised else " (schooled)"

    def states(self) -> tuple[dict[str, Any], dict[str, Any]]:
        ours = twin.state_of(self.other) if self.side == "python" \
            else self.core.brain_state(self.held.handle)
        return dict(ours), dict(twin.state_of(self.brain))

    def moment(self, t: int) -> tuple[dict[str, Any], dict[str, Any], str]:
        event = self.script.moment(t, self.action)
        theirs = life.python_moment(self.brain, self.script, event)
        if self.side == "python":
            ours = life.python_moment(self.other, self.script, event)
        else:
            ours = life.core_moment(self.core, self.held, self.script, event)
        self.action = theirs.get("action", self.action)
        return ours, theirs, event["operation"]

    def keep(self, python: str, core: str) -> None:
        if python:
            life.keep_python(self.brain, self.action, python)
        if core and self.side == "core":
            Path(core).write_bytes(pack(self.states()[0]))


class Pets:
    """The pet's life: a brain as the school leaves it, saved, loaded and reset, and from
    there the moments of the pet's mind on both sides. ``directory`` takes the library's
    saved brain."""

    def __init__(self, a: argparse.Namespace, contract: dict[str, Any], core: Any,
                 directory: str) -> None:
        self.side, self.core, self.directory = a.side, core, directory
        beside: dict[str, Any] | None = None
        if a.kept:
            brain, _, beside = life.kept_whole(a.kept)
            if beside is None:
                raise SystemExit(f"{a.kept} keeps no life of the pet (kept by a run of the "
                                 "first life: name --schooled or --raised)")
            self.first, path = a.at, ""
        else:
            self.first = 0
            if a.brain:  # a brain as the library saved it, loaded and reset
                from cadence import Brain

                brain, path = Brain.load(a.brain), a.brain
                brain.reset()
            else:
                school = {**composition.SCHOOL,
                          **(composition.SCHOOL_MEMORY if a.school else {})}
                brain = composition.compose(size=a.size,
                                            genes={**school, **json.loads(a.genes)})
                life.school_python(brain, composition.CLASSROOM, seed=a.seed)
                brain, path = life.begin_python(brain, directory)
        self.script = life.Pet(contract, composition.look_of(contract), life.widths_of(brain),
                               seed=a.seed, rests=a.rests, lessons=a.lessons)
        heat = [float(v) for v in a.slot_heat.split(",")] if a.slot_heat else None
        self.python = life.Library(brain, heat)
        other_mind = None if beside is None else beside["core" if a.core else "python"]
        if a.side == "python":
            other, _ = life.begin_python(brain, directory)
            named = twin.state_of(brain)
            twin.restore(other, _kept_state(a.core, named) if a.core else named)
            self.other: Any = life.Library(other, heat)
        elif a.core:
            self.other = life.Handle(core, core.brain(unpack(Path(a.core).read_bytes())),
                                     a.untouched, heat)
        elif path:  # the saved brain crosses as ``export.py`` writes it, and is reset
            self.other = life.Handle(core, core.brain(unpack(export.exported(path))),
                                     a.untouched, heat)
            self.other.ask("reset")
        else:
            self.other = life.Handle(core, core.brain(twin.state_of(brain)), a.untouched, heat)
        self.mind = life.Mind(self.python, self.script,
                              kept=None if beside is None else beside["python"])
        self.other_mind = life.Mind(self.other, self.script, kept=other_mind)
        given = [Path(a.brain).name] if a.brain and not a.kept else [a.size]
        given += [told for told, on in (("the school's episodic records", a.school),
                                        ("with rests", a.rests), ("with lessons", a.lessons))
                  if on]
        self.told = f" (the pet, {', '.join(given)})"

    def states(self) -> tuple[dict[str, Any], dict[str, Any]]:
        return self.other.state(), self.python.state()

    def moment(self, t: int) -> tuple[dict[str, Any], dict[str, Any], str]:
        event = self.script.moment(t)
        theirs = self.mind.moment(event, self.directory)
        ours = self.other_mind.moment(event, self.directory)
        return ours, theirs, "session" if event["session"] else event["operation"]

    def keep(self, python: str, core: str) -> None:
        if python:
            life.keep_python(self.python.brain, None, python,
                             beside={"python": self.mind.kept(), "core": self.other_mind.kept()})
        if core and self.side == "core":
            Path(core).write_bytes(pack(self.other.state()))

    def account(self) -> str:
        """What the run's moments held on the library's side, by its kind, and what the
        library's file left out of the brain's state at the run's latest session."""
        told = "  the run held: " + ", ".join(
            f"{count} {kind}" for kind, count in sorted(self.mind.counts.items()))
        told += "\n  the library's brain lived: " + ", ".join(
            f"{count} moments {kind}" for kind, count in sorted(self.python.lived.items()))
        left = getattr(self.python, "unsaved", None)
        if left is not None:
            told += (f"\n  the library's file left out {len(left[0])} entries of the state "
                     f"({', '.join(gathered(left[0]))}) and gave {len(left[1])} back at their "
                     f"start ({', '.join(left[1])})")
        return told


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("moments", type=int, nargs="?", default=300)
    p.add_argument("--from", dest="kept", default="",
                   help="a library brain kept by an earlier run (--keep-python)")
    p.add_argument("--at", type=int, default=0, help="the moment the kept brain stands at")
    p.add_argument("--core", default="",
                   help="the core's state kept by an earlier run (--keep-core); without it "
                        "the core starts from the library's brain")
    p.add_argument("--keep-python", default="", help="write the library's brain at the end")
    p.add_argument("--keep-core", default="", help="write the core's state at the end")
    p.add_argument("--every", type=int, default=50,
                   help="moments between two comparisons of the whole state")
    p.add_argument("--schooled", action="store_true",
                   help="the first life: the first composition, taught within its life")
    p.add_argument("--raised", action="store_true",
                   help="the first life on the first composition at the pet's widths, from "
                        "its raising on")
    p.add_argument("--size", default="standard", choices=sorted(composition.SIZES),
                   help="the size of the pet's brain")
    p.add_argument("--genes", default="{}",
                   help="options of Brain.compose laid over the pet's and the school's, as JSON")
    p.add_argument("--school", action="store_true",
                   help="the pet's brain with the school's episodic records "
                        "(compose.SCHOOL_MEMORY)")
    p.add_argument("--brain", default="",
                   help="the pet's life on a brain the library saved (Brain.save), in the place "
                        "of the composed and taught one")
    p.add_argument("--lessons", action="store_true",
                   help="the pet's life with a lesson on the moment's observations every so "
                        "often")
    p.add_argument("--side", choices=("core", "python"), default="core",
                   help="what lives beside the library's brain: the core, or a second "
                        "library brain restored from the first one's state")
    p.add_argument("--seed", type=int, default=7, help="the life's seed")
    p.add_argument("--slot-heat", default="",
                   help="a factor a motor slot on the temperature where live draws its answers, "
                        "as the pet's mind gives the lie slot (mind.posture), such as 1,1,1,1,1,0.3")
    p.add_argument("--show", type=int, default=12, help="the entries apart that are named")
    p.add_argument("--trail", type=int, default=0,
                   help="at each comparison of the state, name this many of its largest gaps")
    p.add_argument("--rests", action="store_true",
                   help="the pet's life with rests and the brain's own recall consolidation "
                        "(the page's life sets the consolidation to the contract's and rests "
                        "at no moment)")
    p.add_argument("--wasm", default="",
                   help="the core's WebAssembly module, run through Node, in the place of the "
                        "shared library; with both: before the path, the two held against "
                        "each other")
    p.add_argument("--untouched", action="store_true",
                   help="at a session of the pet's life the core's brain is made again from "
                        "its state as exported, with what the library's file leaves out")
    p.add_argument("--drift", action="store_true",
                   help="live on after a state or an answer's floats apart, to show how the "
                        "gaps grow, and keep both sides at the end; the run fails all the "
                        "same, at the first entry apart")
    a = p.parse_args()

    contract = composition.spec()
    core = core_of(a.wasm) if a.side == "core" or a.core else None
    with tempfile.TemporaryDirectory() as directory:
        if a.schooled or a.raised:
            lived_life: Any = Schooled(a, contract, core)
        else:
            lived_life = Pets(a, contract, core, directory)
        return run(a, lived_life)


def run(a: argparse.Namespace, both: Any) -> int:
    """The run's moments on both sides, compared, and the run's account."""
    first = both.first
    answers, states = Tally(), Tally()
    began = time.perf_counter()
    lived, failed = 0, ""

    def state_check(t: int) -> bool:
        found = compared(*both.states())
        states.add(found)
        if a.trail:
            worst = sorted(found[1], key=lambda pair: -pair[1])[:a.trail]
            print(f"  state after moment {t}: {found[0]} to the bit, {len(found[1])} within: "
                  + ", ".join(f"{name} {gap:.1e}" for name, gap in worst), flush=True)
        if found[2]:
            print(f"  state after moment {t}: {len(found[2])} entries apart: "
                  f"{shown(found[2], a.show)}")
        return not found[2]

    if not state_check(first - 1):
        failed = f"the state at the start (before moment {first})"
    ended = bool(failed) and not a.drift
    forked = False  # an integer, a flag or a shape of an answer apart: the lives part there
    for t in range(first, first + a.moments):
        if ended:
            break
        ours, theirs, operation = both.moment(t)
        lived += 1
        found = compared(ours, theirs)
        answers.add(found)
        if found[2]:
            print(f"  moment {t} ({operation}): {len(found[2])} entries apart: "
                  f"{shown(found[2], a.show)}")
            forked = any(not isinstance(why, float) for _, why in found[2])
            if forked or not a.drift:
                state_check(t)
            failed = failed or f"the answers of moment {t}"
            if forked or not a.drift:
                break
        if (lived % a.every == 0 or lived == a.moments) and not state_check(t):
            failed = failed or f"the state after moment {t}"
            ended = not a.drift
    if not failed or (a.drift and not forked):
        both.keep(a.keep_python, a.keep_core)
    if hasattr(both, "account"):
        print(both.account())
    for name, gap in sorted(states.gaps.items(), key=lambda pair: -pair[1])[:a.show]:
        print(f"  state within: {name} {gap:.1e}")
    for name, gap in sorted(answers.gaps.items(), key=lambda pair: -pair[1])[:a.show]:
        print(f"  answers within: {name} {gap:.1e}")
    beside = "the core" if a.side == "core" else "a restored library brain"
    print(f"LIFE {first}..{first + lived} beside {beside}{both.told}: {lived} moments "
          f"({time.perf_counter() - began:.0f} s); answers: {answers.told()}; "
          f"state at {states.checks} checks: {states.told()}"
          + (f"; FAILED at {failed}" if failed else ""))
    return 1 if failed or answers.apart or states.apart else 0


if __name__ == "__main__":
    sys.exit(main())
