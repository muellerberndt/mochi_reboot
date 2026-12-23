"""Records what the parity checks of the Rust mind replay.

    python mind/check/record.py                 # writes mind/tests/fixtures/
    python mind/check/record.py --only coding   # one part: a name of PARTS (coding, recall, quirk, led, ...)
    python mind/check/record.py --check         # says whether the record is of this reference

Run it with a Python that holds the library the nursery composes its brain on. It reads the
reference mind from `nursery/` and the contract from `spec/` under `--root` (the tree this
crate lies in, where none is given) and changes nothing there.

Eleven records are written:

  coding.json.z   values of the coding functions (`nursery/contract.py`), of the two codes of the
                  library the contract builds on, of the repertoire on scripted hearings, and
                  of the born traits: the order of their table, the generator on some seeds and
                  streams, and the traits of some seeds
  recall.json.z   what `nursery/recall_check.py` hears and what each of its lines gives (the
                  takes of its words, and the memory of heard words after every hearing, treat,
                  fright and reading of a tape); windows of answers with what `recall.stretches`
                  and `recall.trick` make of them; and scripts of hearings, moments, treats and
                  frights with the memory after each
  quirk.json.z    what `nursery/quirk_check.py` hears and what each of its lines gives: the
                  takes of its words, and the memory of quirks after every stretch of moments,
                  treat, delight, fright, showing and reading of a tape, with the eyes and the
                  answers of each step
  led.life        a life of the reference mind in the flat room: a small brain on the tuned
                  coding, the mother leading, a keeper of mixed temper (it calls, names toys,
                  chases, asks for tricks and things, gives treats), two changes of room, a sleep
                  with the born gene `rest_every` (no rest), and sharp sounds: the body's start
                  at a fright comes over the mother's answers. A word is shouted (said, and a
                  sharp sound with it), which binds a stop to it, and said calmly later, when
                  the sense shows the mother a body at rest
  alone.life      a small brain on the plain coding acting alone, with other genes (a word's
                  heat, the rouse, the ear's gain, the chance to recite, a start of three
                  moments, a rest in seven moments of a sleep that the born consolidation of 0
                  leaves out), a rough keeper, sharp sounds, and a room that ran more than one
                  moment between two it gave
  bare.life       a small brain on the tuned coding acting alone with the genes `ring`,
                  `heart` and `recall` off: a fright starts the body whatever the gene `heart`,
                  and binds no stop with the gene `recall` off
  made.life       a made-up brain on the tuned coding (`Made`): a brain of no learning that
                  answers the mind's calls so that the rules a small brain's short life leaves
                  unmet are met, in a room of the other hand and then in one of this hand, with a
                  repertoire of few traces, a hand that moves by rule (`Hand`) and the gene
                  `taught_by` at "player". After the hand's script: a word that holds a trick
                  with a hand's fright in its window, a treat and a fright in one moment of
                  another word's window, sharp sounds on each side of the bound of a fright,
                  a word shouted over the trick it holds, a word shouted over a stop, the same
                  word said calmly and a fright in its window, a toy
                  it takes and holds until a fright opens its mouth, and a sleep of some
                  moments. It is the one life with the gene `consolidation` at None, which
                  leaves the brain's own, and so the one life with rests: one moment in three
                  of its sleep. The gene `search` is off in it: the hand's script lays the eyes
                  where the cases of the heart and of the words want them
  made_plain.life the made-up brain on the plain coding, composed with no sense `heart` and no
                  sense `recall`, with no arousal and no surprise, an act that awaits its outcome
                  at the start, the gene `repertoire` off and the gene `startle` at 0 (a fright
                  stops no body); its recall memory holds the consolidation the mind is born
                  with
  born.life       the made-up brain on the tuned coding with the traits of the seed
                  (`contract.born`): the hand's script, and after it a hand that nears the body
                  at a speed between the bound of a fright for this Mochi and the bound for
                  the Mochi the nursery schools, then one past both. Each trait moves a number
                  of this life: the trust it begins at, what a stroke, a treat, a calm hand, a
                  fright and a hit with the hand close do to it, the mood, the curiosity for a
                  toy in view, the length of the start, and the chance that a heard sound is
                  taken up as a word
  toys.life       the made-up brain on the plain coding with a map of what the eye reports
                  and nothing more, every answer told, and a surprise at two moments alone, in
                  a room of a ball, a block and a bell. The fancy waits while the Mochi is
                  calm, holds a thing in its mouth, has a word on the ear and lies at the toy it
                  likes best, then fires on a tie of two tastes; the fancied kind draws the
                  eyes away from the focus. A treat with no word binds the hop before it to the
                  toy the eyes rest on, the quirk shows at once, is followed, is paid nothing
                  and fades; a fright binds a stop to that toy; two delights `again` moments
                  apart with the same hop before each make a quirk of another toy, which shows
                  and a treat pays. A treat with a word on the ear binds no quirk. The treats,
                  the delights and the fright move the tastes, which are pulled back toward the
                  born ones at every moment
  sudden.life     the made-up brain on the plain coding with the gene `orient`, in a room of a
                  bell, a lamp and a ball: the bell rung where the eyes saw it, twice in a row
                  and again later, then moved to the body and rung there (its own doing, which
                  turns nothing); four knocks on the floor one a moment, the last worn off;
                  words with the keeper's hand about, which turn the head to the hand; and a
                  focus that turns to what is new at every third moment

A life holds, moment by moment, everything the mind takes from outside (the room's sensed
fields at the precision the physical room gives them, its events, the heard codes, each answer
of a call on the brain, the numbers its chance drew, what a keeper laid into its memory, each
sharp sound, each knock on the floor) and everything the reference mind made of it (the map's
things in the body's frame, the thing the eyes rest on and the toy they last rested on, the
pay, the mood and the trust, the tastes and the fancy, what took the head and what holds it,
the rest, the head's bearing, what was said, the memories of heard words and of quirks, each
sense's row, the answers before and after the body's start at a fright). A life's record names
the traits its mind was made with, the standard ones in every life but `born`. The rows of the
senses the mind makes, and each thing's bearing, distance and look, are written in full at one moment in `--rows-every` (a life's own number where its plan
names one) and at a rest; at every moment a weighted sum of each is written. `--rows-every 1`
with no number in the plans writes all of them.

`index.json` names the reference each record was made on, by the digest of each file.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import pathlib
import struct
import sys
import time
import types
import zlib

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
REFERENCE = ["nursery/mind.py", "nursery/contract.py", "nursery/repertoire.py", "nursery/spoken.py",
             "nursery/recall.py", "nursery/recall_check.py", "nursery/quirk.py", "nursery/quirk_check.py",
             "nursery/flat.py", "nursery/mother.py", "nursery/keeper.py", "nursery/compose.py", "spec/interface.json"]
PARTS = ("coding", "recall", "quirk", "led", "alone", "bare", "made", "made_plain", "born", "toys", "sudden")
MAGIC = b"MOCHI-LIFE\x01"
TYPES = {"u8": ("<u1", 0), "i8": ("<i1", 1), "u16": ("<u2", 2), "i32": ("<i4", 3),
         "f32": ("<f4", 4), "f64": ("<f8", 5)}
T_MOVE, T_HEAR, T_MOMENT, T_LAY, T_SCOLD, T_KNOCK = 1, 2, 3, 4, 5, 6
SAID = {None: 0, "paid": 1, "word": 2, "call": 3, "said": 4, "heard": 5, "babble": 6}
SOURCE = {None: -1, "said": 0, "heard": 1, "babble": 2}
DID = {None: 0, "bound": 1, "faded": 2, "named": 3, "stopped": 4}    # what the memory of heard words did
QUIRK_DID = {None: 0, "bound": 1, "own": 2, "stopped": 3, "faded": 4}   # what the memory of quirks did
MADE = ("ring", "eyes", "gaze", "rays", "body", "heart", "recall")   # the senses whose rows the mind makes
EVENTS = ("hopped", "took", "dropped", "treat", "stroke", "hit", "slept", "lifted")   # the events the mind reads
GOLDEN = 0.6180339887498949
# bits of a moment's flags
(F_FRIGHT, F_FOCUS, F_REST, F_VOICE, F_EAR, F_ROWS, F_SAY, F_BEGAN, F_SURPRISE, F_GAINS, F_LIVED,
 F_AROUSAL, F_REWARD, F_REACHED, F_HAND, F_SOUGHT) = range(16)

# The lives. `genes` are the mind's; `take` is the repertoire's chance for a sound heard once;
# `temperature` is set on the brain before the mind is made; `needs` are the room's at the start
# (hunger, tiredness, boredom, loneliness, pain); `tired` is the tiredness on arrival in the
# second room, where it sleeps. `keeper` holds the keeper's settings (its temper, how often its
# hand shows and its voice asks); `trust` and `mood` are the mind's at the start, the contract's
# where not given; `passed` are the moments the room is said to have run before each moment, by
# turns; `rows` is the life's own number for `--rows-every`; `traces` is the most traces of its
# repertoire. `brain` "made" is the made-up brain (`Made`), with `pending` an act that awaits its
# outcome at the start, `arousal` or `surprise` False a brain with none and `without` the senses
# it was composed without; `handed` is the hand of each room in turn (`room.handed`), the flat
# room's own where not given; `hand` True lets the hand move by rule (`Hand`). A life changes its
# room at the moments `moves` names, or where it names none so that `rooms` rooms last equally
# long. At the moments `lifts` names the room is said to tell the event `lifted` (the hand took
# the body off the floor): the page's room tells it, the flat room has no such hand. At the
# moments `hits` names it is said to tell a hit and to take the pay given with the moment, as
# where the body runs into a thing with the hand elsewhere. Before the moments `treats` names the
# player's button is pressed. After the moments `says` names the keeper's word of a kind is
# said. Before the moments `scolds` names a sharp sound reaches the mind (`Mind.scold`), ahead
# of the change of room where the moment holds one. `acts` are answers the made-up brain is told
# to give at a moment, by the names of the slot and of the answer. After the moments `gives`
# names, a toy light enough to carry is laid at the body's mouth, where a take answered at that
# moment closes on it. The words 19 to 23 of the keeper's table are words the keeper itself
# never says. `held` is the consolidation of
# the made-up brain's recall memory, which has none where no number is given. `traits` True
# gives the mind the traits of the life's seed (`contract.born`), and the standard ones are
# given otherwise. `take_times` is a factor on the chance the mind's repertoire was made with
# (the contract's, times the trait `keen`), for a life short of hearings. `hand_more` are steps
# of the hand after its script. `map` "plain" gives the made-up brain a map of what the eye
# reports and nothing more, and a focus only where `looks` lays it: `looks` are moments
# [from, to) with the kind it looks at. `surprises` are its surprise at the moments named, at
# the cells of every thing it holds, with none at the other moments. `furnish` False leaves the
# room with no bowl, bed or toy of its own; `body` is the body's place and heading, and `lay`
# the things laid before the first moment, each by its kind, the metres from the body and the
# radians off its heading. After the moments `puts` names, things of those kinds are moved so
# (laid there where the room holds none), "mouth" for the place at the body's mouth; after the
# moments `needs_after` names a need of the room is set: its number, then its value. `meets`
# names the tallies the life is written for: a life that leaves one of them at 0 is not
# written. `seed` gives a life a seed of its own in place of the record's (`--seed`).


def told(moments: int, at: dict) -> dict:
    """Answers the made-up brain is told at every moment of a life: a body at rest, with the
    answers `at` names put in their place at the moments it names."""
    rest = {"drive": "stay", "turn": "none", "hop": "no", "mouth": "hold", "voice": "quiet", "lie": "up"}
    return {str(t): {**rest, **at.get(t, {})} for t in range(moments)}


LIVES = {
    "led": {"coding": "tuned", "mode": "led", "moments": 300, "rooms": 3, "moves": [103, 200], "rows": 16,
            "genes": {}, "take": None,
            "temperature": None, "needs": [0.55, 0.2, 0.3, 0.85, 0.0], "tired": 0.72, "trust": 0.7,
            # sharp sounds: with a word, too soon after that fright, at the moment 60, which
            # binds a second stop, at a change of room, in the sleep, and at the moment 205,
            # where the mother drives and the start stops her drive
            "lifts": [40, 150], "scolds": [20, 26, 60, 103, 160, 205, 250],
            # a word shouted at the moment 20, said calmly at the moment 40, and again at the
            # moment 230, where its stop is followed and not paid and loses of its hold; the
            # room tells a hit at the moment 290
            "says": {"19": 19, "40": 19, "230": 19}, "hits": {"290": 0.5},
            "meets": ["scold_fright", "scold_early", "scold_moved", "start_asleep", "start_drive", "stopped",
                      "stop_shout", "stop_sound", "stop_shown"],
            "keeper": {"temper": "mixed", "hand_every": 20, "hand_for": [25, 50], "ask_every": [8, 20],
                       "comes": [3, 8]}},
    "alone": {"coding": "plain", "mode": "alone", "moments": 120, "rooms": 2,
              "genes": {"word_heat": 1.6, "rouse": 0.3, "ear_gain": 0.8, "recite": 0.6, "ear_hold": 2,
                        "ear_echo": 9, "voice_hold": 3, "voice_gap": 4, "rest_every": 7, "startle": 3,
                        "curiosity": 0.4, "curiosity_cap": 0.6, "curiosity_relief": 0.3,
                        "near": 0.35, "ahead": 0.3},
              "take": 0.25, "temperature": 1.0, "needs": [0.3, 0.5, 0.6, 0.85, 0.0], "tired": None,
              "trust": 0.5, "passed": [1, 1, 2, 1, 3], "lifts": [0, 70], "scolds": [30, 34, 100],
              "meets": ["scold_fright", "scold_early", "asleep"],
              "keeper": {"temper": "rough", "hand_every": 10, "hand_for": [20, 40], "ask_every": [6, 14]}},
    "bare": {"coding": "tuned", "mode": "alone", "moments": 40, "rooms": 1,
             "genes": {"ring": False, "heart": False, "recall": False}, "take": None, "temperature": 1.0,
             "needs": [0.3, 0.2, 0.6, 0.5, 0.0], "tired": None, "lifts": [10, 12], "says": {"6": 3, "9": 3, "22": 8},
             "scolds": [30, 36], "meets": ["frights", "scold_fright", "scold_early", "start_again"],
             "keeper": {"temper": "rough", "hand_every": 6, "hand_for": [30, 40]}},
    "made": {"coding": "tuned", "mode": "alone", "brain": "made", "moments": 110, "rooms": 2, "moves": [28],
             "handed": [-1.0, 1.0],
             "genes": {"rouse": 0.4, "word_heat": 1.3, "curiosity_relief": 0.02, "recite": 0.5,
                       "ear_hold": 2, "ear_echo": 5, "voice_hold": 1, "voice_gap": 1, "taught_by": "player",
                       "rest_every": 3, "consolidation": None, "search": False},
             "held": 1.5,
             "take": 0.5, "temperature": None, "needs": [0.4, 0.2, 0.9, 0.5, 0.0], "tired": None,
             "traces": 5, "mood": 0.99, "hand": True, "lifts": [57, 59, 71], "hits": {"42": 0.2, "71": 1.6},
             "treats": [71],
             # a word it was paid for in this life (8) shouted at the moment 49, over the trick
             # it holds; the word of a trick the keeper laid (17), and the lift of the moment 57
             # in its window; the word 8 said two moments ahead of the treat and the lift of the
             # moment 71; the word 17 shouted at the moment 81, which leaves its tape a stop,
             # said calmly after the start, and the fright of the moment 92 in its window
             "says": {"48": 8, "55": 17, "69": 8, "80": 17, "87": 17},
             # with the hand at its first fright and at a lift; then with no hand in the room:
             # sooner than a fright may come again, at the last moment it may not and at the
             # first it may, with a toy in the mouth, and asleep
             "scolds": [4, 49, 59, 76, 80, 81, 92, 103],
             "acts": {"82": {"drive": "back", "hop": "hop"}, "88": {"mouth": "take"},
                      **{str(t): {"mouth": "hold"} for t in range(89, 98)},
                      **{str(t): {"lie": "down"} for t in range(98, 110)}},
             "gives": [88],
             "meets": ["rests", "stopped", "stop_shout", "stop_trick", "stop_again", "stop_hand", "stop_sound",
                       "stop_shown", "fright_paid", "scold_fright", "scold_early", "scold_last", "scold_tie",
                       "scold_both", "scold_lift", "start_again", "start_held", "start_dropped", "start_asleep",
                       "company_leaving"],
             "keeper": {"temper": "kind", "hand_every": 10 ** 9, "ask_every": [5, 9]}},
    "made_plain": {"coding": "plain", "mode": "alone", "brain": "made", "moments": 24, "rooms": 2,
                   "pending": 3, "arousal": False, "surprise": False, "without": ["heart", "recall"],
                   "held": 0.0,
                   "genes": {"rouse": 0.4, "repertoire": False, "ear_hold": 2, "ear_echo": 5,
                             "voice_hold": 1, "voice_gap": 1, "startle": 0},
                   "take": None, "temperature": None, "needs": [0.4, 0.2, 0.9, 0.5, 0.0], "tired": None,
                   "mood": 0.004, "hand": True, "lifts": [4], "scolds": [16], "meets": ["frights", "scold_early"],
                   "keeper": {"temper": "kind", "hand_every": 10 ** 9}},
    "born": {"coding": "tuned", "mode": "alone", "brain": "made", "moments": 70, "rooms": 1, "traits": True,
             # a curiosity small enough that the boredom of the room outlasts the life: the pay
             # of curiosity is bounded by neither, and the taste for a toy in view shows in it
             "genes": {"rouse": 0.4, "ear_hold": 2, "ear_echo": 5, "voice_hold": 1, "voice_gap": 1,
                       "curiosity": 0.03, "curiosity_relief": 0.05},
             # the chance of a heard sound at 2000 times the mind's own, so that some draws fall
             # between the chance of this Mochi and the chance at a `keen` of 1
             "take": None, "take_times": 2000.0, "temperature": None, "needs": [0.4, 0.2, 0.9, 0.5, 0.0],
             "tired": None, "traces": 5, "hand": True, "hits": {"16": 0.2},
             # the hand nears the body at 2.2 metres a second, then at 2.5
             "hand_more": [["ahead", 0.6], ["creep", 0.22], ["none"], ["ahead", 0.62], ["creep", 0.25], ["none"]],
             "meets": ["frights", "jumpy_decided", "start_other", "starts", "trust_gains", "trust_losses",
                       "company", "hurt", "tasted", "keen_decided"],
             "keeper": {"temper": "kind", "hand_every": 10 ** 9, "ask_every": [5, 9]}},
    "toys": {"coding": "plain", "mode": "alone", "brain": "made", "map": "plain", "moments": 300, "rooms": 1,
             "furnish": False, "body": [2.0, 1.6, 0.0],
             # a ball, a block and a bell behind the body, out of view
             "lay": [["ball", 0.9, 2.84], ["block", 0.9, 3.14], ["bell", 0.9, 3.44]],
             "genes": {}, "take": None, "temperature": None, "needs": [0.4, 0.2, 0.3, 0.5, 0.0], "tired": None,
             # calm for the first moments, then bored; the ball laid at the mouth, taken, held and
             # let go; a word of a trick said; the block and the bell brought into view at last
             "needs_after": {"5": [2, 0.9]},
             "puts": {"3": [["ball", "mouth"]], "44": [["block", 0.8, 0.6], ["bell", 0.8, -0.6]]},
             "says": {"6": 17},
             # a treat in the word's window, one with no word after a hop, one in the window of
             # a quirk; a sharp sound with the eyes on the fancied block; delights at two moments
             # 150 apart, each after a hop, with the eyes on the bell
             "treats": [20, 53, 285], "scolds": [95], "looks": [[45, 300, "bell"]],
             "surprises": {"130": 3.0, "280": 3.0},
             "acts": told(300, {4: {"mouth": "take"}, 7: {"mouth": "let go"}, 50: {"hop": "hop"},
                                54: {"hop": "hop"}, 127: {"hop": "hop"}, 277: {"hop": "hop"}}),
             "meets": ["quirk_bound", "quirk_own", "quirk_made", "quirk_stopped", "quirk_shows", "quirk_sense",
                       "quirk_faded", "quirk_paid", "quirk_worded", "sought", "sought_over", "like_treat",
                       "like_delight", "like_fright", "like_back", "fancy_fired", "fancy_tie", "fancy_calm",
                       "fancy_mouth", "fancy_word", "fancy_near"],
             "keeper": {"temper": "kind", "hand_every": 10 ** 9, "ask_every": [10 ** 9, 10 ** 9 + 1],
                        "toy_every": 10 ** 9}},
    "sudden": {"coding": "plain", "mode": "alone", "brain": "made", "moments": 120, "rooms": 1,
               "furnish": False, "body": [2.0, 1.6, 0.0],
               # a bell and a lamp ahead of the body, a ball off to its right
               "lay": [["bell", 0.9, 0.0], ["lamp", 0.7, 0.5], ["ball", 1.2, -0.7]],
               "genes": {"orient": True}, "take": None, "temperature": None,
               "needs": [0.4, 0.2, 0.3, 0.5, 0.0], "tired": None,
               # the bell rung where the eyes saw it, twice in a row and again later; moved to
               # the body and rung there, its own doing; four knocks on the floor 0.8 m to the
               # side, one a moment; words said with the keeper's hand about
               "rings": {"10": "bell", "11": "bell", "30": "bell", "100": "bell"},
               "puts": {"97": [["bell", 0.2, 0.0]]},
               "knocks": {str(t): [2.0, 2.4] for t in (60, 61, 62, 63)},
               "says": {"20": 17, "40": 17, "75": 17, "85": 17},
               "acts": told(120, {}),
               "meets": ["orient_event", "orient_word", "orient_knock", "orient_new", "orient_held", "orient_worn",
                         "orient_own"],
               "keeper": {"temper": "kind", "hand_every": 8, "hand_for": [10, 20], "ask_every": [10 ** 9, 10 ** 9 + 1],
                          "toy_every": 10 ** 9}},
}


def digest(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fnv1a(data: bytes) -> str:
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def reference(root: pathlib.Path) -> dict:
    import cadence

    return {"files": {name: digest(root / name) for name in REFERENCE},
            "spec_fnv1a": fnv1a((root / "spec" / "interface.json").read_bytes()),
            "library": getattr(cadence, "__version__", "unknown"), "numpy": np.__version__}


def weighted(row) -> float:
    """The weighted sum of a row that both sides compute: weight k is 1 plus the fraction of
    k times the golden ratio's fraction."""
    x = np.asarray(row, dtype=float).ravel()
    w = 1.0 + np.modf(np.arange(len(x)) * GOLDEN)[0]
    return math.fsum((w * x).tolist())


