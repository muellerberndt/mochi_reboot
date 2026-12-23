"""The core's WebAssembly module in the place of the shared library, for the checks.

``WasmCore`` offers what ``cadence_core.Core`` offers (``call``, ``brain``, ``brain_call``,
``brain_state``, ``brain_drop``, ``probe``, the version) and forwards each call to a Node
process that holds the module (``wasm_host.mjs``, which states the protocol of the pipe).
A check takes one or the other by its argument ``--wasm``:

    python check/primitives.py --wasm target/wasm32-unknown-unknown/release/cadence_core.wasm
    python check/primitives.py --wasm both:target/wasm32-unknown-unknown/release/cadence_core.wasm

With ``both:`` before the path every call is made on the shared library and on the module, and
the two answers are held against each other bit for bit (``Both``): the check reads the
library's answers, and a line at the end says how many calls the two builds answered alike.
The first five calls answered apart are named, or as many as ``CADENCE_CORE_APART`` says.

Node is the program ``node`` of the path, or the one the environment variable ``NODE`` names.
"""
from __future__ import annotations

import atexit
import os
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any, Mapping

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "py"))

from cadence_core import Core, Refused, pack, unpack  # noqa: E402

HOST = -100  # the host's own code: the reply holds the reason as text
VERSION, PROBE, CALL, BRAIN_NEW, BRAIN_CALL, BRAIN_EXPORT, BRAIN_DROP, EXPORTS = range(8)


