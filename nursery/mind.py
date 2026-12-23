"""The mind: what stands between the room and the brain at every moment.

The Python here is the reference for the Rust mind the page runs (`mind/`). One moment:

1. the eye's reports go to the brain's map (`brain.space.moment`);
2. the map's things, read in the body's frame, fill the sense `ring`;
3. the brain's focus (drawn by surprise in the library) fills `eyes` and `gaze` and turns the
   head;
4. the moment's pay is the room's (meal, treat, stroke, sleep, hit), the curiosity pay
   (boredom falls with the surprise on the map, and that fall is paid as a meal is by hunger)
   and a fright where the hand comes at the body fast or lifts a Mochi that trusts it little;
5. its mood and its trust move with what the moment brought, and fill the sense `heart`;
6. the memory of heard words fills the sense `recall` (`recall.py`);
7. the brain lives the moment and answers its six slots.

The heart. Mood is how it is with itself: it follows its ease (1 less its heaviest need) and is
lifted or lowered by every pay. Trust is what the hand and the treats of its player were to it:
strokes, treats and a calm hand near it raise it; a hand that comes at it fast, a hand that
picks it up while it trusts little, and a hit with the hand close lower it. Both are born rules (spec `mind.heart`) on what was lived, and the
brain takes them as a sense: what a happy, a sad, a trusting or a shy Mochi does is learned
(`mother.py`). The gene `heart=False` holds both at their first values.

The ear. Two words as the ear codes them lie close (cosine 0.74 at the median of the word
table), most of each code being the level a band that a voice and a microphone lay on every
word. The brain takes a heard code with each band's mean over the utterance taken out
(`contract.adapted`): the takes of one word stay alike (0.89), two words lie apart (0.19), and
another microphone changes neither. The ear holds an utterance for `ear_hold` moments and its
fading echo for `ear_echo` more: a word is on the ear while the acts that answer it are chosen.
The page keeps the ear shut while Mochi's own voice sounds. A word excites it: while the word
or the louder half of its echo is on the ear, the answers are drawn at `word_heat` times the
choice's temperature, so a word is followed by acts it seldom shows, and a treat can pick one.

The voice. A spoken answer begins an utterance of `voice_hold` moments, and `voice_gap`
moments of silence follow it. What is said: a sound the brain was paid for at moments like this
one (`Brain.say`, its records of bound moments); else a word of its repertoire
(`repertoire.py`), where the records bring one back for the moment or, at one utterance in
seven (`recite`), one drawn by how often it was heard; else its own call, a sound it is born
with and no other Mochi has. Words are rare: a heard sound becomes a word of the repertoire
with a small chance that grows with how often a sound like it was heard.

Nothing here chooses an action. The ring is a fixed read of the map in the body's frame; the
gene `ring=False` leaves it silent, for a brain that reads the map's own sense alone. A brain
composed with the tuned coding takes every reading on tuned cells and the ring by kind (for
each kind the map holds, where its nearest thing lies); one composed with the plain coding
takes the room's readings side by side and the ring by bearing.
"""
from __future__ import annotations

import numpy as np

from contract import (ANSWER, BEARINGS, EAR, FLOOR, KIND, KINDS, LOOK, MOMENT, NEED_CENTRES,
                      PER_BEARING, READINGS, RING_BEARING, RING_NEAR, RING_PER_KIND, SENSES, SLOT,
                      SLOTS, SPEC, TASTED, TUNED, adapted, along, around, bells, body_tuned,
                      look_read, look_rows, made_up, near, rays_tuned, standard, wrap)
from quirk import Quirks
from recall import NAMELESS, Recall
from repertoire import Repertoire
from rows import whole

