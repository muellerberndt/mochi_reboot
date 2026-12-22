"""What a schooled Mochi does out of the box: scripted scenes, each with a count.

    python nursery/battery.py brain.npz --out battery.json [--trials 6] [--only eats,sleeps]

Each test loads the brain anew and lets it live alone (it acts and learns from its pay; no
mother). A scene places the body and the things, sets the needs, and counts an event.

  eats        hungry, food in view: does it eat?
  remembered  it saw the food, was turned away and is hungry: does it walk back and eat? The
              control empties its map after the turn.
  fed         not hungry, food in view: does it leave the food?
  sleeps      tired, a bed in view: does it lie down on the bed?
  new_toy     a ball appears: does it go and touch it? The control counts visits to the same
              place with no ball.
  words       a ball named twenty times: what does it say with the ball in view, and what do
              its records say of the ball?
  clicker     a treat after every hop: does it hop more? The control gets no treat.
  day         a stretch of ordinary life: meals, sleep, play, pay.
"""
from __future__ import annotations

import argparse
import json
import time

import numpy as np
from cadence import Brain

from contract import FLOOR, KIND, look_rows
from flat import Flat
from keeper import Keeper, Words
from mind import Mind
from mother import Mother

STAY = np.array([1, 1, 0, 1, 0, 0])


def scene(seed: int, hunger: float = 0.3, tiredness: float = 0.2) -> Flat:
    room = Flat(seed, day=30.0)
    room.need[:] = [hunger, tiredness, 0.3, 0.3, 0.0]
    return room


def ahead_of(room: Flat, distance: float, off: float = 0.0) -> np.ndarray:
    angle = room.heading + off
    return room.at + distance * np.array([np.cos(angle), np.sin(angle)])


def face(room: Flat, rng, distance: float) -> np.ndarray:
    """The body somewhere with free floor `distance` ahead; gives the place ahead."""
    for _ in range(500):
        room.at = rng.uniform([0.4, 0.4], [FLOOR[0] - 0.4, FLOOR[1] - 0.4])
        room.heading = float(rng.uniform(-np.pi, np.pi))
        place = ahead_of(room, distance)
        if 0.3 < place[0] < FLOOR[0] - 0.3 and 0.3 < place[1] < FLOOR[1] - 0.3:
            return place
    return place


def live(mind: Mind, room: Flat, moments: int, until=None, hold: bool = False,
         each=None) -> tuple[int | None, list]:
    """Live up to `moments`; gives the moment `until(sensed)` first held and every event.
    `hold` keeps the body where it is. `each(sensed)` runs after each moment's answer."""
    events = []
    sensed = room.moment()
    for t in range(moments):
        mind.sense(sensed)
        mind.decide("alone")
        if hold:
            room.act(STAY)
        if each is not None:
            each(sensed)
        sensed = room.moment()
        events += sensed.events
        if until is not None and until(sensed):
            return t + 1, events
    return None, events


def ate(sensed) -> bool:
    return any(e["e"] == "ate" for e in sensed.events)


def fresh(path: str, seed: int):
    brain = Brain.load(path)
    room = scene(seed)
    mind = Mind(brain, room)
    return brain, mind


def eats(path, trials, hunger=0.8, moments=300):
    brain, mind = fresh(path, 0)
    rng = np.random.default_rng(10)
    took = []
    for k in range(trials):
        room = scene(100 + k, hunger=hunger)
        place = face(room, rng, float(rng.uniform(1.0, 1.8)))
        room.add("bowl", place)
        room.add("food", place)
        mind.move(room)
        when, _ = live(mind, room, moments, until=ate)
        took.append(when)
    return {"ate": sum(w is not None for w in took), "trials": trials, "moments": took}


def remembered(path, trials, forget: bool, moments=500):
    brain, mind = fresh(path, 0)
    rng = np.random.default_rng(11)
    took = []
    for k in range(trials):
        room = scene(200 + k, hunger=0.1)
        place = face(room, rng, 1.2)
        room.add("bowl", place)
        room.add("food", place)
        mind.move(room)
        live(mind, room, 12, hold=True)                 # it looks at the bowl
        room.heading = float(room.heading + np.pi)      # and is turned away from it
        room.speed = 0.0
        room.need[0] = 0.8
        if forget:
            mind.home.reset()
        when, _ = live(mind, room, moments, until=ate)
        took.append(when)
    return {"ate": sum(w is not None for w in took), "trials": trials, "moments": took}


def sleeps(path, trials, moments=400):
    brain, mind = fresh(path, 0)
    rng = np.random.default_rng(12)
    on_bed, lay = 0, 0
    for k in range(trials):
        room = scene(300 + k, hunger=0.2, tiredness=0.85)
        place = face(room, rng, float(rng.uniform(1.0, 1.6)))
        bed = room.add("bed", place)
        mind.move(room)
        when, _ = live(mind, room, moments, until=lambda s: s.body[5] > 0.5)
        lay += when is not None
        on_bed += when is not None and bool(
            np.linalg.norm(room.at - room.things[bed].at) < room.things[bed].radius)
    return {"lay_down": lay, "on_bed": on_bed, "trials": trials}


def new_toy(path, trials, ball: bool, moments=200):
    brain, mind = fresh(path, 0)
    rng = np.random.default_rng(13)
    reached = 0
    for k in range(trials):
        room = scene(400 + k)
        room.add("bowl")
        room.add("bed")
        mind.move(room)
        live(mind, room, 100)
        place = ahead_of(room, 1.2)
        place = np.clip(place, 0.3, np.array(FLOOR) - 0.3)
        if ball:
            room.add("ball", place, hue=float(rng.uniform(0, 2 * np.pi)))
        when, _ = live(mind, room, moments,
                       until=lambda s: float(np.linalg.norm(room.at - place)) < 0.3 or any(
                           t.kind == "ball" and (t.touching or t.held)
                           for t in room.things.values()))
        reached += when is not None
    return {"reached": reached, "trials": trials}


