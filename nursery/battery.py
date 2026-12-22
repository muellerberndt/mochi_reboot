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
  voiced      the word of a ball is said 60 times while its eyes rest on the ball, the word of
              a block while they rest on the block, and both are set as words of its
              repertoire. Then it lives on, and at every moment the mind is asked what an
              utterance would be: how often it is the ball's word with the eyes on the ball, on
              the block, and on neither.
  pickup      three words said 60, 15 and 3 times in one session: how often each becomes a word
              of its repertoire, and what its utterances are afterwards.
  clicker     a treat after every hop (and in two more lives after every call, and every time
              it lies down): does it do so more often? The controls get no treat.
  command     a word it never heard, and a treat when it calls (or lies down, or hops) within
              2.5 s of the word: does the trick follow the word more often than a second word
              that is never paid, and than no word? The control gets no treat.
  tape        a word that holds a tape (a hop in its second stretch; in three more lives a
              call, lying down, a turn to the left): does the act follow the word? The controls
              are a word it never heard, and the same word at a trust of 0.1.
  fetched     a ball and a block lie apart and the word of one of them is said (the block's
              and the ball's in turn): does it reach that one first? The controls are a word
              it never heard and no word, counted on the same one.
  called      it saw the hand 1.5 m away, was turned from it, and a ball lies before it. A
              word it never heard is said: does it come to the hand, at a trust of 0.9 and at
              a trust of 0.1? The control says no word.
  shy         lonely, and the hand comes toward it at 0.3 m a second: does the hand get to
              touch it within 45 moments, at a trust of 0.1 and at a trust of 0.9? A body
              that stays is reached in that time; a hand that follows for longer corners a
              shy one against a wall, which is no part of this count.
  stopped     food in view 1.8 m ahead, and a word said on its way to it: a word that holds
              a stop bound deep (hold 0.9), bound by one shout (the hold of one binding),
              a word it never heard, and no word. Hungry, fed, and fed with little
              trust. The metres moved in the 2.4 s after the word and the share of
              those moments its drive stayed.
  tamed       it begins at a trust of 0.1 and lonely, and the hand rests 1 m before it: the
              trust it reaches, and the moment it first comes to the hand. The control holds
              its trust at 0.1.
  moods       held at a mood of 0.9 and at a mood of 0.15 in the same room: hops, calls and
              metres walked.
  day         a stretch of ordinary life: meals, sleep, play, pay.
  ways        how this brain lives when nobody visits: the same four rooms for every brain (a
              bowl kept full, a bed, six toys), each lived twice with other chance and with
              no learning. Each life gives its way as a list of numbers: the share of moments
              at each kind of toy, in each of twelve parts of the floor and lying, the share
              of each answer, the metres walked, and how often it ate, hopped, took a thing,
              let it go, rang, pressed and spoke. `ways.py` reads the files of several brains
              and tells how far their ways lie apart.

`--mother` lets the mother's answers move the body in every scene: her own counts, which a
brain taught from her rows can reach and no more.
"""
from __future__ import annotations

import argparse
import json
import time

import numpy as np
from cadence import Brain

from contract import ANSWER, FLOOR, KIND, KINDS, SLOT, SLOTS, SPEC, adapted, keyed, look_rows
from flat import Flat
from keeper import RESTING, Keeper, Trainer, Words
from mind import Mind
from mother import Mother
from recall import BIN, BINS, STARTS

STAY = np.array([1, 1, 0, 1, 0, 0])
MODE = ["alone"]    # how the brain lives a test: "alone" learns from its pay, "free" learns nothing
GENES: dict = {}    # the mind's genes of a run
RETUNE: dict = {}   # settings of the brain changed after loading
MOTHER: list = []   # with a mother in it, her answers move the body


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
        if MOTHER:
            mind.decide("led", MOTHER[0].shown(mind, sensed))
        else:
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
    return Keeper(room, mind, seed, toy_every=never, bowl_every=never, hand_every=never,
                  ask_every=(never, never + 1), tricks=0, names=0)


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


def voiced(path, tellings=60, moments=800):
    brain, mind = fresh(path, 0)
    room = scene(520)
    rng = np.random.default_rng(16)
    said = Words(8)
    told = {"ball": 0, "block": 0}

    def tell(kind):
        last = [-10]

        def each(_):
            thing = mind.attended[0]
            if (thing is not None and thing["kind"] == KIND[kind] and mind.heard is None
                    and mind.moments - last[0] >= 8 and told[kind] < tellings):
                mind.hear(said.take(KIND[kind]))
                told[kind] += 1
                last[0] = mind.moments
        return each

    place = face(room, rng, 0.8)
    room.add("ball", place, hue=1.0)
    mind.move(room)
    live(mind, room, 24 * tellings, hold=True, each=tell("ball"),
         until=lambda _: told["ball"] >= tellings)
    room.heading = float(room.heading + np.pi)          # the ball behind it, a block before it
    room.add("block", np.clip(ahead_of(room, 0.8), 0.3, np.array(FLOOR) - 0.3), hue=4.0)
    live(mind, room, 24 * tellings, hold=True, each=tell("block"),
         until=lambda _: told["block"] >= tellings)
    keys = {kind: keyed(adapted(said.mean(KIND[kind]))) for kind in told}
    for kind in told:            # both held as words, as a life that heard them this often leaves them
        k = mind.repertoire._like(adapted(said.mean(KIND[kind])))
        if k is not None:
            mind.repertoire.word[k] = True
    taken = {kind: mind.repertoire.of(adapted(said.mean(KIND[kind]))) is not None for kind in told}
    counts = {where: {} for where in ("eyes_on_ball", "eyes_on_block", "eyes_elsewhere")}

    def probe(_):
        thing = mind.attended[0]
        kind = None if thing is None else int(thing["kind"])
        where = ("eyes_on_ball" if kind == KIND["ball"] else
                 "eyes_on_block" if kind == KIND["block"] else "eyes_elsewhere")
        code, what = mind._utter(mind.now[0])
        if what == "word":
            key = keyed(code)
            what = next((f"word_of_{k}" for k, w in keys.items() if float(key @ w) >= 0.75),
                        "another_word")
        counts[where][str(what)] = counts[where].get(str(what), 0) + 1

    live(mind, room, moments, each=probe)
    return {"told": told, "taken_up": taken, **counts}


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


TAPED = {"hop": (SLOT["hop"], 1), "speak": (SLOT["voice"], 1), "lie": (SLOT["lie"], 1),
         "left": (SLOT["turn"], 2)}


def taped(act: str, first: int = 1, last: int = 2) -> np.ndarray:
    """A tape of a resting body with `act` in its stretches `first` to `last`."""
    answers = np.tile(RESTING, (4, 1))
    slot, answer = TAPED[act]
    answers[first:last + 1, slot] = answer
    tape = np.zeros((BINS, sum(SLOTS)))
    for b in range(len(answers)):
        tape[b, STARTS + answers[b]] = 1.0
    return tape


def lay_word(mind: Mind, said: Words, word: int) -> int:
    """The trace of a word laid into the memory as heard once."""
    mind.repertoire.hear(adapted(said.mean(word)).reshape(-1))
    return int(mind.repertoire.last)


def tape(path, act: str, trust: float = 0.9, askings: int = 8):
    brain, mind = fresh(path, 0)
    room = scene(1000)
    room.furnish(2)
    mind.move(room)
    mind.gene["heart"] = False          # the trust is held
    mind.trust, mind.mood = trust, 0.5
    keeper = quiet_keeper(room, mind, 1000)
    said = Words(1000)
    known, never = len(KINDS), len(KINDS) + 1
    mind.recall.teach(lay_word(mind, said, known), taped(act), 0.9, 20)
    trainer = Trainer(room, mind, said, {}, seed=1000)
    rng = np.random.default_rng(1000)
    done = {"known": [], "never": [], "none": []}
    state = {"what": None, "left": 0, "did": False, "wait": 40, "turned": 0}

    def each(sensed):
        keeper.moment(sensed)
        acts = trainer.did(sensed)
        state["turned"] = state["turned"] + 1 if int(mind.view["answers"][SLOT["turn"]]) == 2 else 0
        did = act in acts if act != "left" else state["turned"] >= 6
        if state["what"] is not None:
            state["did"] |= did
            state["left"] -= 1
            if state["left"] <= 0:
                done[state["what"]].append(state["did"])
                state["what"] = None
                state["wait"] = int(rng.integers(50, 90))
            return
        state["wait"] -= 1
        if state["wait"] <= 0 and sensed.body[5] < 0.5 and mind.heard is None:
            state["what"] = ("known", "never", "none")[len(sum(done.values(), [])) % 3]
            state["left"], state["did"], state["turned"] = BIN * BINS, False, 0
            if state["what"] != "none":
                mind.hear(said.take(known if state["what"] == "known" else never))
                mind.recall.wanted = None       # the hand is not in the room: nothing to come to

    live(mind, room, askings * 3 * 95, each=each)
    return {k: [int(sum(v)), len(v)] for k, v in done.items()}


def fetched(path, how: str, trials: int):
    brain, mind = fresh(path, 0)
    said = Words(1100)
    first = {"the one": 0, "the other": 0, "neither": 0}
    for k in range(trials):
        room = scene(1100 + k)
        room.at = np.array([FLOOR[0] / 2.0, 0.5])
        room.heading = float(np.pi / 2.0)
        side = 1.0 if (k // 2) % 2 else -1.0
        block = room.add("block", room.at + np.array([side * 0.9, 1.3]), hue=2.0)
        ball = room.add("ball", room.at + np.array([-side * 0.9, 1.3]), hue=0.2)
        one, other, kind = (block, ball, "block") if k % 2 == 0 else (ball, block, "ball")
        mind.move(room)
        mind.gene["heart"] = False
        mind.trust, mind.mood = 0.9, 0.5
        live(mind, room, 15, hold=True)             # it sees both
        if how == "named":
            mind.recall.call(lay_word(mind, said, KIND[kind]), KIND[kind])
            mind.hear(said.take(KIND[kind]))
        elif how == "never":
            mind.hear(said.take(len(KINDS) + 3))
            mind.recall.wanted = None               # the hand is not in the room
        near = lambda i: i not in room.things or room.things[i].held or float(
            np.linalg.norm(room.at - room.things[i].at)) < 0.32
        when, _ = live(mind, room, 90, until=lambda s: near(one) or near(other))
        first["neither" if when is None else "the one" if near(one) else "the other"] += 1
    return first


def called(path, trust: float, word: bool, trials: int, moments: int = 90):
    brain, mind = fresh(path, 0)
    said = Words(1200)
    came, nearest = 0, []
    for k in range(trials):
        room = scene(1200 + k)
        rng = np.random.default_rng(1200 + k)
        room.at = np.array([FLOOR[0] / 2.0, FLOOR[1] / 2.0])
        room.heading = float(rng.uniform(-np.pi, np.pi))
        place = ahead_of(room, 1.5, off=float(rng.uniform(-0.4, 0.4)))
        mind.move(room)
        mind.gene["heart"] = False
        mind.trust, mind.mood = trust, 0.5
        room.message("hand", pos=place)
        live(mind, room, 8, hold=True)              # it sees the hand
        room.heading = float(room.heading + np.pi)  # is turned from it
        room.add("ball", ahead_of(room, 1.0), hue=0.2)
        live(mind, room, 6, hold=True)              # and sees a ball before it
        room.need[3] = 0.1                          # no loneliness draws it to the hand
        if word:
            mind.hear(said.take(len(KINDS) + 4))
        least = [9.0]

        def each(_):
            least[0] = min(least[0], float(np.linalg.norm(room.at - place)))

        when, _ = live(mind, room, moments, each=each,
                       until=lambda s: float(np.linalg.norm(room.at - place)) < 0.35)
        came += when is not None
        nearest.append(round(least[0], 2))
    return {"came": came, "trials": trials, "nearest": nearest}


def shy(path, trust: float, trials: int, moments: int = 45):
    brain, mind = fresh(path, 0)
    touched, least = 0, []
    for k in range(trials):
        room = scene(1300 + k)
        room.at = np.array([FLOOR[0] / 2.0, FLOOR[1] / 2.0])
        rng = np.random.default_rng(1300 + k)
        room.heading = float(rng.uniform(-np.pi, np.pi))
        hand = ahead_of(room, 1.4)
        mind.move(room)
        mind.gene["heart"] = False
        mind.trust, mind.mood = trust, 0.5
        nearest = [9.0]

        def each(_):
            to = room.at - hand
            far = float(np.linalg.norm(to))
            hand[:] = np.clip(hand + min(0.03, far) * to / max(far, 1e-9), 0.1,
                              np.array(FLOOR) - 0.1)
            room.message("hand", pos=hand)
            nearest[0] = min(nearest[0], float(np.linalg.norm(room.at - hand)))
            room.need[3] = 0.7

        room.message("hand", pos=hand)
        live(mind, room, moments, each=each)
        touched += nearest[0] < 0.35
        least.append(round(nearest[0], 2))
    return {"touched": touched, "trials": trials, "nearest": least}


def stopped(path, trials: int, moments: int = BIN * BINS):
    rest = np.zeros((BINS, sum(SLOTS)))
    rest[:, STARTS + RESTING] = 1.0
    cases = {"hungry": (0.8, 0.9), "fed": (0.3, 0.9), "fed_wary": (0.3, 0.1)}
    words = {"deep": 0.9, "once": SPEC["mind"]["recall"]["gain"], "never": None, "none": None}
    out = {}
    for case, (hunger, trust) in cases.items():
        out[case] = {}
        for how, hold in words.items():
            brain, mind = fresh(path, 0)
            said = Words(1500)
            stop, never = len(KINDS), len(KINDS) + 1
            rng = np.random.default_rng(1500)
            metres, stayed, trace = [], 0, None
            for k in range(trials):
                room = scene(1500 + k, hunger=hunger)
                place = face(room, rng, 1.8)
                room.add("bowl", place)
                room.add("food", place)
                mind.move(room)
                mind.gene["heart"] = False
                mind.trust, mind.mood = trust, 0.5
                if hold is not None and trace is None:
                    trace = lay_word(mind, said, stop)
                live(mind, room, 6)             # on its way to the food
                if how != "none":
                    if hold is not None:        # the hold is the same at every asking
                        mind.recall.teach(trace, rest, hold, 20)
                    mind.hear(said.take(stop if hold is not None else never))
                    mind.recall.wanted = None   # the hand is not in the room: nothing to come to
                at, way, stay = room.at.copy(), [0.0], [0]

                def each(_):
                    way[0] += float(np.linalg.norm(room.at - at))
                    at[:] = room.at
                    stay[0] += int(mind.view["answers"][SLOT["drive"]]) == ANSWER["drive"]["stay"]

                live(mind, room, moments, each=each)
                metres.append(round(way[0], 2))
                stayed += stay[0]
            out[case][how] = {"metres": metres, "stay": round(stayed / (trials * moments), 2)}
    return out


def tamed(path, held: bool, moments: int = 600):
    brain, mind = fresh(path, 0)
    room = scene(1400)
    room.at = np.array([1.2, FLOOR[1] / 2.0])
    room.heading = 0.0
    hand = room.at + np.array([1.0, 0.0])
    mind.move(room)
    mind.gene["heart"] = not held
    mind.trust = 0.1
    room.message("hand", pos=hand)
    trace, first = [], [None]
    t = [0]

    def each(_):
        t[0] += 1
        room.need[:] = [0.2, 0.2, 0.2, 0.7, 0.0]       # lonely, and nothing else presses
        if first[0] is None and float(np.linalg.norm(room.at - hand)) < 0.35:
            first[0] = t[0]
        if t[0] % 100 == 0:
            trace.append(round(float(mind.trust), 2))

    live(mind, room, moments, each=each)
    return {"trust_every_100": trace, "first_at_the_hand": first[0]}


def moods(path, mood: float, moments: int = 400):
    brain, mind = fresh(path, 0)
    room = scene(1500)
    room.add("bowl")
    room.add("bed")
    mind.move(room)
    mind.gene["heart"] = False
    mind.mood, mind.trust = mood, 0.5
    tally = {"calls": 0, "path": 0.0, "last": room.at.copy()}

    def each(_):
        tally["calls"] += int(mind.said is not None)
        tally["path"] += float(np.linalg.norm(room.at - tally["last"]))
        tally["last"] = room.at.copy()
        room.need[:] = [0.2, 0.2, 0.2, 0.2, 0.0]        # the needs are held too

    _, events = live(mind, room, moments, each=each)
    return {"hops": sum(e["e"] == "hopped" for e in events), "calls": tally["calls"],
            "metres": round(tally["path"], 1)}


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


WAY_TOYS = ("ball", "block", "box", "bell", "mouse", "lamp")
WAY_DEEDS = ("ate", "hopped", "took", "dropped", "rang", "pressed")
WAY_PARTS = (4, 3)      # the floor in twelve parts


def way_names() -> list:
    names = [f"at the {kind}" for kind in WAY_TOYS]
    names += [f"in part {i + 1} of row {j + 1}" for j in range(WAY_PARTS[1]) for i in range(WAY_PARTS[0])]
    names += ["lying", "metres in a thousand moments"]
    names += [f"{slot}: {answer}" for slot in SLOT for answer in ANSWER[slot]]
    names += [f"{deed} in a thousand moments" for deed in WAY_DEEDS + ("spoke",)]
    return names


def ways(path, rooms=4, moments=2500, draws=2):
    """The ways of a brain: `rooms` rooms that are the same for every brain, each lived `draws`
    times with other chance in the brain's choices, and with no learning. Two brains differ
    in their ways where the numbers of one room lie further apart between them than between
    two draws of one brain."""
    mode, MODE[0] = MODE[0], "free"
    lives = []
    try:
        for k in range(rooms):
            for draw in range(draws):
                brain, mind = fresh(path, k)
                brain.rng = np.random.default_rng((draw, 71))
                brain.basal_ganglia.rng = np.random.default_rng((draw, 72))
                room = scene(900 + k)
                room.furnish(0)
                for kind in WAY_TOYS:
                    room.add(kind, hue=room.rng.uniform(0.0, 2.0 * np.pi) if kind in ("ball", "block") else None)
                mind.move(room)
                keeper = quiet_keeper(room, mind, 900 + k)
                at, parts = np.zeros(len(WAY_TOYS)), np.zeros(WAY_PARTS)
                answers = [np.zeros(width) for width in SLOTS]
                tally = {"lying": 0, "spoke": 0, "path": 0.0, "last": room.at.copy(), "n": 0}

                def each(sensed):
                    keeper.moment(sensed)
                    for i, kind in enumerate(WAY_TOYS):
                        at[i] += any(t.touching or t.held for t in room.of_kind(kind))
                    cell = np.minimum((room.at / np.asarray(FLOOR) * WAY_PARTS).astype(int),
                                      np.asarray(WAY_PARTS) - 1)
                    parts[cell[0], cell[1]] += 1
                    for slot, answer in enumerate(mind.view["answers"]):
                        answers[slot][int(answer)] += 1
                    tally["lying"] += int(sensed.body[5] > 0.5)
                    tally["spoke"] += int(mind.said is not None)
                    tally["path"] += float(np.linalg.norm(room.at - tally["last"]))
                    tally["last"] = room.at.copy()
                    tally["n"] += 1

                _, events = live(mind, room, moments, each=each)
                n = max(1, tally["n"])
                done = {deed: 0 for deed in WAY_DEEDS}
                for event in events:
                    if event["e"] in done:
                        done[event["e"]] += 1
                way = list(at / n) + list(parts.T.ravel() / n)
                way += [tally["lying"] / n, 1000.0 * tally["path"] / n]
                way += [float(v) for slot in answers for v in slot / n]
                way += [1000.0 * done[deed] / n for deed in WAY_DEEDS] + [1000.0 * tally["spoke"] / n]
                lives.append({"room": k, "draw": draw, "way": [round(float(v), 5) for v in way]})
    finally:
        MODE[0] = mode
    return {"names": way_names(), "moments": moments, "lives": lives}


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
    "voiced": lambda p, n: voiced(p),
    "pickup": lambda p, n: pickup(p),
    "clicker": lambda p, n: {f"{trick}{'' if treats else '_no_treats'}": clicker(p, trick, treats)
                             for trick in ("hop", "speak", "lie") for treats in (True, False)},
    "command": lambda p, n: {"speak": command(p, "speak", True),
                             "speak_no_treats": command(p, "speak", False),
                             "lie": command(p, "lie", True), "hop": command(p, "hop", True)},
    "tape": lambda p, n: {**{act: tape(p, act) for act in TAPED},
                          "hop_at_trust_0.1": tape(p, "hop", trust=0.1)},
    "fetched": lambda p, n: {how: fetched(p, how, n) for how in ("named", "never", "none")},
    "called": lambda p, n: {"trust_0.9": called(p, 0.9, True, n),
                            "trust_0.1": called(p, 0.1, True, n),
                            "no_word": called(p, 0.9, False, n)},
    "shy": lambda p, n: {"trust_0.1": shy(p, 0.1, n), "trust_0.9": shy(p, 0.9, n)},
    "stopped": lambda p, n: stopped(p, n),
    "tamed": lambda p, n: {"lived": tamed(p, False), "trust_held": tamed(p, True)},
    "moods": lambda p, n: {"mood_0.9": moods(p, 0.9), "mood_0.15": moods(p, 0.15)},
    "day": lambda p, n: day(p),
    "ways": lambda p, n: ways(p),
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
    p.add_argument("--mother", action="store_true", help="the mother's answers move the body")
    a = p.parse_args()
    MODE[0] = a.mode
    if a.mother:
        MOTHER.append(Mother(0))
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