RULES = SPEC["mind"]
GENES = {
    "ring": True,          # the map read in the body's frame
    "curiosity": float(RULES["curiosity"]["gain"]),    # curiosity for a thing's full surprise on the map
    "curiosity_cap": float(RULES["curiosity"]["cap"]),  # the most curiosity of a moment
    "curiosity_relief": float(RULES["curiosity"]["relief"]),  # the boredom a unit of curiosity takes away
    "ear_hold": int(RULES["ear"]["hold"]),             # moments an utterance stays on the ear
    "ear_echo": int(RULES["ear"]["echo"]),             # moments its echo fades over after that
    "ear_gain": float(RULES["ear"]["gain"]),           # the length of a heard code as the brain takes it
    "word_heat": float(RULES["ear"]["heat"]),          # times the choice's temperature while a word is on the ear
    "lie_heat": float(RULES["posture"]["lie_heat"]),   # times the choice's temperature for the lie slot where it draws
    "rouse": float(RULES["ear"]["rouse"]),             # the arousal a word on the ear holds the brain at
    "voice_hold": int(RULES["voice"]["hold"]),         # moments an utterance of its own lasts
    "voice_gap": int(RULES["voice"]["gap"]),           # moments of silence after it
    "repertoire": True,    # words are the few heard sounds it took up (`repertoire.py`)
    "heart": True,         # mood and trust move with what is lived
    "recall": True,        # the memory of heard words shows what was paid after a word
    "quirks": True,        # the memory of quirks shows what was paid at a kind of toy (`quirk.py`)
    "liking": True,        # the tastes move with what a toy brought (spec `mind.liking`)
    "fancy": True,         # a bored Mochi wants the toy it likes best (spec `mind.fancy`)
    "recite": float(RULES["said"]["recite"]),          # the chance an utterance with no word for the moment is a word
    "sleep_calm": float(RULES["sleep"]["calm"]),   # the arousal threshold a brain lives at while lying; 0 for its own
    "rest_every": int(RULES["sleep"]["rest_every"]),   # moments between two rests while asleep; 0 for no rest
    "consolidation": float(RULES["sleep"]["consolidation"]),   # the brain's recall consolidation in this
                           # life (lessons of paid acts at paid moments and in a rest); None leaves the brain's own
    "startle": int(RULES["heart"]["fright"]["startle"]),   # moments a fright stops the body for; 0 for none
    "taught_by": "all",    # the pay the brain learns from: "all", or "player" for what its player
                           # did to it alone (treat, stroke, fright, hit)
    "near": 0.3,           # metres within which a thing is the focus's thing
    "search": bool(RULES["recall"]["search"]),   # a kind a word wants draws the eyes to the nearest known thing of it
    "ahead": 0.26,         # radians around the head's direction the eyes rest on with no focus
    "orient": True,        # something sudden takes the head and the eyes (spec `mind.orient`)
}
SILENT_LOOK = {name: np.zeros((1, LOOK.widths[name])) for name in READINGS}
MOOD, TRUST, FRIGHT = (RULES["heart"][k] for k in ("mood", "trust", "fright"))
LIKING, FANCY, ORIENT = RULES["liking"], RULES["fancy"], RULES["orient"]
QUIRK_TOYS = frozenset(int(k) for k in TASTED) | {KIND["hand"]}   # the kinds a quirk is kept for
PLAYERS_PAY = ("treat", "stroke", "fright", "hit")    # the pay a player's hand and button give
WEIGHTS = np.array(MOOD["weights"], dtype=float)


