"""The memory of quirks, checked on scripted moments (`quirk.py`).

    python nursery/quirk_check.py

No brain and no room: the answers of each moment are written here, the eyes are laid on a toy,
and a treat, a delight or a fright is given. Each line states what the memory must hold after
it.
"""
from __future__ import annotations

import numpy as np

from contract import EAR, KIND, SLOT, SLOTS, adapted
from quirk import RULES, Quirks
from keeper import Words
from recall import BIN, BINS, RESTING, SPAN, STARTS, Recall
from repertoire import Repertoire

NAMES = [["back", "stay", "ahead"], ["right", "none", "left"], ["no hop", "hop"],
         ["let go", "hold", "take"], ["quiet", "speak"], ["up", "down"]]
AGAIN = int(RULES["again"])
BALL, BELL, BLOCK, RADIO, BOWL = (KIND[k] for k in ("ball", "bell", "block", "radio", "bowl"))


def answers(**given) -> np.ndarray:
    out = RESTING.copy()
    for slot, answer in given.items():
        out[SLOT[slot]] = answer
    return out


WALK, SPIN = answers(drive=2), answers(turn=2)


class Life:
    """The two memories, moved a moment at a time. `eyes` is the kind the eyes rest on and
    how far it lies."""

    def __init__(self) -> None:
        self.said = Words(3)
        self.repertoire = Repertoire(EAR.width, 0)
        self.recall = Recall(self.repertoire)
        self.quirk = Quirks(self.recall)
        self.recall.quirk = self.quirk
        self.eyes = (None, 0.0)
        self.events: list = []

    def live(self, moments: int, given=RESTING, events=(), spoke: bool = False) -> None:
        for _ in range(moments):
            self.recall.happened(set(events))
            events = ()
            self.quirk.see(*self.eyes, word=self.recall.window is not None)
            self.recall.moment(given, False, spoke)
            self.quirk.moment(*self.recall.past[-1])
            if self.quirk.event:
                self.events.append(self.quirk.event)
                self.quirk.event = None

    def hop(self, body=RESTING) -> None:
        hop = np.array(body).copy()
        hop[SLOT["hop"]] = 1
        self.live(1, hop)
        self.live(1, body, events=["hopped"])

    def treat(self) -> str | None:
        worded = self.recall.window is not None
        self.recall.treat()
        if not worded:
            self.quirk.treat(*self.eyes)
        return self.took()

    def delight(self) -> str | None:
        if self.recall.window is None:
            self.quirk.delight(*self.eyes)
        return self.took()

    def fright(self) -> str | None:
        worded = self.recall.window is not None
        self.recall.fright()
        if not worded:
            self.quirk.fright(*self.eyes)
        return self.took()

    def took(self) -> str | None:
        event, self.quirk.event = self.quirk.event, None
        return event

    def tape(self, k: int) -> str:
        out = []
        for b in range(BINS):
            row = self.quirk.tape[k, b]
            if not row.any():
                break
            acts = []
            for s, (start, width) in enumerate(zip(STARTS, SLOTS)):
                part = row[start:start + width]
                if int(part.argmax()) != RESTING[s] and part.max() > 0.05:
                    share = "" if part.max() > 0.999 else f" {part.max():.2f}"
                    acts.append(NAMES[s][int(part.argmax())] + share)
            out.append(" and ".join(acts) or "rest")
        return ", ".join(out) or "nothing"

    def shows(self) -> str:
        """What the sense shows from the next moment on, by stretch."""
        out = []
        self.live(1)
        for b in range(BINS):
            acts = self.recall.shown()["acts"]
            out.append(" and ".join(NAMES[s][a] for s, a in acts.items() if a != RESTING[s])
                       or ("rest" if acts else "nothing"))
            self.live(BIN)
        return ", ".join(out)


class Table:
    def __init__(self) -> None:
        self.lines, self.failed = 0, 0

    def row(self, what: str, must: str, found: str, ok: bool) -> None:
        self.lines += 1
        self.failed += not ok
        print(f"{what:74s} {must:58s} {found:58s} {'ok' if ok else 'FAILS'}")


