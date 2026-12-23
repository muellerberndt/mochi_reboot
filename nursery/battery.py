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
  paws        a room with a ball, a bell, a mouse, a radio and a lamp (and a bowl, a bed and a
              keeper who fills the bowl): how often a hop paws a thing, of each kind, and what
              the paws did (switched, rang, ran, kicked); the metres the ball rolled.
  aim         a ball and the bowl: a treat each time a ball it pawed passes within 0.25 m of
              the bowl's middle while it rolls (the player's trick of the page: "kick the ball
              to the bowl"). A ball that came to rest after a kick is put back within 1 m of
              the bowl. By thousand moments: kicks, and kicks that reached the bowl. The
              control gets no treat.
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

from contract import ANSWER, FLOOR, KIND, KINDS, SLOT, SLOTS, SPEC, adapted, born, keyed, look_rows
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


def animal(path, seed: int, moments: int = 9000):
    """A day of an animal alone in its room: a bowl a keeper fills, a bed, three toys, and a new
    toy now and then; no hand, no asks, no words. Each moment counts as one of: asleep (lying),
    eating (at the bowl with food in it while hungry at 0.3 or more), playing (a toy touched or
    held, or a toy rung, pressed or taken), walking (more than 5 mm a moment) or still. Then how
    the needs led it: the share of tired moments (0.7 or more) it lay, on the bed or anywhere,
    and how soon it lay down once tired; the share of rested moments (under 0.3) it lay; its
    lying bouts; the moments from hungry (0.5) to the next meal; the moments from a new toy's
    arrival to its first touch; and how often each slot gave what the mother would."""
    brain, mind = fresh(path, seed)
    room = scene(seed)
    room.furnish(3)
    mind.move(room)
    never = 10 ** 9
    keeper = Keeper(room, mind, seed, toy_every=1200, hand_every=never,
                    ask_every=(never, never + 1), tricks=0, names=0)
    mother = Mother(seed)
    shares = dict.fromkeys(("asleep", "eating", "playing", "walking", "still"), 0)
    tired = {"moments": 0, "lying": 0, "on_bed": 0, "to_lie": [], "since": None}
    rested = {"moments": 0, "lying": 0}
    hungry = {"to_meal": [], "since": None}
    toys = {"arrived": {}, "to_touch": []}
    bouts, bout = [], 0
    agree, n = np.zeros(6), 0
    last = room.at.copy()
    metres = [0.0]
    known = set(room.things)

    def each(sensed):
        nonlocal bout, n, last
        keeper.moment(sensed)
        agree[:] += np.asarray(mind.view["answers"]) == mother.shown(mind, sensed)
        hunger, tiredness = float(sensed.raw_needs[0]), float(sensed.raw_needs[1])
        lying = bool(sensed.body[5] > 0.5)
        beds = room.of_kind("bed")
        on_bed = lying and any(np.linalg.norm(b.at - room.at) < b.radius for b in beds)
        bowls = room.of_kind("bowl")
        food = room.of_kind("food")
        at_bowl = any(np.linalg.norm(b.at - room.at) < 0.35 for b in bowls) and bool(food)
        toy_kinds = [t for t in room.things.values() if t.kind not in ("bowl", "bed", "food")]
        touched = [t.id for t in toy_kinds if t.touching or t.held]
        played = touched or any(e["e"] in ("rang", "pressed", "took") for e in sensed.events)
        step = float(np.linalg.norm(room.at - last))
        last = room.at.copy()
        metres[0] += step
        if lying:
            shares["asleep"] += 1
        elif at_bowl and hunger >= 0.3:
            shares["eating"] += 1
        elif played:
            shares["playing"] += 1
        elif step > 0.005:
            shares["walking"] += 1
        else:
            shares["still"] += 1
        if tiredness >= 0.7:
            tired["moments"] += 1
            tired["lying"] += int(lying)
            tired["on_bed"] += int(on_bed)
            if tired["since"] is None:
                tired["since"] = n
        if tired["since"] is not None and lying:
            tired["to_lie"].append(n - tired["since"])
            tired["since"] = None
        if tiredness < 0.3:
            rested["moments"] += 1
            rested["lying"] += int(lying)
        if lying:
            bout += 1
        elif bout:
            bouts.append(bout)
            bout = 0
        if hunger >= 0.5 and hungry["since"] is None:
            hungry["since"] = n
        if hungry["since"] is not None and any(e["e"] == "ate" for e in sensed.events):
            hungry["to_meal"].append(n - hungry["since"])
            hungry["since"] = None
        for thing in room.things:
            if thing not in known:
                known.add(thing)
                if room.things[thing].kind not in ("food", "bowl", "bed"):
                    toys["arrived"][thing] = n
        for thing in touched:
            if thing in toys["arrived"]:
                toys["to_touch"].append(n - toys["arrived"].pop(thing))
        n += 1

    _, events = live(mind, room, moments, each=each)
    if bout:
        bouts.append(bout)
    n = max(1, n)
    counts: dict = {}
    for event in events:
        counts[event["e"]] = counts.get(event["e"], 0) + 1
    share = lambda a, b: round(a / b, 3) if b else None
    return {"moments": n, "events": counts,
            "shares": {k: round(v / n, 3) for k, v in shares.items()},
            "tired": {"moments": tired["moments"], "lying": share(tired["lying"], tired["moments"]),
                      "on_bed": share(tired["on_bed"], tired["moments"]),
                      "to_lie": tired["to_lie"], "never_lay": tired["since"] is not None},
            "rested": {"moments": rested["moments"],
                       "lying": share(rested["lying"], rested["moments"])},
            "bouts": {"count": len(bouts), "mean": round(float(np.mean(bouts)), 1) if bouts else 0,
                      "longest": max(bouts, default=0), "over_50": sum(b > 50 for b in bouts)},
            "hungry": {"to_meal": hungry["to_meal"], "unfed_at_end": hungry["since"] is not None},
            "new_toys": {"to_touch": toys["to_touch"], "untouched": len(toys["arrived"])},
            "metres": round(metres[0], 1),
            "as_the_mother": [round(float(v), 3) for v in agree / n]}