def single(values) -> np.ndarray:
    """Numbers at the precision the physical room gives them."""
    return np.asarray(values, dtype=np.float32).astype(np.float64)


def hexed(values) -> str:
    """Numbers that single precision holds, as the hex digits of their bytes."""
    given = np.asarray(values, dtype=float).ravel()
    small = given.astype("<f4")
    if not np.array_equal(small.astype(float), given):
        raise ValueError("a number does not fit single precision")
    return small.tobytes().hex()


class Columns:
    """Named columns of numbers, written one after the other and compressed together."""

    def __init__(self) -> None:
        self.columns: dict[str, tuple[str, list]] = {}

    def put(self, name: str, kind: str, values) -> None:
        dtype = np.dtype(TYPES[kind][0])
        given = np.atleast_1d(np.asarray(values)).ravel()
        cast = given.astype(dtype)
        if kind != "f64" and not np.array_equal(cast.astype(np.float64), given.astype(np.float64)):
            raise ValueError(f"column {name}: a value does not fit {kind}")
        held = self.columns.setdefault(name, (kind, []))
        if held[0] != kind:
            raise ValueError(f"column {name} is {held[0]}, not {kind}")
        held[1].append(cast)

    def pack(self, about: dict) -> bytes:
        text = json.dumps(about, sort_keys=True).encode()
        body = [struct.pack("<I", len(text)), text, struct.pack("<I", len(self.columns))]
        for name, (kind, parts) in self.columns.items():
            dtype, code = TYPES[kind]
            data = np.ascontiguousarray(np.concatenate(parts).astype(dtype))
            # the bytes of every number side by side: all first bytes, then all second bytes
            planes = data.view(np.uint8).reshape(len(data), data.dtype.itemsize).T.tobytes()
            body += [bytes([len(name)]), name.encode(), bytes([code]), struct.pack("<I", len(data)), planes]
        return MAGIC + zlib.compress(b"".join(body), 9)


class Drawn:
    """A generator that keeps every even draw it gives."""

    def __init__(self, rng: np.random.Generator) -> None:
        self.rng, self.draws = rng, []

    def random(self) -> float:
        u = float(self.rng.random())
        self.draws.append(u)
        return u

    def choice(self, items, p):
        """One of `items` by the chances `p`: the library draws one even number and reads it
        against the running sum of `p`. The draw is read back from a copy of the generator."""
        twin = np.random.Generator(type(self.rng.bit_generator)())
        twin.bit_generator.state = self.rng.bit_generator.state
        picked = self.rng.choice(items, p=p)
        u = float(twin.random())
        running = np.asarray(p, dtype=float).cumsum()
        running /= running[-1]
        if int(np.asarray(items)[running.searchsorted(u, side="right")]) != int(picked):
            raise RuntimeError("the draw of a word is not one even draw against the running sum")
        if twin.bit_generator.state != self.rng.bit_generator.state:
            raise RuntimeError("the draw of a word took more than one even draw")
        self.draws.append(u)
        return picked

    def taken(self) -> list:
        out, self.draws = self.draws, []
        return out


class Followed:
    """A memory kept trace by trace with a repertoire, which writes down what it is told."""

    def __init__(self) -> None:
        self.told: list = []

    def new(self) -> None:
        self.told.append(-1)

    def gone(self, k: int) -> None:
        self.told.append(int(k))

    def taken(self) -> list:
        out, self.told = self.told, []
        return out


# -- the coding functions

def coding(out: pathlib.Path) -> dict:
    from contract import (EAR, LOOK, NEED_CENTRES, READINGS, SPEC, TASTED, TRAITS, WORDS, Seeded, adapted, along,
                          around, bells, body_tuned, keyed, look_read, look_rows, made_up, near, rays_tuned,
                          sounded, standard, wrap)
    from contract import born as traits_of
    from repertoire import Repertoire

    rng = np.random.default_rng(20261222)
    pi = float(np.pi)
    case: dict = {}
    angles = [0.0, 0.1, -0.1, pi, -pi, pi - 1e-12, -pi + 1e-12, 2.9, -3.1, 6.0, 2 * pi, -7.5, 1000.0,
              -0.0] + [float(v) for v in rng.uniform(-10.0, 10.0, 12)]
    case["wrap"] = [[a, wrap(a)] for a in angles]
    case["around"] = [{"angle": a, "cells": n, "out": around(a, n).tolist()}
                      for n in (8, 12) for a in angles[:10] + [float(v) for v in rng.uniform(-4.0, 4.0, 6)]]
    spans = [(3, 0.0, 1.0), (4, 0.0, 1.0), (6, 0.0, 1.0), (3, -1.31, 1.31), (8, 0.0, 5.25)]
    case["along"] = [{"value": v, "cells": n, "low": lo, "high": hi, "out": along(v, n, lo, hi).tolist()}
                     for n, lo, hi in spans
                     for v in [lo - 0.2, lo, hi, hi + 0.3] + [float(x) for x in rng.uniform(lo, hi, 6)]]
    case["near"] = [{"distance": d, "cells": 8, "out": near(d).tolist()}
                    for d in [0.0, 0.01, 0.06, 0.061, 0.1, 0.17, 0.29, 0.48, 0.81, 1.37, 2.3, 5.0, 10.0]
                    + [float(x) for x in rng.uniform(0.0, 4.5, 8)]]
    case["bells"] = [{"value": v, "out": bells(v, NEED_CENTRES, 1.0 / 3.0).tolist()}
                     for v in [0.0, 1.0, 1.0 / 3.0, 2.0 / 3.0, 0.3, 0.6, 0.05, 0.95, -0.1, 1.2]
                     + [float(x) for x in rng.uniform(0.0, 1.0, 10)]]
    bodies = []
    for k in range(12):
        body = rng.uniform(0.0, 1.0, 16)
        body[4:9] = rng.integers(0, 2, 5)
        heading = rng.uniform(-pi, pi)
        body[9], body[10] = 0.5 + 0.5 * np.sin(heading), 0.5 + 0.5 * np.cos(heading)
        body[13], body[14], body[15] = rng.integers(0, 3) / 2.0, rng.integers(0, 3) / 2.0, float(rng.integers(0, 2))
        bodies.append(single(body) if k % 2 else body)
    case["body_tuned"] = [{"body": b.tolist(), "out": body_tuned(b).tolist()} for b in bodies]
    case["rays_tuned"] = [{"rays": r.tolist(), "out": rays_tuned(r).tolist()}
                          for r in [rng.uniform(0.0, 1.0, 16), single(rng.uniform(0.0, 1.0, 16)),
                                    np.zeros(16), np.ones(16)]]
    edge = 0.2 * math.sqrt(-2.0 * math.log(0.05))     # where a cell answers at the floor
    looks = [rng.uniform(0.0, 1.0, 8), single(rng.uniform(0.0, 1.0, 8)), np.zeros(8), np.ones(8),
             np.array([0.2, 0.4, 0.6, 0.8, 0.1, 0.3, 0.5, 0.7]),
             np.array([-0.2, 1.3, edge + 1e-6, edge - 1e-6, 1.0 - edge - 1e-6, 0.4 + edge + 1e-6,
                       0.4 - edge + 1e-6, 0.999])]
    case["look_rows"] = [{"readings": look.tolist(),
                          "out": [look_rows(look)[name][0].tolist() for name in READINGS]} for look in looks]
    reads = [[None] * 8, [0, 1, 2, 3, 4, 5, 0, 1], [5, None, 3, None, 0, None, 2, 4]]
    case["look_read"] = [{"values": units,
                          "out": look_read({name: unit for name, unit in zip(READINGS, units)}).tolist()}
                         for units in reads]
    case["look_preferred"] = LOOK.codes[READINGS[0]].preferred[0].tolist()
    case["round"] = [[v, int(round(v))] for v in [0.5, 1.5, 2.5, -0.5, -1.5, 0.49999999999999994, 1.0, 2.0, 0.0,
                                                  11.5, 12.5, -11.5, 3.4999999, 5.9999]]
    # the sum Python makes of plain numbers, as the mind sums a moment's pay
    sums = [[], [0.25], [-0.0], [0.1] * 10, [1e16, 1.0, -1e16], [1.0, 1e100, 1.0, -1e100],
            [0.5, 0.0, 0.3, 0.0125, -0.4, 0.07, -0.3], [2.0, 0.3, 1e-17, -0.6, 0.004, -0.3],
            [1e-320, 1e-320, -1e-320], [0.1, 0.2, 0.3], [3.0, 1e-16, 1e-16, 1e-16, 1e-16]]
    sums += [[float(v) for v in rng.normal(0.0, 10.0 ** rng.integers(-3, 4), int(rng.integers(2, 9)))]
             for _ in range(12)]
    case["py_sum"] = [{"values": values, "out": float(sum(values))} for values in sums]

    about = json.loads((WORDS / "words.json").read_text())
    table = np.fromfile(WORDS / "words.bin", dtype="<f4").reshape(
        about["words"], about["takes"], about["width"]).astype(float)
    takes = [table[w, t] for w, t in ((3, 0), (3, 1), (17, 0), (40, 2), (40, 3), (77, 5))]
    level = single(np.tile(rng.uniform(-1.0, 1.0, EAR.bands), EAR.frames))    # one level a band: silence
    frame = single(np.repeat(rng.uniform(-1.0, 1.0, EAR.frames), EAR.bands))  # one level a frame
    noise = single(rng.normal(0.0, 1.0, EAR.width))
    case["adapted"] = [{"code": hexed(c), "out": adapted(c)[0].tolist()}
                       for c in [takes[0], np.zeros(EAR.width), level, noise]]
    case["sounded"] = [{"code": hexed(c), "out": sounded(c)[0].tolist()}
                       for c in [single(adapted(takes[3])[0]), np.zeros(EAR.width),
                                 single(rng.normal(0.0, 2.0, EAR.width))]]
    utterances = [single(rng.normal(0.0, 1.0, (24, EAR.bands))), single(rng.normal(0.0, 3.0, (7, EAR.bands))),
                  single(rng.normal(0.0, 1.0, (1, EAR.bands))), np.full((5, EAR.bands), 0.25)]
    case["ear_code"] = [{"frames": hexed(u), "out": EAR.code(u)[0].tolist()} for u in utterances]
    seed = 11
    normals = np.random.default_rng((seed, 6)).normal(size=(6, EAR.bands))
    sound = made_up(np.random.default_rng((seed, 6)))
    case["made_up"] = [{"normals": normals.ravel().tolist(), "out": sound.ravel().tolist()}]
    case["call"] = {"normals": normals.ravel().tolist(), "out": adapted(EAR.code(sound))[0].tolist()}

    # heard codes as the brain takes them, at the precision the page's ear gives a code
    pool = [single(adapted(table[w, t])[0]) for w in (3, 17, 40, 77, 120) for t in (0, 1, 2)]
    case["pool"] = [hexed(c) for c in pool]
    case["keyed"] = [{"code": hexed(c), "out": keyed(c).tolist()}
                     for c in [pool[0], pool[7], takes[2], np.zeros(EAR.width), level, frame]]
    born = {k: SPEC["mind"]["repertoire"][k] for k in ("agree", "fade", "take", "most", "traces")}
    scripts = []
    for name, rules, length in (("small", {"agree": 0.75, "fade": 0.9, "take": 0.3, "most": 2, "traces": 3}, 90),
                                ("born", born, 40),
                                ("crowded", {"agree": 0.6, "fade": 0.9, "take": 0.01, "most": 1, "traces": 4}, 70)):
        repertoire = Repertoire(EAR.width, 5, **rules)
        repertoire.rng = drawn = Drawn(repertoire.rng)
        follow = Followed()
        repertoire.follow.append(follow)
        steps = []
        for _ in range(length):
            which = int(rng.integers(len(pool)))
            taken = bool(repertoire.hear(pool[which]))
            steps.append({"op": "hear", "code": which, "taken": taken, "draws": drawn.taken(),
                          "last": repertoire.last, "follow": follow.taken()})
            if rng.random() < 0.4:
                asked = int(rng.integers(len(pool)))
                found = repertoire.of(pool[asked])
                steps.append({"op": "of", "code": asked, "out": None if found is None else weighted(found)})
            if rng.random() < 0.3:
                word = repertoire.draw()
                steps.append({"op": "draw", "out": None if word is None else weighted(word),
                              "draws": drawn.taken()})
            steps[-1]["depth"] = repertoire.depth.tolist()
            steps[-1]["word"] = [bool(v) for v in repertoire.word]
            steps[-1]["sums"] = [weighted(c) for c in repertoire.codes]
            steps[-1]["keys"] = [weighted(c) for c in repertoire.keys]
        scripts.append({"name": name, "rules": rules, "steps": steps, "heard": int(repertoire.heard),
                        "words": int(repertoire.word.sum())})
    case["repertoire"] = scripts

    # what a Mochi is born with: the order of the table (one draw a trait), the generator on
    # some seeds and streams, and the traits of some seeds
    stream = int(SPEC["mind"]["traits"]["draw"]["stream"])
    seeded = []
    for seed, flow in ((7, stream), (0, 0), (0, stream), (1, stream), (2 ** 32 - 1, 77), (123456789, 5)):
        chance = Seeded(seed, flow)
        seeded.append({"seed": seed, "stream": flow, "state": f"{chance.state:016x}",
                       "uniform": [chance.uniform() for _ in range(5)]})
    case["traits"] = {"order": list(TRAITS), "tasted": [int(kind) for kind in TASTED], "stream": stream,
                      "bounds": {name: [float(rule["low"]), float(rule["high"])] for name, rule in TRAITS.items()},
                      "standard": standard(), "seeded": seeded,
                      "born": [{"seed": seed, "traits": traits_of(seed)}
                               for seed in (0, 1, 2, 3, 4, 7, 11, 12345, 2 ** 31 - 1, 2 ** 32 - 1)]}
    text = json.dumps(case).encode()
    (out / "coding.json.z").write_bytes(zlib.compress(text, 9))
    return {"file": "coding.json.z", "bytes": (out / "coding.json.z").stat().st_size,
            "cases": {k: len(v) for k, v in case.items() if isinstance(v, list)},
            "repertoire": [{"name": s["name"], "steps": len(s["steps"]), "words": s["words"]} for s in scripts]}


