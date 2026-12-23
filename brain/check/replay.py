"""A part's calls in a synthetic life, replayed in the core.

A life of ``check/life.py`` runs on the library's brain, the reference: the pet's life (a
brain as the school leaves it, saved, loaded and reset, and the moments of the pet's mind) or,
with ``--schooled``, the first life of this port (the first composition, taught by lessons
within its life). Every call of the part's methods is kept with the part's state before it,
its arguments, what it returned and the state after it (``cadence_core.parts``). Each call is
then made in the core on the state before, and what it returned and the state it leaves are
compared entry by entry: to the bit, within a tolerance (shown), or apart (the first few
shown). A part with no call recorded fails the check.

    python check/replay.py arousal [moments] [--stream] [--methods a,b] [--from kept.pickle]
    python check/replay.py learner 30 --schooled
    python check/replay.py brain 20 --methods reset,map.reset --then map.reset,reset

A part module may define ``calling(obj, method, args, kwargs) -> (args, kwargs, after)``: the
call's arguments as the Python method takes them and ``after()``, the named arguments known
once the call has run. ``--stream`` replays each call as it is made and keeps none. A kept
call owns its arrays (a view of an array the library writes in place is copied when the call
is kept) and carries a digest of every entry, taken when it is kept and held against the entry
when the call is replayed: an entry that changed in memory between the two is named and fails
the run. A call apart is shown with the place where each entry is furthest apart.
``--skip N`` lives N moments before the recording begins. A call the library refuses
(``ValueError``, ``RuntimeError``) is checked as well: the core must refuse it. ``--then``
names calls made once after the life's moments, without arguments (a call the life itself
never makes). ``--retunes`` gives ``retune`` calls made after the life's moments one after
another, with commas: a temperature alone, or settings by name joined by ``+``
(``actor_eta=0.2+actor_eta_bias=none``, ``arousal.heat=1.5`` for the mapping ``arousal``);
values the library refuses among them (zero or a negative temperature, ``nan``, ``true``, a
rate above its bound). ``--rests`` lives the pet's life with rests and the brain's own recall
consolidation. ``--school`` composes the pet's brain with the school's episodic records
(``compose.SCHOOL_MEMORY``), ``--brain FILE`` lives the pet's life on a brain the library saved,
``--lessons`` gives the pet's life its lessons (``check/life_check.py`` names the same).
"""
from __future__ import annotations

import argparse
import os
import sys
import tempfile
import time
import zlib
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent / "py"))
sys.path.insert(0, str(HERE))
os.environ.setdefault("NUMBA_NUM_THREADS", "1")

import compose as composition  # noqa: E402
import life  # noqa: E402
from cadence_core import Refused  # noqa: E402
from cadence_core.parts import part as part_module  # noqa: E402
from wasm_core import core_of  # noqa: E402

p = argparse.ArgumentParser()
p.add_argument("part")
p.add_argument("moments", type=int, nargs="?", default=40)
p.add_argument("--tolerance", type=float, default=1e-9)
p.add_argument("--calls", type=int, default=4000, help="the most calls kept")
p.add_argument("--stream", action="store_true",
               help="replay each call as it is made, keeping none (every call of the life)")
p.add_argument("--methods", default="",
               help="the part's methods recorded, by name with commas (every one by default)")
p.add_argument("--seed", type=int, default=7, help="the life's seed")
p.add_argument("--skip", type=int, default=0, help="moments lived before the recording begins")
p.add_argument("--from", dest="kept", default="",
               help="a reference brain kept by check/life.py (keep_python), lived on from "
                    "the moment --at")
p.add_argument("--at", type=int, default=0, help="the moment a kept brain stands at")
p.add_argument("--show", type=int, default=5, help="the calls apart that are shown")
p.add_argument("--then", default="",
               help="calls of the part brain made once after the life's moments, without "
                    "arguments, by name with commas")
p.add_argument("--retunes", default="",
               help="retune calls of the part brain made after the life's moments, with "
                    "commas: a temperature, or name=value settings joined by + (a number, "
                    "nan, inf, true or none)")
p.add_argument("--rests", action="store_true",
               help="the pet's life with rests and the brain's own recall consolidation")