QUIRK_ACTS = {"hop": (SLOT["hop"], 1), "speak": (SLOT["voice"], 1), "lie": (SLOT["lie"], 1)}


def _act_tape(act: str) -> np.ndarray:
    tape = np.zeros((BINS, sum(SLOTS)))
    rest = RESTING.copy()
    slot, answer = QUIRK_ACTS[act]
    rest[slot] = answer
    tape[0, STARTS + rest] = 1.0
    return tape


def quirk(path, how: str, trials: int, act: str = "speak", moments: int = 1500):
    """A ball lies in the room and the body begins near it. `taught`: the ball holds the quirk
    of an act (a call; with `act` a hop or lying down) as an earlier life would have left it.
    `treated`: nothing is held, and a treat follows each time it does the act with the eyes
    on the ball within reach of the quirk, 2 moments after it, at most one in 15 moments,
    for the first 900 moments. `none`: nothing is held and no treat comes. Counted: how often
    the eyes came to rest on the ball within that reach 150 moments or more after the last
    count, and how often the act followed within the 6 moments after; how often it did the
    act in all; and what the memory holds at the end."""
    out = {"rested": 0, "followed": 0, "acts": 0, "treats": 0, "showed": 0, "holds": []}
    slot, answer = QUIRK_ACTS[act]
    reach, again = float(SPEC["mind"]["quirk"]["range"]), int(SPEC["mind"]["quirk"]["again"])
    for k in range(trials):
        brain, mind = fresh(path, 40 + k)
        room = scene(1100 + k)
        room.furnish(0)
        ball = room.add("ball", hue=1.0)
        room.at = room.things[ball].at + np.array([0.5, 0.0])
        room.at = np.clip(room.at, 0.3, np.asarray(FLOOR) - 0.3)
        mind.move(room)
        mind.trust = 0.8
        keeper = quiet_keeper(room, mind, 1100 + k)
        if how == "taught" and mind.quirk is not None:
            mind.quirk.teach(KIND["ball"], _act_tape(act), 0.9, 12)
        state = {"since": again, "open": -1, "due": -1, "last": -100, "t": 0, "lay": False}

        def each(sensed):
            keeper.moment(sensed)
            t = state["t"]
            state["t"] += 1
            state["since"] += 1
            kind, far = mind._rested()
            at_ball = kind == KIND["ball"] and far <= reach
            if at_ball and state["since"] >= again and state["open"] < 0:
                out["rested"] += 1
                state["since"], state["open"], state["hop"] = 0, t, False
            hop = int(mind.view["answers"][slot]) == answer and (
                act != "speak" or mind.said is not None) and (act != "lie" or not state["lay"])
            state["lay"] = int(mind.view["answers"][SLOT["lie"]]) == 1
            out["acts"] += hop
            if state["open"] >= 0:
                state["hop"] = state["hop"] or hop
                if t - state["open"] >= 6:
                    out["followed"] += state["hop"]
                    state["open"] = -1
            if mind.quirk is not None and mind.quirk.on() and len(mind.quirk.window["answers"]) == 1:
                out["showed"] += 1
            if how == "treated" and t < 900:
                if hop and at_ball and t - state["last"] >= 15 and state["due"] < 0:
                    state["due"], state["last"] = t + 2, t
                if state["due"] == t:
                    room.message("treat")
                    out["treats"] += 1
                    state["due"] = -1

        live(mind, room, moments, each=each)
        out["holds"].append(None if mind.quirk is None else round(float(mind.quirk.hold[KIND["ball"]]), 3))
    return out