def check() -> int:
    t = Table()
    print(f"{'':74s} {'what must hold':58s} {'the memory':58s}")

    # a treat with no word binds the trick of the last moments to the toy the eyes rest on
    life = Life()
    life.eyes = (BALL, 0.5)
    life.live(20, WALK)
    life.hop()
    took = life.treat()
    t.row("a hop, the eyes on a ball 0.5 m away, then a treat with no word",
          "bound to the ball: a hop, at a hold of 0.6",
          f"{took}, {life.tape(BALL)}, hold {life.quirk.hold[BALL]:.2f}",
          took == "bound" and life.tape(BALL) == "hop" and abs(life.quirk.hold[BALL] - 0.6) < 1e-12)
    shown = life.shows()
    t.row("the eyes rest on the ball in the moments after", "the tape shows: a hop in its first stretch",
          shown, shown.startswith("hop") and "hop" not in shown[3:])
    life.live(40)
    t.row("the quirk was shown and nothing was done", "the hold stays: a tape that was not followed keeps it",
          f"hold {life.quirk.hold[BALL]:.2f}", abs(life.quirk.hold[BALL] - 0.6) < 1e-12)
    life.live(AGAIN - 1 - SPAN - 40)
    early = life.recall.shown()["acts"]
    life.live(1)
    t.row(f"the eyes stay on the ball: {AGAIN - 1} moments after the quirk began to show, and {AGAIN}",
          "nothing shows, then the tape shows again", f"{'nothing' if not early else 'shown'}, "
          f"{'shown' if life.recall.shown()['acts'] else 'nothing'}",
          not early and bool(life.recall.shown()["acts"]))

    # followed with nothing after it: it fades; treated: it grows
    life = Life()
    life.eyes = (BALL, 0.5)
    life.live(20)
    life.hop()
    life.treat()
    holds = []
    for _ in range(3):
        for _ in range(2 * AGAIN):      # the eyes rest on the ball until the quirk shows
            if life.quirk.on():
                break
            life.live(1)
        if life.quirk.on():
            life.hop()                  # it is followed
        life.live(40)                   # and the window closes with nothing after it
        holds.append(float(life.quirk.hold[BALL]))
    t.row("the quirk is followed three times and nothing comes after it",
          "hold 0.51, 0.43 and then no showing: 0.43",
          ", ".join(f"{h:.2f}" for h in holds),
          abs(holds[0] - 0.51) < 1e-9 and abs(holds[1] - 0.4335) < 1e-9 and holds[2] == holds[1])
    life = Life()
    life.eyes = (BALL, 0.5)
    life.live(20)
    life.hop()
    life.treat()
    life.live(1)
    life.hop()
    took = life.treat()
    t.row("the quirk shows, is followed, and a treat follows", "paid for what was done since it showed: hold 0.84",
          f"{took}, {life.tape(BALL)}, hold {life.quirk.hold[BALL]:.2f}, paid {int(life.quirk.paid[BALL])}",
          took == "bound" and life.tape(BALL) == "hop" and abs(life.quirk.hold[BALL] - 0.84) < 1e-12)

    # where no quirk is bound
    life = Life()
    life.eyes = (BALL, 1.5)
    life.live(20)
    life.hop()
    far = life.treat()
    life.eyes = (BOWL, 0.3)
    life.hop()
    bowl = life.treat()
    life.eyes = (None, 0.0)
    life.hop()
    none = life.treat()
    t.row("a treat with the eyes on a ball 1.5 m away, on the bowl, on nothing", "nothing is bound",
          f"{far}, {bowl}, {none}; holds {life.quirk.hold.max():.2f}",
          far is None and bowl is None and none is None and life.quirk.hold.max() == 0.0)
    life = Life()
    life.eyes = (BALL, 0.5)
    life.live(20)
    life.hop()
    life.treat()
    life.eyes = (BLOCK, 0.5)
    life.live(AGAIN)
    t.row("a quirk at the ball, and the eyes rest on a block", "nothing shows",
          "nothing" if not life.recall.shown()["acts"] else "shown", not life.recall.shown()["acts"])

    # a word on the ear takes the treat, and no quirk shows under a word
    life = Life()
    life.eyes = (BALL, 0.5)
    life.live(20)
    life.hop()
    life.treat()
    life.live(SPAN + 40 + AGAIN)
    k = life.recall.repertoire
    life.repertoire.hear(adapted(life.said.take(5)).reshape(-1))
    life.recall.heard(None, ())
    word = int(life.repertoire.last)
    life.live(1)
    under = life.recall.shown()
    life.live(1, answers(lie=1))
    life.live(6, answers(lie=1))
    took = life.treat()
    t.row("a word reaches the ear with the eyes on the ball, it lies down, a treat follows",
          "no quirk shows under the word, and the word takes the treat",
          f"{'nothing' if not under['acts'] else 'shown'}, quirk {took}, "
          f"word {'bound' if life.recall.bound(word) else 'not bound'}, ball hold {life.quirk.hold[BALL]:.2f}",
          not under["acts"] and took is None and life.recall.bound(word)
          and abs(life.quirk.hold[BALL] - 0.6) < 1e-12)

    # its own delight
    life = Life()
    life.eyes = (BELL, 0.4)
    life.live(20, WALK)
    first = life.delight()
    one = float(life.quirk.hold[BELL])
    again = life.delight()
    life.live(AGAIN, WALK)
    bound_after_one = life.quirk.bound(BELL)
    second = life.delight()
    two = float(life.quirk.hold[BELL])
    t.row("walking at a bell 0.4 m away: a delight, one a moment later, one 150 moments later",
          "own at 0.35, nothing, own at 0.58: the quirk is made",
          f"{first} at {one:.2f}, {again}, {second} at {two:.2f}, {life.tape(BELL)}",
          first == "own" and abs(one - 0.35) < 1e-12 and again is None and not bound_after_one
          and second == "own" and abs(two - 0.5775) < 1e-12 and life.quirk.bound(BELL))
    life = Life()
    life.eyes = (BELL, 0.4)
    life.live(20, WALK)
    life.delight()
    made = []
    for _ in range(3):
        life.live(AGAIN, SPIN)
        life.delight()
        made.append(life.quirk.bound(BELL))
    t.row("a delight while walking at a bell, then three while turning on the spot",
          "two tricks: no quirk after one turn and after two, a quirk of turning after three",
          ", ".join("a quirk" if m else "no quirk" for m in made) + f": {life.tape(BELL).split(', ')[0]}",
          made == [False, False, True])

    # a fright with no word binds a stop
    life = Life()
    life.eyes = (RADIO, 0.6)
    life.live(20, WALK)
    took = life.fright()
    shown = life.shows()
    t.row("walking at a radio 0.6 m away, a fright with no word", "a stop at the radio: rest in every stretch",
          f"{took}, shows {shown}", took == "stopped" and shown == ", ".join(["rest"] * BINS))

    print(f"\n{t.lines - t.failed} of {t.lines} lines hold")
    return t.failed


if __name__ == "__main__":
    raise SystemExit(1 if check() else 0)