# -- the memory of heard words

class Scripted:
    """A repertoire and a memory of heard words that go through a script. Each step is kept with
    what the memory held after it; `met` counts the cases the script came through."""

    MET = ("bound", "stopped", "faded", "named", "gone", "gone_close", "gone_shift", "wanted", "reached", "shown",
           "taught")

    def __init__(self, takes: list, seed: int, rules: dict) -> None:
        import recall as memory
        from contract import EAR
        from repertoire import Repertoire

        self.takes, self.rules = takes, rules
        self.r = Repertoire(EAR.width, seed, **rules)
        self.r.rng = self.drawn = Drawn(self.r.rng)
        self.m = memory.Recall(self.r)
        self.told_of = Followed()
        self.r.follow.append(self.told_of)
        self.steps: list = []
        self.met = dict.fromkeys(self.MET, 0)
        gone = self.m.gone

        def went(k) -> None:
            w = self.m.window
            self.met["gone"] += 1
            self.met["gone_close"] += int(w is not None and w["k"] == k)
            self.met["gone_shift"] += int(w is not None and w["k"] > k)
            gone(k)

        self.m.gone = went

    def hear(self, which: int, shown, near: list) -> None:
        from contract import adapted

        taken = bool(self.r.hear(adapted(self.takes[which]).reshape(-1)))
        self.m.heard(shown, set(near))
        self.told_of.taken()
        self._after({"op": "hear", "take": which, "shown": shown, "near": near, "draws": self.drawn.taken(),
                     "taken": taken, "last": self.r.last})

    def forget(self) -> None:
        self.m.forget()
        self._after({"op": "forget"})

    def teach(self, k: int, tape, hold: float, paid: int) -> None:
        self.m.teach(k, tape, hold, paid)
        self.met["taught"] += 1
        self._after({"op": "teach", "k": k, "tape": np.asarray(tape).ravel().astype(int).tolist(), "hold": hold,
                     "paid": paid})

    def call(self, k: int, kind: int, tally: float) -> None:
        self.m.call(k, kind, tally)
        self.met["taught"] += 1
        self._after({"op": "call", "k": k, "kind": kind, "tally": tally})

    def live(self, answers, told: list, treat: bool, reached: bool, spoke: bool, fright: bool = False) -> None:
        """A moment in the order of the mind: the room's events, a treat, a fright, the sense,
        the answers."""
        m = self.m
        self.met["shown"] += int(bool(m.shown()["acts"]))
        m.happened(set(told))
        if treat:
            m.treat()
        if fright:
            m.fright()
        sense = weighted(m.read())
        self.met["wanted"] += int(m.wanted is not None)
        self.met["reached"] += int(reached and m.wanted is not None)
        m.moment(answers, reached, spoke)
        self._after({"op": "live", "answers": [int(v) for v in answers], "events": told, "treat": treat,
                     "fright": fright, "reached": reached, "spoke": spoke, "sense": sense})

    def _after(self, step: dict) -> None:
        from contract import SLOTS

        m = self.m
        shown, w, followed = m.shown(), m.window, m.followed()
        for did in ("bound", "stopped", "faded", "named"):
            self.met[did] += int(m.event == did)
        step["after"] = [
            DID[m.event], [shown["acts"].get(s, -1) for s in range(len(SLOTS))], int(shown["word"]),
            None if m.wanted is None else [int(m.wanted[0]), int(m.wanted[1]), float(m.wanted[2])],
            None if w is None else [int(w["k"]), len(w["answers"]), len(w["before"]),
                                    int(w["shown"]), int(w["paid"]), int(w["reached"])],
            followed, len(m.past), len(m.hold),
            weighted(np.concatenate([m.tape.ravel(), m.hold, m.paid.astype(float), m.name.ravel()])),
            weighted(m.read())]
        m.event = None
        self.steps.append(step)


def word_memory(out: pathlib.Path) -> dict:
    """The lines of `nursery/recall_check.py` with what each hears and what the memory holds
    after it, windows of answers with their stretches and tricks, and scripts of hearings,
    moments, treats and frights."""
    import contextlib
    import io
    import re

    import keeper
    import recall as memory
    import recall_check
    from contract import EAR, KINDS, SLOTS, adapted
    from repertoire import Repertoire

    takes: list = []      # every take the lines hear, as the word table holds it
    events: list = []     # what the memory held after a hearing, a treat, a fright, a silence, a tape read
    own = (keeper.Words.take, recall_check.Life.__init__, recall_check.Life.hear, recall_check.Life.tape,
           memory.Recall.treat, memory.Recall.forget, memory.Recall.fright)

    def held(m) -> dict:
        return {"event": m.event, "hold": m.hold.tolist(), "paid": [int(v) for v in m.paid],
                "sum": weighted(m.tape), "names": weighted(m.name)}

    def take(self, word):
        given = own[0](self, word)
        takes.append(given.reshape(-1).copy())
        return given

    def begun(self) -> None:
        own[1](self)
        self.repertoire.rng = Drawn(self.repertoire.rng)
        events.append({"at": "life"})

    def heard(self, word, shown=None):
        k = own[2](self, word, shown)
        r, m = self.repertoire, self.recall
        kind, shown, w = shown, m.shown(), m.window
        events.append({"at": "hear", "word": int(word), "take": len(takes) - 1, "draws": r.rng.taken(),
                       "shown": None if kind is None else int(kind),
                       "trace": int(k), "depth": r.depth.tolist(), "words": [bool(v) for v in r.word],
                       "acts": [shown["acts"].get(s, -1) for s in range(len(SLOTS))],
                       "wanted": None if m.wanted is None else [int(m.wanted[0]), int(m.wanted[1]), float(m.wanted[2])],
                       "window": None if w is None else [int(w["k"]), len(w["before"]), bool(w["shown"])],
                       **held(m)})
        return k

    def tape(self, k):
        text = own[3](self, k)
        m = self.recall
        events.append({"at": "tape", "trace": int(k), "text": text, "tape": m.tape[k].ravel().tolist(),
                       "bound": bool(m.bound(k)), **held(m)})
        return text

    def treated(self) -> None:
        own[4](self)
        events.append({"at": "treat", **held(self)})

    def silent(self) -> None:
        own[5](self)
        events.append({"at": "forget", **held(self)})

    def frightened(self) -> None:
        own[6](self)
        events.append({"at": "fright", **held(self)})

    (keeper.Words.take, recall_check.Life.__init__, recall_check.Life.hear, recall_check.Life.tape,
     memory.Recall.treat, memory.Recall.forget, memory.Recall.fright) = (
        take, begun, heard, tape, treated, silent, frightened)
    try:
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            failed = recall_check.main()
    finally:
        (keeper.Words.take, recall_check.Life.__init__, recall_check.Life.hear, recall_check.Life.tape,
         memory.Recall.treat, memory.Recall.forget, memory.Recall.fright) = own
    printed = [re.split(r" {2,}", line.rstrip()) for line in said.getvalue().splitlines() if line.strip()]
    if failed or any(len(parts) != 4 or parts[3] != "ok" for parts in printed[:-1]) or len(printed[-1]) != 1:
        raise RuntimeError("the reference's own lines of the word memory do not hold:\n" + said.getvalue())
    lines = [dict(zip(("what", "wanted", "got"), parts)) for parts in printed[:-1]]

    # windows of answers, and what a treat binds of them
    rng = np.random.default_rng(20261223)

    def window(length: int, lively: float) -> np.ndarray:
        answers = np.tile(memory.RESTING, (length, 1))
        for s, width in enumerate(SLOTS):
            change = rng.random(length) < lively
            answers[change, s] = rng.integers(width, size=int(change.sum()))
        return answers

    def marked(length: int, often: float) -> np.ndarray:
        marks = np.full((length, len(SLOTS)), -1)
        for s, width in enumerate(SLOTS):
            change = rng.random(length) < often
            marks[change, s] = rng.integers(width, size=int(change.sum()))
        return marks

    lengths = [0, 1, 3, 4, 5, 8, 11, 12, 23, 24, 25, 30] + [int(v) for v in rng.integers(1, 40, 12)]
    windows = [window(n, float(rng.choice([0.1, 0.4, 0.9]))) for n in lengths]
    stretches = [{"answers": w.tolist(), "out": memory.stretches(w).tolist()} for w in windows]
    tricks = []
    for n in [0, 1, 4, 7, 16, 22, 24, 25, 36, 52] + [int(v) for v in rng.integers(1, 53, 20)]:
        answers, marks = window(n, 0.5), marked(n, float(rng.choice([0.0, 0.02, 0.1])))
        tricks.append({"answers": answers.tolist(), "marks": marks.tolist(),
                       "out": memory.trick(answers, marks).tolist()})

    # a script by chance: hearings, moments, treats, frights, silences and what a keeper lays, on
    # a small repertoire
    long = Scripted(takes, 9, {"agree": 0.75, "fade": 0.97, "take": 0.2, "most": 2, "traces": 4})
    for _ in range(360):
        u = float(rng.random())
        if u < 0.08:
            which = int(rng.integers(len(takes)))
            shown = (3 + which) % len(KINDS) if rng.random() < 0.6 else None
            long.hear(which, shown, sorted({int(k) for k in rng.integers(len(KINDS), size=int(rng.integers(0, 3)))}))
        elif u < 0.10:
            long.forget()
        elif u < 0.13 and len(long.m.hold):
            k = int(rng.integers(len(long.m.hold)))
            if rng.random() < 0.5:
                long.teach(k, keeper.tape_of(rng), float(rng.uniform(0.6, 1.0)), int(rng.integers(1, 16)))
            else:
                long.call(k, int(rng.integers(len(KINDS))), float(rng.uniform(0.4, 1.0)))
        else:
            answers = window(1, 0.25)[0]
            acts = long.m.shown()["acts"]
            if acts and rng.random() < 0.6:       # it does what the tape shows
                answers = memory.RESTING.copy()
                for s, answer in acts.items():
                    answers[s] = answer
            told = [e for e, chance in (("hopped", 0.1), ("took", 0.05), ("dropped", 0.05)) if rng.random() < chance]
            if "took" in told and "dropped" in told:
                told.remove("dropped")
            treat = bool(rng.random() < 0.1)
            fright = bool(rng.random() < 0.05)
            long.live(answers, told, treat, bool(rng.random() < 0.08), bool(rng.random() < 0.08), fright)

    # a script by rule, on a repertoire of two traces that takes no word: a trace goes while its
    # own word's window is open, then one below the trace of the open window
    short = Scripted(takes, 9, {"agree": 0.75, "fade": 0.97, "take": 0.0, "most": 2, "traces": 2})
    first, second, third, fourth = 0, 3, 6, 8     # takes of four words that are unlike each other
    walk = memory.RESTING.copy()
    walk[0] = 2
    for which, moments in ((first, 2), (first, 1), (second, 2), (third, 2), (third, 1), (fourth, 3)):
        short.hear(which, None, [])
        for _ in range(moments):
            short.live(walk, [], False, False, False)
    short.live(walk, [], True, False, False)

    # a script by rule at the bounds of the rules, on a repertoire that takes no word
    edges = Scripted(takes, 9, {"agree": 0.75, "fade": 0.97, "take": 0.0, "most": 2, "traces": 4})
    rule, hand, ball, box = memory.RULES, KINDS.index("hand"), KINDS.index("ball"), KINDS.index("box")
    hop, turn, both = (memory.RESTING.copy() for _ in range(3))
    hop[2], turn[1], both[2], both[4] = 1, 0, 1, 1

    def taped(*rows) -> np.ndarray:
        tape = np.zeros((memory.BINS, sum(SLOTS)))
        for b, row in enumerate(rows):
            tape[b, np.asarray(memory.STARTS) + np.asarray(row)] = 1.0
        return tape

    def edge(held: bool, what: str) -> None:
        if not held:
            raise RuntimeError(f"the script edges of the word memory does not meet: {what}")

    # a word that holds neither acts nor a name wants the hand, and nothing with the hand in reach
    edges.hear(first, None, [hand])
    edge(edges.m.wanted is None, "a word wants nothing of the hand in reach")
    edges.live(walk, [], False, False, False)
    edges.hear(first, None, [ball])
    edge(edges.m.wanted is not None and edges.m.wanted[0] == hand, "a word that holds nothing wants the hand")
    edges.live(walk, [], False, False, False)
    # a word that names a kind wants it, and nothing with a thing of the kind in reach
    edges.call(0, ball, 0.9)
    edges.hear(first, None, [ball])
    edge(edges.m.wanted is None, "a word wants nothing of a named kind in reach")
    edges.live(walk, [], False, False, False)
    edges.hear(first, None, [box, hand])
    edge(edges.m.wanted is not None and edges.m.wanted[0] == ball, "a word wants the kind it names")
    edges.live(walk, [], False, False, False)
    # a treat at the last moment of the pay window binds
    edges.hear(second, None, [])
    for _ in range(int(rule["pay_window"])):
        edges.live(walk, [], False, False, False)
    edge(not edges.m.bound(1) and len(edges.m.window["answers"]) == int(rule["pay_window"]), "a full pay window")
    edges.live(walk, [], True, False, False)
    edge(edges.m.bound(1) and edges.m.window is None, "a treat at the end of the pay window binds")
    # under a shown tape the moments before the word are no part of the trick
    for _ in range(3):
        edges.live(turn, [], False, False, False)
    edges.hear(second, None, [])
    edge(edges.m.window["shown"] and len(edges.m.window["before"]) == int(rule["before"]), "a shown tape, moments before")
    for _ in range(3):
        edges.live(walk, [], False, False, False)
    edges.live(walk, [], True, False, False)
    edge(edges.m.paid[1] == 2, "a second paid window")
    # a word paid often keeps the most hold the floor allows
    edges.hear(third, None, [])
    edges.teach(2, taped(hop), 0.62, 14)
    edges.hear(third, None, [])
    edges.live(hop, [], False, False, False)
    edges.forget()
    edge(edges.m.hold[2] == float(rule["floor_most"]), "a hold at the floor's most")
    # a tape followed by half of its acts counts as followed
    edges.teach(2, taped(both), 0.9, 2)
    edges.hear(third, None, [])
    edges.live(hop, [], False, False, False)
    edge(edges.m.followed() == 0.5, "a tape followed by half")
    edges.forget()
    edge(abs(edges.m.hold[2] - 0.9 * float(rule["fade"])) < 1e-12, "a tape followed by half fades")
    # a fright with no word on the ear binds nothing
    rest, met = taped(memory.RESTING)[0], edges.met
    edges.live(walk, [], False, False, False, True)
    edge(met["stopped"] == 0, "a fright with no word on the ear")
    # a shouted word: the fright comes with no answer in the window, where a treat binds nothing
    edges.hear(fourth, None, [])
    edge(edges.m.wanted is not None and not edges.m.window["answers"], "a new word wants the hand")
    paid = met["bound"]
    edges.live(walk, [], True, False, False, True)
    edge(met["stopped"] == 1 and met["bound"] == paid and edges.m.bound(3) and edges.m.wanted is None
         and edges.m.paid[3] == 1 and (edges.m.tape[3] == rest).all()
         and edges.m.hold[3] == float(rule["gain"]), "a shouted word holds a stop")
    # the window is paid: neither a treat nor a second fright binds in it
    edges.live(walk, [], True, False, False, True)
    edge(met["stopped"] == 1 and met["bound"] == paid and edges.m.paid[3] == 1, "a paid window takes no second stop")
    # a fright at the last moment of the pay window binds
    edges.hear(fourth, None, [])
    for _ in range(int(rule["pay_window"])):
        edges.live(walk, [], False, False, False)
    edge(len(edges.m.window["answers"]) == int(rule["pay_window"]) and not edges.m.window["paid"], "a full pay window")
    edges.live(walk, [], False, False, False, True)
    edge(met["stopped"] == 2 and edges.m.paid[3] == 2 and edges.m.window is None
         and (edges.m.tape[3] == rest).all(), "a fright at the end of the pay window binds a stop")
    # a word that names a kind takes no stop
    edges.hear(first, None, [])
    edges.live(walk, [], False, False, False, True)
    edge(met["stopped"] == 2 and edges.m.named(0) == ball and not edges.m.bound(0), "a word that names a kind takes no stop")
    # a fright on a word that holds a trick moves every stretch toward the stop
    edges.hear(second, None, [])
    trick_ = edges.m.tape[1].copy()
    edge(edges.m.bound(1) and not (trick_ == rest).all(axis=1).any(), "a word that holds a trick")
    edges.live(walk, [], False, False, False, True)
    edge(met["stopped"] == 3 and np.allclose(edges.m.tape[1], trick_ + float(rule["rate"]) * (rest - trick_), atol=1e-15)
         and not np.array_equal(edges.m.tape[1], trick_), "a stop moves a trick toward rest")
    # a tape whose hold fell under what shows is cleared before the stop is taken
    edges.teach(2, taped(hop), 0.3, 1)
    edges.hear(third, None, [])
    edge(not edges.m.bound(2) and edges.m.tape[2].any(), "a tape that shows nothing")
    edges.live(walk, [], False, False, False, True)
    edge(met["stopped"] == 4 and (edges.m.tape[2] == rest).all() and edges.m.paid[2] == 2
         and abs(edges.m.hold[2] - (0.3 + float(rule["gain"]) * 0.7)) < 1e-12, "a faded tape is cleared before a stop")

    for name, script, wanted in (("long", long, [case for case in Scripted.MET if case != "gone_close"]),
                                 ("short", short, ("gone_close", "gone_shift", "bound")),
                                 ("edges", edges, ("bound", "stopped", "faded", "wanted", "taught"))):
        if not all(script.met[case] for case in wanted):
            raise RuntimeError(f"the script {name} of the word memory leaves a case unmet: {script.met}")
    scripts = [{"name": name, "rules": script.rules, "steps": script.steps, "met": script.met}
               for name, script in (("long", long), ("short", short), ("edges", edges))]

    record = {"lines": lines, "last": printed[-1][0], "takes": [hexed(t) for t in takes], "events": events,
              "stretches": stretches, "tricks": tricks, "scripts": scripts}
    (out / "recall.json.z").write_bytes(zlib.compress(json.dumps(record).encode(), 9))
    return {"file": "recall.json.z", "bytes": (out / "recall.json.z").stat().st_size, "lines": len(lines),
            "takes": len(takes), "events": len(events), "stretches": len(stretches), "tricks": len(tricks),
            "scripts": [{"name": s["name"], "steps": len(s["steps"]), **s["met"]} for s in scripts]}