p.add_argument("--schooled", action="store_true",
               help="the first life: the first composition, taught within its life")
p.add_argument("--wasm", default="",
               help="the core's WebAssembly module, run through Node, in the place of the "
                    "shared library; with both: before the path, the two held against "
                    "each other")
p.add_argument("--size", default="standard", choices=sorted(composition.SIZES),
               help="the size of the pet's brain")
p.add_argument("--school", action="store_true",
               help="the pet's brain with the school's episodic records (compose.SCHOOL_MEMORY)")
p.add_argument("--brain", default="",
               help="the pet's life on a brain the library saved (Brain.save)")
p.add_argument("--lessons", action="store_true",
               help="the pet's life with a lesson on the moment's observations every so often")
a = p.parse_args()

module = part_module(a.part)
REFUSED = {"refused": np.bool_(True)}  # what a refused call answers, on either side
calling = getattr(module, "calling", None)
core = core_of(a.wasm)
kept: list = []
moved: list = []  # the kept entries that changed in memory after their call was kept
recording = {"on": False}
tally = {"calls": 0, "bitwise": 0, "close": 0, "apart": 0, "worst": 0.0, "shown": 0}
off: dict[str, list] = {}  # each entry not to the bit: the calls where it is not, its largest gap
methods: dict[str, int] = {}  # the calls checked of each method
each: dict[str, list] = {}  # of each method: its calls to the bit, within the tolerance, apart
refusals: dict[str, int] = {}  # of those, the calls the library refused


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


def check(k, name, before, args, theirs_out, theirs_after):
    """One call made in the core on the state before, against what the library did."""
    tally["calls"] += 1
    methods[name] = methods.get(name, 0) + 1
    if theirs_out is REFUSED:
        refusals[name] = refusals.get(name, 0) + 1
    try:
        after, out = core.call(a.part, name, before, args)
    except Refused:  # the core refused the call where the library raises
        after, out = {}, REFUSED
    except (RuntimeError, ValueError) as error:  # the core faulted
        after, out = {}, {"fault": np.asarray(len(str(error)), dtype=np.int64)}
    gaps = []
    far = []  # the entries beyond the tolerance, for the calls shown
    for label, ours, theirs in (("out", out, theirs_out), ("state", after, theirs_after)):
        if set(ours) != set(theirs):
            gaps.append((f"{label} names", sorted(set(ours) ^ set(theirs))[:6], np.inf))
            continue
        for key, value in theirs.items():
            x, y = np.asarray(ours[key]), np.asarray(value)
            if x.shape != y.shape:
                gaps.append((f"{label}.{key} shape", (x.shape, y.shape), np.inf))
            elif x.tobytes() != y.astype(x.dtype).tobytes():
                gap = gap_of(x, y)
                gaps.append((f"{label}.{key}", gap, gap))
                if gap > a.tolerance:
                    far.append((label, key, x, y))
    for label, _, gap in gaps:
        held = off.setdefault(f"{name}: {label}", [0, 0.0])
        held[0] += 1
        held[1] = max(held[1], gap)
    counts = each.setdefault(name, [0, 0, 0])
    if not gaps:
        tally["bitwise"] += 1
        counts[0] += 1
        return
    largest = max(g[2] for g in gaps)
    tally["worst"] = max(tally["worst"], largest)
    if largest <= a.tolerance:
        tally["close"] += 1
        counts[1] += 1
    else:
        tally["apart"] += 1
        counts[2] += 1
        if tally["shown"] < a.show:
            tally["shown"] += 1
            print(f"  call {k} {name}: apart {gaps[:4]}")
            for entry in far[:4]:
                print("    " + furthest(*entry, before))


def digests(named):
    """A digest of each entry of named arrays."""
    return {key: zlib.crc32(np.ascontiguousarray(value)) for key, value in named.items()}


def keep(entry):
    """A call kept for the replay after the life: each of its named arrays its own copy where
    it is a view of another array, and a digest of every entry as it is kept."""
    name, *parts = entry
    parts = [part if part is REFUSED else
             {key: value if isinstance(value, np.ndarray) and value.flags.owndata
              else np.array(value) for key, value in part.items()} for part in parts]
    kept.append(((name, *parts), [digests(part) for part in parts]))


