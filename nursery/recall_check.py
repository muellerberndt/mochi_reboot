"""The memory of heard words, checked on scripted moments (`recall.py`).

    python nursery/recall_check.py

No brain and no room: the answers of each moment are written here, a word is laid on the ear and
a treat is given, as a player would. Each line states what the memory must hold after it. The
words are takes of the nursery's word table, heard through the repertoire as in a life.
"""
from __future__ import annotations

import numpy as np

from contract import EAR, KIND, SLOT, SLOTS, adapted
from keeper import Words
from recall import BIN, BINS, RESTING, STARTS, Recall
from repertoire import Repertoire

NAMES = [["back", "stay", "ahead"], ["right", "none", "left"], ["no hop", "hop"],
         ["let go", "hold", "take"], ["quiet", "speak"], ["up", "down"]]


def answers(**given) -> np.ndarray:
    out = RESTING.copy()
    for slot, answer in given.items():
        out[SLOT[slot]] = answer
    return out


WALK, SPIN = answers(drive=2), answers(turn=2)


class Life:
    """A memory with its repertoire, moved a moment at a time."""

    def __init__(self) -> None:
        self.said = Words(3)
        self.repertoire = Repertoire(EAR.width, 0)
        self.recall = Recall(self.repertoire)

    def live(self, moments: int, given=RESTING, events=(), spoke: bool = False) -> None:
        """`events` are the room's events of the first of these moments: they tell of the answer
        before it."""
        for _ in range(moments):
            self.recall.happened(set(events))
            events = ()
            self.recall.moment(given, False, spoke)

    def hop(self, body=RESTING) -> None:
        """A hop: the answer, and the room's word that it took place a moment later."""
        hop = np.array(body).copy()
        hop[SLOT["hop"]] = 1
        self.live(1, hop)
        self.live(1, body, events=["hopped"])

    def hear(self, word: int, shown: int | None = None) -> int:
        self.repertoire.hear(adapted(self.said.take(word)).reshape(-1))
        self.recall.heard(shown, ())
        return int(self.repertoire.last)

    def tape(self, k: int) -> str:
        """The tape as words: by stretch, every answer that is no rest, with its share."""
        out = []
        for b in range(BINS):
            row = self.recall.tape[k, b]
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


