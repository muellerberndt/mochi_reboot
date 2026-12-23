"""What the page's brain view shows of a moment (`mind_view.brain`): the neurons of each region
of the brain, how much each region's pattern changed, the motor neurons and the dopamine.

The regions are the populations of the brain's connectome (`Connectome.populations`): the
sensory code, its modules, the association and prefrontal cortex, the motor neurons, the
history of what was heard and the recall of its own recent moments, and the observer regions
of a brain composed with them (`observers`: regions that read every other one and return to it
from above); and the parts of its
observation population, one for each sense the brain was composed on (a sense of several
parts joins them; `space` is the map the brain reads). Of each region a fixed sample of its
neurons is given (`cells`, at most `CELLS` evenly spaced), each with the magnitude of its
settled activation at this moment (`basal_ganglia.state`), and the region's `change`: the mean
magnitude of the change of all its neurons' activations since the moment before. A region's
mean activity moves little from moment to moment; which of its neurons fire moves a great
deal, and that is what the view draws. The dopamine is the actor-critic's prediction error of
the moment's lesson (`basal_ganglia.dopamine`), given only at a moment that learned: positive
where the moment brought more than the brain expected, negative where it brought less."""

from __future__ import annotations

import numpy as np

REGIONS = ("sensory", "module_0", "module_1", "association", "prefrontal", "motor",
           "history", "recall", "next", "recall_1", "next_1", "observer_0", "observer_1")
CELLS = 24          # the neurons of a region given at most


class BrainReading:
    """Reads one brain, moment by moment. The dopamine of a lesson is given once."""

    def __init__(self, brain) -> None:
        self.brain = brain
        self.last_dopamine = None
        self.before: np.ndarray | None = None
        populations = brain.connectome.populations
        self.regions = {f"areas:{name}": np.asarray(populations[name], dtype=np.intp)
                        for name in REGIONS if name in populations and len(populations[name])}
        observed = populations.get("observation")
        base = None if observed is None or not len(observed) else int(np.min(observed))
        for name, part in ({} if base is None else brain.senses).items():
            parts = [part] if isinstance(part, slice) else [p for p in getattr(part, "values", list)()
                                                            if isinstance(p, slice)]
            if parts:
                self.regions[f"senses:{name}"] = np.concatenate(
                    [np.arange(base + p.start, base + p.stop) for p in parts])
        self.sampled = {key: index[np.unique(np.linspace(0, len(index) - 1, min(CELLS, len(index)))
                                             .round().astype(int))]
                        for key, index in self.regions.items()}

    def read(self) -> dict | None:
        held = getattr(self.brain, "basal_ganglia", None)
        state = getattr(held, "state", None)
        if state is None:
            return None
        a = np.abs(np.asarray(state.activation, dtype=float).reshape(-1))
        if len(a) < self.brain.connectome.n:
            return None
        a = a[:self.brain.connectome.n]
        moved = np.zeros_like(a) if self.before is None else np.abs(a - self.before)
        self.before = a.copy()
        dopamine = getattr(held, "dopamine", None)
        fresh = dopamine is not None and dopamine is not self.last_dopamine
        self.last_dopamine = dopamine
        motor = self.regions.get("areas:motor")
        return {
            "change": {key: round(float(moved[index].mean()), 5) for key, index in self.regions.items()},
            "cells": {key: [round(float(v), 3) for v in a[index]] for key, index in self.sampled.items()},
            "motor": [] if motor is None else [round(float(v), 3) for v in a[motor]],
            "dopamine": round(float(np.mean(dopamine)), 4) if fresh else None,
        }