def unmoved(k, entry, taken):
    """A kept call's arrays held against the digests taken when it was kept: an entry that
    changed in memory since is told and counted."""
    name, *parts = entry
    for label, part, digest in zip(("state before", "arguments", "answer", "state after"),
                                   parts, taken):
        changed = [key for key, value in digests(part).items() if value != digest[key]]
        if changed:
            moved.append((k, name, label, changed))
            print(f"  call {k} {name}: the kept {label} changed in memory after the call was "
                  f"kept: {changed[:6]}")


def furthest(label, key, ours, theirs, before):
    """Where an entry is furthest apart: the place, the core's number and the library's
    there, the count of entries beyond the tolerance, and for an entry of the state the number
    the state before the call holds at that place."""
    gap = np.abs(ours.astype(float) - theirs.astype(float))
    gap = np.where(np.isnan(gap), np.inf, gap)
    at = np.unravel_index(int(np.argmax(gap)), gap.shape) if gap.ndim else ()
    text = (f"{label}.{key} at {tuple(int(i) for i in at)}: the core {ours[at].item()!r}, the "
            f"library {theirs[at].item()!r}, {int((gap > a.tolerance).sum())} of {gap.size} "
            "entries apart")
    held = np.asarray(before[key]) if label == "state" and key in before else None
    if held is not None and held.shape == ours.shape:
        text += f"; before the call {held[at].item()!r}"
    return text


def crossing(what, *args, **kwargs):
    """A part's state or a call's arguments as named arrays. A failure here is the check's
    own (a state the part module cannot name), never a refusal of the brain: it ends the run,
    since the life answers a refusal and goes on."""
    try:
        return what(*args, **kwargs)
    except Exception:  # noqa: BLE001
        import traceback

        traceback.print_exc()
        print(f"FAIL: {a.part}: the state or the arguments of a call cannot cross (above)")
        sys.stdout.flush()
        os._exit(3)


owners = getattr(module, "OWNERS", {})  # a function of a module, the part its first argument
then = [m for m in a.then.split(",") if m]
chosen = [m for m in a.methods.split(",") if m] or list(module.METHODS)
chosen += [m for m in then if m not in chosen]
for name in chosen:
    arguments, result = module.METHODS[name]
    owner = owners.get(name, module.CLASS)
    attribute = name.replace(".", "_")  # a call named ``part.call`` is the owner's ``part_call``
    method = getattr(owner, attribute)
    read = isinstance(method, property)  # a property is recorded as a call of its getter

    def recorded(self, *args, _m=method.fget if read else method, _n=name, _a=arguments,
                 _r=result, **kwargs):
        if not recording["on"]:
            return _m(self, *args, **kwargs)
        before = crossing(module.state_of, self) if a.stream or len(kept) < a.calls else None
        after = dict
        if calling is not None:
            args, kwargs, after = crossing(calling, self, _n, args, kwargs)
        try:
            value = _m(self, *args, **kwargs)
        except (RuntimeError, ValueError):
            # a refusal is checked too: the core must refuse the same call
            if before is not None:
                entry = (_n, before, crossing(lambda: {**_a(*args, **kwargs), **after()}),
                         REFUSED, {})
                if a.stream:
                    check(tally["calls"], *entry)
                else:
                    keep(entry)
            raise
        if before is not None:
            entry = crossing(lambda: (_n, before, {**_a(*args, **kwargs), **after()},
                                      _r(value), module.state_of(self)))
            if a.stream:
                check(tally["calls"], *entry)
            else:
                keep(entry)
        return value
    setattr(owner, attribute, property(recorded) if read else recorded)
getattr(module, "recording", lambda: None)()  # a part whose class checks its own methods



class Recorded(life.Library):
    """The library's side of the pet's life with a session's save and load out of the record
    (no calls of the handle); the reset that follows them is recorded."""

    def session(self, directory: str, event: dict) -> None:
        on, recording["on"] = recording["on"], False
        self.brain, _ = life.reloaded(self.brain, directory)
        recording["on"] = on
        self.ask("reset")