def main() -> int:
    rows = []

    def row(what: str, wanted: str, got: str, ok: bool) -> None:
        rows.append((what, wanted, got, bool(ok)))

    # a trick named as it happens: the hop is over when the word reaches the mind
    life = Life()
    life.live(10, WALK)
    life.hop(WALK)
    life.live(10, WALK)                     # 1.2 s from the hop to the word on the ear
    k = life.hear(17)
    life.live(8, WALK)
    life.recall.treat()
    row("a hop, the word 1.2 s after it, a treat 0.8 s after the word", "hop",
        life.tape(k), life.recall.bound(k) and life.tape(k) == "hop")
    life.hear(17)
    shown = life.recall.shown()["acts"]
    row("the word again: what the sense shows at once", "a hop on a resting body",
        ", ".join(NAMES[s][a] for s, a in shown.items()),
        [shown.get(s) for s in range(len(SLOTS))] == [1, 1, 1, 1, 0, 0])
    life.live(5)
    life.hop()
    life.live(3)
    late = life.recall.followed()
    life.recall.treat()
    hold = float(life.recall.hold[k])
    row("answered in the second stretch and paid", "hop, in the first stretch; hold 0.84",
        f"{life.tape(k)}; hold {hold:.2f}", life.tape(k) == "hop" and abs(hold - 0.84) < 1e-9
        and late == 0.0)

    # followed with no treat: the hold falls
    life.recall.forget()
    life.hear(17)
    life.hop()
    life.live(40)
    faded = float(life.recall.hold[k])
    row("answered at once, no treat", "hold 0.84 times 0.85", f"hold {faded:.3f}",
        abs(faded - 0.84 * 0.85) < 1e-9)

    # the way it moved, where the window holds no marked act
    life = Life()
    life.live(20, SPIN)
    k = life.hear(18)
    life.live(6, SPIN)
    life.recall.treat()
    row("turning left, the word, a treat", "left in six stretches",
        life.tape(k), life.tape(k) == ", ".join(["left"] * 6))
    life.recall.forget()
    life.hear(18)
    life.live(12, SPIN)                     # 1.2 s of the turn, and the treat comes early
    life.recall.treat()
    row("the word again, a treat after 1.2 s of the turn", "the later stretches at 0.70",
        life.tape(k), life.tape(k) == "left, left, left, left 0.70, left 0.70, left 0.70")

    # a take that took nothing is no act
    life = Life()
    life.live(10, WALK)
    life.live(1, answers(drive=2, mouth=2))
    life.live(5, WALK)
    k = life.hear(19)
    life.live(6, WALK)
    life.recall.treat()
    row("walking, a take that took nothing, the word, a treat", "ahead in six stretches",
        life.tape(k), life.tape(k) == ", ".join(["ahead"] * 6))

    # two acts: from the first to the last
    life = Life()
    life.live(6, WALK)
    life.hop(WALK)
    life.live(3, WALK)
    life.live(1, WALK, spoke=True)
    life.live(4, WALK)
    k = life.hear(20)
    life.live(5, WALK)
    life.recall.treat()
    row("a hop, a sound of its own 0.5 s later, the word, a treat", "hop, speak",
        life.tape(k), life.tape(k) == "hop, speak")

    # the word first: an act since the word is the trick, and an earlier one is left out
    life = Life()
    life.live(6)
    life.live(1, spoke=True)
    life.live(9)
    k = life.hear(13)
    life.live(4)
    life.hop()
    life.live(4)
    life.recall.treat()
    row("a sound of its own, the word 1 s later, a hop, a treat", "hop",
        life.tape(k), life.tape(k) == "hop")

    # lying down
    life = Life()
    life.live(12, WALK)
    life.live(6, answers(lie=1))
    k = life.hear(21)
    life.live(6, answers(lie=1))
    life.recall.treat()
    row("lying down, the word 0.6 s later, a treat 0.6 s after the word",
        "down in two stretches: it lay since the word", life.tape(k), life.tape(k) == "down, down")

    # an act older than the reach of a first word
    life = Life()
    life.hop()
    life.live(20)
    k = life.hear(22)
    life.live(6)
    life.recall.treat()
    row("a hop 2.1 s before the word", "rest: the hop is out of reach",
        life.tape(k), life.tape(k) == ", ".join(["rest"] * 6))

    # a late treat
    life = Life()
    life.hop()
    k = life.hear(23)
    life.live(37)
    life.recall.treat()
    row("a treat 3.7 s after the word", "nothing", life.tape(k), not life.recall.bound(k))

    # a shouted word: the fright comes with the word and binds a stop
    life = Life()
    life.live(10, WALK)
    k = life.hear(5)
    life.recall.fright()
    hold = float(life.recall.hold[k])
    row("walking, a word shouted", "rest in six stretches; hold 0.60",
        f"{life.tape(k)}; hold {hold:.2f}", life.recall.bound(k)
        and life.tape(k) == ", ".join(["rest"] * 6) and abs(hold - 0.6) < 1e-9)
    life.live(40)
    life.hear(5)
    shown = life.recall.shown()["acts"]
    row("the word again, said calmly: what the sense shows at once", "a body at rest",
        ", ".join(NAMES[s][a] for s, a in shown.items()),
        [shown.get(s) for s in range(len(SLOTS))] == list(RESTING))
    life.live(40)
    faded = float(life.recall.hold[k])
    row("it stayed, and neither a fright nor a treat came", "hold 0.60 times 0.85",
        f"hold {faded:.3f}", abs(faded - 0.6 * 0.85) < 1e-9)
    life.hear(5)
    life.live(8, WALK)
    life.recall.fright()
    again = float(life.recall.hold[k])
    row("the word again, and a fright 0.8 s after it", "hold 0.804",
        f"hold {again:.3f}", abs(again - (0.51 + 0.6 * 0.49)) < 1e-9 and int(life.recall.paid[k]) == 2)

    # a trick's word shouted: the tape moves toward the stop
    life = Life()
    life.live(10)
    k = life.hear(6)
    life.live(3)
    life.hop()
    life.live(3)
    life.recall.treat()
    life.live(40)
    life.hear(6)
    life.recall.fright()
    once = life.tape(k)
    life.live(40)
    life.hear(6)
    life.recall.fright()
    row("a word that holds a hop, shouted twice", "the hop at 0.70 after one shout, rest after two",
        f"{once.split(', ')[0]}; {life.tape(k).split(', ')[0]}",
        once == ", ".join(["hop 0.70"] + ["rest"] * 5) and life.tape(k) == ", ".join(["rest"] * 6))

    # a late fright, and the word of a thing
    life = Life()
    k = life.hear(7)
    life.live(37)
    life.recall.fright()
    row("a fright 3.7 s after the word", "nothing", life.tape(k), not life.recall.bound(k))
    life = Life()
    for _ in range(3):
        k = life.hear(8, shown=KIND["ball"])
        life.live(40)
    life.hear(8)
    life.recall.fright()
    row("the word of a ball, shouted", "no stop; it names the ball",
        f"{life.tape(k)}; names kind {life.recall.named(k)}",
        not life.recall.bound(k) and life.recall.named(k) == KIND["ball"])

    wide = [max(len(r[c]) for r in rows) for c in range(3)]
    for what, wanted, got, ok in rows:
        print(f"{what:<{wide[0]}}  {wanted:<{wide[1]}}  {got:<{wide[2]}}  {'ok' if ok else 'FAILS'}")
    failed = [r[0] for r in rows if not r[3]]
    print(f"\n{len(rows) - len(failed)} of {len(rows)} lines hold"
          + ("" if not failed else ": " + "; ".join(failed) + " FAILS"))
    return len(failed)


if __name__ == "__main__":
    raise SystemExit(main())
