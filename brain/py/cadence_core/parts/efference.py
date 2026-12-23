"""``cadence.stream.Efference`` in the core: a working trace written from the issued command
(``issue``), its state a trace's (``trace``). A replay and a forecast hold its arrays aside and
set them back as a working trace's (``arrays``, ``_restore_traces``); ``reside`` leaves it on the
host under any kernel, as the library does for every trace that is not a plain ``Trace``."""

from __future__ import annotations

from typing import Any

import numpy as np

from cadence.stream import Efference
from .trace import METHODS as TRACE_METHODS
from .trace import outside, restore, state_of

CLASS = Efference
OUTSIDE, recording = outside(Efference)
OWNERS = {"_restore_traces": OUTSIDE}
__all__ = ["CLASS", "METHODS", "OUTSIDE", "OWNERS", "recording", "restore", "state_of"]


def _issue(command: Any) -> dict[str, Any]:
    return {"command": np.array(command, dtype=np.float64)}


METHODS = {
    **TRACE_METHODS,
    "issue": (_issue, lambda value: {}),
}
