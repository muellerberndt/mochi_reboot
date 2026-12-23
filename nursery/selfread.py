"""What a brain's own regions hold of the brain and of a heard word: two readings of a schooled
brain, each a set of linear readouts fitted on some moments and tried on others.

    python nursery/selfread.py brain.npz --out selfread.json [--moments 4000] [--trials 48]

`own`: the brain lives a day of the battery's kind (a furnished room, a keeper with toys, the
hand and words), learning from its pay. At every moment the magnitudes of the settled
activations of a region are a reading, and four things about the brain itself are targets:
its answer of each slot at the next moment, whether its own surprise at this moment lies over
the median, which of its regions changed most since the moment before, and the sign of the
dopamine of a moment that learned. A readout is fitted on the first two thirds of the day and
tried on the last third. The regions read are the observer regions of a brain composed with
them, the association cortex, the prefrontal cortex, the first module and the sensory region,
each by 64 evenly spaced neurons (all of a smaller one), and 64 evenly spaced inputs of the
observation. A region that reads the brain itself tells these targets better than the inputs
do.

`bound`: a ball and a block lie ahead of it, one to the left and one to the right, and it
looks at both. Then the word of one of them is said with neither in its eyes' centre, and the
regions are read over the three moments after the word, the body held. The target is the
side of the named one. A readout is fitted on half the trials and tried on the other half,
and the halves are swapped. The side of the named toy is neither the layout nor the word: a
reading that tells it joins the two. In `named` the head turns as the mind turns it, toward
the toy its memory of words wants, and the eyes then tell the side as well; in `named_still`
and the control the head stays where it was when the word came, so the eyes carry no news of
the word. The control (`never_still`) says a word it never heard and marks a toy of the same
draw as the named one: there the side can be told from no reading.

A readout is least squares with a fixed ridge (`RIDGE`) on readings scaled to unit variance
on the fitted moments, one output for each class, the largest taken. Each score is given
with the share of the most common class of the tried moments (`chance`).
"""
from __future__ import annotations

import argparse
import json

import numpy as np

import battery
from battery import fresh, lay_word, live, scene
from contract import FLOOR, KIND, KINDS, SLOTS
from keeper import Keeper, Words

RIDGE = 10.0        # the readouts' ridge, fixed before any reading
WIDTH = 64          # neurons read of a region
CHANGED = ("sensory", "module_0", "module_1", "association", "prefrontal", "motor", "history")


def spread(index: np.ndarray, n: int = WIDTH) -> np.ndarray:
    """At most `n` evenly spaced entries of `index`."""
    if len(index) <= n:
        return index
    return index[np.unique(np.linspace(0, len(index) - 1, n).round().astype(int))]


def sources(brain) -> dict[str, np.ndarray]:
    """The neurons each reading takes: observer regions, cortex regions and inputs."""
    pops = brain.connectome.populations
    out = {}
    for name in sorted(pops):
        if name.startswith("observer_") and len(pops[name]):
            out[name] = spread(np.asarray(pops[name]))
    for name in ("association", "prefrontal", "module_0", "sensory", "observation"):
        if name in pops and len(pops[name]):
            out["inputs" if name == "observation" else name] = spread(np.asarray(pops[name]))
    return out


def activation(brain) -> np.ndarray | None:
    state = getattr(brain.basal_ganglia, "state", None)
    if state is None:
        return None
    return np.abs(np.asarray(state.activation, dtype=float).reshape(-1))[:brain.connectome.n]


def readout(x_fit, y_fit, x_try, y_try) -> dict:
    """The share of tried rows a ridge readout fitted on the others tells right, and chance."""
    classes = np.unique(np.concatenate([y_fit, y_try]))
    if len(classes) < 2 or len(y_try) == 0:
        return {"score": None, "chance": None, "tried": int(len(y_try))}
    mean, sd = x_fit.mean(axis=0), x_fit.std(axis=0) + 1e-9
    a, b = (x_fit - mean) / sd, (x_try - mean) / sd
    a, b = np.hstack([a, np.ones((len(a), 1))]), np.hstack([b, np.ones((len(b), 1))])
    target = (y_fit[:, None] == classes[None, :]).astype(float)
    w = np.linalg.solve(a.T @ a + RIDGE * np.eye(a.shape[1]), a.T @ target)
    told = classes[np.argmax(b @ w, axis=1)]
    common = max(np.mean(y_try == c) for c in classes)
    return {"score": round(float(np.mean(told == y_try)), 3), "chance": round(float(common), 3),
            "tried": int(len(y_try))}