# -- the memory of quirks

def quirk_memory(out: pathlib.Path) -> dict:
    """The lines of `nursery/quirk_check.py` with what each hears and what the memories hold
    after each of its steps: every stretch of moments lived, treat, delight and fright, every
    tape read and every showing."""
    import keeper
    import quirk_check
    import recall as memory
    from contract import KINDS, SLOTS

    takes: list = []      # every take the lines hear, as the word table holds it
    steps: list = []      # what the memories held after each step
    lines: list = []      # each line as the check states it
    life_ = quirk_check.Life
    own = (keeper.Words.take, life_.__init__, life_.live, life_.treat, life_.delight, life_.fright, life_.tape,
           life_.shows, memory.Recall.heard, quirk_check.Table.row)

    def held(life, at: str, **more) -> None:
        q, m = life.quirk, life.recall
        w = q.window
        followed = q.followed()
        steps.append({"at": at, **more, "event": q.event, "hold": q.hold.tolist(), "paid": [int(v) for v in q.paid],
                      "sum": weighted(q.tape), "since": int(q.since), "delighted": int(q.delighted),
                      "window": None if w is None else [int(w["k"]), len(w["answers"]), int(w["paid"])],
                      "followed": followed, "acts": [m.shown()["acts"].get(s, -1) for s in range(len(SLOTS))],
                      "sense": weighted(m.read()), "events": list(life.events)})

    def take(self, word):
        given = own[0](self, word)
        takes.append(given.reshape(-1).copy())
        return given

    def begun(self) -> None:
        own[1](self)
        self.repertoire.rng = Drawn(self.repertoire.rng)
        steps.append({"at": "life"})

    def lived(self, moments, given=memory.RESTING, events=(), spoke=False) -> None:
        own[2](self, moments, given, events, spoke)
        held(self, "live", moments=int(moments), answers=[int(v) for v in given], told=list(events),
             spoke=bool(spoke), eyes=[None if self.eyes[0] is None else int(self.eyes[0]), float(self.eyes[1])])

    def given(index: int, what: str):
        def call(self):
            eyes = [None if self.eyes[0] is None else int(self.eyes[0]), float(self.eyes[1])]
            took = own[index](self)
            held(self, what, took=took, eyes=eyes)
            return took
        return call

    def tape(self, k):
        text = own[6](self, k)
        held(self, "tape", kind=int(k), text=text, tape=self.quirk.tape[k].ravel().tolist(),
             bound=bool(self.quirk.bound(k)))
        return text

    def shows(self):
        text = own[7](self)
        held(self, "shows", text=text)
        return text

    def heard(self, shown=None, near=()):
        own[8](self, shown, near)
        r = self.repertoire
        steps.append({"at": "hear", "take": len(takes) - 1, "draws": r.rng.taken(), "trace": r.last,
                      "depth": r.depth.tolist(), "words": [bool(v) for v in r.word]})

    def row(self, what, must, found, ok) -> None:
        lines.append({"what": what, "wanted": must, "got": found, "ok": bool(ok)})
        own[9](self, what, must, found, ok)

    (keeper.Words.take, life_.__init__, life_.live, life_.treat, life_.delight, life_.fright, life_.tape,
     life_.shows, memory.Recall.heard, quirk_check.Table.row) = (
        take, begun, lived, given(3, "treat"), given(4, "delight"), given(5, "fright"), tape, shows, heard, row)
    try:
        import contextlib
        import io
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            failed = quirk_check.check()
    finally:
        (keeper.Words.take, life_.__init__, life_.live, life_.treat, life_.delight, life_.fright, life_.tape,
         life_.shows, memory.Recall.heard, quirk_check.Table.row) = own
    if failed or not all(line["ok"] for line in lines):
        raise RuntimeError("the reference's own lines of the memory of quirks do not hold:\n" + said.getvalue())
    last = said.getvalue().strip().splitlines()[-1]
    record = {"lines": lines, "last": last, "takes": [hexed(t) for t in takes], "steps": steps,
              "kinds": len(KINDS), "rules": {k: v for k, v in quirk_check.RULES.items()}}
    (out / "quirk.json.z").write_bytes(zlib.compress(json.dumps(record).encode(), 9))
    return {"file": "quirk.json.z", "bytes": (out / "quirk.json.z").stat().st_size, "lines": len(lines),
            "takes": len(takes), "steps": len(steps)}


# -- a made-up brain

class Made:
    """A brain of no learning, for the lives `made` and `made_plain`. A small brain's short life
    leaves rules of the mind unmet: two things of one kind on the map, a thing held out of view
    where the eye reports one, a surprise past the full one that neither the cap nor the boredom
    hides, a gain past the full one, an arousal above the rouse. This brain answers every call
    the mind makes so that each is met within a few moments.
    Its map holds what the eye reports in seven ways by turns, and things of its own beside them;
    its focus, its arousal, its gains and what its records say go through their cases by the
    moment's number; its answers for the body are drawn. The brain is its own map (`space`).
    The recorder tells it where the body stands and the place straight ahead of the head, a kind
    for its focus to rest on (`look_at`), the moments its body stays where it is (`still`) and
    answers to give at a moment in place of the drawn ones (`told`). With `held` in its plan it
    holds a recall memory of that consolidation, which no mind of these lives sets anew. With
    `map` "plain" its map holds what the eye reports as it reports it and its focus rests only
    where it is told to look; with `surprises` its surprise is the plan's at the moments named,
    at every thing it holds, and none at the others."""

    CHANCES = ((0.15, 0.15, 0.7), (0.3, 0.4, 0.3), (0.9, 0.1), (0.4, 0.3, 0.3), (0.5, 0.5), (0.93, 0.07))
    LEVELS = (0.0, 0.2, 0.39, 0.41, 0.8)        # the arousal, around the rouse of the life
    SURPRISES = (0.0, 0.6, 2.9, 3.1, 5.5)       # around the full surprise
    REACH = (0.0, 0.29, 0.31, 0.6)              # the focus from a thing, around the gene `near`
    SAID_FROM = (None, "said", "said", "heard", "heard", "babble", None)
    SPOTS = ((1.0, 0.8), (3.1, 2.3))            # where it holds two levers

    def __init__(self, seed: int, coding_: str, plan: dict) -> None:
        from cadence.space.map import Map
        from contract import CELLS, KINDS, LOOK, PLANE, SENSES, TUNED

        self.rng = np.random.default_rng((seed, 404))
        at, self.senses = 0, {}     # the senses it was composed on, each with its place in a row
        for name, width in (TUNED if coding_ == "tuned" else SENSES).items():
            if name not in plan.get("without", ()):
                self.senses[name] = slice(at, at + int(width))
                at += int(width)
        self.learner = types.SimpleNamespace(config=types.SimpleNamespace(temperature=0.25))
        self.decision_id = plan.get("pending")
        self.space = self
        # the cells lie where the library's map lays them
        self.centers = np.asarray(Map(PLANE, CELLS, units=len(KINDS), values=LOOK.widths).centers, dtype=float)
        self.surprise = (types.SimpleNamespace(last=np.zeros((1, len(self.centers))))
                         if plan.get("surprise", True) else None)
        self.arousal = types.SimpleNamespace(level=0.0) if plan.get("arousal", True) else None
        self.orienting = types.SimpleNamespace(gains=self.gains)
        if plan.get("held") is not None:
            self.recall = types.SimpleNamespace(consolidation=float(plan["held"]))
        self.bound = types.SimpleNamespace(said_from=[None])
        self.echoes = plan["genes"].get("repertoire", True)   # whether its records give back a heard sound
        self.plain = plan.get("map") == "plain"     # a map of what the eye reports and nothing more
        self.surprises = plan.get("surprises")      # the surprise at the moments named, by the moment
        self.focus = None
        self.kinds = len(KINDS)
        self.held: list = []      # what the map holds at this moment
        self.at = None            # the body's place, which the recorder tells
        self.ahead = None         # a place straight ahead of the head, which the recorder tells
        self.look_at = None       # a kind its focus rests on where the map holds one in view
        self.pair = False         # whether it holds two things of unlike kinds where it holds the hand
        self.unseen = False       # whether it holds the hand its focus rests on out of view
        self.still = False        # whether the body stays where it is at this moment
        self.told: dict = {}      # answers it gives at this moment, by the slot's name
        self.ear = None           # the last sound on its ear
        self.n = self.fresh = self.asked = 0

    def retune(self, temperature: float) -> None:
        self.learner.config.temperature = float(temperature)

    # -- the map

    def reset(self) -> None:
        self.held, self.fresh = [], 0

    def things(self) -> list:
        return self.held

    def moment(self, seen, lit) -> None:
        from contract import KIND, READINGS

        n, rng, held = self.n, self.rng, []
        self.n, self.fresh = n + 1, self.fresh + 1
        aim = (n + 1) % 6             # the focus: none at 0, far from every thing at 5
        twice = n % 5 == 3            # the moments it holds one thing twice at one place

        def step(length: float) -> np.ndarray:
            angle = rng.uniform(0.0, 2.0 * np.pi)
            return length * np.array([np.cos(angle), np.sin(angle)])

        def hold(kind, place, state, since, values) -> None:
            place = np.asarray(place, dtype=float)
            near = np.argsort(np.linalg.norm(self.centers - place, axis=1), kind="stable")
            cells = near[:1 + (n + len(held)) % 3]
            held.append({"kind": int(kind), "place": place, "cells": cells, "pieces": [cells],
                         "since": since, "state": state, "values": values})

        # at a room's first moment the map holds nothing
        for i, (kind, place, rows) in enumerate(seen if self.fresh > 1 else []):
            place = np.asarray(place, dtype=float)
            values = {name: int(np.argmax(rows[name])) for name in READINGS}
            if self.plain:            # as the eye reports it
                hold(kind, place, "seen", 0, values)
                continue
            if (n + i) % 4 == 1:      # a reading the map holds nothing of
                values[READINGS[(n + i) % len(READINGS)]] = None
            way = (n + i) % 7
            if way == 1:              # held beside the report, as near as one thing lies to its report
                hold(kind, place + step(0.1), "seen", 0, values)
            elif way == 2:            # held beside the report, farther than that
                hold(kind, place + step(0.3), "seen", 0, values)
            elif way == 3:            # held out of view where the eye reports it
                hold(kind, place, "held", 3, values)
            elif way == 6:            # held as another kind
                hold((kind + 1) % self.kinds, place, "seen", 0, values)
            else:
                hold(kind, place, "seen", 0, values)
            if way == 4:              # with a second of its kind out of view
                hold(kind, place + step(rng.uniform(0.25, 0.9)), "held", 5, dict(values))
            elif way == 5:            # with a second of its kind in view at its side
                hold(kind, place + step(0.12), "seen", 0, dict(values))
        if self.fresh > 1 and not self.plain:
            if self.fresh > 2:        # two levers out of view, in one order and the other by turns
                for spot in self.SPOTS[::1 if n % 2 else -1]:
                    hold(KIND["lever"], spot, "held", self.fresh, dict.fromkeys(READINGS, n % 6))
            if twice and held:        # one thing twice at one place: in view, and held with another look
                first = held[0]
                held.append({**first, "values": dict.fromkeys(READINGS, 3),
                             **({"state": "held", "since": 2} if first["state"] == "seen"
                                else {"state": "seen", "since": 0})})
            if aim in (0, 5) and self.ahead is not None:    # two things in view at one place ahead of the head
                for unit in (1, 4):
                    hold(KIND["mouse"], self.ahead, "seen", 0, dict.fromkeys(READINGS, unit))
            if n % 7 == 3:            # a kind known with no place
                held.append({"kind": KIND["radio"], "place": None, "cells": np.zeros(0, dtype=np.intp),
                             "pieces": [], "since": None, "state": "not known where",
                             "values": dict.fromkeys(READINGS)})
            if n % 11 == 5 and self.at is not None:     # a thing where the body stands
                hold(KIND["treat"], self.at.copy(), "held", 1, dict.fromkeys(READINGS, 2))
            if n % 13 == 6:           # a place that no cell holds
                hold(KIND["light"], np.array(self.SPOTS[0]) + 0.5, "held", 4, dict.fromkeys(READINGS, 1))
                held[-1]["cells"] = held[-1]["cells"][:0]
            hand = next((entry for entry in held if entry["kind"] == KIND["hand"] and entry["state"] == "seen"),
                        None)
            if self.pair and hand is not None:      # two things as near the hand as can be, the later kind first
                for kind in sorted((KIND["bell"], KIND["mouse"]), reverse=True):
                    hold(kind, hand["place"].copy(), "held", 2, dict.fromkeys(READINGS, 2))
        self.held = held

        placed = [entry for entry in held if entry["place"] is not None and len(entry["cells"])]
        if aim == 0 or self.plain:
            self.focus = None
        else:                         # at a thing (the one held twice, where one is), beside it, or far
            at = (np.array([9.0, 9.0]) if aim == 5 or not placed
                  else placed[0 if twice else n % len(placed)]["place"] + step(self.REACH[aim - 1]))
            # a focus at every third moment is one the map turned to (`turned`, sense "map")
            self.focus = types.SimpleNamespace(place=at, held=1 + (7 * n) % 45,
                                               salience=float(rng.uniform(0.0, 2.0)),
                                               sense="map" if n % 3 == 0 else "eyes", turned=n % 3 == 0)
        shown = next((entry for entry in placed if entry["kind"] == self.look_at and entry["state"] == "seen"), None)
        if shown is not None:         # the kind it was told to look at
            self.focus = types.SimpleNamespace(place=shown["place"].copy(), held=1 + n % 30, salience=1.0,
                                               sense="eyes", turned=False)
            if self.unseen and shown["kind"] == KIND["hand"]:     # held out of view where the eyes rest on it
                shown["state"], shown["since"] = "held", 1
        if self.surprise is not None:
            last = np.zeros((1, len(self.centers)))
            if self.surprises is not None:    # the plan's surprise of the moment at every thing
                for entry in placed:
                    last[0, entry["cells"]] = float(self.surprises.get(str(n), 0.0))
            else:
                for j, entry in enumerate(placed[:2]):
                    most = self.SURPRISES[(n + j) % len(self.SURPRISES)]
                    last[0, entry["cells"]] = most * np.linspace(1.0, 0.5, len(entry["cells"]))
            self.surprise.last = last
        if self.arousal is not None:
            self.arousal.level = self.LEVELS[n % len(self.LEVELS)]

    # -- the orienting, the moment, the records

    def gains(self, places) -> np.ndarray:
        """A gain a place, from under one to past two: one answer for a place within a moment."""
        places = np.asarray(places, dtype=float).reshape(-1, 2)
        wave = np.sin(places @ np.array([12.9898, 78.233]) + self.n) * 43758.5453
        return 0.5 + 3.0 * (wave - np.floor(wave))

    def live(self, observation, reward=None, rest=None) -> np.ndarray:
        from contract import ANSWER, SLOT

        rng = self.rng
        ear = np.asarray(observation["ear"], dtype=float).reshape(-1)
        if ear.any():
            self.ear = ear.copy()
        answers = np.array([rng.choice(len(chances), p=chances) for chances in self.CHANCES])
        if self.still:                # stay, turn nowhere
            answers[0], answers[1] = 1, 1
        for slot, answer in self.told.items():
            answers[SLOT[slot]] = ANSWER[slot][answer]
        change = rng.random()
        if self.focus is not None and change < 0.5:     # the focus is dropped, or held one moment more
            kept = self.focus
            self.focus = None if change < 0.2 else types.SimpleNamespace(
                place=kept.place.copy(), held=kept.held + 1, salience=kept.salience, sense=kept.sense,
                turned=False)
        return answers

    def say(self, observation) -> np.ndarray:
        from contract import EAR

        way, self.asked = self.asked % len(self.SAID_FROM), self.asked + 1
        sound = np.zeros(EAR.width)
        if way == 3 and self.echoes and self.ear is not None:     # a sound it heard
            sound = 0.8 * self.ear
        elif way not in (0, 2):       # a sound of a few bands; at 0 and 2 the records hold none
            sound[self.rng.choice(EAR.width, 6, replace=False)] = self.rng.choice([-1.0, -0.5, 0.25, 0.75], 6)
        self.bound.said_from = [] if way == 6 else [self.SAID_FROM[way]]
        return sound[None]


