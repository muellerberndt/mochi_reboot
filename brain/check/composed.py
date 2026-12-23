"""A composed brain's state file by a size's name, for the checks that start from one: the
timings (``timing.py``) and the Rust tests of the typed API (``tests/``).

    python check/composed.py --size tiny --out target/test/tiny.cad1
    python check/composed.py --size tiny --school --out target/test/tiny-school.cad1

``--school`` composes the brain as the school does (``compose.SCHOOL`` with its episodic
records, ``compose.SCHOOL_MEMORY``) and retunes it as its classroom does
(``compose.CLASSROOM``).

This is the one place those checks compose a brain: ``composition`` gives the arguments of
``compose.py`` beside the crate for a size, and ``composed`` runs it with the interpreter that
runs this script (the Cadence library is installed there). ``tiny`` is a brain for tests: its
senses, slots and map are the pet's, its modules are narrow.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
COMPOSE = HERE.parent / "compose.py"
sys.path.insert(0, str(HERE.parent))

import compose as pet  # noqa: E402
# a size's module widths, the width of its code and of its bound records
SIZES: dict[str, tuple[tuple[int, int, int], int, int]] = {
    "tiny": ((32, 16, 16), 64, 64),
    "small": ((96, 48, 48), 192, 192),
    "standard": ((128, 64, 64), 256, 256),
    "large": ((256, 128, 128), 512, 512),
}


def composition(size: str, out: str | Path, seed: int = 0, school: bool = False) -> list[str]:
    """The arguments of ``compose.py`` for the pet's brain of ``size``, written to ``out``;
    with ``school`` composed and retuned as the school does."""
    modules, code, bound = SIZES[size]
    out_args = ["--modules", ",".join(str(w) for w in modules), "--code", str(code),
                "--bound", str(bound), "--seed", str(seed), "--out", str(out)]
    if school:
        out_args += ["--genes", json.dumps({**pet.SCHOOL, **pet.SCHOOL_MEMORY}),
                     "--retune", json.dumps(pet.CLASSROOM)]
    return out_args


def composed(size: str, out: str | Path, seed: int = 0, school: bool = False) -> Path:
    """Composes the pet's brain of ``size`` and writes its state file to ``out``."""
    out = Path(out)
    out.parent.mkdir(parents=True, exist_ok=True)
    made = subprocess.run([sys.executable, str(COMPOSE), *composition(size, out, seed, school)],
                          capture_output=True, text=True)
    if made.returncode != 0:
        raise RuntimeError(f"compose.py failed:\n{made.stdout}{made.stderr}")
    return out


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--size", choices=sorted(SIZES), default="tiny")
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--school", action="store_true",
                   help="composed and retuned as the school does, with its episodic records")
    p.add_argument("--out", required=True, help="the state file to write")
    a = p.parse_args()
    out = composed(a.size, a.out, a.seed, a.school)
    print(f"{out}: {out.stat().st_size} bytes ({a.size}{', the school' if a.school else ''})")


if __name__ == "__main__":
    main()
