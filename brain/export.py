"""A brain the library saved, as a state file of the core.

    python brain/export.py brain.npz --out mochi.cad1

The file ``Brain.save`` wrote is loaded with ``Brain.load`` and its whole state written as
named arrays (``cadence_core.parts.brain.state_of``, ``cadence_core.pack``): what the Rust
core loads (``Animal::load``) and a page fetches. The brain crosses as it was saved; a session
of the pet begins with ``reset`` on the loaded brain, in the page as in the library. A brain
with a part the core holds no port of is refused with the reason. This script runs outside the
page.
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent


def loaded(path: str | Path) -> Any:
    """The brain ``Brain.save`` wrote at ``path``."""
    from cadence import Brain

    return Brain.load(str(path))


def state_of(brain: Any) -> dict[str, Any]:
    """The brain's whole state as named arrays, in the order the core reads them."""
    sys.path.insert(0, str(HERE / "py"))
    from cadence_core.parts import brain as brain_part

    return dict(brain_part.state_of(brain))


def exported(path: str | Path) -> bytes:
    """The state file of the brain saved at ``path``."""
    sys.path.insert(0, str(HERE / "py"))
    from cadence_core import pack

    return pack(state_of(loaded(path)))


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("brain", help="the file Brain.save wrote")
    p.add_argument("--out", default="mochi.cad1", help="the state file to write")
    a = p.parse_args()
    try:
        data = exported(a.brain)
    except ValueError as refused:  # a part the core holds no port of
        sys.exit(f"export.py: {refused}")
    Path(a.out).write_bytes(data)
    print(f"{a.out}: {len(data)} bytes from {a.brain}")


if __name__ == "__main__":
    main()
