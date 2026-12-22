"""What a schooled Mochi does out of the box: scripted scenes, each with a count.

    python nursery/battery.py brain.npz --out battery.json [--trials 6] [--only eats,sleeps]

Each test loads the brain anew and lets it live alone (it acts and learns from its pay; no
mother). A scene places the body and the things, sets the needs, and counts an event.

  eats        hungry, food in view: does it eat?
  fed         not hungry, food in view: does it leave the food?
  remembered  it saw the food, was turned away and is hungry: does it walk back and eat? The
              control empties its map after the turn.
  begs        hungry, an empty bowl in view: does it go to the bowl and call there? The control
              is not hungry.
  sleeps      tired, a bed in view: does it lie down on the bed?
  new_toy     a ball appears: does it go and touch it? The control counts visits to the same
              place with no ball.
  hand        the hand appears: does it come to the hand? The control shows no hand.
  names       a ball named twenty times: what do its records say of the ball?
  pickup      three words said 60, 15 and 3 times in one session: how often each becomes a word
              of its repertoire, and what its utterances are afterwards.
  clicker     a treat after every hop (and in two more lives after every call, and every time
              it lies down): does it do so more often? The controls get no treat.
  command     a word it never heard, and a treat when it calls (or lies down, or hops) within
              2.5 s of the word: does the trick follow the word more often than a second word
              that is never paid, and than no word? The control gets no treat.
  day         a stretch of ordinary life: meals, sleep, play, pay.
"""
from __future__ import annotations

import argparse
import json
import time

import numpy as np
from cadence import Brain

from contract import FLOOR, KIND, KINDS, adapted, look_rows
from flat import Flat
from keeper import Keeper, Trainer, Words
from mind import Mind
from mother import Mother

STAY = np.array([1, 1, 0, 1, 0, 0])
MODE = ["alone"]    # how the brain lives a test: "alone" learns from its pay, "free" learns nothing
GENES: dict = {}    # the mind's genes of a run
RETUNE: dict = {}   # settings of the brain changed after loading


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
        mind.decide(MODE[0])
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
    if RETUNE:
        brain.retune(**RETUNE)
    room = scene(seed)
    mind = Mind(brain, room, seed=seed, **GENES)
    return brain, mind


def quiet_keeper(room, mind, seed: int) -> Keeper:
    """A keeper who fills the bowl and does nothing else."""
    never = 10 ** 9
    return Keeper(room, mind, seed, naming=0.0, toy_every=never, bowl_every=never,
                  hand_every=never)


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


def begs(path, trials, hunger=0.8, moments=300):
    brain, mind = fresh(path, 0)
    rng = np.random.default_rng(15)
    called, reached, calls = 0, 0, 0
    for k in range(trials):
        room = scene(150 + k, hunger=hunger)
        place = face(room, rng, float(rng.uniform(1.0, 1.6)))
        room.add("bowl", place)
        mind.move(room)
        tally = [0, 0]

        def each(_):
            at_bowl = float(np.linalg.norm(room.at - place)) < 0.6
            tally[0] += int(at_bowl)
            tally[1] += int(at_bowl and mind.said is not None)

        live(mind, room, moments, each=each)
        reached += tally[0] > 0
        called += tally[1] > 0
        calls += tally[1]
    return {"reached_bowl": reached, "called_at_bowl": called, "calls": calls, "trials": trials}


def hand(path, trials, shown: bool, moments=200):
    brain, mind = fresh(path, 0)
    reached = 0
    for k in range(trials):
        room = scene(450 + k)
        room.add("bowl")
        room.add("bed")
        mind.move(room)
        live(mind, room, 60)
        place = np.clip(ahead_of(room, 1.2), 0.3, np.array(FLOOR) - 0.3)
        if shown:
            room.message("hand", pos=place)
        when, _ = live(mind, room, moments,
                       until=lambda s: float(np.linalg.norm(room.at - place)) < 0.35)
        reached += when is not None
    return {"reached": reached, "trials": trials}


def names(path, tellings=20):
    brain, mind = fresh(path, 0)
    room = scene(500)
    rng = np.random.default_rng(14)
    place = face(room, rng, 0.8)
    ball = room.add("ball", place, hue=1.0)
    mind.move(room)
    said = Words(7)
    told = [0]

    def name(_):
        if told[0] < tellings and mind.moments % 30 == 0 and mind.heard is None:
            mind.hear(said.take(KIND["ball"]))
            told[0] += 1

    live(mind, room, tellings * 30 + 30, hold=True, each=name)
    word = adapted(said.mean(KIND["ball"])).reshape(-1)
    word /= np.linalg.norm(word)
    eyes = look_rows(room.things[ball].look)
    asked = np.asarray(brain.say({"eyes": eyes}), dtype=float).reshape(-1)
    knows = float(asked @ word / max(np.linalg.norm(asked), 1e-12)) if asked.any() else 0.0
    return {"told": told[0], "records_say_the_word": round(knows, 3),
            "from": list(getattr(brain.bound, "said_from", []))}


