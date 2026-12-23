"""A schooling: rounds of lives and classrooms, a weaning life, and the battery.

    python nursery/school.py --out runs/a --lives 24 --moments 5000 --lead 1,0.5,0.25,0 --epochs 2,1,1,1 --wean 20000

Round k runs `--lives` lives side by side, each of `--moments` moments, the mother leading the
k-th share of `--lead`: in round 0 a newly composed brain rides along while she moves the body,
from round 1 on the brain the classroom taught acts in the stretches she does not lead, and she
answers every moment it lives. Then the classroom teaches the brain from the rows of every round
so far, the k-th count of `--epochs` passes, in lessons mixed across all of them. `--held` more
lives a round are held out: the classroom scores the brain on them and never teaches from them.

After the last round the brain lives `--wean` moments alone and learns from its pay, and the
battery (`battery.py`) counts what it does out of the box, before and after that life.

    out/round_<k>/life_<seed>/{rows.npz,log.jsonl}    out/held_<k>/life_<seed>/...
    out/brain_<k>.npz, out/class_<k>.log              the brain after the classroom of round k
    out/wean/{brain.npz,log.jsonl}                    out/battery_taught.json, out/battery_weaned.json
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))


def run(args: list, out: str) -> subprocess.Popen:
    os.makedirs(os.path.dirname(out), exist_ok=True)
    return subprocess.Popen([sys.executable, *args], cwd=HERE, stdout=open(out + ".out", "w"),
                            stderr=open(out + ".err", "w"))


def wait(jobs: list, what: str) -> None:
    failed = [job.args for job in jobs if job.wait() != 0]
    if failed:
        raise RuntimeError(f"{what}: {len(failed)} of {len(jobs)} failed, first {failed[0]}")


def lives(a, folder: str, first: int, count: int, lead: float, brain: str) -> None:
    jobs = []
    for seed in range(first, first + count):
        out = os.path.join(a.out, folder, f"life_{seed}")
        if os.path.exists(os.path.join(out, "rows.npz")):   # lived in an earlier run
            continue
        args = ["life.py", "--out", out, "--seed", str(seed), "--moments", str(a.moments),
                "--lead", str(lead), "--size", a.size, "--compose", a.compose, "--genes", a.genes,
                "--mother", a.mother, "--keeper", a.keeper, "--day", str(a.day),
                "--start", a.start, "--fancy", a.fancy]
        if brain:
            args += ["--brain", brain]
        jobs.append(run(args, os.path.join(out, "life")))
    wait(jobs, folder)


def school(a) -> None:
    os.makedirs(a.out, exist_ok=True)
    leads = [float(v) for v in a.lead.split(",")]
    epochs = [int(v) for v in a.epochs.split(",")]
    epochs += [epochs[-1]] * (len(leads) - len(epochs))
    etas = a.eta.split(";")
    brain = a.brain
    notes = {"settings": vars(a), "rounds": []}
    for k, lead in enumerate(leads):
        started = time.time()
        first = a.seed * 100000 + k * 1000
        jobs_brain = brain if (k or a.brain) else ""
        taught = os.path.join(a.out, f"brain_{k + 1}.npz")
        if not os.path.exists(taught):
            lives(a, f"round_{k}", first, a.lives, lead, jobs_brain)
            lives(a, f"held_{k}", first + 500, a.held, lead, jobs_brain)
            args = ["classroom.py", "--rows", os.path.join(a.out, "round_*", "life_*", "rows.npz"),
                    "--held", os.path.join(a.out, "held_*", "life_*", "rows.npz"),
                    "--out", taught, "--log", os.path.join(a.out, f"class_{k}.log"),
                    "--epochs", str(epochs[k]), "--batch", str(a.batch),
                    "--balance", str(a.balance), "--habits", str(a.habits),
                    "--eta", etas[min(k, len(etas) - 1)],
                    "--keep", a.keep,
                    "--seed", str(a.seed + k), "--size", a.size, "--compose", a.compose,
                    "--retune", a.retune, "--report-every", str(a.report_every)]
            if a.most:
                args += ["--most", str(a.most)]
            if brain:
                args += ["--brain", brain]
            wait([run(args, os.path.join(a.out, f"class_{k}"))], f"classroom {k}")
        brain = taught
        notes["rounds"].append({"round": k, "lead": lead, "brain": taught,
                                "minutes": round((time.time() - started) / 60.0, 1)})
        json.dump(notes, open(os.path.join(a.out, "school.json"), "w"), indent=1)
    jobs = []
    if a.battery:
        jobs.append(run(["battery.py", brain, "--out", os.path.join(a.out, "battery_taught.json")],
                        os.path.join(a.out, "battery_taught")))
    if a.wean:
        out = os.path.join(a.out, "wean")
        wait([run(["life.py", "--out", out, "--seed", str(a.seed * 100000 + 99000),
                   "--moments", str(a.wean), "--lead", "0", "--learn", "--no-rows", "--brain", brain,
                   "--genes", a.genes, "--mother", a.mother, "--keeper", a.keeper,
                   "--day", str(a.day), "--tricks", a.tricks], os.path.join(out, "life"))],
             "weaning")
        if a.battery:
            jobs.append(run(["battery.py", os.path.join(out, "brain.npz"), "--out",
                             os.path.join(a.out, "battery_weaned.json")],
                            os.path.join(a.out, "battery_weaned")))
    wait(jobs, "battery")
    notes["done"] = True
    json.dump(notes, open(os.path.join(a.out, "school.json"), "w"), indent=1)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--out", required=True)
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--brain", default="", help="a saved brain to school on; without it one is composed")
    p.add_argument("--size", default="standard")
    p.add_argument("--compose", default='{"learning_surprise": false}',
                   help="genes of the composition, as JSON")
    p.add_argument("--report-every", type=int, default=500)
    p.add_argument("--retune", default='{"learning_credit_calibration": 64}',
                   help="settings the classroom changes after composing or loading, as JSON")
    p.add_argument("--genes", default="{}", help="the mind's genes, as JSON")
    p.add_argument("--mother", default="{}", help="the mother's settings, as JSON")
    p.add_argument("--keeper", default="{}", help="the keeper's settings, as JSON")
    p.add_argument("--fancy", default="{}", help="the constants of a fancy in the school's lives, as JSON")
    p.add_argument("--lives", type=int, default=24)
    p.add_argument("--moments", type=int, default=5000)
    p.add_argument("--lead", default="1,0.5,0.25,0", help="the mother's share of each round")
    p.add_argument("--epochs", default="2,1,1,1", help="the classroom's passes after each round")
    p.add_argument("--batch", type=int, default=32)
    p.add_argument("--balance", type=float, default=0.75)
    p.add_argument("--habits", type=float, default=0.75)
    p.add_argument("--eta", default="0.003,0.001;0.001;0.0005;0.0003",
                   help="the lesson's step for each pass of a classroom, the rounds apart by ';'")
    p.add_argument("--most", type=int, default=0, help="the classroom teaches from a sample of this many rows")
    p.add_argument("--wean", type=int, default=20000)
    p.add_argument("--tricks", default="", help="tricks a trainer teaches in the weaning life")
    p.add_argument("--held", type=int, default=3, help="lives a round holds out")
    p.add_argument("--keep", default="best", choices=["best", "last"])
    p.add_argument("--day", type=float, default=30.0)
    p.add_argument("--start", default="wide", choices=["plain", "wide"],
                   help="wide: every life begins at a drawn mood and drawn needs (`life.py`)")
    p.add_argument("--battery", action="store_true")
    school(p.parse_args())
