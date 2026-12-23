"""The time a moment takes in the core, natively and in WebAssembly.

    python check/timing.py                                   # the shared library
    python check/timing.py --wasm target/wasm32-unknown-unknown/release/cadence_core.wasm

For each size (``--sizes``, by the names of ``composed.py``) a brain is composed, loaded into
the core and lived ``--lived`` moments; then ``--moments`` moments are timed, call by call:

* the learning moment: ``live`` with the senses and the pay of the act before;
* the whole moment as a page makes it: the map's moment, ``map.things``, ``orienting.gains``,
  ``focus``, ``live``, and the readings after it (``surprise.moment``, ``focus``, and ``status``
  and ``map.surprise`` where the core holds these calls).

The time is the time inside the core's exported function: natively the clock stands around the
foreign call, in WebAssembly the host's clock (Node's ``performance``) stands around the
exported function. Either way it holds the reading of the arguments from their named arrays,
the call and the writing of the answer as named arrays; it holds neither the packing of the
arguments in Python nor the copies into and out of the module's memory. One thread.

The senses of a timed moment are a number on every unit of every sense (none silent, which a
brain's sums skip), three things seen with their looks, and two fifths of the map's cells in
view. A rest of the brain (``live`` with ``rest``) is timed once at the end, on its own line.

``--state FILE`` times the brain of a state file in the place of the composed sizes (a brain
the library saved, as ``export.py`` writes it), reset after it is loaded as a page's session
begins:

    python check/timing.py --state school.cad1
"""
from __future__ import annotations

import argparse
import ctypes
import statistics
import sys
import time
from pathlib import Path
from typing import Any

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "py"))
sys.path.insert(0, str(HERE))

import composed  # noqa: E402
from cadence_core import Core, pack, unpack  # noqa: E402
from wasm_core import WasmCore  # noqa: E402


class Native:
    """A brain in the shared library, each call timed around the foreign call alone."""

    name = "native"

    def __init__(self, state: bytes) -> None:
        self.core = Core()
        started = time.perf_counter()
        self.handle = int(self.core.lib.core_brain_new(state, len(state)))
        self.loaded = 1000.0 * (time.perf_counter() - started)
        if self.handle < 0:
            raise RuntimeError(f"the core refused the state ({self.handle})")

    def call(self, method: str, args: bytes) -> tuple[float, dict[str, Any]]:
        lib, name = self.core.lib, method.encode()
        at, length = ctypes.c_void_p(), ctypes.c_size_t()
        started = time.perf_counter()
        code = int(lib.core_brain_call(self.handle, name, len(name), args, len(args),
                                       ctypes.byref(at), ctypes.byref(length)))
        ms = 1000.0 * (time.perf_counter() - started)
        if code < 0:
            raise RuntimeError(f"{method}: the core answered {code}")
        try:
            out = ctypes.string_at(at, length.value) if length.value else b""
        finally:
            lib.core_release(at, length)
        return ms, unpack(out) if out else {}

    def saved(self) -> tuple[float, int]:
        lib = self.core.lib
        at, length = ctypes.c_void_p(), ctypes.c_size_t()
        started = time.perf_counter()
        code = int(lib.core_brain_export(self.handle, ctypes.byref(at), ctypes.byref(length)))
        ms = 1000.0 * (time.perf_counter() - started)
        if code < 0:
            raise RuntimeError(f"the core answered {code}")
        lib.core_release(at, length)
        return ms, int(length.value)

    def memory(self) -> int | None:
        return None


class Wasm:
    """A brain in the WebAssembly module, each call timed by the host around the export."""

    name = "wasm"

    def __init__(self, state: bytes, wasm: str) -> None:
        self.core = WasmCore(wasm)
        code, out = self.core._reply(3, state)
        self.loaded = self.core.ms
        (self.handle,) = np.frombuffer(out, dtype="<i8")
        if self.handle < 0:
            raise RuntimeError(f"the core refused the state ({self.handle})")

    def call(self, method: str, args: bytes) -> tuple[float, dict[str, Any]]:
        code, out = self.core._reply(4, int(self.handle).to_bytes(8, "little", signed=True),
                                     method.encode(), args)
        if code < 0:
            raise RuntimeError(f"{method}: the core answered {code}")
        return self.core.ms, unpack(out) if out else {}

    def saved(self) -> tuple[float, int]:
        code, out = self.core._reply(5, int(self.handle).to_bytes(8, "little", signed=True))
        if code < 0:
            raise RuntimeError(f"the core answered {code}")
        return self.core.ms, len(out)

    def memory(self) -> int | None:
        return int(self.core.exports()["memory"])