class WasmCore:
    """The WebAssembly module, held by a Node process for as long as this object lives."""

    def __init__(self, wasm: str | os.PathLike[str], node: str | None = None) -> None:
        if not Path(wasm).is_file():
            raise FileNotFoundError(f"no WebAssembly module at {wasm}")
        node = node or os.environ.get("NODE") or "node"
        self._host: Any = subprocess.Popen([node, str(HERE / "wasm_host.mjs"), str(wasm)],
                                           stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.ms = 0.0  # the milliseconds the latest call spent inside the module
        self.code = 0  # the latest call's code
        (self.version,) = struct.unpack("<I", self._asked(VERSION))

    def close(self) -> None:
        host, self._host = self._host, None
        if host is not None:
            host.stdin.close()
            host.wait()
            host.stdout.close()

    def __del__(self) -> None:
        try:
            self.close()
        except Exception:  # the interpreter is ending
            pass

    def _read(self, n: int) -> bytes:
        data = self._host.stdout.read(n)
        if len(data) != n:
            raise RuntimeError(f"cadence core: the WebAssembly host ended ({self._host.poll()})")
        return bytes(data)

    def _reply(self, op: int, *fields: bytes) -> tuple[int, bytes]:
        """One request and its reply: the call's code and its output."""
        if self._host is None:
            raise RuntimeError("cadence core: the WebAssembly host is closed")
        body = bytes([op]) + b"".join(struct.pack("<I", len(f)) + f for f in fields)
        if len(body) >= 1 << 32:
            raise ValueError("cadence core: a request of 4 GiB or more does not cross the pipe")
        self._host.stdin.write(struct.pack("<I", len(body)) + body)
        self._host.stdin.flush()
        (length,) = struct.unpack("<I", self._read(4))
        reply = self._read(length)
        self.code, self.ms = struct.unpack_from("<id", reply, 0)
        if self.code == HOST:
            raise RuntimeError(f"cadence core: {reply[12:].decode()}")
        return self.code, reply[12:]

    def _asked(self, op: int, *fields: bytes) -> bytes:
        """As ``Core._taken``: the output, or what the shared library's caller raises."""
        code, out = self._reply(op, *fields)
        if code == -5:  # what the Python refuses with a ValueError or a RuntimeError
            raise Refused("cadence core: the brain refused the call")
        if code < 0:
            raise RuntimeError(f"cadence core: the call refused ({code})")
        return out

    def call(self, part: str, method: str, state: Mapping[str, Any],
             args: Mapping[str, Any]) -> tuple[dict[str, np.ndarray], dict[str, np.ndarray]]:
        both = unpack(self._asked(CALL, part.encode(), method.encode(), pack(state), pack(args)))
        after = {k[6:]: v for k, v in both.items() if k.startswith("state:")}
        out = {k[4:]: v for k, v in both.items() if k.startswith("out:")}
        return after, out

    def brain(self, state: Mapping[str, Any]) -> int:
        code, out = self._reply(BRAIN_NEW, pack(state))
        (handle,) = struct.unpack("<q", out)
        if handle < 0:
            raise RuntimeError(f"cadence core: the brain's state refused ({handle})")
        return int(handle)

    def brain_call(self, handle: int, method: str, args: Mapping[str, Any]) -> dict[str, Any]:
        return unpack(self._asked(BRAIN_CALL, struct.pack("<q", int(handle)), method.encode(),
                                  pack(args)))

    def brain_state(self, handle: int) -> dict[str, np.ndarray]:
        return unpack(self._asked(BRAIN_EXPORT, struct.pack("<q", int(handle))))

    def brain_drop(self, handle: int) -> None:
        self._asked(BRAIN_DROP, struct.pack("<q", int(handle)))

    def probe(self, name: str, **named: Any) -> dict[str, np.ndarray]:
        return unpack(self._asked(PROBE, name.encode(), pack(named)))

    def exports(self) -> dict[str, Any]:
        """The module's size, its exports, and its memory as it stands."""
        import json

        return dict(json.loads(self._asked(EXPORTS).decode()))


def _alike(a: Any, b: Any) -> bool:
    """Whether two answers are the same names in the same order, each array of the same type,
    shape and bytes."""
    if isinstance(a, tuple):
        return isinstance(b, tuple) and len(a) == len(b) and all(map(_alike, a, b))
    if isinstance(a, dict):
        return (isinstance(b, dict) and list(a) == list(b)
                and all(_alike(a[k], b[k]) for k in a))
    if isinstance(a, np.ndarray) or isinstance(b, np.ndarray):
        a, b = np.asarray(a), np.asarray(b)
        return a.dtype == b.dtype and a.shape == b.shape and a.tobytes() == b.tobytes()
    return bool(a == b)


class Both:
    """Every call on the shared library and on the module, the two answers held against each
    other bit for bit. The caller is given the library's answer (or its refusal); what the two
    builds answered apart is counted, the first few are named, and ``told`` says the sum."""

    def __init__(self, wasm: str | os.PathLike[str], show: int = 5) -> None:
        self.native, self.wasm = Core(), WasmCore(wasm)
        self.version = self.native.version
        self.calls = self.apart = 0
        self.gap, self.gap_at = 0.0, ""  # the largest gap between two numbers, and its call
        self.show = show
        self._handles: list[tuple[int, int] | None] = []
        if self.wasm.version != self.native.version:
            raise RuntimeError(f"the library is version {self.native.version}, the module "
                               f"{self.wasm.version}")
        atexit.register(self.told)

    def told(self) -> None:
        print(f"native and wasm: {self.calls} calls, {self.calls - self.apart} answered with "
              f"the same bits, {self.apart} apart"
              + (f" (the largest gap {self.gap:.1e}, at {self.gap_at})" if self.apart else ""))

    def _both(self, what: str, native: Any, wasm: Any) -> Any:
        """``native()`` and ``wasm()``, one call each, held against each other."""
        answers: list[tuple[str, Any]] = []
        for made in (native, wasm):
            try:
                answers.append(("answer", made()))
            except (Refused, RuntimeError) as failure:
                answers.append((type(failure).__name__, str(failure)))
        self.calls += 1
        if not _alike(answers[0], answers[1]):
            self.apart += 1
            gap = _gap(answers[0], answers[1])
            if gap > self.gap or not self.gap_at:
                self.gap, self.gap_at = gap, f"call {self.calls}, {what}"
            if self.apart <= self.show:
                print(f"  native and wasm apart at call {self.calls}: {what}: "
                      f"{_first_apart(answers[0], answers[1])}")
        kind, answer = answers[0]
        if kind == "answer":
            return answer
        raise (Refused if kind == "Refused" else RuntimeError)(answer)

    def call(self, part: str, method: str, state: Mapping[str, Any],
             args: Mapping[str, Any]) -> tuple[dict[str, np.ndarray], dict[str, np.ndarray]]:
        after, out = self._both(f"{part}.{method}",
                                lambda: self.native.call(part, method, state, args),
                                lambda: self.wasm.call(part, method, state, args))
        return after, out

    def brain(self, state: Mapping[str, Any]) -> int:
        self._handles.append((self.native.brain(state), self.wasm.brain(state)))
        return len(self._handles) - 1

    def _pair(self, handle: int) -> tuple[int, int]:
        pair = self._handles[handle] if 0 <= handle < len(self._handles) else None
        if pair is None:
            raise RuntimeError("cadence core: the call refused (-4)")
        return pair

    def brain_call(self, handle: int, method: str, args: Mapping[str, Any]) -> dict[str, Any]:
        a, b = self._pair(handle)
        return dict(self._both(f"brain {method}",
                               lambda: self.native.brain_call(a, method, args),
                               lambda: self.wasm.brain_call(b, method, args)))

    def brain_state(self, handle: int) -> dict[str, np.ndarray]:
        a, b = self._pair(handle)
        return dict(self._both("brain state", lambda: self.native.brain_state(a),
                               lambda: self.wasm.brain_state(b)))

    def brain_drop(self, handle: int) -> None:
        a, b = self._pair(handle)
        self._handles[handle] = None
        self.native.brain_drop(a)
        self.wasm.brain_drop(b)

    def probe(self, name: str, **named: Any) -> dict[str, np.ndarray]:
        return dict(self._both(f"probe {name}", lambda: self.native.probe(name, **named),
                               lambda: self.wasm.probe(name, **named)))


def _gap(a: Any, b: Any) -> float:
    """The largest gap between two numbers of two answers; infinite where the answers differ
    in more than their numbers (other names, shapes, types, or one of them a refusal)."""
    if isinstance(a, tuple) and isinstance(b, tuple) and len(a) == len(b):
        return max((_gap(x, y) for x, y in zip(a, b)), default=0.0)
    if isinstance(a, dict) and isinstance(b, dict) and list(a) == list(b):
        return max((_gap(a[k], b[k]) for k in a), default=0.0)
    if isinstance(a, np.ndarray) and isinstance(b, np.ndarray):
        if a.dtype != b.dtype or a.shape != b.shape:
            return float("inf")
        if a.tobytes() == b.tobytes():
            return 0.0
        if a.dtype.kind != "f":
            return float("inf")
        with np.errstate(invalid="ignore"):
            apart = np.abs(a - b)[a.view(np.uint64) != b.view(np.uint64)]
        return float("inf") if np.isnan(apart).any() else float(apart.max(initial=0.0))
    return 0.0 if _alike(a, b) else float("inf")


def _first_apart(a: Any, b: Any, at: str = "") -> str:
    """Where two answers first differ, in words."""
    if isinstance(a, tuple) and isinstance(b, tuple) and len(a) == len(b):
        for k, (x, y) in enumerate(zip(a, b)):
            if not _alike(x, y):
                return _first_apart(x, y, f"{at}[{k}]")
    if isinstance(a, dict) and isinstance(b, dict):
        if list(a) != list(b):
            return f"{at}: other names ({sorted(set(a) ^ set(b))[:4]})"
        for k in a:
            if not _alike(a[k], b[k]):
                return _first_apart(a[k], b[k], f"{at} {k}")
    if isinstance(a, np.ndarray) and isinstance(b, np.ndarray):
        if a.dtype != b.dtype or a.shape != b.shape:
            return f"{at}: {a.dtype}{a.shape} against {b.dtype}{b.shape}"
        if a.dtype.kind == "f":
            off = a.view(np.uint64) != b.view(np.uint64)
            gap = np.nanmax(np.abs(a - b)) if off.any() else 0.0
            return f"{at}: {int(off.sum())} of {a.size} numbers, the largest gap {gap:.3e}"
        return f"{at}: {int((a != b).sum())} of {a.size} entries"
    return f"{at}: {a!r} against {b!r}"[:200]


def core_of(wasm: str = "") -> Any:
    """The core a check runs on: the shared library with no ``wasm``, the WebAssembly module
    at the path ``wasm``, or with ``both:`` before the path the two held against each other."""
    if not wasm:
        return Core()
    if wasm.startswith("both:"):
        return Both(wasm[len("both:"):], show=int(os.environ.get("CADENCE_CORE_APART", "5")))
    return WasmCore(wasm)
