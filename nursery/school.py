"""A young Mochi's schooling: a life in furnished rooms with a mother and a keeper.

    python nursery/school.py --out runs/a --seed 0 --moments 60000 --plan shown:800,alone:200

`--plan` is a cycle of modes and moments: "shown" (the mother moves the body and each moment is
a lesson), "watched" (the young one acts and learns from its pay, and each moment is a lesson
too) and "alone" (it acts and learns from its pay alone). `--wean` moments at the end are lived
alone. The log (`log.jsonl`) holds one line every `--log-every` moments: the pay by part, the
meals, the needs, how often the young one's own answers were the mother's, and the pace.
"""
from __future__ import annotations

import argparse
import json
import os
import time

import numpy as np

from compose import compose
from contract import SLOT
from flat import Flat
from keeper import Keeper
from mind import Mind
from mother import Mother


def plan_of(text: str) -> list[tuple[str, int]]:
    out = []
    for part in text.split(","):
        mode, moments = part.split(":")
        if mode not in ("shown", "watched", "alone"):
            raise ValueError(f"no mode {mode!r}")
        out.append((mode, int(moments)))
    return out


def mode_at(t: int, plan: list[tuple[str, int]]) -> str:
    t %= sum(m for _, m in plan)
    for mode, moments in plan:
        if t < moments:
            return mode
        t -= moments
    return plan[-1][0]


def school(a) -> dict:
    os.makedirs(a.out, exist_ok=True)
    brain = compose(a.seed, a.size, **json.loads(a.brain))
    room = Flat(a.seed, day=a.day)
    room.furnish(a.toys)
    mind = Mind(brain, room, **json.loads(a.genes))
    mother = Mother(a.seed, **json.loads(a.mother))
    keeper = Keeper(room, mind, a.seed)
    plan = plan_of(a.plan)
    log = open(os.path.join(a.out, "log.jsonl"), "a")
    tally = fresh()
    sensed = room.moment()
    started = time.perf_counter()
    for t in range(a.moments):
        if t and t % a.room_every == 0:
            room = Flat(a.seed + 1000 * (t // a.room_every), day=a.day)
            room.furnish(a.toys)
            room.need = sensed.raw_needs.copy()
            mind.move(room)
            keeper.room = room
            sensed = room.moment()
        mode = "alone" if t >= a.moments - a.wean else mode_at(t, plan)
        mind.sense(sensed)
        shown = mother.shown(mind, sensed)
        answers = mind.decide(mode, None if mode == "alone" else shown)
        keeper.moment(sensed)
        count(tally, mind, sensed, answers, shown, mode)
        sensed = room.moment()
        if (t + 1) % a.log_every == 0:
            line = report(tally, t + 1, time.perf_counter() - started, mother, keeper)
            log.write(json.dumps(line) + "\n")
            log.flush()
            print(json.dumps(line), flush=True)
            tally = fresh()
            started = time.perf_counter()
        if a.save_every and (t + 1) % a.save_every == 0:
            brain.save(os.path.join(a.out, f"brain_{t + 1}.npz"))
    brain.save(os.path.join(a.out, "brain.npz"))
    return {"out": a.out}


def fresh() -> dict:
    return {"n": 0, "pay": {}, "needs": np.zeros(5), "hungry": 0, "events": {}, "agree": np.zeros(6),
            "judged": 0, "modes": {}, "said": 0, "doing": {}, "focus": 0, "speak": 0, "lie": 0}


def count(tally, mind, sensed, answers, shown, mode) -> None:
    tally["n"] += 1
    for part, value in mind.view["pay"].items():
        tally["pay"][part] = tally["pay"].get(part, 0.0) + float(value)
    tally["needs"] += sensed.raw_needs
    tally["hungry"] += int(sensed.raw_needs[0] > 0.8)
    for event in sensed.events:
        tally["events"][event["e"]] = tally["events"].get(event["e"], 0) + 1
    tally["modes"][mode] = tally["modes"].get(mode, 0) + 1
    if mode != "shown":
        tally["agree"] += np.asarray(answers) == np.asarray(shown)
        tally["judged"] += 1
    tally["said"] += int(mind.view["said"] is not None)
    tally["focus"] += int(mind.view["focus"] is not None)
    tally["speak"] += int(answers[SLOT["voice"]] == 1)
    tally["lie"] += int(answers[SLOT["lie"]] == 1)


def report(tally, t, seconds, mother, keeper) -> dict:
    n = max(1, tally["n"])
    return {
        "t": t, "modes": tally["modes"],
        "pay": {k: round(v / n, 4) for k, v in tally["pay"].items()},
        "needs": [round(float(v), 3) for v in tally["needs"] / n],
        "hungry_share": round(tally["hungry"] / n, 3), "events": tally["events"],
        "agree": [round(float(v), 3) for v in tally["agree"] / max(1, tally["judged"])],
        "said": tally["said"], "speak": tally["speak"], "lie_share": round(tally["lie"] / n, 3),
        "focus_share": round(tally["focus"] / n, 3), "named": keeper.named,
        "ms": round(1e3 * seconds / n, 1),
    }


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--out", required=True)
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--size", default="standard")
    p.add_argument("--moments", type=int, default=20000)
    p.add_argument("--wean", type=int, default=0)
    p.add_argument("--plan", default="shown:800,alone:200")
    p.add_argument("--day", type=float, default=30.0)
    p.add_argument("--toys", type=int, default=3)
    p.add_argument("--room-every", type=int, default=6000)
    p.add_argument("--log-every", type=int, default=1000)
    p.add_argument("--save-every", type=int, default=0)
    p.add_argument("--genes", default="{}", help="the mind's genes, as JSON")
    p.add_argument("--brain", default="{}", help="genes of the composition, as JSON")
    p.add_argument("--mother", default="{}", help="the mother's settings, as JSON")
    school(p.parse_args())
