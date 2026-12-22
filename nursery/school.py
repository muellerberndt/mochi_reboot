"""A young Mochi's schooling: a life in furnished rooms with a mother and a keeper.

    python nursery/school.py --out runs/a --seed 0 --moments 60000 --plan shown:800,alone:200

`--plan` is a cycle of modes and moments: "shown" (the mother moves the body and each moment is
a lesson), "watched" (the young one acts and learns from its pay, and each moment is a lesson
too) and "alone" (it acts and learns from its pay alone). `--wean` moments at the end are lived
alone. The log (`log.jsonl`) holds one line every `--log-every` moments: the pay by part, the
meals, the needs, how often the young one's own answers were the mother's (`agree_by`: its
sampled answers when it acts; `before_by`: its best answer before a lesson, by the habit the
mother shows), each region's share of the motor's teaching contrast, and the pace.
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
from mother import Mother, weight_of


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
    brain = compose(a.seed, a.size, a.coding, **json.loads(a.brain))
    if json.loads(a.retune):
        brain.retune(**json.loads(a.retune))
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
        if mode == "shown" and t % a.probe_every == 0:   # its own answer before the lesson
            own = np.asarray(brain.predict(mind.now[0])).reshape(-1)
            by = tally["before"].setdefault(mother.doing, [np.zeros(6), 0])
            by[0] += own == shown
            by[1] += 1
        answers = mind.decide(mode, None if mode == "alone" else shown, weight_of(shown, a.rare))
        keeper.moment(sensed)
        count(tally, mind, sensed, answers, shown, mode, mother.doing)
        if mode != "alone":
            credit(tally, brain)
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
            "judged": 0, "modes": {}, "said": 0, "doing": {}, "focus": 0, "speak": 0, "lie": 0,
            "credit": {}, "lessons": 0, "before": {}}


def credit(tally, brain) -> None:
    """The lesson's teaching contrast in each region as a share of the motor's (the library's
    `learning_credit_window` report): how much of a correction at the motor reaches the
    region."""
    last = getattr(brain, "last_learning", None) or {}
    motor = float(last.get("demonstration_credit_motor_contrast", 0.0) or 0.0)
    if motor <= 0.0:
        return
    tally["lessons"] += 1
    for key, value in last.items():
        if (key.startswith("demonstration_credit_") and key.endswith("_contrast")
                and "voltage" not in key and "motor" not in key):
            region = key[len("demonstration_credit_"):-len("_contrast")]
            tally["credit"][region] = tally["credit"].get(region, 0.0) + float(value) / motor


def count(tally, mind, sensed, answers, shown, mode, doing) -> None:
    tally["n"] += 1
    for part, value in mind.view["pay"].items():
        tally["pay"][part] = tally["pay"].get(part, 0.0) + float(value)
    tally["needs"] += sensed.raw_needs
    tally["hungry"] += int(sensed.raw_needs[0] > 0.8)
    for event in sensed.events:
        tally["events"][event["e"]] = tally["events"].get(event["e"], 0) + 1
    tally["modes"][mode] = tally["modes"].get(mode, 0) + 1
    if mode != "shown":
        same = np.asarray(answers) == np.asarray(shown)
        tally["agree"] += same
        tally["judged"] += 1
        by = tally["doing"].setdefault(doing, [np.zeros(6), 0])
        by[0] += same
        by[1] += 1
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
        "agree_by": {doing: [round(float(v), 2) for v in same / max(1, n_)] + [n_]
                     for doing, (same, n_) in tally["doing"].items()},
        "before_by": {doing: [round(float(v), 2) for v in same / max(1, n_)] + [n_]
                      for doing, (same, n_) in tally["before"].items()},
        "lessons": tally["lessons"],
        "credit_share": {k: round(v / max(1, tally["lessons"]), 5)
                         for k, v in tally["credit"].items()},
        "ms": round(1e3 * seconds / n, 1),
    }


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--out", required=True)
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--size", default="standard")
    p.add_argument("--coding", default="tuned", choices=["tuned", "plain"])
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
    p.add_argument("--retune", default="{}", help="settings changed after composing, as JSON")
    p.add_argument("--rare", type=float, default=4.0, help="the weight of a lesson that shows a seldom answer")
    p.add_argument("--probe-every", type=int, default=4, help="shown moments between two reads of its own answer")
    school(p.parse_args())