def retuned(text: str) -> dict[str, object]:
    """One retune as ``--retunes`` names it: a temperature alone, or ``name=value`` settings
    joined by ``+``; a value is a number, a flag (``true``, ``false``) or ``none``. A name
    ``arousal.<setting>`` joins the mapping ``arousal``."""
    words = {"true": True, "false": False, "none": None}
    settings: dict[str, object] = {}
    patch: dict[str, object] = {}
    for part in text.split("+"):
        name, _, value = part.rpartition("=")
        number = words[value.lower()] if value.lower() in words else float(value)
        if name.startswith("arousal."):
            patch[name[len("arousal."):]] = number
        else:
            settings[name or "temperature"] = number
    if patch:
        settings["arousal"] = patch
    return settings


contract = composition.spec()
began = time.perf_counter()
first = a.at if a.kept else 0
if a.schooled:
    script = life.Script(contract, composition.look_of(contract), seed=a.seed)
    brain, action = life.kept_python(a.kept) if a.kept else (composition.compose_schooled(),
                                                              None)
    for t in range(first, first + a.skip + a.moments):
        recording["on"] = t >= first + a.skip
        event = script.moment(t, action)
        out = life.python_moment(brain, script, event)
        action = out.get("action", action)
else:
    with tempfile.TemporaryDirectory() as directory:
        beside = None
        if a.kept:
            brain, _, beside = life.kept_whole(a.kept)
            if beside is None:
                sys.exit(f"{a.kept} keeps no life of the pet (name --schooled)")
        elif a.brain:  # a brain as the library saved it, loaded and reset
            from cadence import Brain

            brain = Brain.load(a.brain)
            brain.reset()
        else:
            school = {**composition.SCHOOL, **(composition.SCHOOL_MEMORY if a.school else {})}
            brain = composition.compose(size=a.size, genes=school)
            life.school_python(brain, composition.CLASSROOM, seed=a.seed)
            brain, _ = life.begin_python(brain, directory)
        pet = life.Pet(contract, composition.look_of(contract), life.widths_of(brain),
                       seed=a.seed, rests=a.rests, lessons=a.lessons)
        port = Recorded(brain)
        mind = life.Mind(port, pet, kept=None if beside is None else beside["python"])
        for t in range(first, first + a.skip + a.moments):
            recording["on"] = t >= first + a.skip
            mind.moment(pet.moment(t), directory)
        brain = port.brain
recording["on"] = True
for name in then:  # the wrapped call, on the part as the life left it
    getattr(owners.get(name, module.CLASS), name.replace(".", "_"))(brain)
for text in filter(None, a.retunes.split(",")):
    try:
        brain.retune(**retuned(text))
    except (RuntimeError, ValueError):  # a refusal, which the record holds
        pass
recorded_calls = tally["calls"] if a.stream else len(kept)
print(f"{a.part}: {recorded_calls} calls over {a.moments} moments "
      f"({time.perf_counter() - began:.0f} s)")
if not recorded_calls:
    print(f"FAIL: no call of {a.part} was recorded: its methods ({', '.join(module.METHODS)}) "
          "never ran, or their recording broke")
    sys.exit(2)

for k, (entry, taken) in enumerate(kept):
    unmoved(k, entry, taken)
    check(k, *entry)
print("  calls: " + ", ".join(
    f"{n} {k}" + (f" ({refusals[k]} refused)" if k in refusals else "")
    for k, n in sorted(methods.items())))
for key, (calls, gap) in sorted(off.items()):
    print(f"  not to the bit: {key} in {calls} calls, largest {gap:.1e}")
for key, (bitwise, close, apart) in sorted(each.items()):
    print(f"  {key}: {methods[key]} calls, {bitwise} bitwise, {close} within, {apart} apart")
print(f"REPLAY {a.part}: {tally['calls']} calls, {tally['bitwise']} bitwise, {tally['close']} "
      f"within {a.tolerance:g} (largest {tally['worst']:.1e}), {tally['apart']} apart")
if moved:
    print(f"FAIL: what was kept of {len({m[0] for m in moved})} calls changed in memory after "
          "it was kept (above): the record of those calls is not what the library did")
    sys.exit(3)
sys.exit(1 if tally["apart"] or not tally["calls"] else 0)
