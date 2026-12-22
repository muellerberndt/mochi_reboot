"""The brain's vitals over a stretch of a life: what its learning did to it.

A life that learns can lose what its schooling gave it. The vitals say where to look: how far
the synapses moved from where the life began, how the critic's forecast erred, how often the
choice was heated, how many lessons the recall memory's consolidation gave the cortex at paid
moments (`lessons`), what the rests taught, what the memories hold, and which answers each slot
gave. `life.py` writes them into every line of its log (`vitals`).

    vitals = Vitals(brain)
    vitals.moment(answers)        # after every decision
    line["vitals"] = vitals.report()
"""
from __future__ import annotations

import numpy as np

from contract import SLOTS


class Vitals:
    def __init__(self, brain) -> None:
        self.brain = brain
        self.weights = np.array(brain.brain.weights, dtype=float)
        self.bias = np.array(brain.brain.bias, dtype=float)
        self.critic = float(np.asarray(brain.basal_ganglia.b_critic))
        self.rest = None            # the report of the last rest seen, to count each rest once
        self._clear()

    def _clear(self) -> None:
        self.n = 0
        self.sums = dict.fromkeys(("td", "value", "entropy", "want", "heat", "level"), 0.0)
        self.learned = self.heated = self.calm = 0
        self.lessons = 0.0          # rows the cortex was taught at paid moments, outside a rest
        self.rests = dict.fromkeys(("rests", "acts", "needed", "taught", "moved"), 0.0)
        self.answers = [np.zeros(width) for width in SLOTS]

    def moment(self, answers) -> None:
        """After a decision: the readings of this moment."""
        brain = self.brain
        self.n += 1
        for slot, answer in enumerate(np.asarray(answers, dtype=int)):
            self.answers[slot][answer] += 1
        arousal = brain.last_arousal
        if arousal:
            self.sums["want"] += float(arousal["want"])
            self.sums["level"] += float(arousal["level"])
            self.calm += int(arousal["mode"] != "aroused")
            if arousal["heated_slot"] is not None:
                self.heated += 1
                self.sums["heat"] += float(arousal["temperature"]) / float(brain.learner.config.temperature)
            if arousal["learned"]:
                learning = brain.last_learning
                self.learned += 1
                self.sums["td"] += abs(float(learning.get("td_error", 0.0)))
                self.sums["value"] += float(learning.get("value", 0.0))
                self.sums["entropy"] += float(learning.get("policy_entropy", 0.0))
                self.lessons += float(learning.get("consolidation_taught", 0.0))
        rest = getattr(brain, "last_rest", None)
        if rest and rest is not self.rest:
            self.rest = rest
            self.rests["rests"] += 1
            for part in ("acts", "needed", "taught", "moved"):
                self.rests[part] += float(rest.get("rest_" + part, 0.0))

    def report(self) -> dict:
        """The stretch since the last report, and the drift since the life began."""
        brain = self.brain
        n, learned, heated = max(1, self.n), max(1, self.learned), max(1, self.heated)
        weights = np.asarray(brain.brain.weights, dtype=float)
        bias = np.asarray(brain.brain.bias, dtype=float)
        episodic = getattr(brain, "_episodic", None)
        held = {} if episodic is None else episodic.arrays()
        line = {
            "drift": round(float(np.linalg.norm(weights - self.weights) / max(1e-12, np.linalg.norm(self.weights))), 5),
            "drift_bias": round(float(np.linalg.norm(bias - self.bias) / max(1e-12, np.linalg.norm(self.bias))), 5),
            "critic_bias": round(float(np.asarray(brain.basal_ganglia.b_critic)) - self.critic, 4),
            "learned": round(self.learned / n, 3),
            "calm": round(self.calm / n, 3),
            "td": round(self.sums["td"] / learned, 4),
            "value": round(self.sums["value"] / learned, 4),
            "entropy": round(self.sums["entropy"] / learned, 3),
            "want": round(self.sums["want"] / n, 3),
            "level": round(self.sums["level"] / n, 3),
            "heated": round(self.heated / n, 3),
            "heat": round(self.sums["heat"] / heated, 3),
            "lessons": int(self.lessons),
            "rest": {part: int(value) for part, value in self.rests.items()},
            "journal": int(len(brain.paid_counts)),
            "writes": int(brain.hippocampus.writes) if brain.hippocampus is not None else 0,
            "records": {name.split("/")[0]: round(float(np.sum(value)), 3)
                        for name, value in held.items() if name.endswith("/mass")},
            "answers": [[round(float(v), 3) for v in tally / n] for tally in self.answers],
        }
        self._clear()
        return line
