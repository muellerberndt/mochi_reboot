"""One life in the nursery: furnished rooms, a keeper, and a mother who answers every moment.

    python nursery/life.py --out runs/a/life_0 --seed 0 --moments 4000 --lead 1.0
    python nursery/life.py --out runs/a/life_1 --seed 1 --moments 4000 --lead 0.3 --brain brain.npz
    python nursery/life.py --out runs/a/wean --seed 2 --moments 20000 --lead 0 --learn --brain brain.npz

The life is cut into stretches of `--stretch` moments. In a share `--lead` of them the mother's
answers move the body. In the others the young one acts: with `--learn` it learns from its pay
and its brain is saved at the end (`brain.npz`), without it it acts as it would and learns
nothing. No moment of a life is a lesson. What the brain was given at each moment is written
beside the mother's answers (`rows.npz`), and the classroom teaches from the rows of many lives.

Each life has a keeper of its own temper (kind, mixed or rough, `keeper.py`) and begins at a
trust drawn between 0.05 and 0.95, so the rows of a schooling hold a shy Mochi with a kind
keeper as well as a trusting one with a rough keeper. With `--start wide`, as a schooling runs
its lives, the life begins at a drawn mood and drawn needs too, and half of its thousands of
moments begin so again, at a drawn trust: the rows hold a starving, a worn out and a low Mochi
finding its way back, which a life that begins well fed seldom comes to, and a shy Mochi late
in a life, where a calm hand tames it within one visit. With `--traits born` the young one has
the traits of the life's seed (`contract.born`); a schooling runs with the standard Mochi.

The log (`log.jsonl`) holds one line every `--log-every` moments: the pay by part, the meals, the
needs, the mood and the trust, how often the brain's own answers were the mother's by the habit
she shows (`as_mother`), what the keeper did, the pace, and the brain's vitals (`vitals.py`: how
far its synapses moved since the life began, the critic's error, what its rests taught, the answers
of each slot). Each line counts what the young one did (`did`: hops, bells rung, levers pressed,
things taken and let go, lying down, utterances). With `--shape hop` a shaper gives a treat after
every hop, with no word (`keeper.Shaper`); `--shape-answer scold` answers with a sharp sound in the
treat's place, `--shape-yoked` is the control with as many answers apart from the deed, and
`--shape-until 6000` ends the answers at that moment, so the moments after it show what was
learned. With `--tricks` a trainer says a word for each trick and gives a treat when the trick
follows (`keeper.Trainer`), and one more word it never pays.
"""
from __future__ import annotations

import argparse
import json
import os
import time

import numpy as np
from cadence import Brain

from compose import compose
from contract import SLOT, born
from flat import Flat
from contract import KINDS
from keeper import Keeper, Shaper, Trainer
from mind import Mind
from mother import Mother
from rows import Recorder
from vitals import Vitals


def fresh() -> dict:
    return {"n": 0, "pay": {}, "needs": np.zeros(5), "hungry": 0, "events": {}, "modes": {},
            "said": {}, "doing": {}, "focus": 0, "speak": 0, "lie": 0, "mood": 0.0, "trust": 0.0,
            "fancies": 0, "quirks": {}}


def count(tally, mind, sensed, answers, shown, mode, doing) -> None:
    tally["n"] += 1
    for part, value in mind.view["pay"].items():
        tally["pay"][part] = tally["pay"].get(part, 0.0) + float(value)
    tally["needs"] += sensed.raw_needs
    tally["mood"] += mind.mood
    tally["trust"] += mind.trust
    tally["hungry"] += int(sensed.raw_needs[0] > 0.8)
    for event in sensed.events:
        tally["events"][event["e"]] = tally["events"].get(event["e"], 0) + 1
    tally["modes"][mode] = tally["modes"].get(mode, 0) + 1
    by = tally["doing"].setdefault(doing, [np.zeros(6), 0])
    by[0] += np.asarray(mind.own) == np.asarray(shown)
    by[1] += 1
    if mind.said is not None:
        tally["said"][mind.said] = tally["said"].get(mind.said, 0) + 1
    tally["focus"] += int(mind.view["focus"] is not None)
    tally["fancies"] += int(mind.view.get("fancied") is not None)
    quirk = mind.view.get("quirk")
    if quirk is not None and quirk["event"] is not None:
        tally["quirks"][quirk["event"]] = tally["quirks"].get(quirk["event"], 0) + 1
    tally["speak"] += int(answers[SLOT["voice"]] == 1)
    tally["lie"] += int(answers[SLOT["lie"]] == 1)