def own(path, moments: int = 4000, seed: int = 900) -> dict:
    mode, battery.MODE[0] = battery.MODE[0], "alone"
    try:
        brain, mind = fresh(path, seed)
        room = scene(seed)
        room.furnish(3)
        mind.move(room)
        keeper = Keeper(room, mind, seed)
        read = sources(brain)
        pops = brain.connectome.populations
        changed = {name: np.asarray(pops[name]) for name in CHANGED if name in pops and len(pops[name])}
        rows = {name: [] for name in read}
        answers, surprise, busiest, dopamine, paid = [], [], [], [], []
        last = {"a": None, "dopamine": None}

        def each(sensed):
            keeper.moment(sensed)
            a = activation(brain)
            if a is None:
                return
            for name, index in read.items():
                rows[name].append(a[index])
            answers.append(list(mind.view["answers"]))
            surprise.append(0.0 if brain.surprise is None else float(np.max(brain.surprise.moment)))
            moved = np.zeros_like(a) if last["a"] is None else np.abs(a - last["a"])
            busiest.append(max(changed, key=lambda n: float(moved[changed[n]].mean())))
            last["a"] = a
            d = getattr(brain.basal_ganglia, "dopamine", None)
            fresh_d = d is not None and d is not last["dopamine"]
            last["dopamine"] = d
            paid.append(fresh_d)
            dopamine.append(float(np.mean(d)) if fresh_d else 0.0)

        live(mind, room, moments, each=each)
    finally:
        battery.MODE[0] = mode
    n = len(answers)
    cut = (2 * (n - 1)) // 3
    x = {name: np.asarray(r) for name, r in rows.items()}
    acts = np.asarray(answers)
    high = np.asarray(surprise) > np.median(surprise)
    busy = np.asarray(busiest)
    sign = np.sign(np.asarray(dopamine))
    paid = np.asarray(paid)
    out = {"moments": n, "fitted": cut, "paid_moments": int(paid.sum()), "regions": {}}
    for name, xs in x.items():
        region = {}
        for slot, (slot_name, _) in enumerate(zip(("drive", "turn", "hop", "mouth", "voice", "lie"), SLOTS)):
            # the readings of a moment against the answer of the next
            region[f"next_{slot_name}"] = readout(xs[:cut], acts[1:cut + 1, slot], xs[cut:n - 1], acts[cut + 1:, slot])
        region["surprise_high"] = readout(xs[:cut], high[:cut], xs[cut:], high[cut:])
        region["busiest_region"] = readout(xs[:cut], busy[:cut], xs[cut:], busy[cut:])
        fit, tried = paid & (np.arange(n) < cut), paid & (np.arange(n) >= cut)
        region["dopamine_sign"] = readout(xs[fit], sign[fit], xs[tried], sign[tried])
        out["regions"][name] = region
    return out


def bound(path, trials: int = 48, seed: int = 1500) -> dict:
    """The side of a named toy in the regions' readings after its word, and the control."""
    brain, mind = fresh(path, 0)
    said = Words(seed)
    read = sources(brain)
    out = {}
    for how in ("named", "named_still", "never_still"):
        rows = {name: [] for name in read}
        sides = []
        for k in range(trials):
            rng = np.random.default_rng((seed, k))
            room = scene(seed + k)
            room.at = np.array([FLOOR[0] / 2.0, 0.5])
            room.heading = float(np.pi / 2.0)
            left = 1.0 if rng.random() < 0.5 else -1.0     # where the block lies: +1 the body's left
            block = room.add("block", room.at + np.array([-left * 0.8, 1.2]), hue=2.0)
            ball = room.add("ball", room.at + np.array([left * 0.8, 1.2]), hue=0.2)
            kind = "block" if rng.random() < 0.5 else "ball"
            mind.move(room)
            mind.gene["heart"] = False
            mind.trust, mind.mood = 0.9, 0.5
            live(mind, room, 15, hold=True)             # it sees both
            if how.startswith("named"):
                mind.recall.call(lay_word(mind, said, KIND[kind]), KIND[kind])
                mind.hear(said.take(KIND[kind]))
            else:
                mind.hear(said.take(len(KINDS) + 3 + k % 4))
                mind.recall.wanted = None
            seen = []
            still = room.head if how.endswith("still") else None

            def each(sensed):
                if still is not None:           # the head stays where the word found it
                    room.set_head(still)
                    room.head = still
                a = activation(brain)
                if a is not None:
                    seen.append(a)

            live(mind, room, 3, hold=True, each=each)
            a = np.mean(seen, axis=0)
            for name, index in read.items():
                rows[name].append(a[index])
            sides.append(int(left if kind == "block" else -left))
        y = np.asarray(sides)
        half = np.arange(trials) % 2 == 0
        result = {}
        for name, r in rows.items():
            xs = np.asarray(r)
            one = readout(xs[half], y[half], xs[~half], y[~half])
            two = readout(xs[~half], y[~half], xs[half], y[half])
            scores = [s["score"] for s in (one, two) if s["score"] is not None]
            result[name] = {"score": round(float(np.mean(scores)), 3) if scores else None,
                            "chance": round(float(max(np.mean(y == 1), np.mean(y == -1))), 3),
                            "halves": [one["score"], two["score"]]}
        out[how] = result
    return out


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("brain")
    p.add_argument("--out", default="")
    p.add_argument("--moments", type=int, default=4000)
    p.add_argument("--trials", type=int, default=48)
    p.add_argument("--only", default="own,bound")
    a = p.parse_args()
    results = {}
    for name in a.only.split(","):
        results[name] = own(a.brain, a.moments) if name == "own" else bound(a.brain, a.trials)
        print(name, json.dumps(results[name]), flush=True)
        if a.out:
            with open(a.out, "w") as f:
                json.dump(results, f, indent=1)