def fads(path, trials: int, moments: int = 4000):
    """Lives alone in a room with a bell, a wind-up mouse, a ball, a lamp and a block, and
    nobody treats: which quirks its own delight makes. For each life the kinds that hold a
    quirk at the end with the first stretch of their tape, how often its delight bound and
    how often a quirk showed."""
    names = ["drive", "turn", "hop", "mouth", "voice", "lie"]
    lives = []
    for k in range(trials):
        brain, mind = fresh(path, 60 + k)
        room = scene(1200 + k)
        room.need[2] = 0.6
        room.furnish(0)
        for kind in ("bell", "mouse", "ball", "lamp", "block"):
            room.add(kind, hue=1.0 if kind in ("ball", "block") else None)
        mind.move(room)
        keeper = quiet_keeper(room, mind, 1200 + k)
        seen = {"own": 0, "showed": 0, "faded": 0}

        def each(sensed):
            keeper.moment(sensed)
            event = mind.view["quirk"]["event"]
            if event in seen:
                seen[event] += 1
            if mind.view["quirk"]["kind"] is not None and len(mind.quirk.window["answers"]) == 1:
                seen["showed"] += 1

        live(mind, room, moments, each=each)
        held = {}
        for kind in range(len(KINDS)):
            if mind.quirk.hold[kind] > 0.0:
                first = mind.quirk.tape[kind, 0]
                acts = {names[s]: int(first[start:start + width].argmax())
                        for s, (start, width) in enumerate(zip(STARTS, SLOTS))
                        if int(first[start:start + width].argmax()) != RESTING[s]}
                held[KINDS[kind]] = {"hold": round(float(mind.quirk.hold[kind]), 2),
                                     "quirk": bool(mind.quirk.bound(kind)), "first": acts}
        lives.append({"held": held, **seen})
    return lives


