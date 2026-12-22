"""Mochi's brain, composed on the Cadence library from the contract's widths.

    python nursery/compose.py out.npz [--seed 0] [--size standard|large]
"""
from __future__ import annotations

import argparse

from cadence import Brain
from cadence.space.map import Map

from contract import CELLS, KINDS, LOOK, PLANE, SENSES, SLOTS, TUNED

SIZES = {
    "small": {"modules": (96, 48, 48), "code": 192, "bound": 192},
    "standard": {"modules": (128, 64, 64), "code": 256, "bound": 256},
    "large": {"modules": (256, 128, 128), "code": 512, "bound": 512},
}


def compose(seed: int = 0, size: str = "standard", coding: str = "tuned", **genes) -> Brain:
    """A brain with every part Mochi uses: the senses by name, six action slots, a deep
    cortex taught through its apical side, the map of the room with learned physics and
    surprise, the brain's own surprise and focus, records of bound moments with a voice in the
    ear's format, a recall memory with consolidation at rest, arousal and maturity. `coding`
    is how the senses are given: "tuned" (every reading on tuned cells, the ring by kind) or
    "plain" (the room's readings side by side, the ring by bearing). A gene given as None
    leaves that part out. The library's lesson rehearsal is left out: the classroom mixes the
    rows of many lives in every lesson (`classroom.py`)."""
    home = Map(PLANE, CELLS, units=len(KINDS), values=LOOK.widths, physics=True, surprise=True,
               empty="near")
    widths = {"tuned": TUNED, "plain": SENSES}[coding]
    senses = {name: (LOOK.widths if name == "eyes" else width) for name, width in widths.items()}
    shape = SIZES[size]
    options = dict(
        senses=senses, actions=sum(SLOTS), slots=SLOTS, code=shape["code"],
        cortex_reads="both", modules=shape["modules"], apical=0.1, returns=1.0,
        teaching="deep", trained=[home], surprise={"hold": 0.95}, bound=shape["bound"],
        voice="ear", recall_heads=2, recall_strength=True, recall_importance=True,
        recall_consolidation=2.0, recall_match=0.75,
        arousal={"threshold": 0.0}, temperature=0.1,
        actor_gamma=0.98, actor_entropy=0.02, actor_consolidation=1.0,
        maturity=True, memory_fade=1.2e-4, learning_credit_window=15, seed=seed)
    options.update(genes)
    options = {name: value for name, value in options.items() if value is not None}
    return Brain.compose(**options)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("out")
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--size", default="standard", choices=sorted(SIZES))
    a = p.parse_args()
    brain = compose(a.seed, a.size)
    brain.save(a.out)
    print("composed", a.size, "seed", a.seed, "inputs", brain.inputs, "->", a.out)