class Life:
    """The made-up senses and reports of a moment, from a seed."""

    def __init__(self, layout: dict[str, Any], seed: int) -> None:
        self.rng = np.random.default_rng(seed)
        # each sense with its width; a sense given by its fields as its mark (a name that ends
        # in a slash), its fields after it. The map's read is the brain's own.
        self.senses: list[tuple[str, int]] = []
        for name, span in layout.items():
            if not name.startswith("senses.") or "/" in name or name == "senses.space":
                continue
            fields = [(k, int(v[1] - v[0])) for k, v in layout.items() if k.startswith(name + "/")]
            self.senses += [(name + "/", 0), *fields] if fields else [(name, int(span[1] - span[0]))]
        self.centers = np.asarray(layout["map.centers"], dtype=float).reshape(-1, 2)
        self.units = int(np.asarray(layout["map.units"]).reshape(-1)[0])
        self.valued = int(np.asarray(layout["map.width"]).reshape(-1)[0]) - self.units

    def senses_of(self, pay: float | None, rest: bool = False) -> bytes:
        args: dict[str, Any] = {}
        for name, width in self.senses:
            args[name] = (np.zeros(0) if name.endswith("/")
                          else self.rng.uniform(0.05, 1.0, (1, width)))
        if pay is not None:
            args["reward"] = np.array([pay])
        if rest:
            args["rest"] = np.array([True])
        return pack(args)

    def reports(self, seen: int = 3) -> bytes:
        at = self.rng.integers(0, len(self.centers), seen)
        return pack({
            "reports.kind": self.rng.integers(0, self.units, seen).astype(np.int64),
            "reports.place": self.centers[at],
            "reports.sense": np.zeros(seen, dtype=np.int64),
            "reports.values": self.rng.uniform(0.0, 1.0, (seen, self.valued)),
            "reports.named": np.ones((seen, self.valued), dtype=bool),
            "lit.kind": np.int64(1),
            "lit.flags": self.rng.random(len(self.centers)) < 0.4,
        })

    def places(self, count: int = 3) -> bytes:
        return pack({"places": self.centers[self.rng.integers(0, len(self.centers), count)]})


def told(label: str, times: list[float]) -> str:
    return (f"{label:<38}{statistics.fmean(times):>9.2f}{statistics.median(times):>9.2f}"
            f"{max(times):>9.2f}")


def timed(brain: Any, moments: int, lived: int, seed: int) -> list[str]:
    none = pack({})
    _, layout = brain.call("layout", none)
    life = Life(layout, seed)
    after = ["surprise.moment", "focus"]
    for extra in ("status", "map.surprise"):  # the calls of the page's readings, where held
        try:
            brain.call(extra, none)
            after.append(extra)
        except RuntimeError:
            pass
    parts: dict[str, list[float]] = {}

    def moment(keep: bool, pay: float | None) -> None:
        spent = {}
        spent["map.moment"], _ = brain.call("map.moment", life.reports())
        spent["map.things"], _ = brain.call("map.things", none)
        spent["orienting.gains"], _ = brain.call("orienting.gains", life.places())
        spent["focus"], _ = brain.call("focus", none)
        spent["live"], _ = brain.call("live", life.senses_of(pay))
        spent["the readings after"] = sum(brain.call(name, none)[0] for name in after)
        if keep:
            for name, ms in spent.items():
                parts.setdefault(name, []).append(ms)
            parts.setdefault("the whole moment", []).append(sum(spent.values()))

    for k in range(lived):
        moment(False, None if k == 0 else float(life.rng.uniform(-1.0, 1.0)))
    for _ in range(moments):
        moment(True, float(life.rng.uniform(-1.0, 1.0)))
    rest, _ = brain.call("live", life.senses_of(0.5, rest=True))
    lines = [told("live with pay (the learning moment)", parts["live"]),
             told("the whole moment of a page", parts["the whole moment"])]
    for name in ("map.moment", "map.things", "orienting.gains", "focus", "the readings after"):
        lines.append(told("  " + name, parts[name]))
    lines.append(f"{'a rest of the brain (live, rest), once':<38}{rest:>9.2f}")
    lines.append(f"  the readings after: {', '.join(after)}")
    return lines


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--wasm", default="", help="the core's WebAssembly module, run through Node")
    p.add_argument("--sizes", default="standard,large", help="the sizes, with commas")
    p.add_argument("--moments", type=int, default=100, help="the moments timed")
    p.add_argument("--lived", type=int, default=30, help="the moments lived before")
    p.add_argument("--seed", type=int, default=11, help="the seed of the made-up senses")
    p.add_argument("--states", default=str(HERE.parent / "target" / "timing"),
                   help="where the composed state files are kept between runs")
    p.add_argument("--state", default="",
                   help="a state file timed in the place of the composed sizes, reset after it "
                        "is loaded")
    a = p.parse_args()
    runs = ([("", Path(a.state))] if a.state else
            [(size, Path(a.states) / f"{size}.cad1") for size in filter(None, a.sizes.split(","))])
    for size, path in runs:
        if size and not path.is_file():
            composed.composed(size, path)
        state = path.read_bytes()
        brain: Any = Wasm(state, a.wasm) if a.wasm else Native(state)
        if not size:  # a session of a page begins with a reset of the loaded brain
            brain.call("reset", pack({}))
        lines = timed(brain, a.moments, a.lived, a.seed)
        saved, length = brain.saved()
        if size:
            modules, code, bound = composed.SIZES[size]
            name = f"{size} ({','.join(map(str, modules))}; code {code}; bound {bound})"
        else:
            name = path.name
        print(f"{name}, {brain.name}: "
              f"state file {len(state)} bytes, loaded in {brain.loaded:.1f} ms, "
              f"saved ({length} bytes) in {saved:.1f} ms")
        memory = brain.memory()
        if memory is not None:
            print(f"  the module's memory after the run: {memory} bytes")
        print(f"  {'milliseconds over ' + str(a.moments) + ' moments':<38}{'mean':>9}{'median':>9}"
              f"{'slowest':>9}")
        for line in lines:
            print("  " + line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