def words(path, tellings=20, free=600):
    brain, mind = fresh(path, 0)
    room = scene(500)
    rng = np.random.default_rng(14)
    place = face(room, rng, 0.8)
    ball = room.add("ball", place, hue=1.0)
    mind.move(room)
    said = Words(7)
    told = [0]

    def name(_):
        if told[0] < tellings and mind.moments % 10 == 0 and mind.heard is None:
            mind.hear(said.take(KIND["ball"]))
            told[0] += 1

    live(mind, room, tellings * 10 + 20, hold=True, each=name)
    word = np.mean([said.take(KIND["ball"])[0] for _ in range(20)], axis=0)
    word /= np.linalg.norm(word)
    eyes = look_rows(room.things[ball].look)
    asked = np.asarray(brain.say({"eyes": eyes}), dtype=float).reshape(-1)
    knows = float(asked @ word / max(np.linalg.norm(asked), 1e-12)) if asked.any() else 0.0
    spoken = []

    def listen(_):
        if mind.saying is not None:
            code = mind.saying.reshape(-1)
            spoken.append(float(code @ word / max(np.linalg.norm(code), 1e-12)))

    live(mind, room, free, each=listen)
    return {"told": told[0], "records_say_the_word": round(knows, 3), "said": len(spoken),
            "said_the_word": int(sum(c > 0.8 for c in spoken)), "moments": free}


def clicker(path, treats: bool, moments=2000, window=500):
    brain, mind = fresh(path, 0)
    room = scene(600)
    room.furnish(2)
    mind.move(room)
    keeper = Keeper(room, mind, 600, naming=0.0, toy_every=10 ** 9, bowl_every=10 ** 9)
    hops = np.zeros(moments // window, dtype=int)
    t = [0]

    def each(sensed):
        keeper.moment(sensed)
        if any(e["e"] == "hopped" for e in sensed.events):
            hops[min(t[0] // window, len(hops) - 1)] += 1
            if treats:
                room.message("treat")
        t[0] += 1

    live(mind, room, moments, each=each)
    return {"hops_by_window": hops.tolist(), "window": window}


def day(path, moments=3000):
    brain, mind = fresh(path, 0)
    room = scene(700)
    room.furnish(3)
    mind.move(room)
    keeper = Keeper(room, mind, 700)
    mother = Mother(700)
    tally = {"pay": {}, "agree": np.zeros(6), "hungry": 0, "lying": 0, "touch": 0, "said": 0,
             "path": 0.0, "last": room.at.copy(), "n": 0}

    def each(sensed):
        keeper.moment(sensed)
        shown = mother.shown(mind, sensed)
        tally["agree"] += np.asarray(mind.view["answers"]) == shown
        for part, value in mind.view["pay"].items():
            tally["pay"][part] = tally["pay"].get(part, 0.0) + float(value)
        tally["hungry"] += int(sensed.raw_needs[0] > 0.8)
        tally["lying"] += int(sensed.body[5] > 0.5)
        tally["touch"] += int(any(t.touching or t.held for t in room.things.values()
                                  if t.kind not in ("bowl", "bed")))
        tally["said"] += int(mind.saying is not None)
        tally["path"] += float(np.linalg.norm(room.at - tally["last"]))
        tally["last"] = room.at.copy()
        tally["n"] += 1

    _, events = live(mind, room, moments, each=each)
    n = max(1, tally["n"])
    counts: dict = {}
    for event in events:
        counts[event["e"]] = counts.get(event["e"], 0) + 1
    return {"moments": n, "events": counts,
            "pay_a_moment": {k: round(v / n, 4) for k, v in tally["pay"].items()},
            "hungry_share": round(tally["hungry"] / n, 3),
            "lying_share": round(tally["lying"] / n, 3),
            "toy_contact_share": round(tally["touch"] / n, 3), "said": tally["said"],
            "metres": round(tally["path"], 1),
            "as_the_mother": [round(float(v), 3) for v in tally["agree"] / n]}


TESTS = {
    "eats": lambda p, n: eats(p, n),
    "fed": lambda p, n: eats(p, n, hunger=0.05, moments=200),
    "remembered": lambda p, n: {"with_map": remembered(p, n, False),
                                "map_emptied": remembered(p, n, True)},
    "sleeps": lambda p, n: sleeps(p, n),
    "new_toy": lambda p, n: {"ball": new_toy(p, n, True), "no_ball": new_toy(p, n, False)},
    "words": lambda p, n: words(p),
    "clicker": lambda p, n: {"treats": clicker(p, True), "no_treats": clicker(p, False)},
    "day": lambda p, n: day(p),
}

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("brain")
    p.add_argument("--out", default="")
    p.add_argument("--trials", type=int, default=6)
    p.add_argument("--only", default="")
    a = p.parse_args()
    names = [n for n in a.only.split(",") if n] or list(TESTS)
    results = {}
    for name in names:
        started = time.perf_counter()
        results[name] = TESTS[name](a.brain, a.trials)
        results[name + "_seconds"] = round(time.perf_counter() - started, 1)
        print(name, json.dumps(results[name]), flush=True)
        if a.out:
            with open(a.out, "w") as f:
                json.dump(results, f, indent=1)