class Hand:
    """A player's hand that moves by rule, for the lives of the made-up brain. It comes before
    the eyes at the distances of a script, so that each rule of the heart is met in one pass: a
    fright, a fast hand too soon after one, a hand that leaves, one that passes beside the body,
    one that stops out of range, a hit with the hand close, a calm hand near the body before and
    after the wait is over, a stroke and a treat. At the steps `point` it lies at a toy in view
    and the made-up brain is told to look at that toy; at the steps `show` it lies there and the
    brain is told to look at the hand, at `show` with `two` with two things of unlike kinds held
    at the hand's own place, at `show` with `held` with the hand held out of view on its map.
    The recorder says the word of what the hand showed as it shows it
    and at set moments after (`word`). One step is taken after each moment and tells where the
    hand is at the next."""

    START = 2       # the moment of the first step
    # what the hand does: `ahead` and `turned` with the metres from the body, `turned` with the
    # radians off the head's direction as well, `creep` with the metres it moves toward the body,
    # `leave` with the metres it moves straight away from it
    SCRIPT = (
        ("ahead", 1.5), ("ahead", 0.45), ("ahead", 1.5), ("ahead", 0.45), ("none",), ("stroke",), ("treat",),
        ("none",), ("none",), ("ahead", 1.3), ("ahead", 0.6), ("ahead", 0.25), ("ahead", 0.6), ("ahead", 0.17),
        ("none",), ("point",), ("point",), ("point",), ("point",), ("none",), ("ahead", 0.5),
        ("turned", 0.5, 0.6), ("ahead", 1.6), ("ahead", 0.85), ("none",), ("none",), ("ahead", 1.0),
        ("ahead", 0.6), ("none",), ("point",), ("point",), ("point",), ("point",), ("point",), ("none",),
        ("stroke",), ("treat",), ("none",), ("ahead", 0.6), ("keep",), ("keep",), ("keep",), ("creep", 0.04),
        ("creep", 0.02), ("leave", 0.26), ("ahead", 1.25), ("keep",), ("none",), ("show",), ("show", "held"),
        ("show", "two"), ("show", "two"), ("none",))
    PASSED = {27: 3}        # the moments the room is said to have run before the moment after a step
    # the steps the body stays where it is at, so that the script's distances hold. After the
    # last step no hand is in the room, and the body stays: what the hand showed last is kept
    # for as long as the contract says, and for no moment more
    STILL = frozenset([*range(-1, 4), *range(8, 14), *range(19, 24), *range(25, 28), *range(36, 70)])

    # the word of a shown thing is said this many moments after the hand showed it, and once
    # more at the last moment it counts (the contract's `name_before`)
    SAID_AFTER = (0, 5)

    def __init__(self, more=()) -> None:
        """`more` are steps after the script's."""
        self.script = self.SCRIPT + tuple(tuple(step) for step in more)
        self.at: np.ndarray | None = None
        self.showed: int | None = None      # the kind the hand showed last
        self.said: set = set()              # the words said of it, by the moments since

    def still(self, t: int) -> bool:
        return t - self.START in self.STILL

    def word(self, pointed, moved: bool) -> str | None:
        """Whether the word of the thing the hand showed is said after this moment, and when:
        `once` as the hand shows it, `after` a few moments later, `last` at the last moment the
        mind keeps what was shown, `late` a moment after that, `moved` after a change of room.
        `pointed` is what the mind keeps of the showing."""
        from contract import SPEC

        last = int(SPEC["mind"]["recall"]["name_before"])
        if pointed is None:
            if self.showed is None:
                return None
            self.said = set()
            return "moved" if moved else "late"
        kind, since = int(pointed[0]), int(pointed[1])
        if kind != self.showed or (since == 0 and self.said - {0}):     # another thing, or shown again
            self.showed, self.said = kind, set()
        if since in (*self.SAID_AFTER, last) and since not in self.said:
            self.said.add(since)
            return "once" if since == 0 else "last" if since == last else "after"
        return None

    def step(self, t: int, room, brain) -> int:
        """The step after the moment `t`. Gives the moments the room is said to run before the
        next one."""
        from contract import KIND
        from keeper import TOYS

        number = t - self.START
        do = self.script[number] if 0 <= number < len(self.script) else ("none",)
        body, way = np.asarray(room.at, dtype=float), float(room.heading + room.head)
        brain.look_at, brain.pair, brain.unseen = None, False, False
        if do[0] in ("ahead", "turned"):
            angle = way + (do[2] if do[0] == "turned" else 0.0)
            self.at = body + do[1] * np.array([np.cos(angle), np.sin(angle)])
        elif do[0] in ("creep", "leave") and self.at is not None:
            to = body - self.at
            metres = do[1] if do[0] == "creep" else -do[1]
            self.at = self.at + metres * to / max(float(np.linalg.norm(to)), 1e-9)
        elif do[0] in ("point", "show"):
            toys = [thing for thing in room.things.values() if thing.kind in TOYS and not thing.held]
            toys = [thing for thing in toys if room.visible(thing.at[None])[0]]
            if toys:
                toy = min(toys, key=lambda thing: float(np.linalg.norm(thing.at - body)))
                self.at = toy.at + np.array([0.05, 0.0])
                brain.look_at = KIND[toy.kind] if do[0] == "point" else KIND["hand"]
                brain.pair, brain.unseen = do[1:] == ("two",), do[1:] == ("held",)
            else:
                self.at = None
        elif do[0] == "none":
            self.at = None
        elif do[0] in ("stroke", "treat"):
            room.message(do[0])
        room.message("hand", pos=None if self.at is None else self.at.copy())
        return self.PASSED.get(number, 1)


# -- a life

def roomed(sensed, passed: int = 1):
    """What the room sensed, at the precision the physical room gives it, after `passed`
    moments of the room."""
    for name in ("rays", "touch", "body", "needs", "since", "raw_needs"):
        setattr(sensed, name, single(getattr(sensed, name)))
    sensed.head = float(np.float32(sensed.head))
    sensed.pay = {part: float(np.float32(value)) for part, value in sensed.pay.items()}
    for thing in sensed.seen:
        thing["place"], thing["look"] = single(thing["place"]), single(thing["look"])
    sensed.passed = int(passed)
    return sensed