def pickup(path, sessions=40, free=1500):
    brain, mind = fresh(path, 0)
    counts = {"often": 60, "at times": 15, "seldom": 3}
    taken = dict.fromkeys(counts, 0)
    for k in range(sessions):
        mind = Mind(brain, scene(900 + k), seed=900 + k)
        said = Words(900 + k)
        order = np.random.default_rng(900 + k).permutation(
            np.repeat(np.arange(len(counts)), list(counts.values())))
        for word in order:
            mind.hear(said.take(int(word)))
        for word, name in enumerate(counts):
            taken[name] += mind.repertoire.of(adapted(said.mean(word))) is not None
    brain, mind = fresh(path, 0)            # one life with a word it took up
    room = scene(950)
    room.furnish(2)
    mind.move(room)
    said = Words(950)
    hearings = 0
    while mind.repertoire.of(adapted(said.mean(0))) is None and hearings < 500:
        mind.hear(said.take(0))
        hearings += 1
    keeper = quiet_keeper(room, mind, 950)
    kinds: dict = {}

    def each(sensed):
        keeper.moment(sensed)
        if mind.said is not None:
            kinds[mind.said] = kinds.get(mind.said, 0) + 1

    live(mind, room, free, each=each)
    return {"said_in_session": counts, "taken_up_of_sessions": taken, "sessions": sessions,
            "hearings_until_taken_up": hearings, "utterances": kinds, "moments": free}


def clicker(path, trick: str, treats: bool, moments=3000, window=500):
    brain, mind = fresh(path, 0)
    room = scene(600)
    room.furnish(2)
    room.add("box")
    mind.move(room)
    keeper = quiet_keeper(room, mind, 600)
    watcher = Trainer(room, mind, Words(600), {}, seed=600)
    done = np.zeros(moments // window, dtype=int)
    t = [0]

    def each(sensed):
        keeper.moment(sensed)
        if trick in watcher.did(sensed):
            done[min(t[0] // window, len(done) - 1)] += 1
            if treats:
                room.message("treat")
        t[0] += 1

    live(mind, room, moments, each=each)
    return {"by_window": done.tolist(), "window": window}


def command(path, trick: str, treats: bool, moments=6000):
    brain, mind = fresh(path, 0)
    room = scene(800)
    room.furnish(2)
    mind.move(room)
    keeper = quiet_keeper(room, mind, 800)
    said = Words(800)
    paid, never = len(KINDS), len(KINDS) + 1        # two words of no kind
    trainer = Trainer(room, mind, said, {paid: trick, never: None}, seed=800, treats=treats)

    def each(sensed):
        keeper.moment(sensed)
        trainer.moment(sensed)

    live(mind, room, moments, each=each)
    return trainer.rates(trick)


def day(path, moments=3000):
    brain, mind = fresh(path, 0)
    room = scene(700)
    room.furnish(3)
    mind.move(room)
    keeper = Keeper(room, mind, 700)
    mother = Mother(700)
    said: dict = {}
    tally = {"pay": {}, "agree": np.zeros(6), "hungry": 0, "lying": 0, "touch": 0,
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
        if mind.said is not None:
            said[mind.said] = said.get(mind.said, 0) + 1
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
            "toy_contact_share": round(tally["touch"] / n, 3), "said": said,
            "words": int(len(mind.repertoire.words())),
            "metres": round(tally["path"], 1),
            "as_the_mother": [round(float(v), 3) for v in tally["agree"] / n]}


TESTS = {
    "eats": lambda p, n: eats(p, n),
    "fed": lambda p, n: eats(p, n, hunger=0.05, moments=200),
    "remembered": lambda p, n: {"with_map": remembered(p, n, False),
                                "map_emptied": remembered(p, n, True)},
    "begs": lambda p, n: {"hungry": begs(p, n), "fed": begs(p, n, hunger=0.05)},
    "sleeps": lambda p, n: sleeps(p, n),
    "new_toy": lambda p, n: {"ball": new_toy(p, n, True), "no_ball": new_toy(p, n, False)},
    "hand": lambda p, n: {"hand": hand(p, n, True), "no_hand": hand(p, n, False)},
    "names": lambda p, n: names(p),
    "pickup": lambda p, n: pickup(p),
    "clicker": lambda p, n: {f"{trick}{'' if treats else '_no_treats'}": clicker(p, trick, treats)
                             for trick in ("hop", "speak", "lie") for treats in (True, False)},
    "command": lambda p, n: {"speak": command(p, "speak", True),
                             "speak_no_treats": command(p, "speak", False),
                             "lie": command(p, "lie", True), "hop": command(p, "hop", True)},
    "day": lambda p, n: day(p),
}

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("brain")
    p.add_argument("--out", default="")
    p.add_argument("--trials", type=int, default=6)
    p.add_argument("--only", default="")
    p.add_argument("--genes", default="{}", help="the mind's genes, as JSON")
    p.add_argument("--retune", default="{}", help="settings of the brain changed after loading, as JSON")
    p.add_argument("--mode", default="alone", choices=["alone", "free"],
                   help="free: the brain acts as it would and learns nothing")
    a = p.parse_args()
    MODE[0] = a.mode
    GENES.update(json.loads(a.genes))
    RETUNE.update(json.loads(a.retune))
    chosen = [n for n in a.only.split(",") if n] or list(TESTS)
    results = {}
    for name in chosen:
        started = time.perf_counter()
        results[name] = TESTS[name](a.brain, a.trials)
        results[name + "_seconds"] = round(time.perf_counter() - started, 1)
        print(name, json.dumps(results[name]), flush=True)
        if a.out:
            with open(a.out, "w") as f:
                json.dump(results, f, indent=1)