def lever(path, trials: int, moments: int = 6000):
    """A room with a bed, a lever and nothing to eat: a bump of the body presses the lever
    and a piece of food drops beside it, at most one in 10 s. Nobody shows it. Counted by
    thousand moments: presses, meals, and the hunger at the end of each thousand; and what
    the memory of quirks holds for the lever at the end."""
    lives = []
    for k in range(trials):
        brain, mind = fresh(path, 80 + k)
        room = scene(1300 + k, hunger=0.5)
        room.add("bed")
        room.add("lever")
        room.at = room.free(0.12)
        mind.move(room)
        by = {"pressed": [0] * (moments // 1000), "ate": [0] * (moments // 1000), "hunger": []}
        state = {"t": 0}

        def each(sensed):
            t = state["t"]
            state["t"] += 1
            for event in sensed.events:
                if event["e"] in ("pressed", "ate") and t // 1000 < len(by["ate"]):
                    by[event["e"]][t // 1000] += 1
            if t % 1000 == 999:
                by["hunger"].append(round(float(sensed.raw_needs[0]), 2))

        live(mind, room, moments, each=each)
        held = None if mind.quirk is None else {
            "hold": round(float(mind.quirk.hold[KIND["lever"]]), 2),
            "quirk": bool(mind.quirk.bound(KIND["lever"])), "paid": int(mind.quirk.paid[KIND["lever"]])}
        lives.append({**by, "lever": held})
    return lives


def _pawed_now(room: Flat, sensed) -> int | None:
    """The thing a hop of this moment pawed, None for a hop that pawed nothing or no hop."""
    if not any(e["e"] == "hopped" for e in sensed.events):
        return None
    return room.pawed


def paws(path, trials: int, moments: int = 3000):
    """Lives of `moments` moments in a room with a ball, a bell, a mouse, a radio and a lamp:
    the hops, the paws by kind, the events of the paws and the metres the ball rolled."""
    lives = []
    for k in range(trials):
        brain, mind = fresh(path, 90 + k)
        room = scene(1400 + k, hunger=0.2, tiredness=0.2)
        bowl = room.add("bowl")
        room.add("food", room.things[bowl].at)
        room.add("bed")
        for kind in ("ball", "bell", "mouse", "radio", "lamp"):
            room.add(kind, hue=0.3 if kind == "ball" else None)
        room.at = room.free(0.12)
        mind.move(room)
        keeper = quiet_keeper(room, mind, 1400 + k)
        ball = room.of_kind("ball")[0]
        count = {"hops": 0, "pawed": {}, "events": {}, "ball_metres": 0.0}
        last = {"ball": ball.at.copy()}

        def each(sensed):
            keeper.moment(sensed)
            count["hops"] += sum(e["e"] == "hopped" for e in sensed.events)
            pawed = _pawed_now(room, sensed)
            if pawed is not None and pawed in room.things:
                kind = room.things[pawed].kind
                count["pawed"][kind] = count["pawed"].get(kind, 0) + 1
            for e in sensed.events:
                if e["e"] in ("switched", "pressed", "rang", "ran", "took"):
                    count["events"][e["e"]] = count["events"].get(e["e"], 0) + 1
            if not ball.held:
                count["ball_metres"] += float(np.linalg.norm(ball.at - last["ball"]))
            last["ball"] = ball.at.copy()

        live(mind, room, moments, each=each)
        count["ball_metres"] = round(count["ball_metres"], 1)
        lives.append(count)
    return lives


def aim(path, treats: bool, trials: int = 3, moments: int = 6000, near: float = 0.25):
    """A ball and the bowl, and a treat each time a ball it pawed passes within `near` of
    the bowl's middle while it rolls on from the paw. Counted by thousand moments."""
    lives = []
    for k in range(trials):
        brain, mind = fresh(path, 95 + k)
        room = scene(1500 + k, hunger=0.2, tiredness=0.2)
        bowl = room.things[room.add("bowl")]
        room.add("bed")
        rng = np.random.default_rng((1500 + k, 5))

        def near_bowl() -> np.ndarray:
            for _ in range(200):
                spot = bowl.at + rng.uniform(0.4, 1.0) * np.array(
                    [np.cos(a := rng.uniform(-np.pi, np.pi)), np.sin(a)])
                if 0.3 < spot[0] < FLOOR[0] - 0.3 and 0.3 < spot[1] < FLOOR[1] - 0.3:
                    return spot
            return room.free(0.07)

        ball = room.things[room.add("ball", near_bowl(), hue=0.3)]
        room.at = room.free(0.12)
        mind.move(room)
        keeper = quiet_keeper(room, mind, 1500 + k)
        windows = moments // 1000
        by = {"kicks": [0] * windows, "reached": [0] * windows, "treats": [0] * windows}
        state = {"t": 0, "rolling": False, "reached": False, "rest": 0}

        def each(sensed):
            t = state["t"]
            state["t"] += 1
            w = min(t // 1000, windows - 1)
            keeper.moment(sensed)
            if _pawed_now(room, sensed) == ball.id:
                by["kicks"][w] += 1
                state.update(rolling=True, reached=False, rest=0)
            if not state["rolling"]:
                return
            if (not state["reached"] and not ball.held
                    and np.linalg.norm(ball.at - bowl.at) < near):
                state["reached"] = True
                by["reached"][w] += 1
                if treats:
                    room.message("treat")
                    by["treats"][w] += 1
            moving = float(np.linalg.norm(ball.speed)) > 0.02 and not ball.held
            state["rest"] = 0 if moving else state["rest"] + 1
            if state["rest"] >= 20:     # at rest: the player puts it back near the bowl
                state["rolling"] = False
                if not ball.held:
                    room.message("move", id=ball.id, pos=near_bowl())

        live(mind, room, moments, each=each)
        lives.append(by)
    return lives


WAY_TOYS = ("ball", "block", "box", "bell", "mouse", "lamp")
WAY_DEEDS = ("ate", "hopped", "took", "dropped", "rang", "pressed")
WAY_PARTS = (4, 3)      # the floor in twelve parts


def fancy(path, trials: int, moments: int = 3000):
    """Lives of `moments` moments with a bed, a bowl a quiet keeper fills, and a ball, a
    block, a box, a bell, a mouse and a lamp, each Mochi with the traits of its seed. For
    each life: the kind it was born liking best of the six, the kind it likes best at the end,
    how often its liking made it want a toy and how often a thing of that kind was reached
    within the want, the share of moments it touched or held each kind, what it took, and
    how many of the toys lie within 0.6 m of the bed at the start and at the end."""
    lives = []
    for k in range(trials):
        seed = 60 + k
        brain = Brain.load(path)
        if RETUNE:
            brain.retune(**RETUNE)
        room = scene(1400 + k)
        room.furnish(0)
        for kind in WAY_TOYS:
            room.add(kind, hue=room.rng.uniform(0.0, 2.0 * np.pi) if kind in ("ball", "block") else None)
        mind = Mind(brain, room, seed=seed, traits=born(seed), **GENES)
        keeper = quiet_keeper(room, mind, 1400 + k)
        bed = room.of_kind("bed")[0]
        toys = {t.id: t.kind for kind in WAY_TOYS for t in room.of_kind(kind)}
        by_bed = lambda: int(sum(float(np.linalg.norm(room.things[i].at - bed.at)) < 0.6
                                 for i in toys if i in room.things))
        liked = lambda: max(WAY_TOYS, key=lambda kind: float(mind.taste[KIND[kind]]))
        first, start = liked(), by_bed()
        at, took, wants, state = np.zeros(len(WAY_TOYS)), {kind: 0 for kind in WAY_TOYS}, [], {"open": None}

        def each(sensed):
            keeper.moment(sensed)
            for i, kind in enumerate(WAY_TOYS):
                at[i] += any(t.touching or t.held for t in room.of_kind(kind))
            fancied = mind.view.get("fancied")
            if fancied is not None:
                wants.append([KINDS[fancied], False])
                state["open"] = len(wants) - 1
            if state["open"] is not None:
                wants[state["open"]][1] |= bool(mind.reached)
                if mind.recall.wanted is None:
                    state["open"] = None
            for event in sensed.events:
                if event["e"] == "took" and event["id"] in toys:
                    took[toys[event["id"]]] += 1

        live(mind, room, moments, each=each)
        lives.append({"born_liking": first, "likes": liked(),
                      "taste": {kind: round(float(mind.taste[KIND[kind]]), 2) for kind in WAY_TOYS},
                      "wanted": {kind: [sum(1 for w in wants if w[0] == kind),
                                        sum(1 for w in wants if w[0] == kind and w[1])]
                                 for kind in WAY_TOYS if any(w[0] == kind for w in wants)},
                      "at": {kind: round(float(v) / moments, 3) for kind, v in zip(WAY_TOYS, at)},
                      "took": {kind: n for kind, n in took.items() if n},
                      "by_bed": [start, by_bed()], "hunger": round(float(room.need[0]), 2)})
    return lives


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
    "animal": lambda p, n: {f"seed_{s}": animal(p, s) for s in (800, 801)},
    "quirk": lambda p, n: {f"{act}_{how}": quirk(p, how, n, act) for act in ("speak", "lie")
                           for how in ("taught", "treated", "none")},
    "fads": lambda p, n: fads(p, n),
    "lever": lambda p, n: lever(p, n),
    "paws": lambda p, n: paws(p, n),
    "aim": lambda p, n: {"treats": aim(p, True), "no_treats": aim(p, False)},
    "fancy": lambda p, n: fancy(p, n),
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