def life(out: pathlib.Path, name: str, a) -> dict:
    """One life of the reference mind, written as `name`.life. The loop is the one of
    `nursery/life.py`."""
    from compose import compose
    from contract import (ANSWER, EAR, KIND, MOMENT, READINGS, SENSES, SLOT, SLOTS, TASTED, TUNED, adapted,
                          look_rows, made_up)
    from contract import born as traits_of
    from flat import CARRY, STOCK, Flat
    from keeper import TOYS, Keeper
    from mind import FANCY, FRIGHT, LIKING, ORIENT, PLAYERS_PAY, QUIRK_TOYS, RULES, TRUST, Mind
    from mother import Mother
    from recall import NAMELESS, RESTING, STARTS

    plan = LIVES[name]
    led, coding_, genes = plan["mode"] == "led", plan["coding"], plan["genes"]
    made = plan.get("brain") == "made"
    seed = plan.get("seed", a.seed)
    moments = a.moments if a.moments else plan["moments"]
    rows_every = plan.get("rows", a.rows_every)
    room_every = -(-moments // plan["rooms"])
    moves = set(plan["moves"]) if "moves" in plan else set(range(room_every, moments, room_every))
    widths = TUNED if coding_ == "tuned" else SENSES
    turns = plan.get("passed", [1])
    lifts, hits, says = set(plan.get("lifts", ())), plan.get("hits", {}), plan.get("says", {})
    treats, scolds, gives = set(plan.get("treats", ())), set(plan.get("scolds", ())), set(plan.get("gives", ()))
    acted = plan.get("acts", {})
    puts, needs_after = plan.get("puts", {}), plan.get("needs_after", {})
    knocks, rings = plan.get("knocks", {}), plan.get("rings", {})
    whys = [*ORIENT["events"], "word", "knock", "new"]     # what takes the head, as the record numbers it
    stay, let_go = ANSWER["drive"]["stay"], ANSWER["mouth"]["let go"]
    script = Hand(plan.get("hand_more", ())) if plan.get("hand") else None

    brain = Made(seed, coding_, plan) if made else compose(seed, "small", coding_)
    if plan["temperature"] is not None:
        brain.retune(temperature=plan["temperature"])
    taken_senses = [sense for sense in widths if sense in brain.senses]

    def consolidation():
        """The consolidation of the brain's recall memory, None for a brain with none."""
        kept_ = getattr(getattr(brain, "recall", None), "consolidation", None)
        return None if kept_ is None else float(kept_)

    def put(room, kind: str, metres, radians: float = 0.0) -> None:
        """A thing of `kind` moved `metres` from the body and `radians` off its heading, or to
        the body's mouth where `metres` is "mouth"; laid there where the room holds none."""
        radius = float(STOCK[kind][0])
        if metres == "mouth":
            place = room.mouth_at(radius)
        else:
            angle = float(room.heading) + float(radians)
            place = room.at + float(metres) * np.array([np.cos(angle), np.sin(angle)])
        thing = next((thing for thing in room.things.values() if thing.kind == kind), None)
        if thing is None:
            room.add(kind, place)
        else:
            room.message("move", id=thing.id, pos=place)

    def furnished(number: int, needs):
        room = Flat(seed + 1000 * number, day=30.0)
        if plan.get("furnish", True):
            room.furnish(3)
        if plan.get("body") is not None:
            room.at, room.heading = np.array(plan["body"][:2], dtype=float), float(plan["body"][2])
        for kind, *where in plan.get("lay", ()):
            put(room, kind, *where)
        room.need = np.array(needs, dtype=float)
        if plan.get("handed"):
            room.handed = plan["handed"][number % len(plan["handed"])]
        return room

    room = furnished(0, plan["needs"])
    consolidated = [consolidation()]
    # the records were lived at the brain's own arousal threshold while lying (`sleep_calm` 0)
    # unless a life says otherwise: the replay's genes say the same (mind/tests/replay.rs)
    mind = Mind(brain, room, seed=seed, traits=traits_of(seed) if plan.get("traits") else None,
                **{"sleep_calm": 0.0, **genes})
    consolidated.append(consolidation())
    if consolidated[1] != (consolidated[0] if None in (consolidated[0], mind.gene["consolidation"])
                           else float(mind.gene["consolidation"])):
        raise RuntimeError("the recorder reads the rule of the consolidation otherwise than the mind")
    trait = {key: ([float(v) for v in value] if key == "taste" else float(value)) for key, value in mind.trait.items()}
    own_take = float(mind.repertoire.take)      # the contract's chance times the trait `keen`
    if own_take != float(RULES["repertoire"]["take"]) * trait["keen"] or mind.trust != min(
            1.0, TRUST["start"] * trait["bold"]):
        raise RuntimeError("the recorder reads the traits `keen` and `bold` otherwise than the mind")
    if plan["take"] is not None:
        mind.repertoire.take = plan["take"]
    if plan.get("take_times") is not None:
        mind.repertoire.take *= float(plan["take_times"])
    # a fast hand's bound and the moments of a start, for this Mochi
    fast_from = FRIGHT["speed"] / trait["jumpy"]
    start_for = int(round(mind.gene["startle"] * trait["jumpy"]))
    if plan.get("traces") is not None:
        mind.repertoire.traces = int(plan["traces"])
    pending = bool(mind.pending)
    home = brain.space
    cols = Columns()
    tally = {"moments": 0, "hearings": 0, "taken": 0, "moves": 0, "rests": 0, "asleep": 0, "said": {},
             "full_rows": 0, "paid_moments": 0, "curious_moments": 0, "focused": 0, "attended": 0,
             "retunes": 0, "roused": 0, "say_sources": {}, "words_drawn": 0, "recite_draws": 0,
             # moments that met: two things of one kind at unlike distances; the later of them the
             # nearer; a thing where the body stands; an entry of the map with no place or no cell;
             # a surprise past the full one; a gain past the full one; an arousal above the rouse
             # with a word on the ear; the eyes on one of two things equally far
             "twins": 0, "later_nearer": 0, "at_body": 0, "unplaced": 0, "past_surprise": 0,
             "past_gain": 0, "above_rouse": 0, "equal": 0, "hands": [],
             # the heart. Moments with the hand in view; frights; a hand fast toward the body and
             # near it too soon after a fright; one fast toward it that stops out of range; one
             # fast beside it; one that is fast over one moment and not over those the room ran;
             # a fright at the first moment one may come again. Then a calm hand near the body:
             # counted; too soon after a fright; out of range; near and not calm; at the first
             # moment it counts again. A hit with the hand close, a hit with it elsewhere, the
             # events, moments the mood stood at an end of its range, moments of more than one
             # moment of the room with the hand in view at both ends
             "hand_seen": 0, "frights": 0, "fright_early": 0, "fright_far": 0, "beside": 0, "slowed": 0,
             "fright_tie": 0, "company": 0, "company_early": 0, "company_far": 0, "company_fast": 0,
             "company_tie": 0, "company_leaving": 0, "hurt": 0, "hit_far": 0, "hit_between": 0,
             "events": dict.fromkeys(EVENTS, 0), "mood_end": 0,
             "passed_over": 0,
             # the hand takes the body off the floor: moments the room told of it; a fright of
             # it alone; one sooner after a fright than a fast hand frightens; one at the moment
             # of a fast hand's fright; a lift at a trust that takes no fright of it; a lift at
             # the trust the contract names
             "lifts": 0, "lift_fright": 0, "lift_early": 0, "lift_both": 0, "lift_calm": 0, "lift_tie": 0,
             # a sharp sound: those told; frights of one alone; those of one told ahead of a
             # change of room, which come at the first moment of the other room; those with no
             # hand in view; those at the first moment a fright may come again; sharp sounds
             # sooner after a fright than that, which frighten no one, and those among them at
             # the last such moment; a sharp sound at the moment of a fast hand's fright, and one
             # at the moment of a lift's
             "scolds": 0, "scold_fright": 0, "scold_moved": 0, "scold_alone": 0, "scold_tie": 0,
             "scold_early": 0, "scold_last": 0, "scold_both": 0, "scold_lift": 0,
             # the body's start: moments a fright stopped the body; those at which the stop
             # changed the drive, the hop and the mouth; frights that came while it was stopped;
             # stopped moments at which it held a thing its answer kept, and the moments after
             # them at which the room told that it fell; stopped moments asleep
             "starts": 0, "start_drive": 0, "start_hop": 0, "start_mouth": 0, "start_again": 0,
             "start_held": 0, "start_dropped": 0, "start_asleep": 0,
             # the pay the brain learns from: moments the player's parts are another number
             # than the total, so that the gene `taught_by` decides it; with that gene at
             # "player", moments more than one of those parts paid and moments their sum is
             # another number than the parts added one after another. Then the moments the total
             # is another number than its parts added one after another
             "taught_apart": 0, "taught_parts": 0, "taught_carried": 0, "total_carried": 0,
             # the memory of heard words. What a keeper laid; what the memory did, as the view
             # tells it; moments a word wanted a thing, wanted the hand, and reached what it
             # wanted; moments the sense showed acts; traces that went, with a word's window
             # moved down or closed by it; what each treat met. Then the hand that shows a
             # thing: moments the mind held what was shown; words the recorder said of it at
             # once, a few moments after, at the last moment it counts, a moment too late and
             # after a change of room, each with the hearings among them that named the thing;
             # and hearings with another word on the ear
             "laid": 0, "bound": 0, "stopped": 0, "faded": 0, "named": 0, "wanted": 0, "wanted_hand": 0,
             "reached": 0, "shown": 0, "gone": 0, "gone_shift": 0, "gone_close": 0, "treat_met": {},
             # a fright and the word on the ear: what each fright met with the gene `recall`
             # on. Stops bound with no moment since the word (a shouted word); over a tape
             # that showed a trick; over a stop; at a hand's fright; at a sharp sound's alone.
             # Hearings of a word that holds a stop, and moments the sense showed a body at
             # rest in every slot for such a word. Frights whose word's window the treat of
             # the same moment paid
             "fright_met": {}, "stop_shout": 0, "stop_trick": 0, "stop_again": 0, "stop_hand": 0,
             "stop_sound": 0, "stop_heard": 0, "stop_shown": 0, "fright_paid": 0,
             # what it was born with. Moments a hand in range, at a time a fright may come,
             # neared at a speed between the bound for this Mochi and the bound for the Mochi
             # the nursery schools; frights whose start lasts another number of moments than
             # the gene names; moments a stroke, a treat or a calm hand moved the trust, and
             # moments a fright or a hit with the hand close did; moments the pay of
             # curiosity is another number than with every taste at 1; hearings at which the
             # chance drew between the chance of this Mochi and the chance at a `keen` of 1
             "jumpy_decided": 0, "start_other": 0, "trust_gains": 0, "trust_losses": 0, "tasted": 0,
             "keen_decided": 0,
             "pointed": 0, "said_of": {}, "named_of": {}, "over_a_word": 0,
             # moments the eyes rested on the hand itself: all; those at which the hand showed
             # a thing; those with the hand held out of view and a thing within its range; those
             # with no thing it could show within range; those with more than one; those with
             # two of unlike kinds as near as each other and nearest
             "on_hand": 0, "hand_shows": 0, "hand_unseen": 0, "hand_alone": 0, "hand_choice": 0,
             "hand_tie": 0,
             # the memory of quirks: what it did, as the view tells it; quirks made by a second
             # delight; windows of a quirk that opened, and treats or delights that paid one;
             # moments the sense showed a quirk; treats with a word on the ear and a toy in
             # reach of a quirk, which bind none
             "quirk_bound": 0, "quirk_own": 0, "quirk_stopped": 0, "quirk_faded": 0, "quirk_made": 0,
             "quirk_shows": 0, "quirk_paid": 0, "quirk_sense": 0, "quirk_worded": 0,
             # the eyes drawn to a wanted kind, and those moments at which the focus chose
             # another thing
             "sought": 0, "sought_over": 0,
             # the orienting reflex: moments a room event, a word, a knock and the brain's own
             # turn to what is new took the head; moments a sudden thing held the eyes; sources
             # worn off; sounds of its own doing; knocks given
             "orient_event": 0, "orient_word": 0, "orient_knock": 0, "orient_new": 0, "orient_held": 0,
             "orient_worn": 0, "orient_own": 0, "knocks": 0,
             # the liking: treats, delights and frights that moved a taste; moments a taste lay
             # away from the born one, so that the pull back moved it
             "like_treat": 0, "like_delight": 0, "like_fright": 0, "like_back": 0,
             # the fancy, at the moments it was due: a word wanted a thing; a word on the ear;
             # calm; lying; a thing in the mouth; a fancy that fired, one on a tie of tastes, and
             # none for want of a liked toy; and moments the toy it likes best lay within reach
             "fancy_wanted": 0, "fancy_word": 0, "fancy_calm": 0, "fancy_lying": 0, "fancy_mouth": 0,
             "fancy_fired": 0, "fancy_tie": 0, "fancy_none": 0, "fancy_near": 0}

    # the mind's chance, and the numbers its call was drawn on
    mind.rng = own = Drawn(mind.rng)
    mind.repertoire.rng = words = Drawn(mind.repertoire.rng)
    normals = np.random.default_rng((seed, 6)).normal(size=(6, EAR.bands))
    if not np.array_equal(adapted(EAR.code(made_up(np.random.default_rng((seed, 6))))), mind.call):
        raise RuntimeError("the call is not the made-up sound of the seed")
    cols.put("call_normals", "f64", normals)
    cols.put("call", "f64", mind.call)
    if plan.get("trust") is not None:
        mind.trust = float(plan["trust"])
    if plan.get("mood") is not None:
        mind.mood = float(plan["mood"])

    heard_codes: list = []        # the code of each hearing as the brain takes it
    said_codes: list = []         # the code of each utterance
    told: dict = {}               # what the mind told the room at this moment
    calls: dict = {}              # the calls on the brain in `decide`

    def watch(room):
        set_head, curiosity = room.set_head, room.curiosity

        def head(bearing):
            told["head"] = float(bearing)
            set_head(bearing)

        def curious(amount):
            told["curiosity"] = float(amount)
            curiosity(amount)

        room.set_head, room.curiosity = head, curious

    def kept() -> None:
        """The repertoire after a hearing."""
        r = mind.repertoire
        cols.put("rep_n", "u8", len(r.codes))
        cols.put("rep_heard", "i32", r.heard)
        cols.put("rep_last", "i8", -1 if r.last is None else r.last)
        cols.put("rep_depth", "f64", r.depth)
        cols.put("rep_word", "u8", r.word.astype(int))
        cols.put("rep_sum", "f64", [weighted(c) for c in r.codes])
        cols.put("rep_key", "f64", [weighted(c) for c in r.keys])

    def marks_of(lived) -> int:
        """One number of the answers and the marked acts of some moments."""
        return sum((i + 1) * (s + 2) * (3 * (int(answers[s]) + 1) + 11 * (int(marks[s]) + 1))
                   for i, (answers, marks) in enumerate(lived) for s in range(len(SLOTS)))

    def remembered(event, every: bool) -> None:
        """The memory of heard words: what it did (`event`), what its sense shows, the word on
        the ear and what it wants, and what it keeps (trace by trace where `every`)."""
        m = mind.recall
        shown, wanted, w = m.shown(), m.wanted, m.window
        cols.put("rc_event", "u8", DID[event])
        cols.put("rc_acts", "i8", [shown["acts"].get(s, -1) for s in range(len(SLOTS))])
        cols.put("rc_word", "u8", int(shown["word"]))
        cols.put("rc_wanted", "i8", -1 if wanted is None else wanted[0])
        if wanted is not None:
            cols.put("rc_left", "i32", wanted[1])
            cols.put("rc_tally", "f64", wanted[2])
        cols.put("rc_window", "i8", -1 if w is None else w["k"])
        if w is not None:
            followed = m.followed()
            cols.put("rc_rows", "u8", len(w["answers"]))
            cols.put("rc_before", "u8", len(w["before"]))
            cols.put("rc_flags", "u8", int(w["shown"]) | int(w["paid"]) << 1 | int(w["reached"]) << 2
                     | int(followed is not None) << 3)
            cols.put("rc_followed", "f64", 0.0 if followed is None else followed)
            cols.put("rc_marks", "i32", [marks_of(zip(w["answers"], w["marks"])), marks_of(w["before"])])
        cols.put("rc_past", "u8", len(m.past))
        cols.put("rc_past_marks", "i32", marks_of(m.past))
        cols.put("rc_n", "u8", len(m.hold))
        cols.put("rc_all", "f64", weighted(np.concatenate(
            [m.tape.ravel(), m.hold, m.paid.astype(float), m.name.ravel()])))
        cols.put("rc_every", "u8", int(every))
        if every:
            for k in range(len(m.hold)):
                cols.put("rc_tape", "f64", weighted(m.tape[k]))
                cols.put("rc_hold", "f64", m.hold[k])
                cols.put("rc_paid", "i32", m.paid[k])
                cols.put("rc_name", "f64", weighted(m.name[k]))

    def quirked(event, every: bool) -> None:
        """The memory of quirks: what it did (`event`) and the kind it did it to, the kind whose
        quirk shows and its acts, the quirk that shows, the two counts of moments, and what it
        keeps (kind by kind where `every`)."""
        q = mind.quirk
        if q is None:
            return
        shown = q.shown()
        cols.put("qk_event", "u8", QUIRK_DID[event])
        cols.put("qk_at", "i8", -1 if q.at is None else q.at)
        cols.put("qk_kind", "i8", -1 if shown["kind"] is None else shown["kind"])
        cols.put("qk_acts", "i8", [shown["acts"].get(s, -1) for s in range(len(SLOTS))])
        w = q.window
        cols.put("qk_window", "i8", -1 if w is None else w["k"])
        if w is not None:
            followed = q.followed()
            cols.put("qk_rows", "u8", len(w["answers"]))
            cols.put("qk_flags", "u8", int(w["paid"]) | int(followed is not None) << 1)
            cols.put("qk_followed", "f64", 0.0 if followed is None else followed)
            cols.put("qk_marks", "i32", marks_of(zip(w["answers"], w["marks"])))
        cols.put("qk_since", "i32", q.since)
        cols.put("qk_delighted", "i32", q.delighted)
        cols.put("qk_all", "f64", weighted(np.concatenate([q.tape.ravel(), q.hold, q.paid.astype(float)])))
        cols.put("qk_every", "u8", int(every))
        if every:
            for k in range(len(q.hold)):
                cols.put("qk_tape", "f64", weighted(q.tape[k]))
                cols.put("qk_hold", "f64", q.hold[k])
                cols.put("qk_paid", "i32", q.paid[k])

    hear, inside = mind.hear, {"hear": False, "treated": False, "stopped": False}

    def stop_of(k) -> bool:
        """Whether the tape of a trace holds a stop: a body at rest in every stretch it holds."""
        held_ = mind.recall.tape[k]
        held_ = held_[held_.any(axis=1)]
        return bool(len(held_)) and all(int(row[start:start + width].argmax()) == RESTING[s]
                                        for row in held_ for s, (start, width) in enumerate(zip(STARTS, SLOTS)))

    def hearing(code):
        code = np.asarray(code, dtype=float).reshape(-1)
        inside["hear"] = True
        try:
            taken = bool(hear(code))
        finally:
            inside["hear"] = False
        cols.put("tag", "u8", T_HEAR)
        cols.put("hear_code", "f32", code)
        cols.put("hear_taken", "u8", int(taken))
        draws = words.taken()
        if draws and mind.gene["repertoire"]:      # the chance of this Mochi, and the chance at a `keen` of 1
            r = mind.repertoire
            through = draws[0] < min(1.0, r.take * r.depth[r.last] ** 2)
            plainly = draws[0] < min(1.0, r.take / trait["keen"] * r.depth[r.last] ** 2)
            if taken and not through:
                raise RuntimeError("the recorder reads the chance of a word otherwise than the repertoire")
            if through and not plainly:     # the chance of this Mochi let the sound through
                tally["keen_decided"] += int(taken)
            elif plainly and not through:   # the other chance would have: whether a word had been made of it
                others = np.flatnonzero(r.word)
                tally["keen_decided"] += int(len(others) < r.most or r.depth[others].min() < r.depth[r.last])
        open_ = mind.recall.window
        tally["stop_heard"] += int(open_ is not None and open_["shown"] and stop_of(open_["k"]))
        cols.put("hear_draws_n", "u8", len(draws))
        cols.put("hear_draws", "f64", draws)
        cols.put("hear_sum", "f64", weighted(mind.heard[0]))
        heard_codes.append(mind.heard[0].reshape(-1).copy())
        kept()
        remembered(mind.recall.event, True)
        tally["hearings"] += 1
        tally["taken"] += int(taken)
        return taken

    mind.hear = hearing

    # what a keeper lays into the memory: a sound for the repertoire, then a tape or a name
    laid: dict = {}
    heard_by, teach, call = mind.repertoire.hear, mind.recall.teach, mind.recall.call

    def lain(code, key=None):
        if inside["hear"]:
            return heard_by(code, key)
        code = single(np.asarray(code, dtype=float).reshape(-1))    # at the precision of a heard code
        taken = bool(heard_by(code))
        laid.update(code=code, taken=taken, draws=words.taken())
        return taken

    def lay(k: int, tape=None, hold=None, paid=None, kind=None, tally_=None) -> None:
        if not laid or mind.repertoire.last != k:
            raise RuntimeError("a keeper lays a tape or a name on the trace of the sound it laid")
        cols.put("tag", "u8", T_LAY)
        cols.put("lay_code", "f32", laid["code"])
        cols.put("lay_taken", "u8", int(laid["taken"]))
        cols.put("lay_draws_n", "u8", len(laid["draws"]))
        cols.put("lay_draws", "f64", laid["draws"])
        cols.put("lay_k", "u8", k)
        cols.put("lay_named", "u8", int(tape is None))
        if tape is None:
            cols.put("lay_kind", "u8", kind)
            cols.put("lay_tally", "f64", tally_)
        else:
            cols.put("lay_tape", "u8", np.asarray(tape, dtype=float).ravel())
            cols.put("lay_hold", "f64", hold)
            cols.put("lay_paid", "i32", paid)
        kept()
        remembered(mind.recall.event, True)
        laid.clear()
        tally["laid"] += 1

    def tape_laid(k, tape, hold, paid) -> None:
        teach(k, tape, hold, paid)
        lay(int(k), tape=tape, hold=float(hold), paid=int(paid))

    def called(k, kind, tally_=1.0) -> None:
        call(k, kind, tally_)
        lay(int(k), kind=int(kind), tally_=float(tally_))

    mind.repertoire.hear, mind.recall.teach, mind.recall.call = lain, tape_laid, called

    # what the tally counts of the memory
    gone, treat, stop = mind.recall.gone, mind.recall.treat, mind.recall.fright

    def went(k) -> None:
        w = mind.recall.window
        tally["gone"] += 1
        tally["gone_close"] += int(w is not None and w["k"] == k)
        tally["gone_shift"] += int(w is not None and w["k"] > k)
        gone(k)

    def treated() -> None:
        m = mind.recall
        w = m.window
        if w is None:
            met = "no word on the ear"
        elif w["paid"]:
            met = "a window paid before"
        elif not w["answers"]:
            met = "no moment since the word"
        elif len(w["answers"]) > m.rule["pay_window"]:
            met = "a late treat"
        elif m.named(w["k"]) is not None:
            met = "a word that names a kind"
        elif w["reached"]:
            met = "the wanted thing reached"
        else:
            acts = any((marks >= 0).any() for marks in w["marks"])
            met = ("bound: " + ("the first window" if not m.bound(w["k"]) else "a later window") + ", "
                   + ("marked acts" if acts else "the way it moved" if w["shown"]
                      else "the way it moved, from ahead of the word"))
        tally["treat_met"][met] = tally["treat_met"].get(met, 0) + 1
        inside["treated"] = met.startswith("bound")
        treat()

    def frightened() -> None:
        m = mind.recall
        w = m.window
        if w is None:
            met = "no word on the ear"
        elif w["paid"]:
            met = "a window paid before"
            tally["fright_paid"] += int(inside["treated"])
        elif len(w["answers"]) > m.rule["pay_window"]:
            met = "a late fright"
        elif m.named(w["k"]) is not None:
            met = "a word that names a kind"
        else:
            k = w["k"]
            over = ("no tape" if not m.tape[k].any() else "a tape that shows nothing" if not m.bound(k)
                    else "a stop" if stop_of(k) else "a trick")
            met = "stopped: " + ("a shouted word" if not w["answers"] else "a word on the ear") + ", over " + over
            tally["stop_shout"] += int(not w["answers"])
            tally["stop_trick"] += int(over == "a trick")
            tally["stop_again"] += int(over == "a stop")
            inside["stopped"] = True
        tally["fright_met"][met] = tally["fright_met"].get(met, 0) + 1
        stop()

    mind.recall.gone, mind.recall.treat, mind.recall.fright = went, treated, frightened

    # what the tally counts of the liking and the fancy
    like, fancy = mind._like, mind._fancy
    liked_by = {float(LIKING["treat"]): "like_treat", float(LIKING["delight"]): "like_delight",
                float(LIKING["fright"]): "like_fright"}

    def liking(rate, goal) -> None:
        before = mind.taste.copy()
        like(rate, goal)
        tally[liked_by[float(rate)]] += int(bool((mind.taste != before).any()))

    def fancying(sensed_, things_) -> None:
        """The fancy of the moment, and the case it met where it was due."""
        case = None
        if mind.gene["fancy"] and mind.since_fancy + 1 >= FANCY["every"]:
            arrive = float(RULES["recall"]["arrive"])
            known = sorted({int(t_["kind"]) for t_ in things_ if int(t_["kind"]) in mind.tasted})
            near = {int(t_["kind"]) for t_ in things_ if t_["distance"] <= arrive}
            liked = [k for k in known if mind.taste[k] >= FANCY["least"]]
            case = ("fancy_wanted" if mind.recall.wanted is not None else
                    "fancy_word" if mind.recall.window is not None else
                    "fancy_calm" if float(sensed_.raw_needs[2]) < FANCY["bored"] else
                    "fancy_lying" if sensed_.body[5] > 0.5 else
                    "fancy_mouth" if sensed_.body[7] > 0.5 else None)
            if case is None:
                best = max(liked, key=lambda k: (mind.taste[k], -k)) if liked else None
                tally["fancy_near"] += int(best is not None and best in near)
                open_ = [k for k in liked if k not in near]
                top = max((mind.taste[k] for k in open_), default=None)
                tally["fancy_tie"] += int(sum(mind.taste[k] == top for k in open_) > 1)
                case = "fancy_fired" if open_ else "fancy_none"
        fancy(sensed_, things_)
        if case is not None:
            tally[case] += 1
        if (mind.fancied is not None) != (case == "fancy_fired"):
            raise RuntimeError("the recorder reads the rule of the fancy otherwise than the mind")

    mind._like, mind._fancy = liking, fancying

    heat, retune, live, say = mind._heat, brain.retune, brain.live, brain.say

    def heated():
        calls["arousal"] = None if brain.arousal is None else float(brain.arousal.level)
        heat()
        calls["roused"] = None if brain.arousal is None else float(brain.arousal.level)

    def retuned(**settings):
        if list(settings) != ["temperature"]:
            raise RuntimeError("the mind retunes the temperature alone")
        calls.setdefault("retune", []).append(float(settings["temperature"]))
        return retune(**settings)

    def lived(observation, reward=None, rest=None):
        calls["reward"], calls["rest"] = (None if reward is None else float(reward[0])), bool(rest)
        return live(observation, reward=reward, rest=rest)

    def spoken(observation):
        sound = np.asarray(say(observation), dtype=float).reshape(-1)
        calls["say"] = (sound.copy(), (list(getattr(brain.bound, "said_from", [])) or [None])[0])
        return sound

    mind._heat, brain.retune, brain.live, brain.say = heated, retuned, lived, spoken

    def move(room):
        watch(room)
        mind.move(room)
        cols.put("tag", "u8", T_MOVE)
        cols.put("room_handed", "f64", room.handed)
        remembered(mind.recall.event, False)
        done = None if mind.quirk is None else mind.quirk.event
        quirked(done, done is not None)
        tally["moves"] += 1
        tally["hands"].append(float(room.handed))

    def sharp() -> None:
        """A sharp sound reaches the mind."""
        mind.scold()
        cols.put("tag", "u8", T_SCOLD)
        tally["scolds"] += 1

    def focus_of(focus):
        return None if focus is None else (np.asarray(focus.place[:2], dtype=float), int(focus.held),
                                           float(focus.salience))

    move(room)
    mother = Mother(seed)
    keeper = Keeper(room, mind, seed, **plan["keeper"])
    sensed = roomed(room.moment())
    started = time.perf_counter()
    moved = False       # whether the room changed at this moment
    holding = False     # whether a fright stopped the body at the last moment with a thing in its mouth
    for t in range(moments):
        if t in scolds:     # a sharp sound, ahead of the change of room where the moment holds one
            sharp()
        if t in moves:      # another room; the needs go along
            moved = True
            room = furnished(tally["moves"], sensed.raw_needs)
            if plan["tired"] is not None and tally["moves"] == 1:
                room.need[1] = max(room.need[1], plan["tired"])
            move(room)
            keeper.room = room
            keeper.hand, keeper.coming, keeper.stroking = None, 0, 0
            keeper.doing = keeper.toy = keeper.asked = None
            if script is not None:
                script.at = None
            sensed = roomed(room.moment())
        told.clear()
        calls.clear()
        saying_before = mind.saying
        if made:    # where the body stands, and a place 0.4 m straight ahead of the head
            brain.at, heading_ = mind._pose(sensed.body)
            turned = heading_ + room.handed * sensed.head
            brain.ahead = brain.at + 0.4 * np.array([np.cos(turned), np.sin(turned)])
            brain.still = script is not None and script.still(t)
            brain.told = acted.get(str(t), {})
            if "looks" in plan:     # the kind its focus rests on, where the plan names one
                brain.look_at = next((KIND[kind] for begin, end, kind in plan["looks"] if begin <= t < end), None)
        if str(t) in knocks:    # the player's hand knocks on the floor (the map's plane)
            mind.knock(knocks[str(t)])
            cols.put("tag", "u8", T_KNOCK)
            cols.put("knock_place", "f64", np.asarray(knocks[str(t)], dtype=float))
            tally["knocks"] += 1
        if str(t) in rings:     # a thing of the kind sounds where it stands
            ident = next(i for i, th in room.things.items() if th.kind == rings[str(t)])
            sensed.events = [*sensed.events, {"e": "rang", "id": ident, "v": 0.0}]
        if t in lifts:      # the hand takes the body off the floor
            sensed.events = [*sensed.events, {"e": "lifted", "id": 0, "v": 0.4}]
        if str(t) in hits:  # the body runs into a thing
            sensed.events = [*sensed.events, {"e": "hit", "id": 0, "v": 1.0}]
            sensed.pay["hit"] = float(np.float32(sensed.pay["hit"] - hits[str(t)]))
        names = {event["e"] for event in sensed.events}
        if {"took", "dropped"} <= names:
            raise RuntimeError("the room tells of a take and a let go in one moment")
        tally["start_dropped"] += int(holding and "dropped" in names)
        was = None if mind.hand_at is None else np.array(mind.hand_at, dtype=float)
        trusted = float(mind.trust)
        since = mind.since_fright + 1
        scolded, halt = bool(mind.scolded), int(mind.startled)   # a sharp sound waits; moments left of a stop
        inside["treated"] = inside["stopped"] = False
        q = mind.quirk          # the memory of quirks before the moment
        if q is not None:
            bound_before = {k: q.bound(k) for k in QUIRK_TOYS}
            window_before = q.window
            paid_before = window_before is not None and window_before["paid"]
        worded = mind.recall.window is not None
        habit_before = dict(mind.habit)
        mind.sense(sensed)
        observation, pay, total, rest, thing, at, heading, taught = mind.now
        things, (attended, focused) = mind.things, mind.attended
        focus = focus_of(brain.focus)
        surprise = getattr(home, "surprise", None)
        full = t % rows_every == 0 or bool(rest)
        fright = "fright" in pay

        flags = 0
        cols.put("tag", "u8", T_MOMENT)
        for field in ("rays", "touch", "body", "needs", "since", "raw_needs"):
            cols.put(field, "f32", getattr(sensed, field))
        cols.put("head", "f32", sensed.head)
        if list(sensed.pay) != ["meal", "treat", "stroke", "sleep", "hit"]:
            raise RuntimeError("the room's pay has other parts")
        cols.put("pay", "f32", [sensed.pay[part] for part in ("meal", "treat", "stroke", "sleep", "hit")])
        cols.put("events", "u8", sum(1 << k for k, event in enumerate(EVENTS) if event in names))
        cols.put("passed", "u8", sensed.passed)
        for event in EVENTS:
            tally["events"][event] += int(event in names)
        sounds = [(ORIENT["events"].index(event["e"]), int(event.get("id", -1)))
                  for event in sensed.events if event["e"] in ORIENT["events"]]
        cols.put("snd_n", "u8", len(sounds))
        for which, ident in sounds:
            cols.put("snd_name", "u8", which)
            cols.put("snd_id", "i32", ident)
        cols.put("seen_n", "u8", len(sensed.seen))
        for s in sensed.seen:
            cols.put("seen_id", "i32", s["id"])
            cols.put("seen_kind", "u8", s["kind"])
            cols.put("seen_place", "f32", s["place"])
            cols.put("seen_look", "f32", s["look"])
        # what the mind hands the map of the things in view: each look on tuned cells
        cols.put("sum_seen", "f64", weighted(np.concatenate(
            [look_rows(s["look"])[r][0] for s in sensed.seen for r in READINGS]) if sensed.seen else []))
        lit = np.asarray(sensed.lit, dtype=bool)
        if len(lit) != len(home.centers):
            raise RuntimeError("the room answers for other places than the map's cells")
        cols.put("lit", "u8", np.packbits(lit, bitorder="little"))

        # the map after its moment, as the mind read it
        held = home.things()
        cols.put("map_n", "u8", len(held))
        for entry in held:
            placed = entry.get("place") is not None
            cols.put("map_kind", "u8", entry["kind"])
            cols.put("map_placed", "u8", int(placed))
            if placed:
                cols.put("map_place", "f64", entry["place"])
            cols.put("map_since", "i32", -1 if entry["since"] is None else entry["since"])
            cols.put("map_seen", "u8", int(entry["state"] == "seen"))
            values = entry.get("values") or {}
            cols.put("map_values", "i8", [-1 if values.get(r) is None else int(values[r]) for r in READINGS])
            cols.put("map_cells_n", "u16", len(entry["cells"]))
            cols.put("map_cells", "u16", np.asarray(entry["cells"], dtype=int))
        read = [e for e in held if e.get("place") is not None and len(e["cells"])]
        if len(read) != len(things) or any(e["kind"] != t_["kind"] or not np.array_equal(e["place"], t_["place"])
                                           for e, t_ in zip(read, things)):
            raise RuntimeError("the map read again is not the map the mind read")
        apart: dict = {}
        for item in things:
            apart.setdefault(item["kind"], []).append(item["distance"])
        tally["twins"] += int(any(len(set(far)) > 1 for far in apart.values()))
        tally["later_nearer"] += int(any(min(far) < far[0] for far in apart.values()))
        tally["at_body"] += int(any(item["distance"] < 1e-9 for item in things))
        tally["unplaced"] += int(len(read) != len(held))
        if surprise is not None:
            flags |= 1 << F_SURPRISE
            last = np.asarray(surprise.last[0], dtype=float)
            cells = sorted({int(c) for t_ in things for c in t_["cells"] if last[int(c)] != 0.0})
            sparse = np.zeros_like(last)
            sparse[cells] = last[cells]
            surprise.last, whole = sparse[None], surprise.last
            same = mind._curiosity(things)
            surprise.last = whole
            if same != mind._curiosity(things):
                raise RuntimeError("the surprise at the things' cells does not give the curiosity")
            tally["past_surprise"] += int(bool(cells) and float(last[cells].max()) > 3.0)
            cols.put("sur_n", "u16", len(cells))
            cols.put("sur_cell", "u16", cells)
            cols.put("sur_value", "f64", last[cells])
        # the pay of curiosity with every taste at 1
        tasting, mind.taste = mind.taste, np.ones(len(mind.taste))
        plain_ = 4.0 * min(float(sensed.raw_needs[2]), mind.gene["curiosity_relief"] * mind._curiosity(things))
        mind.taste = tasting
        tally["tasted"] += int(plain_ != pay["curiosity"])
        if focus is not None:
            flags |= 1 << F_FOCUS
            cols.put("focus_place", "f64", focus[0])
            cols.put("focus_held", "i32", focus[1])
            cols.put("focus_salience", "f64", focus[2])
            cols.put("focus_turned", "u8", int(bool(brain.focus.turned) and brain.focus.sense == "map"))
            tally["focused"] += 1
        if coding_ == "plain" and mind.gene["ring"] and things:
            flags |= 1 << F_GAINS
            gains = np.asarray(brain.orienting.gains(np.array([t_["place"] for t_ in things])), dtype=float)
            tally["past_gain"] += int(bool((gains > 2.0).any()))
            cols.put("gains_n", "u8", len(gains))
            cols.put("gains", "f64", gains)

        # what the reference mind made of the moment
        cols.put("read_n", "u8", len(things))
        for item in things:
            cols.put("read_kind", "u8", item["kind"])
            cols.put("read_seen", "u8", int(item["seen"]))
            cols.put("read_since", "i32", item["since"])
            if full:
                cols.put("read_bearing", "f64", item["bearing"])
                cols.put("read_distance", "f64", item["distance"])
                cols.put("read_look", "f64", item["look"])
        cols.put("read_sum", "f64", weighted(np.concatenate(
            [np.concatenate([[item["bearing"], item["distance"]], item["look"]]) for item in things])
            if things else []))
        cols.put("attended", "i8", -1 if attended is None else next(
            k for k, item in enumerate(things) if item is attended))
        cols.put("focused", "u8", int(focused))
        tally["attended"] += int(attended is not None)
        if mind.sought:     # the thing the eyes would rest on with no kind wanted
            flags |= 1 << F_SOUGHT
            tally["sought"] += 1
            search, mind.gene["search"] = mind.gene["search"], False
            other, chosen = mind._attended(things, sensed.head)
            mind.gene["search"], mind.sought = search, True
            tally["sought_over"] += int(chosen and other is not attended)
        cols.put("toy", "i8", -1 if mind.toy is None else mind.toy[0])
        if mind.toy is not None:
            cols.put("toy_far", "f64", mind.toy[1])
            cols.put("toy_since", "u8", mind.toy[2])
        # the tastes as the moment left them, and the fancy
        cols.put("likes", "f64", mind.taste[TASTED])
        tally["like_back"] += int(mind.gene["liking"] and bool(
            (mind.taste[TASTED] != np.asarray(trait["taste"], dtype=float)).any()))
        cols.put("fancy_since", "i32", mind.since_fancy)
        cols.put("fancied", "i8", -1 if mind.fancied is None else mind.fancied)
        # the orienting reflex: what took the head, what holds it, the habits, the places seen
        cols.put("oriented", "i8", -1 if mind.oriented is None else whys.index(mind.oriented))
        cols.put("orient_on", "u8", int(mind.orient is not None))
        if mind.orient is not None:
            cols.put("orient_place", "f64", mind.orient["place"])
            cols.put("orient_left", "i32", mind.orient["left"])
            cols.put("orient_why", "u8", whys.index(mind.orient["why"]))
        cols.put("habit_n", "u16", len(mind.habit))
        cols.put("habit_sum", "f64", weighted(np.array([mind.habit[k] for k in sorted(mind.habit)])))
        cols.put("where_n", "u16", len(mind.where))
        if mind.oriented is not None:
            tally["orient_" + (mind.oriented if mind.oriented in ("word", "knock", "new") else "event")] += 1
        tally["orient_held"] += int(mind.orient is not None and mind.sought)
        for key, habit in mind.habit.items():   # a source that came again and turned nothing
            before = habit_before.get(key, 0.0) * float(ORIENT["fade"])
            before = before if before >= 0.01 else 0.0
            came = abs(habit - (before + 1.0)) < 1e-12
            tally["orient_worn"] += int(came and 1.0 / (1.0 + before) < float(ORIENT["least"]))
        for which, ident in sounds:     # a sound of its own doing
            place = mind.where.get(ident)
            tally["orient_own"] += int(mind.gene["orient"] and place is not None
                                       and float(np.linalg.norm(place - at)) <= float(ORIENT["own"]))
        if q is not None:   # a quirk began to show, a treat or a delight paid one, the sense shows one
            w = q.window
            tally["quirk_shows"] += int(w is not None and w is not window_before)
            tally["quirk_paid"] += int(w is not None and w is window_before and w["paid"] and not paid_before)
            tally["quirk_sense"] += int(not mind.recall._on() and q.on())
            tally["quirk_worded"] += int("treat" in names and worded and mind._toy()[0] is not None)
        tally["equal"] += int(attended is not None and sum(
            item["distance"] == attended["distance"] and item["bearing"] == attended["bearing"]
            for item in things) > 1)
        if set(told) != {"head", "curiosity"}:
            raise RuntimeError("the mind told the room no head or no curiosity")
        parts = ["meal", "treat", "stroke", "sleep", "hit", "curiosity"] + ["fright"] * fright
        if told["curiosity"] != pay["curiosity"] or list(pay) != parts or (
                fright and pay["fright"] != FRIGHT["pay"]):
            raise RuntimeError("the pay has other parts, or the curiosity told the room is not its part")
        cols.put("head_to", "f64", told["head"])
        cols.put("curiosity", "f64", pay["curiosity"])
        cols.put("total", "f64", total)
        # the pay the brain learns from: the total, or what its player did to it alone
        players = [float(pay.get(part, 0.0)) for part in PLAYERS_PAY]
        by_player = float(sum(players))
        player = mind.gene["taught_by"] == "player"
        if taught != (by_player if player else total):
            raise RuntimeError("the pay the brain learns from is not the one its gene names")
        cols.put("taught", "f64", taught)
        tally["taught_apart"] += int(by_player != total)
        tally["taught_parts"] += int(player and sum(part != 0.0 for part in players) > 1)
        tally["taught_carried"] += int(player and taught != players[0] + players[1] + players[2] + players[3])
        plain = 0.0
        for part in pay.values():
            plain += float(part)
        tally["total_carried"] += int(total != plain)
        cols.put("asleep_for", "u16", mind.asleep_for)
        tally["paid_moments"] += int(any(sensed.pay.values()))
        tally["curious_moments"] += int(pay["curiosity"] > 0.0)
        tally["asleep"] += int(mind.asleep_for > 0)

        # what the hand showed, and the moments since
        cols.put("pointed", "i8", -1 if mind.pointed is None else mind.pointed[0])
        if mind.pointed is not None:
            cols.put("pointed_for", "u8", mind.pointed[1])
            tally["pointed"] += 1
        eyed = mind.attended[0]
        if eyed is not None and eyed["kind"] == KIND["hand"]:
            by = sorted((float(np.linalg.norm(item["place"] - eyed["place"])), int(item["kind"]))
                        for item in things if item["kind"] not in NAMELESS)
            by = [pair for pair in by if pair[0] <= float(RULES["recall"]["show_range"])]
            tally["on_hand"] += 1
            tally["hand_unseen"] += int(not eyed["seen"] and bool(by))
            by = by if eyed["seen"] else []
            tally["hand_alone"] += int(bool(eyed["seen"]) and not by)
            tally["hand_shows"] += int(bool(by))
            tally["hand_choice"] += int(len(by) > 1)
            tally["hand_tie"] += int(len(by) > 1 and by[0][0] == by[1][0] and by[0][1] != by[1][1])
            if (by[0][1] if by else None) != (mind.pointed[0] if mind.pointed and not mind.pointed[1] else None):
                raise RuntimeError("the hand the eyes rest on shows another thing than the nearest")

        # the heart
        cols.put("mood", "f64", mind.mood)
        cols.put("trust", "f64", mind.trust)
        cols.put("since_fright", "i32", mind.since_fright)
        tally["mood_end"] += int(mind.mood in (0.0, 1.0))
        if fright:
            flags |= 1 << F_FRIGHT
            tally["frights"] += 1
        if mind.reached:
            flags |= 1 << F_REACHED
        if mind.hand_at is not None:
            flags |= 1 << F_HAND
            cols.put("hand_at", "f32", mind.hand_at)
        shown_hand = next((s for s in sensed.seen if s["kind"] == KIND["hand"]), None)
        close = rushed = calm_hand = False
        lifted = "lifted" in names
        taken_up = lifted and trusted < FRIGHT["lift_trust"]
        if (shown_hand is None) != (mind.hand_at is None):
            raise RuntimeError("the mind keeps the hand's place where the eyes report none")
        if shown_hand is not None:      # the cases of the heart's rules, for the tally
            tally["hand_seen"] += 1
            place = np.asarray(shown_hand["place"], dtype=float)
            far = float(np.linalg.norm(place - at))
            close = far < TRUST["hurt_range"]
            if was is not None:
                ran = max(1, int(sensed.passed))
                step, to = place - was, at - was
                speed = float(np.linalg.norm(step)) / (MOMENT * ran)
                nearing = float(step @ to) / max(float(np.linalg.norm(to)), 1e-9) / (MOMENT * ran)
                fast, by, due = nearing > fast_from, far < FRIGHT["range"], since >= FRIGHT["every"]
                rushed = bool(fast and by and due)
                tally["jumpy_decided"] += int(by and due and fast != (nearing > FRIGHT["speed"]))
                tally["fright_early"] += int(fast and by and not due)
                tally["fright_far"] += int(fast and due and not by)
                tally["beside"] += int(not fast and speed > fast_from and by and due)
                tally["slowed"] += int(not fast and by and due and nearing * ran > fast_from)
                tally["fright_tie"] += int(rushed and since == FRIGHT["every"])
                slow, by, calm = speed < TRUST["slow"], far < TRUST["company_range"], since >= TRUST["calm_after"]
                calm_hand = bool(slow and by and calm)
                tally["company"] += int(slow and by and calm)
                tally["company_early"] += int(slow and by and not calm)
                tally["company_far"] += int(slow and calm and not by)
                tally["company_fast"] += int(by and calm and not slow)
                tally["company_tie"] += int(slow and by and since == TRUST["calm_after"])
                tally["company_leaving"] += int(by and calm and not slow and nearing < TRUST["slow"])
                tally["passed_over"] += int(ran > 1)
        shout = scolded and since >= FRIGHT["every"]     # a sharp sound frightens as often as a fast hand
        only = not rushed and not taken_up               # no hand frightens at this moment
        if (rushed or taken_up or shout) != fright or mind.scolded:
            raise RuntimeError("the recorder reads the fright's rule otherwise than the mind")
        if mind.startled != (start_for if fright else halt):
            raise RuntimeError("the recorder reads the start of a fright otherwise than the mind")
        tally["start_other"] += int(fright and start_for != mind.gene["startle"])
        if mind.gene["heart"]:
            tally["trust_gains"] += int(bool({"stroke", "treat"} & names) or calm_hand)
            tally["trust_losses"] += int(fright or ("hit" in names and close))
        if inside["stopped"]:       # a stop was bound to the word on the ear
            tally["stop_hand"] += int(rushed or taken_up)
            tally["stop_sound"] += int(shout and only)
        open_ = mind.recall.window
        tally["stop_shown"] += int(open_ is not None and len(mind.recall.shown()["acts"]) == len(SLOTS)
                                   and stop_of(open_["k"]))
        tally["scold_fright"] += int(shout and only)
        tally["scold_moved"] += int(shout and only and moved)
        tally["scold_alone"] += int(shout and only and shown_hand is None)
        tally["scold_tie"] += int(shout and only and since == FRIGHT["every"])
        tally["scold_early"] += int(scolded and not shout and only)
        tally["scold_last"] += int(scolded and only and since == FRIGHT["every"] - 1)
        tally["scold_both"] += int(scolded and rushed)
        tally["scold_lift"] += int(scolded and taken_up)
        tally["start_again"] += int(fright and halt > 0)
        tally["lifts"] += int(lifted)
        tally["lift_fright"] += int(taken_up and not rushed)
        tally["lift_early"] += int(taken_up and not rushed and since < FRIGHT["every"])
        tally["lift_both"] += int(taken_up and rushed)
        tally["lift_calm"] += int(lifted and not taken_up)
        tally["lift_tie"] += int(lifted and trusted == FRIGHT["lift_trust"])
        tally["hurt"] += int("hit" in names and close)
        tally["hit_far"] += int("hit" in names and not close)
        tally["hit_between"] += int("hit" in names and not close and shown_hand is not None
                                    and float(np.linalg.norm(np.asarray(shown_hand["place"], dtype=float) - at))
                                    < FRIGHT["range"])
        wanted = mind.recall.wanted
        tally["wanted"] += int(wanted is not None and wanted[0] != KIND["hand"])
        tally["wanted_hand"] += int(wanted is not None and wanted[0] == KIND["hand"])
        tally["reached"] += int(mind.reached)
        tally["shown"] += int(bool(mind.recall.shown()["acts"]))

        if rest:
            flags |= 1 << F_REST
            tally["rests"] += 1
        for sense, given in (("touch", sensed.touch), ("needs", sensed.needs), ("since", sensed.since)):
            if not np.array_equal(observation[sense][0], given):
                raise RuntimeError(f"the sense {sense} is not the room's own")
        if [sense for sense in observation if sense != "voice"] != taken_senses:
            raise RuntimeError("the brain is given other senses than it was composed on")
        rows = {}
        for sense in MADE:
            if sense not in observation:
                continue
            given = observation[sense]
            rows[sense] = (np.concatenate([np.asarray(given[r], dtype=float).reshape(-1) for r in READINGS])
                           if sense == "eyes" else np.asarray(given, dtype=float).reshape(-1))
            if len(rows[sense]) != widths[sense]:
                raise RuntimeError(f"the sense {sense} is not as wide as the contract says")
            cols.put("sum_" + sense, "f64", weighted(rows[sense]))
        ear = np.asarray(observation["ear"], dtype=float).reshape(-1)
        if ear.any():
            flags |= 1 << F_EAR
            over = mind.heard[1] - mind.gene["ear_hold"] + 1
            left = 1.0 if over <= 0 else 1.0 - over / (mind.gene["ear_echo"] + 1.0)
            code = mind.gene["ear_gain"] * heard_codes[-1]
            if not np.array_equal(ear, code if over <= 0 else code * left):
                raise RuntimeError("the ear's row is not the heard code times what is left of it")
            cols.put("ear_hearing", "u16", len(heard_codes) - 1)
            cols.put("ear_left", "f64", left)
            cols.put("sum_ear", "f64", weighted(ear))
        elif mind.heard is not None:
            raise RuntimeError("an utterance on the ear reads zeros")
        if "voice" in observation:
            flags |= 1 << F_VOICE
            if not np.array_equal(np.asarray(observation["voice"]).reshape(-1), said_codes[-1]):
                raise RuntimeError("the voice's row is not the utterance's code")
            cols.put("voice_said", "u16", len(said_codes) - 1)

        shown = mother.shown(mind, sensed)
        word_on = mind.heard is not None and mind.heard[1] < mind.gene["ear_hold"] + mind.gene["ear_echo"] // 2
        stopped = int(mind.startled)
        answers = mind.decide("led" if led else "alone", shown)
        # the answers before the body's start: the mother's where she leads, with the brain's
        # own where she leaves a slot to it, and the brain's own where it acts alone
        labels = np.asarray(shown, dtype=int).reshape(len(SLOTS))
        before = np.where(labels >= 0, labels, mind.own) if led else np.asarray(mind.own, dtype=int)
        halted = np.array(before)
        if stopped > 0:     # a fright stops the body: it stays, does not hop and lets go
            halted[SLOT["drive"]], halted[SLOT["hop"]], halted[SLOT["mouth"]] = stay, 0, let_go
        if not np.array_equal(halted, answers) or mind.startled != max(stopped - 1, 0):
            raise RuntimeError("the recorder reads the body's start otherwise than the mind")
        cols.put("own", "u8", before)
        cols.put("startled", "u8", mind.startled)
        tally["starts"] += int(stopped > 0)
        for slot in ("drive", "hop", "mouth"):
            tally["start_" + slot] += int(before[SLOT[slot]] != answers[SLOT[slot]])
        holding = stopped > 0 and room.carried is not None and int(before[SLOT["mouth"]]) != let_go
        tally["start_held"] += int(holding)
        tally["start_asleep"] += int(stopped > 0 and mind.asleep_for > 0)
        if not led:
            flags |= 1 << F_LIVED
            if calls["reward"] is not None:
                flags |= 1 << F_REWARD
            cols.put("reward", "f64", 0.0 if calls["reward"] is None else calls["reward"])
            cols.put("rest_passed", "u8", int(calls["rest"]))
            retunes = calls.get("retune", [])
            cols.put("retune_n", "u8", len(retunes))
            cols.put("retune", "f64", retunes)
            tally["retunes"] += len(retunes)
            if calls["arousal"] is not None:
                flags |= 1 << F_AROUSAL
                cols.put("arousal", "f64", [calls["arousal"], calls["roused"]])
                tally["roused"] += int(calls["roused"] != calls["arousal"])
                tally["above_rouse"] += int(word_on and 0.0 < mind.gene["rouse"] < calls["arousal"])
        cols.put("answers", "u8", np.asarray(answers, dtype=int))
        if "say" in calls:
            flags |= 1 << F_SAY
            cols.put("say_sound", "f64", calls["say"][0])
            cols.put("say_source", "i8", SOURCE[calls["say"][1]])
            key = str(calls["say"][1])
            tally["say_sources"][key] = tally["say_sources"].get(key, 0) + 1
        draws = own.taken()
        cols.put("mind_draws_n", "u8", len(draws))
        cols.put("mind_draws", "f64", draws)
        tally["recite_draws"] += len(draws)
        draws = words.taken()
        cols.put("word_draws_n", "u8", len(draws))
        cols.put("word_draws", "f64", draws)
        tally["words_drawn"] += len(draws)
        cols.put("said", "u8", SAID[mind.said])
        if mind.saying is not None and mind.saying is not saying_before:
            flags |= 1 << F_BEGAN
            said_codes.append(np.asarray(mind.saying, dtype=float).reshape(-1).copy())
            cols.put("said_sum", "f64", weighted(said_codes[-1]))
            tally["said"][str(mind.said)] = tally["said"].get(str(mind.said), 0) + 1
        elif mind.said is not None:
            raise RuntimeError("an utterance began with no code")
        cols.put("uttering", "u8", mind.uttering)
        cols.put("quiet", "u8", mind.quiet)
        cols.put("heard_age", "i32", -1 if mind.heard is None else mind.heard[1])
        cols.put("hot", "u8", int(mind.hot))
        after = focus_of(brain.focus)
        cols.put("view_focus", "u8", int(after is not None))
        if after is not None:
            cols.put("view_place", "f64", after[0])
            cols.put("view_held", "i32", after[1])
            cols.put("view_salience", "f64", after[2])
        view = mind.view
        if (view["focus"] is None) != (after is None) or view["resting"] != bool(rest):
            raise RuntimeError("the view is not of this moment")
        if (view["mood"], view["trust"], view["fright"]) != (mind.mood, mind.trust, fright):
            raise RuntimeError("the view holds another mood, trust or fright than the moment")
        did = view["recall"]["event"]
        if {k: v for k, v in view["recall"].items() if k != "event"} != mind.recall.shown():
            raise RuntimeError("the view holds another reading of the memory than the moment")
        remembered(did, did is not None)
        if did is not None:
            tally[did] += 1
        if view["orient"] != mind.oriented:
            raise RuntimeError("the view names another thing that took the head than the moment")
        if (view["quirk"] is None) != (mind.quirk is None) or view["fancied"] != mind.fancied:
            raise RuntimeError("the view holds another memory of quirks or another fancy than the moment")
        if mind.quirk is not None:
            done = view["quirk"]["event"]
            if view["quirk"] != {"kind": mind.quirk.shown()["kind"], "event": done,
                                 "at": None if done is None else mind.quirk.at}:
                raise RuntimeError("the view holds another reading of the memory of quirks than the moment")
            quirked(done, done is not None)
            if done is not None:
                tally["quirk_" + done] += 1
                tally["quirk_made"] += int(done == "own" and q.bound(q.at) and not bound_before[q.at])
        if view["shown"] != (mind.pointed[0] if mind.pointed is not None and not mind.pointed[1] else None):
            raise RuntimeError("the view shows another kind than the hand showed at this moment")
        cols.put("view_shown", "i8", -1 if view["shown"] is None else view["shown"])

        if full:
            flags |= 1 << F_ROWS
            tally["full_rows"] += 1
            for sense, row in rows.items():
                cols.put("row_" + sense, "f64", row)
        cols.put("flags", "u16", flags)

        if script is not None:      # the word of the thing the hand showed
            when = script.word(mind.pointed, moved)
            if when is not None:
                tally["over_a_word"] += int(mind.heard is not None)
                mind.hear(keeper.words.take(script.showed))
                tally["said_of"][when] = tally["said_of"].get(when, 0) + 1
                tally["named_of"][when] = tally["named_of"].get(when, 0) + int(mind.recall.event == "named")
                if when in ("late", "moved"):
                    script.showed = None
        if str(t) in says:          # a word of the keeper's, said by rule
            mind.hear(keeper.words.take(says[str(t)]))
        moved = False
        keeper.moment(sensed)
        passed = turns[(t + 1) % len(turns)]
        if script is not None:      # the keeper's voice alone: the hand is the script's
            keeper.hand, keeper.hand_left, keeper.doing, keeper.toy = None, 0, None, None
            keeper.coming = keeper.stroking = 0
            passed = script.step(t, room, brain)
        if t + 1 in treats:         # the player's button
            room.message("treat")
        if t in gives:              # a toy light enough to carry, at the body's mouth
            toy = min((thing for thing in room.things.values() if thing.kind in TOYS and not thing.held
                       and thing.mass is not None and thing.mass <= CARRY), key=lambda thing: thing.id)
            room.message("move", id=toy.id, pos=room.mouth_at(toy.radius))
        if str(t) in needs_after:   # a need of the room set
            index, value = needs_after[str(t)]
            room.need[int(index)] = float(value)
        for kind, *where in puts.get(str(t), ()):
            put(room, kind, *where)
        sensed = roomed(room.moment(), passed)
        tally["moments"] += 1
        if (t + 1) % 50 == 0:
            print(f"  {name}: {t + 1} moments, {1e3 * (time.perf_counter() - started) / (t + 1):.0f} ms each",
                  flush=True)
    cols.put("tag", "u8", 0)
    unmet = [case for case in plan.get("meets", ()) if not tally[case]]
    if unmet and not a.moments:
        raise RuntimeError(f"the life {name} leaves cases unmet that it is written for: {unmet}\n{tally}")

    centers = np.asarray(home.centers, dtype=float)
    about = {
        "name": name, "seed": seed, "coding": coding_, "mode": plan["mode"], "moments": moments,
        "brain": plan.get("brain", "small"),
        "genes": genes, "traits": trait, "born": bool(plan.get("traits")),
        "take": plan["take"], "take_times": plan.get("take_times"), "own_take": own_take,
        "fast_from": fast_from, "start_for": start_for,
        "consolidation": consolidated, "ring_width": int(widths["ring"]),
        "temperature": float(mind.cool), "pending": pending, "records": brain.bound is not None,
        "arousal": brain.arousal is not None, "surprise": getattr(home, "surprise", None) is not None,
        "handed": tally["hands"][0], "order": list(widths), "widths": {k: int(v) for k, v in widths.items()},
        "senses": taken_senses, "rows_every": rows_every, "made": [sense for sense in MADE if sense in taken_senses],
        "moves": sorted(moves), "lifts": sorted(lifts), "hits": hits, "treats": sorted(treats), "says": says,
        "scolds": sorted(scolds), "acts": acted, "gives": sorted(gives),
        "needs": plan["needs"], "tired": plan["tired"], "keeper": plan["keeper"],
        "trust": plan.get("trust"), "mood": plan.get("mood"), "traces": plan.get("traces"), "passed": turns,
        "hand": bool(plan.get("hand")), "kept": dict(keeper.count),
        "quirks": mind.quirk is not None, "orient": mind.gene["orient"], "knocks": knocks, "rings": rings,
        "map": plan.get("map"), "surprises": plan.get("surprises"),
        "looks": plan.get("looks"), "furnish": plan.get("furnish", True), "body": plan.get("body"),
        "lay": plan.get("lay"), "puts": puts, "needs_after": needs_after,
        "centers": {"count": len(centers), "first": centers[0].tolist(), "last": centers[-1].tolist(),
                    "sum": weighted(centers)},
        "tally": tally,
    }
    data = cols.pack(about)
    (out / f"{name}.life").write_bytes(data)
    seconds = time.perf_counter() - started
    return {"file": f"{name}.life", "bytes": len(data), "seconds": round(seconds, 1), **{
        k: about[k] for k in ("seed", "coding", "mode", "moments", "genes", "born", "take", "rows_every", "kept",
                              "tally")}}


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--root", default=str(HERE.parent.parent),
                   help="the tree that holds nursery/ and spec/: the reference")
    p.add_argument("--out", default=str(HERE.parent / "tests" / "fixtures"))
    p.add_argument("--only", default="", choices=["", *PARTS])
    p.add_argument("--seed", type=int, default=4)
    p.add_argument("--moments", type=int, default=0, help="moments of a life, where not its own number")
    p.add_argument("--rows-every", type=int, default=8,
                   help="the rows are written in full every so many moments, where a life has no number of its own")
    p.add_argument("--note", default="", help="a word on the reference, kept in the index")
    p.add_argument("--check", action="store_true", help="compare the reference with the record's and write nothing")
    a = p.parse_args()
    root = pathlib.Path(a.root).resolve()
    sys.path.insert(0, str(root / "nursery"))
    out = pathlib.Path(a.out)
    index_path = out / "index.json"
    index = json.loads(index_path.read_text()) if index_path.exists() else {}
    present = reference(root)
    if a.check:
        stale = [f"{part}: {name}" for part in PARTS if part in index
                 for name in REFERENCE if index[part]["reference"]["files"].get(name) != present["files"][name]]
        missing = [part for part in PARTS if part not in index]
        for line in stale:
            print("changed since the record:", line)
        for part in missing:
            print("no record:", part)
        print("the record is of this reference" if not stale and not missing else "record again")
        sys.exit(1 if stale or missing else 0)
    out.mkdir(parents=True, exist_ok=True)
    for part in PARTS:
        if a.only and a.only != part:
            continue
        print(f"recording {part}", flush=True)
        made = (coding(out) if part == "coding" else word_memory(out) if part == "recall"
                else quirk_memory(out) if part == "quirk" else life(out, part, a))
        # the time a recording took is printed and is no part of the record
        index[part] = {**{k: v for k, v in made.items() if k != "seconds"}, "reference": present}
        if a.note:
            index[part]["note"] = a.note
        index_path.write_text(json.dumps(index, indent=1, sort_keys=True) + "\n")
        print(json.dumps({k: v for k, v in made.items() if k != "tally"}), flush=True)
        if "tally" in made:
            print(" ", json.dumps(made["tally"]), flush=True)


if __name__ == "__main__":
    main()