class Mind:
    def __init__(self, brain, room, seed: int = 0, traits: dict | None = None, **genes) -> None:
        """`traits`: what this Mochi is born with (spec `mind.traits`, `contract.born`); with
        none it is the Mochi the nursery schools, every factor at 1."""
        unknown = set(genes) - set(GENES)
        if unknown:
            raise ValueError(f"no gene {sorted(unknown)[0]!r}")
        self.gene = {**GENES, **genes}
        self.trait = standard()
        for name, value in (traits or {}).items():
            if name not in self.trait:
                raise ValueError(f"no trait {name!r}")
            self.trait[name] = [float(v) for v in value] if name == "taste" else float(value)
        if len(self.trait["taste"]) != len(TASTED):
            raise ValueError(f"a taste holds {len(TASTED)} numbers, one for each kind of toy")
        self.taste = np.ones(len(KINDS))    # times the curiosity a thing of each kind gives
        self.taste[TASTED] = self.trait["taste"]
        self.tasted = frozenset(int(k) for k in TASTED)
        self.since_fancy = int(FANCY["every"])   # moments since its liking last made it want a toy
        self.fancied: int | None = None     # the kind its liking made it want at this moment
        if self.gene["taught_by"] not in ("all", "player"):
            raise ValueError(f"taught_by is \"all\" or \"player\", not {self.gene['taught_by']!r}")
        self.brain, self.room, self.home = brain, room, brain.space
        held = getattr(getattr(brain, "recall", None), "consolidation", None)
        if (self.gene["consolidation"] is not None and held is not None
                and float(held) != float(self.gene["consolidation"])):
            brain.retune(recall_consolidation=float(self.gene["consolidation"]))
        self.rng = np.random.default_rng((seed, 5))
        self.call = adapted(EAR.code(made_up(np.random.default_rng((seed, 6)))))
        self.repertoire = Repertoire(EAR.width, seed, **{
            **{k: RULES["repertoire"][k] for k in ("agree", "fade", "most", "traces")},
            "kept": int(RULES["repertoire"]["spoken"]["kept"]),
            "spoken_agree": float(RULES["repertoire"]["spoken"]["agree"]),
            "take": float(RULES["repertoire"]["take"]) * self.trait["keen"]})
        self.recall = Recall(self.repertoire)
        self.quirk = Quirks(self.recall) if self.gene["quirks"] and self.gene["recall"] else None
        self.recall.quirk = self.quirk
        self.mood = float(MOOD["start"])
        self.trust = float(min(1.0, TRUST["start"] * self.trait["bold"]))
        self.hand_at: np.ndarray | None = None   # where the eyes saw the hand a moment ago
        self.since_fright = 1000            # moments since the last fright
        self.scolded = False                # a sharp sound reached it since the last moment
        self.startled = 0                   # moments the body is stopped for after a fright
        self.reached = False                # a thing of the wanted kind lies within reach
        self.uttering = self.quiet = 0      # moments left of its utterance, and of the silence
        self.said: str | None = None        # what the utterance begun at this moment is
        ring = brain.senses["ring"]
        self.tuned = (ring.stop - ring.start) == TUNED["ring"]   # how this brain takes its senses
        room.watch(self.home.centers)
        self.heard: list | None = None      # an utterance on the ear and its age in moments
        self.cool = float(brain.learner.config.temperature)   # the choice's own temperature
        self.hot = False
        self._posture(brain)
        self.saying: np.ndarray | None = None
        # a sampled action awaits its outcome (a loaded brain may hold one)
        self.pending = getattr(brain, "decision_id", None) is not None
        self.lying = False      # the body lies, as the moment's senses report it
        self.calmed = False     # the brain lives at the threshold `sleep_calm` while the body lies
        self.threshold = None   # the brain's own arousal threshold, read when it is first changed
        self.asleep_for = 0
        self.things: list = []              # the map's things in the body's frame
        self.own = np.zeros(len(SLOTS), dtype=int)   # the brain's own answers of the last moment
        self.attended: tuple = (None, False)  # the thing the eyes rest on; whether the focus chose it
        self.sought = False                 # whether a wanted kind drew the eyes to it
        self.toy: list | None = None        # the toy the eyes last rested on: kind, metres, moments since
        self.pointed: list | None = None    # the kind the hand last showed, and the moments since
        self.where: dict = {}               # the room's id of each thing the eyes saw, and where they saw it last
        self.habit: dict = {}               # how much each source of a sudden thing has worn off
        self.orient: dict | None = None     # what took the head: {"place", "left", "why"}
        self.oriented: str | None = None    # what took the head at this moment, for the mind view
        self.called: list = []              # what the ear and the hand brought since the last moment
        self.view: dict = {}
        self.moments = 0

    def hear(self, code: np.ndarray, key: np.ndarray | None = None) -> bool:
        """An utterance reaches the ear: the code the ear gives (`contract.EAR`), and the key of
        a spoken take where the ear gives one (`spoken.py`). Gives whether it was taken up as a
        word at this hearing."""
        heard = adapted(code)
        self.heard = [heard, 0]
        self.called.append(("word", None))
        self.room.heard()
        taken = self.gene["repertoire"] and self.repertoire.hear(heard, key)
        if self.gene["repertoire"] and self.gene["recall"]:
            arrive = float(RULES["recall"]["arrive"])
            shown = None if self.pointed is None else self.pointed[0]
            self.recall.heard(shown, {int(t["kind"]) for t in self.things
                                      if t["distance"] <= arrive})
        return taken

    def scold(self) -> None:
        """A sharp sound reaches it, as a shout is: a fright with no hand in it, at the next
        moment."""
        self.scolded = True

    def knock(self, place) -> None:
        """The player's hand knocks on the floor at `place` (the map's frame, metres)."""
        self.called.append(("knock", np.asarray(place, dtype=float).reshape(2)))

    def _sudden(self, sensed, at: np.ndarray, things: list) -> None:
        """The orienting reflex (spec `mind.orient`): what is sudden at this moment, and the
        head's turn to it."""
        called, self.called = self.called, []
        self.oriented = None
        for seen in sensed.seen:
            self.where[int(seen["id"])] = np.asarray(seen["place"], dtype=float)
        for key in list(self.habit):
            self.habit[key] *= float(ORIENT["fade"])
            if self.habit[key] < 0.01:
                del self.habit[key]
        if self.orient is not None:
            self.orient["left"] -= 1
            if self.orient["left"] <= 0:
                self.orient = None
        if not self.gene["orient"]:
            return
        sources = []
        for event in sensed.events:
            if event["e"] in ORIENT["events"] and int(event.get("id", -1)) in self.where:
                place = self.where[int(event["id"])]
                if np.linalg.norm(place - at) > float(ORIENT["own"]):
                    sources.append((f"{event['e']}:{int(event['id'])}", event["e"], place))
        for why, place in called:
            if why == "word":
                hands = [t for t in things if t["kind"] == KIND["hand"]]
                if hands:
                    sources.append(("word", "word", min(hands, key=lambda t: t["distance"])["place"]))
            else:
                sources.append(("knock", "knock", place))
        focus = self.brain.focus
        if focus is not None and focus.turned and focus.sense == "map" and things:
            new = min(things, key=lambda t: float(np.linalg.norm(t["place"] - focus.place[:2])))
            if np.linalg.norm(new["place"] - focus.place[:2]) <= self.gene["near"]:
                sources.append((f"new:{int(new['kind'])}", "new", None))
        for key, why, place in sources:
            habit = self.habit.get(key, 0.0)
            self.habit[key] = habit + 1.0
            if 1.0 / (1.0 + habit) < float(ORIENT["least"]):
                continue
            self.oriented = why
            if place is not None:
                self.orient = {"place": np.asarray(place, dtype=float), "left": int(ORIENT["hold"]),
                               "why": why}

    def _bearing(self, place: np.ndarray, at: np.ndarray, heading: float) -> float:
        """The bearing of a place from the body, as the map's things have it."""
        to = place - at
        if float(np.linalg.norm(to)) < 1e-9:
            return 0.0
        return self.room.handed * wrap(np.arctan2(to[1], to[0]) - heading)

    def _shown(self) -> int | None:
        """The kind of the thing the hand shows: the thing the eyes rest on where the hand, in
        view, is at it, or the thing nearest the hand where the eyes rest on the hand itself. A
        word names what was shown within `name_before` moments before it reached the ear: a
        spoken word arrives after it was begun, and the eyes move on."""
        thing = self.attended[0]
        if thing is None:
            return None
        at = float(RULES["recall"]["show_range"])
        if thing["kind"] == KIND["hand"]:
            by = [(float(np.linalg.norm(t["place"] - thing["place"])), int(t["kind"]))
                  for t in self.things if t["kind"] not in NAMELESS] if thing["seen"] else []
            by = [(far, kind) for far, kind in by if far <= at]
            return min(by)[1] if by else None
        if thing["kind"] in NAMELESS:
            return None
        hands = [t for t in self.things if t["kind"] == KIND["hand"] and t["seen"]]
        if any(np.linalg.norm(hand["place"] - thing["place"]) <= at for hand in hands):
            return int(thing["kind"])
        return None

    def _rested(self) -> tuple:
        """The kind of the thing the eyes rest on and how far it lies, (None, 0) for none."""
        thing = self.attended[0]
        return (None, 0.0) if thing is None else (int(thing["kind"]), float(thing["distance"]))

    def _toy(self) -> tuple:
        """The toy (or the hand) the eyes rest on within reach of a quirk, or rested on in the
        last moments, and how far it lay; (None, 0) for none. A treat is a thing that draws
        the eyes, so what it is for is the toy they were on before it."""
        return (None, 0.0) if self.toy is None else (self.toy[0], self.toy[1])

    def _watch_toy(self) -> None:
        kind, distance = self._rested()
        if kind in QUIRK_TOYS and distance <= RULES["quirk"]["range"]:
            self.toy = [kind, distance, 0]
        elif self.toy is not None:
            self.toy[2] += 1
            if self.toy[2] > int(RULES["recall"]["name_before"]):
                self.toy = None

    def _like(self, rate: float, goal: float) -> None:
        """The taste for the kind of toy the eyes rest on moves toward `goal` by `rate`."""
        kind, _ = self._toy()
        if self.gene["liking"] and kind in self.tasted:
            self.taste[kind] += float(rate) * (float(goal) - self.taste[kind])

    def _fancy(self, sensed, things: list) -> None:
        """A bored Mochi wants the toy it likes best (spec `mind.fancy`)."""
        self.fancied = None
        self.since_fancy += 1
        if (not self.gene["fancy"] or self.since_fancy < FANCY["every"]
                or self.recall.wanted is not None or self.recall.window is not None
                or float(sensed.raw_needs[2]) < FANCY["bored"]
                or sensed.body[5] > 0.5 or sensed.body[7] > 0.5):
            return
        arrive = float(RULES["recall"]["arrive"])
        known = {int(t["kind"]) for t in things if t["kind"] in self.tasted}
        at_it = {int(t["kind"]) for t in things if t["distance"] <= arrive}
        liked = [k for k in sorted(known - at_it) if self.taste[k] >= FANCY["least"]]
        if liked:
            kind = max(liked, key=lambda k: (self.taste[k], -k))
            self.recall.wanted = [kind, int(RULES["recall"]["want"]), 1.0]
            self.since_fancy, self.fancied = 0, kind

    def _heart(self, sensed, at: np.ndarray, total: float) -> bool:
        """Mood and trust after this moment. Gives whether the moment held a fright."""
        events = {event["e"] for event in sensed.events}
        self.recall.happened(events)
        worded = self.recall.window is not None     # a word on the ear takes the treat or the fright
        if "treat" in events and self.gene["recall"]:
            self.recall.treat()
            if self.quirk is not None and not worded:
                self.quirk.treat(*self._toy())
        if "treat" in events:
            self._like(LIKING["treat"], LIKING["most"])
        hand = next((s for s in sensed.seen if s["kind"] == KIND["hand"]), None)
        self.since_fright += 1
        fright = company = close = False
        if hand is not None:
            place = np.asarray(hand["place"], dtype=float)
            distance = float(np.linalg.norm(place - at))
            if self.hand_at is not None:   # over the time the room ran since it saw the hand last
                over = MOMENT * max(1, int(sensed.passed))
                step, to = place - self.hand_at, at - self.hand_at
                speed = float(np.linalg.norm(step)) / over
                nearing = float(step @ to) / max(float(np.linalg.norm(to)), 1e-9) / over
                fright = (nearing > FRIGHT["speed"] / self.trait["jumpy"]
                          and distance < FRIGHT["range"] and self.since_fright >= FRIGHT["every"])
                company = (speed < TRUST["slow"] and distance < TRUST["company_range"]
                           and self.since_fright >= TRUST["calm_after"])
            close = distance < TRUST["hurt_range"]
            self.hand_at = place
        else:
            self.hand_at = None
        if "lifted" in events and self.trust < FRIGHT["lift_trust"]:
            fright = True                   # taken off the floor by a hand it does not trust
        if self.scolded:
            fright, self.scolded = fright or self.since_fright >= FRIGHT["every"], False
        if fright:
            self._like(LIKING["fright"], LIKING["least"])
            self.since_fright = 0
            self.startled = int(round(self.gene["startle"] * self.trait["jumpy"]))
            total += float(FRIGHT["pay"])
            if self.gene["recall"]:
                self.recall.fright()        # the word on the ear holds a stop from here on
                if self.quirk is not None and not worded:
                    self.quirk.fright(*self._toy())
        if not self.gene["heart"]:
            return fright
        warm, touchy = self.trait["warm"], self.trait["touchy"]
        if "stroke" in events:
            self.trust += min(1.0, TRUST["stroke"] * warm) * (1.0 - self.trust)
        if "treat" in events:
            self.trust += min(1.0, TRUST["treat"] * warm) * (1.0 - self.trust)
        if company:
            self.trust += min(1.0, TRUST["company"] * warm) * (1.0 - self.trust)
        if fright:
            self.trust -= min(1.0, TRUST["fright"] * touchy) * self.trust
        if "hit" in events and close:
            self.trust -= min(1.0, TRUST["hurt"] * touchy) * self.trust
        ease = 1.0 - float(np.max(WEIGHTS * np.asarray(sensed.raw_needs, dtype=float)))
        ease += self.trait["sunny"]
        self.mood = float(np.clip(
            self.mood + MOOD["follow"] * (ease - self.mood) + MOOD["lift"] * total, 0.0, 1.0))
        return fright

    @property
    def listening(self) -> bool:
        """Whether an utterance is on the ear (its echo apart)."""
        return self.heard is not None and self.heard[1] < self.gene["ear_hold"]

    def _ear(self) -> np.ndarray:
        if self.heard is None:
            return np.zeros((1, EAR.width))
        code, age = self.heard
        over = age - self.gene["ear_hold"] + 1
        code = self.gene["ear_gain"] * code
        return code if over <= 0 else code * (1.0 - over / (self.gene["ear_echo"] + 1.0))

    def _heat(self) -> None:
        """A word on the ear excites it: while the word or the louder half of its echo is on
        the ear, the brain draws its answers at `word_heat` times its temperature, and its
        arousal is held at `rouse` or more (a brain calm in its routine neither samples nor
        learns; roused, it does both)."""
        heat, rouse = self.gene["word_heat"], self.gene["rouse"]
        on = (self.heard is not None
              and self.heard[1] < self.gene["ear_hold"] + self.gene["ear_echo"] // 2)
        if on and rouse > 0.0 and self.brain.arousal is not None:
            self.brain.arousal.level = max(float(self.brain.arousal.level), rouse)
        hot = on and heat != 1.0
        if hot != self.hot:
            self.brain.retune(temperature=self.cool * (heat if hot else 1.0))
            self.hot = hot

    def _posture(self, brain) -> None:
        """The lie slot drawn at `lie_heat` times the temperature the other slots are drawn at,
        wherever the brain draws its answers (aroused in `live`, and in `act`); a greedy answer
        is the same. A posture drawn anew with the full chance at every moment breaks a sleep
        after a few moments."""
        heat = float(self.gene["lie_heat"])
        if heat == 1.0 or getattr(brain, "_posture_heat", None) == heat:
            return
        if not hasattr(brain, "_choose"):     # a stand-in that draws nothing takes no notice
            return
        choose = getattr(brain, "_choose_plain", brain._choose)
        slot, slots = SLOT["lie"], len(SLOTS)

        def chosen(x, drive, free, *, greedy, temperature=None, **rest):
            if not greedy:
                base = brain.learner.config.temperature if temperature is None else temperature
                each = np.array(np.broadcast_to(np.asarray(base, dtype=float), (slots,)))
                each[slot] *= heat
                temperature = each
            return choose(x, drive, free, greedy=greedy, temperature=temperature, **rest)

        brain._choose_plain, brain._choose, brain._posture_heat = choose, chosen, heat

    def _sleep_calm(self, lying: bool) -> None:
        """While the body lies the brain lives at the arousal threshold `sleep_calm`, and at its
        own threshold again when the body is up. A brain at a threshold above the arousal it
        reaches lives each moment calm in its routine: it answers greedily and learns nothing,
        so a lying that its answers keep is kept. At its own threshold a schooled brain is
        roused at every moment, and the learning of each moment broke a sleep after a few
        moments (`battery.py` animal). 0 leaves the brain's own threshold at every moment."""
        calm = float(self.gene["sleep_calm"])
        if calm <= 0.0 or self.brain.arousal is None or lying == self.calmed:
            return
        if self.threshold is None:
            self.threshold = float(self.brain.arousal.config.threshold)
        self.brain.retune(arousal_threshold=calm if lying else self.threshold)
        self.calmed = lying

    def calm(self) -> None:
        """The choice back at its own temperature and the arousal at its own threshold (before
        the brain is saved)."""
        if self.hot:
            self.brain.retune(temperature=self.cool)
            self.hot = False
        self._sleep_calm(False)

    def _utter(self, observation) -> tuple[np.ndarray | None, str | None]:
        """What a spoken answer says at this moment, and what it is: "paid", "word", "call",
        or with the gene `repertoire` off what the brain's records give."""
        brain = self.brain
        sound, source = np.zeros(EAR.width), None
        if brain.bound is not None:
            sound = np.asarray(brain.say(observation), dtype=float).reshape(-1)
            source = (list(getattr(brain.bound, "said_from", [])) or [None])[0]
        if not self.gene["repertoire"]:
            return (sound.reshape(1, -1), source) if sound.any() else (None, None)
        if source == "said" and sound.any():
            return sound.reshape(1, -1), "paid"
        word = self.repertoire.of(sound) if source == "heard" else None
        if word is None and self.rng.random() < self.gene["recite"]:
            word = self.repertoire.draw()
        if word is not None:
            return word.reshape(1, -1), "word"
        return self.call.copy(), "call"

    # -- the senses the mind fills

    def _pose(self, body: np.ndarray) -> tuple[np.ndarray, float]:
        heading = float(np.arctan2(body[9] - 0.5, body[10] - 0.5))
        return np.array([body[11] * FLOOR[0], body[12] * FLOOR[1]]), heading

    def _read_map(self, at: np.ndarray, heading: float, seen: list) -> list:
        out = []
        for thing in self.home.things():
            place = thing.get("place")
            if place is None or not len(thing["cells"]):
                continue
            place = np.asarray(place, dtype=float)
            to = place - at
            distance = float(np.linalg.norm(to))
            bearing = 0.0 if distance < 1e-9 else self.room.handed * wrap(
                np.arctan2(to[1], to[0]) - heading)
            look = look_read(thing.get("values"))
            in_view = thing["state"] == "seen"
            if in_view and seen:   # the eye's own reading where the thing is in view
                near = min(seen, key=lambda s: float(np.linalg.norm(s["place"] - place)))
                if near["kind"] == thing["kind"] and np.linalg.norm(near["place"] - place) < 0.2:
                    look = np.asarray(near["look"], dtype=float)
            out.append({"kind": int(thing["kind"]), "place": place, "distance": distance,
                        "bearing": bearing, "look": look, "seen": in_view,
                        "since": int(thing["since"]), "cells": thing["cells"],
                        "state": thing["state"]})
        return out

    def _ring(self, things: list) -> np.ndarray:
        ring = np.zeros((BEARINGS, PER_BEARING))
        if not self.gene["ring"] or not things:
            return ring.reshape(1, -1)
        gains = self.brain.orienting.gains(np.array([t["place"] for t in things])) - 1.0
        nearest = np.full(BEARINGS, np.inf)
        for thing, gain in zip(things, gains):
            k = int(round(thing["bearing"] / (2.0 * np.pi / BEARINGS))) % BEARINGS
            if thing["distance"] < nearest[k]:
                nearest[k] = thing["distance"]
                ring[k, :8] = thing["look"]
                ring[k, 8] = np.exp(-thing["distance"])
                ring[k, 9] = float(thing["seen"])
                ring[k, 10] = float(np.clip(gain, 0.0, 1.0))
        return ring.reshape(1, -1)

    def _ring_by_kind(self, things: list) -> np.ndarray:
        """The map by kind in the body's frame: for each kind the nearest thing's bearing on
        12 fields around the body, its nearness on 3 fields, and whether it is in view."""
        ring = np.zeros((len(KINDS), RING_PER_KIND))
        if not self.gene["ring"]:
            return ring.reshape(1, -1)
        nearest = np.full(len(KINDS), np.inf)
        for thing in things:
            k = thing["kind"]
            if thing["distance"] < nearest[k]:
                nearest[k] = thing["distance"]
                ring[k, :RING_BEARING] = around(thing["bearing"], RING_BEARING)
                ring[k, RING_BEARING:RING_BEARING + RING_NEAR] = near(thing["distance"])
                ring[k, -1] = float(thing["seen"])
        return ring.reshape(1, -1)

    def _gaze_tuned(self, thing, focused: bool, head: float) -> np.ndarray:
        gaze = np.zeros((1, TUNED["gaze"]))
        gaze[0, 20:23] = along(head, 3, -1.31, 1.31)
        if thing is not None:
            gaze[0, :12] = around(thing["bearing"], 12)
            gaze[0, 12:20] = near(thing["distance"], 8)
            gaze[0, 23] = float(focused)
            gaze[0, 24] = float(thing["seen"])
        return gaze

    def _attended(self, things: list, head: float) -> tuple[dict | None, bool]:
        """The thing the eyes rest on: the nearest known thing of the kind a word wants,
        else the focus's thing, else the nearest thing in view straight ahead of the head."""
        wanted = self.recall.wanted
        self.sought = False
        if self.orient is not None and things:     # something sudden holds the eyes
            near = min(things, key=lambda t: float(np.linalg.norm(t["place"] - self.orient["place"])))
            if np.linalg.norm(near["place"] - self.orient["place"]) <= self.gene["near"]:
                self.sought = True
                return near, True
        if self.gene["search"] and wanted is not None:
            sought = [t for t in things if t["kind"] == wanted[0]]
            if sought:
                self.sought = True
                return min(sought, key=lambda t: t["distance"]), True
        focus = self.brain.focus
        if focus is not None and things:
            best = min(things, key=lambda t: float(np.linalg.norm(t["place"] - focus.place[:2])))
            if np.linalg.norm(best["place"] - focus.place[:2]) <= self.gene["near"]:
                return best, True
        ahead = [t for t in things if t["seen"] and abs(wrap(t["bearing"] - head))
                 <= self.gene["ahead"]]
        return (min(ahead, key=lambda t: t["distance"]), False) if ahead else (None, False)

    def _curiosity(self, things: list) -> float:
        surprise = getattr(self.home, "surprise", None)
        if surprise is None or not things:
            return 0.0
        last = np.asarray(surprise.last[0], dtype=float)
        total = sum(min(float(last[np.asarray(t["cells"], dtype=int)].max()), 3.0) / 3.0
                    * float(self.taste[t["kind"]]) for t in things)
        return float(min(self.gene["curiosity_cap"], self.gene["curiosity"] * total))

    # -- one moment

    def moment(self, sensed, mode: str = "alone", shown=None) -> np.ndarray:
        """One moment of the life: `sense`, then `decide`."""
        self.sense(sensed)
        return self.decide(mode, shown)

    def move(self, room) -> None:
        """Another room: the map is emptied and keeps what it learned."""
        self.room = room
        room.watch(self.home.centers)
        self.home.reset()
        self.heard = None
        self.things = []
        self.recall.forget()
        if self.quirk is not None:
            self.quirk.forget()
        self.hand_at = None
        self.pointed = None
        self.toy = None
        self.where, self.habit, self.orient, self.called = {}, {}, None, []

    def sense(self, sensed) -> None:
        """The first half of a moment: the eye's reports reach the map, and the moment's
        observation and pay are made."""
        brain, home, room = self.brain, self.home, self.room
        at, heading = self._pose(sensed.body)
        home.moment(seen=[(s["kind"], s["place"], {f: r[0] for f, r in look_rows(s["look"]).items()})
                          for s in sensed.seen],
                    lit=np.asarray(sensed.lit, dtype=bool))
        things = self.things = self._read_map(at, heading, sensed.seen)
        self._sudden(sensed, at, things)
        thing, focused = self.attended = self._attended(things, sensed.head)
        self._watch_toy()
        shown = self._shown()
        if shown is not None:
            self.pointed = [shown, 0]
        elif self.pointed is not None:
            self.pointed[1] += 1
            if self.pointed[1] > int(RULES["recall"]["name_before"]):
                self.pointed = None
        head = float(sensed.head)
        turn_to = thing["bearing"] if focused else 0.0
        if self.orient is not None:
            turn_to = self._bearing(self.orient["place"], at, heading)
        room.set_head(turn_to)
        gaze = np.zeros((1, SENSES["gaze"]))
        gaze[0, 0], gaze[0, 1] = 0.5 + 0.5 * np.sin(head), 0.5 + 0.5 * np.cos(head)
        if thing is not None:
            gaze[0, 2] = 0.5 + 0.5 * np.sin(thing["bearing"])
            gaze[0, 3] = 0.5 + 0.5 * np.cos(thing["bearing"])
            held = 1.0 if self.sought else min(1.0, brain.focus.held / 20.0) if focused else 0.0
            gaze[0, 4] = held
            gaze[0, 5] = float(abs(wrap(thing["bearing"] - head)) < 0.15)
            gaze[0, 6] = float(thing["seen"])
            gaze[0, 7] = np.exp(-thing["distance"])
        # what is new takes boredom away, and that fall is paid as a meal is by hunger
        fall = min(float(sensed.raw_needs[2]),
                   self.gene["curiosity_relief"] * self._curiosity(things))
        room.curiosity(4.0 * fall)       # the room takes a quarter of the pay from boredom
        pay = dict(sensed.pay, curiosity=4.0 * fall)
        if self._heart(sensed, at, float(sum(pay.values()))):
            pay["fright"] = float(FRIGHT["pay"])
        if pay["curiosity"] >= RULES["quirk"]["delight"]:
            self._like(LIKING["delight"], LIKING["most"])
        if self.gene["liking"]:             # a liking that is not kept up passes
            born = np.asarray(self.trait["taste"], dtype=float)
            self.taste[TASTED] += float(LIKING["back"]) * (born - self.taste[TASTED])
        if self.quirk is not None:
            worded = self.recall.window is not None
            if pay["curiosity"] >= RULES["quirk"]["delight"] and not worded:
                self.quirk.delight(*self._toy())
            self.quirk.see(*self._rested(), word=worded)
        self._fancy(sensed, things)
        total = float(sum(pay.values()))
        taught = total if self.gene["taught_by"] == "all" else float(
            sum(pay.get(part, 0.0) for part in PLAYERS_PAY))
        wanted = self.recall.wanted
        self.reached = wanted is not None and any(
            t["kind"] == wanted[0] and t["distance"] <= RULES["recall"]["arrive"] for t in things)
        observation = {
            "ring": self._ring_by_kind(things) if self.tuned else self._ring(things),
            "eyes": SILENT_LOOK if thing is None else look_rows(thing["look"]),
            "gaze": self._gaze_tuned(thing, focused, head) if self.tuned else gaze,
            "rays": (rays_tuned(sensed.rays) if self.tuned else sensed.rays)[None],
            "touch": sensed.touch[None],
            "body": (body_tuned(sensed.body) if self.tuned else sensed.body)[None],
            "needs": sensed.needs[None], "since": sensed.since[None],
            "ear": self._ear(),
            "heart": np.concatenate([bells(self.mood, NEED_CENTRES, 1.0 / 3.0),
                                     bells(self.trust, NEED_CENTRES, 1.0 / 3.0)])[None],
            "recall": self.recall.read(),
        }
        observation = {name: given for name, given in observation.items()
                       if name in brain.senses}     # a brain takes the senses it was composed on
        if self.saying is not None:
            observation["voice"] = self.saying
        asleep = any(e["e"] == "slept" for e in sensed.events) or (
            self.asleep_for > 0 and sensed.body[5] > 0.5)
        self.asleep_for = self.asleep_for + 1 if asleep else 0
        self.lying = bool(sensed.body[5] > 0.5)
        every = self.gene["rest_every"] if (self.gene["consolidation"] or 0.0) > 0.0 or (
            self.gene["consolidation"] is None) else 0      # a rest teaches through the consolidation
        rest = True if every > 0 and asleep and self.asleep_for % every == 1 else None
        self.now = (observation, pay, total, rest, thing, at, heading, taught)

    def row(self) -> np.ndarray:
        """The brain's whole observation of the moment `sense` made (`rows.whole`)."""
        return whole(self.brain, self.now[0])

    def decide(self, mode: str = "alone", shown=None) -> np.ndarray:
        """The second half: the brain lives the moment. `mode` is "alone" (the brain acts and
        learns from its pay), "free" (it acts as it would alone and learns nothing) or "led"
        (`shown`, one answer a slot, moves the body; -1 leaves a slot to the brain). No mode
        teaches: lessons are given in the classroom, from the rows of many lives. `self.own`
        holds the brain's own answers, which a led body does not take."""
        brain, room = self.brain, self.room
        observation, pay, total, rest, thing, at, heading, taught = self.now
        if mode == "alone":
            self._heat()
            self._sleep_calm(self.lying)
            own = brain.live(observation, reward=[taught] if self.pending else None, rest=rest)
            self.pending = True
        elif mode in ("free", "led"):
            if self.pending:   # the outcome of its last act alone
                brain.learn([taught], [False], observation)
                self.pending = False
            own = brain.act(observation, greedy=mode == "led")
        else:
            raise ValueError(f"no mode {mode!r}")
        own = self.own = np.asarray(own).reshape(-1)
        answers = own
        if mode == "led":
            labels = np.asarray(shown, dtype=int).reshape(len(SLOTS))
            answers = np.where(labels >= 0, labels, own)
        if self.startled > 0:       # a fright stops the body: it stays and lets go of what it holds
            self.startled -= 1
            answers = np.array(answers)
            answers[SLOT["drive"]] = ANSWER["drive"]["stay"]
            answers[SLOT["hop"]] = 0
            answers[SLOT["mouth"]] = ANSWER["mouth"]["let go"]
        self.said = None
        if self.uttering > 0:
            self.uttering -= 1
            if self.uttering == 0:
                self.saying, self.quiet = None, self.gene["voice_gap"]
        elif self.quiet > 0:
            self.quiet -= 1
        elif int(answers[SLOT["voice"]]) == ANSWER["voice"]["speak"]:
            code, what = self._utter(observation)
            if code is not None:
                self.saying, self.uttering, self.said = code, self.gene["voice_hold"], what
        if self.heard is not None:
            self.heard[1] += 1
            if self.heard[1] >= self.gene["ear_hold"] + self.gene["ear_echo"]:
                self.heard = None
        self.recall.moment(answers, self.reached, self.said is not None)
        if self.quirk is not None:
            self.quirk.moment(*self.recall.past[-1])
        room.act(answers)
        focus = brain.focus
        self.view = {
            "focus": None if focus is None else {"place": focus.place[:2].tolist(),
                                                 "held": int(focus.held), "sense": focus.sense,
                                                 "salience": float(focus.salience)},
            "attended": None if thing is None else int(thing["kind"]),
            "pay": pay, "total": total, "answers": answers.tolist(),
            "said": self.said,
            "mood": self.mood, "trust": self.trust, "fright": "fright" in pay,
            "recall": dict(self.recall.shown(), event=self.recall.event),
            "quirk": None if self.quirk is None else {
                "kind": self.quirk.shown()["kind"], "event": self.quirk.event,
                "at": None if self.quirk.event is None else self.quirk.at},
            "shown": None if self.pointed is None or self.pointed[1] else int(self.pointed[0]),
            "fancied": self.fancied, "orient": self.oriented,
            "resting": bool(rest), "mode": mode, "at": at, "heading": heading,
        }
        self.recall.event = None
        if self.quirk is not None:
            self.quirk.event = None
        self.moments += 1
        return answers


def spec_check() -> None:
    assert sum(SENSES.values()) == int(SPEC["own_inputs"])
    assert sum(TUNED.values()) == int(SPEC["brain_senses"]["own_inputs"])