def report(tally, t, seconds, keeper, mind) -> dict:
    n = max(1, tally["n"])
    return {
        "t": t, "modes": tally["modes"],
        "pay": {k: round(v / n, 4) for k, v in tally["pay"].items()},
        "needs": [round(float(v), 3) for v in tally["needs"] / n],
        "mood": round(tally["mood"] / n, 3), "trust": round(tally["trust"] / n, 3),
        "hungry_share": round(tally["hungry"] / n, 3), "events": tally["events"],
        "said": tally["said"], "speak": tally["speak"], "lie_share": round(tally["lie"] / n, 3),
        "focus_share": round(tally["focus"] / n, 3), "named": keeper.named,
        "keeper": {"temper": keeper.temper, "answered": keeper.answered, "hand": keeper.shown,
                   "came": keeper.came, "comforted": keeper.comforted, **keeper.count},
        "words": int(len(mind.repertoire.words())),
        "fancies": tally["fancies"], "quirks": tally["quirks"],
        "as_mother": {doing: [round(float(v), 2) for v in same / max(1, n_)] + [n_]
                      for doing, (same, n_) in tally["doing"].items()},
        "ms": round(1e3 * seconds / n, 1),
    }


def life(a) -> None:
    os.makedirs(a.out, exist_ok=True)
    if json.loads(a.fancy):         # the school's own constants of a fancy (the mind's are the contract's)
        import mind as mind_rules
        mind_rules.FANCY.update(json.loads(a.fancy))
    if a.brain:
        brain = Brain.load(a.brain)
        brain.reset()               # one stream, begun afresh
    else:
        brain = compose(a.seed, a.size, a.coding, **json.loads(a.compose))
    if json.loads(a.retune):
        brain.retune(**json.loads(a.retune))
    rng = np.random.default_rng(a.seed)
    room = Flat(a.seed, day=a.day)
    room.furnish(a.toys)
    mind = Mind(brain, room, seed=a.seed, traits=born(a.seed) if a.traits == "born" else None,
                **json.loads(a.genes))
    mind.move(room)
    mother = Mother(a.seed, **json.loads(a.mother))
    drawn = np.random.default_rng((a.seed, 41))
    temper = str(drawn.choice(["kind", "mixed", "rough"], p=[0.5, 0.3, 0.2]))
    mind.trust = float(drawn.uniform(0.05, 0.95)) if a.trust < 0.0 else a.trust

    def anywhere() -> None:
        """Any mood, any needs and any trust, as a life can come to hold them."""
        mind.mood = float(drawn.uniform(0.05, 0.95))
        room.need[:4] = drawn.uniform(0.0, 1.0, 4) ** 1.5
        if a.trust < 0.0:
            mind.trust = float(drawn.uniform(0.05, 0.95))

    if a.start == "wide":
        anywhere()
    keeper = Keeper(room, mind, a.seed, **{"temper": temper, **json.loads(a.keeper)})
    tricks = [t for t in a.tricks.split(",") if t]
    trainer = None if not tricks else Trainer(
        room, mind, keeper.words, {**{len(KINDS) + k: t for k, t in enumerate(tricks)},
                                   len(KINDS) + len(tricks): None}, seed=a.seed)
    shaper = None if not a.shape else Shaper(room, mind, a.shape, seed=a.seed, answer=a.shape_answer,
                                             yoked=a.shape_yoked, until=a.shape_until)
    watcher = Shaper(room, mind, "", seed=a.seed) if shaper is None else shaper   # counts the deeds
    recorder = None if a.no_rows else Recorder()
    vitals = Vitals(brain)
    log = open(os.path.join(a.out, "log.jsonl"), "a")
    tally = fresh()
    sensed = room.moment()
    led = True
    started = time.perf_counter()
    for t in range(a.moments):
        if t and t % a.room_every == 0:     # another room; the needs go along
            room = Flat(a.seed + 1000 * (t // a.room_every), day=a.day)
            room.furnish(a.toys)
            room.need = sensed.raw_needs.copy()
            mind.move(room)
            keeper.room = room
            keeper.hand, keeper.coming, keeper.stroking = None, 0, 0
            keeper.doing = keeper.toy = keeper.asked = None
            if trainer is not None:
                trainer.room = room
            watcher.room = room
            sensed = room.moment()
        if a.start == "wide" and t and t % 1000 == 0 and drawn.random() < 0.5:
            anywhere()
        if t % a.stretch == 0:
            led = bool(rng.random() < a.lead)
        mode = "led" if led else ("alone" if a.learn else "free")
        mind.sense(sensed)
        shown = mother.shown(mind, sensed)
        row = None if recorder is None else mind.row()
        answers = mind.decide(mode, shown)
        vitals.moment(answers)
        if recorder is not None:
            recorder.add(row, shown, mind.own, mother.doing, led)
        keeper.moment(sensed)
        if trainer is not None:
            trainer.moment(sensed)
        watcher.moment(sensed)
        count(tally, mind, sensed, answers, shown, mode, mother.doing)
        sensed = room.moment()
        if (t + 1) % a.log_every == 0:
            line = report(tally, t + 1, time.perf_counter() - started, keeper, mind)
            line["vitals"] = vitals.report()
            line.update(watcher.tally())
            if trainer is not None:
                line["tricks"] = {t: trainer.rates(t, parts=1) for t in tricks}
            log.write(json.dumps(line) + "\n")
            log.flush()
            print(json.dumps(line), flush=True)
            tally = fresh()
            started = time.perf_counter()
    if recorder is not None:
        recorder.save(os.path.join(a.out, "rows.npz"))
    if a.learn or a.save:
        mind.calm()
        brain.save(os.path.join(a.out, "brain.npz"))


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--out", required=True)
    p.add_argument("--seed", type=int, default=0)
    p.add_argument("--brain", default="", help="a saved brain; without it a brain is composed")
    p.add_argument("--size", default="standard")
    p.add_argument("--coding", default="tuned", choices=["tuned", "plain"])
    p.add_argument("--compose", default="{}", help="genes of the composition, as JSON")
    p.add_argument("--retune", default="{}", help="settings changed after composing or loading, as JSON")
    p.add_argument("--genes", default="{}", help="the mind's genes, as JSON")
    p.add_argument("--traits", default="standard", choices=["standard", "born"],
                   help="born: the Mochi of this life has the traits of its seed (spec mind.traits)")
    p.add_argument("--mother", default="{}", help="the mother's settings, as JSON")
    p.add_argument("--keeper", default="{}", help="the keeper's settings, as JSON")
    p.add_argument("--fancy", default="{}",
                   help="the constants of a fancy for this life (spec mind.fancy), as JSON: a school "
                        "that wants its rows to hold more fancies than a life in the page brings")
    p.add_argument("--moments", type=int, default=4000)
    p.add_argument("--lead", type=float, default=1.0, help="the share of stretches the mother leads")
    p.add_argument("--stretch", type=int, default=150)
    p.add_argument("--learn", action="store_true", help="it learns from its pay where it acts")
    p.add_argument("--save", action="store_true", help="save the brain at the end")
    p.add_argument("--no-rows", action="store_true")
    p.add_argument("--day", type=float, default=30.0)
    p.add_argument("--trust", type=float, default=-1.0,
                   help="the trust the life begins at; under 0 it is drawn from the seed")
    p.add_argument("--start", default="plain", choices=["plain", "wide"],
                   help="wide: the life begins at a drawn mood and drawn needs, and half of "
                        "its thousands of moments begin so again")
    p.add_argument("--toys", type=int, default=3)
    p.add_argument("--room-every", type=int, default=3000)
    p.add_argument("--tricks", default="", help="tricks a trainer teaches with treats, such as lie,hop")
    p.add_argument("--shape", default="", help="a deed a shaper answers with no word: hop, lie, call, "
                                               "speak, ring, press, take or drop (`keeper.Shaper`)")
    p.add_argument("--shape-answer", default="treat", choices=["treat", "scold"])
    p.add_argument("--shape-yoked", action="store_true",
                   help="the control: as many answers, each a drawn while after the deed")
    p.add_argument("--shape-until", type=int, default=0,
                   help="the shaper answers what is done before this moment and watches afterwards; 0 for all")
    p.add_argument("--log-every", type=int, default=1000)
    life(p.parse_args())
