"""The Rust ear against the Cadence library, side by side.

For a few synthesized sounds at 16 kHz the log-mel frames of the Rust front end (read through
its streaming path) are compared with ``cadence.speech.frontend.log_mel(audio, mels=13)``, and
for the same frames the Rust code is compared with ``cadence.senses.Ear(frames=16,
bands=13).code(frames)``. The largest differences are printed. The run fails (exit status 1)
when a frame value differs by more than 1e-6 or a code value by more than 1e-9.

    python check/parity.py [--lib PATH] [--cadence-src DIR] [--corrupt]

``--lib`` is the native library (default: ``target/release`` beside this folder, or the
``MOCHI_VOICE_LIB`` variable). ``--cadence-src`` is a source tree of the library to import in
place of an installed one (or the ``CADENCE_SRC`` variable). ``--corrupt`` adds 1e-5 to one Rust
frame value and 1e-8 to one Rust code value before comparing: that run must fail.
"""
from __future__ import annotations

import argparse
import ctypes
import os
import sys
from pathlib import Path

import numpy as np

FRAME_TOLERANCE = 1e-6
CODE_TOLERANCE = 1e-9
BANDS, FRAMES = 13, 16
RATE = 16000


def find_library(given: str | None) -> Path:
    if given:
        return Path(given)
    if os.environ.get("MOCHI_VOICE_LIB"):
        return Path(os.environ["MOCHI_VOICE_LIB"])
    release = Path(__file__).resolve().parent.parent / "target" / "release"
    for name in ("libmochi_voice.dylib", "libmochi_voice.so", "mochi_voice.dll"):
        if (release / name).exists():
            return release / name
    raise SystemExit("no native library: run `cargo build --release` in voice/ or pass --lib")


def sounds(rng: np.random.Generator) -> dict[str, np.ndarray]:
    """The test sounds, float32 at 16 kHz."""
    t = np.arange(int(0.8 * RATE)) / RATE
    out = {}
    out["sweep 100 Hz to 7 kHz"] = 0.5 * np.sin(2 * np.pi * (100 * t + (6900 / 1.6) * t**2))
    out["white noise"] = 0.2 * rng.standard_normal(len(t))
    vowel = sum(np.sin(2 * np.pi * 180 * k * t) / k * np.exp(-0.5 * ((180 * k - 700) / 300) ** 2)
                for k in range(1, 40))
    out["a vowel with a fade"] = 0.4 * vowel * np.minimum(1, t / 0.05) * np.minimum(1, (t[-1] - t) / 0.2)
    out["clicks in near silence"] = 1e-4 * rng.standard_normal(len(t))
    out["clicks in near silence"][::1777] += 0.9
    out["digital silence"] = np.zeros(len(t))
    out["one frame exactly"] = 0.3 * rng.standard_normal(400)
    out["an odd length"] = 0.3 * rng.standard_normal(12345)
    out["very loud"] = np.clip(3.0 * rng.standard_normal(4000), -1, 1)
    return {name: np.asarray(x, dtype=np.float32) for name, x in out.items()}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--lib")
    parser.add_argument("--cadence-src", default=os.environ.get("CADENCE_SRC"))
    parser.add_argument("--corrupt", action="store_true")
    args = parser.parse_args()
    if args.cadence_src:
        sys.path.insert(0, args.cadence_src)
    from cadence.senses import Ear
    from cadence.speech.frontend import log_mel

    lib = ctypes.CDLL(str(find_library(args.lib)))
    lib.ear_log_mel.argtypes = [ctypes.POINTER(ctypes.c_float), ctypes.c_uint32, ctypes.c_float,
                                ctypes.POINTER(ctypes.POINTER(ctypes.c_double)),
                                ctypes.POINTER(ctypes.c_uint32)]
    lib.ear_log_mel.restype = None
    lib.ear_code.argtypes = [ctypes.POINTER(ctypes.c_double), ctypes.c_uint32,
                             ctypes.POINTER(ctypes.c_double)]
    lib.ear_code.restype = None
    lib.buf_release.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
    lib.buf_release.restype = None

    def rust_frames(pcm: np.ndarray) -> np.ndarray:
        ptr, count = ctypes.POINTER(ctypes.c_double)(), ctypes.c_uint32()
        lib.ear_log_mel(pcm.ctypes.data_as(ctypes.POINTER(ctypes.c_float)), len(pcm), float(RATE),
                        ctypes.byref(ptr), ctypes.byref(count))
        frames = np.ctypeslib.as_array(ptr, shape=(count.value * BANDS,)).copy()
        lib.buf_release(ptr, count.value * BANDS * 8)
        return frames.reshape(count.value, BANDS)

    def rust_code(frames: np.ndarray) -> np.ndarray:
        flat = np.ascontiguousarray(frames, dtype=np.float64)
        out = np.zeros(FRAMES * BANDS)
        lib.ear_code(flat.ctypes.data_as(ctypes.POINTER(ctypes.c_double)), len(frames),
                     out.ctypes.data_as(ctypes.POINTER(ctypes.c_double)))
        return out

    rng = np.random.default_rng(7)
    ear = Ear(frames=FRAMES, bands=BANDS)
    worst_frame, worst_code, failed = 0.0, 0.0, False
    print(f"{'sound':28s} {'frames':>6s} {'log-mel diff':>13s} {'code diff':>11s}")
    for i, (name, pcm) in enumerate(sounds(rng).items()):
        theirs = log_mel(pcm.astype(np.float64), mels=BANDS)
        ours = rust_frames(pcm)
        if ours.shape != theirs.shape:
            print(f"{name:28s} FAIL: {ours.shape} frames against the library's {theirs.shape}")
            failed = True
            continue
        if args.corrupt and i == 0:
            ours[0, 0] += 1e-5
        frame_diff = float(np.abs(ours - theirs).max())
        their_code = ear.code(theirs)[0]
        our_code = rust_code(theirs)
        if args.corrupt and i == 0:
            our_code[0] += 1e-8
        code_diff = float(np.abs(our_code - their_code).max())
        worst_frame, worst_code = max(worst_frame, frame_diff), max(worst_code, code_diff)
        print(f"{name:28s} {len(theirs):6d} {frame_diff:13.3e} {code_diff:11.3e}")

    # the code alone on frames of many lengths, with and without the floor at work
    for n in (1, 2, 3, 15, 16, 17, 33, 100, 299, 300, 451):
        for spread in (0.5, 3.0, 9.0):
            frames = spread * rng.standard_normal((n, BANDS))
            diff = float(np.abs(rust_code(frames) - ear.code(frames)[0]).max())
            worst_code = max(worst_code, diff)
    flat = np.full((20, BANDS), -3.0)
    worst_code = max(worst_code, float(np.abs(rust_code(flat) - ear.code(flat)[0]).max()))

    print(f"largest log-mel difference: {worst_frame:.3e} (allowed {FRAME_TOLERANCE:.0e})")
    print(f"largest code difference:    {worst_code:.3e} (allowed {CODE_TOLERANCE:.0e})")
    if failed or worst_frame > FRAME_TOLERANCE or worst_code > CODE_TOLERANCE:
        print("FAIL")
        return 1
    print("PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
