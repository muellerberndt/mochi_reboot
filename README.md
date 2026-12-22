# Mochi 2.0

A virtual pet whose brain is a [Cadence](https://github.com/muellerberndt/cadence) neural network
(release 1.0.0rc1). Mochi lives in a small physical room that its player furnishes. It sees, hears,
keeps a map of where things are, remembers, rests, and learns from what its life pays.

The page runs no Python: the brain, the room and the mind between them are Rust compiled to
WebAssembly.

## Layout

| Folder | What it holds |
| --- | --- |
| `spec/` | `interface.json`, the contract between the room, the mind and the page: senses and their widths, the six action slots, needs, pay, the scene format |
| `brain/` | The Cadence brain's moment in Rust, checked against the Python library |
| `world/` | The room in Rust with Rapier 3D: body, toys, the senses the room owns, needs and pay |
| `voice/` | The ear and the voice in Rust: the code of a heard utterance, and a voice that says a code |
| `web/` | The page: the room in three.js, the treat button, the toy box, storage |
| `nursery/` | Where a young Mochi is schooled before it reaches a player: the reference mind in Python, a mother that shows the basic habits, a keeper, the classroom and the test battery |

## The nursery

`nursery/` runs on the Python library (`pip install "cadence-net[fast]==1.0.0rc1"`).

```sh
python nursery/school.py --out runs/a --lives 24 --moments 5000 --lead 1,0.5,0.25,0 --wean 20000 --battery
python nursery/battery.py runs/a/wean/brain.npz --out runs/a/battery.json
```

A schooling has three parts.

1. **Lives** (`life.py`). A young Mochi lives in furnished rooms with a keeper, and a mother
   answers every moment: what she would do with its senses (`mother.py`). In some stretches her
   answers move the body, in the others the young one's own. Each moment's observation is written
   beside her answer. No moment of a life is a lesson.
2. **The classroom** (`classroom.py`). The brain is taught from the rows of many lives, in
   lessons of 32 rows drawn across all of them, the seldom answers more often.
3. **Weaning** (`life.py --learn`). The brain lives alone and learns from what its life pays:
   meals, sleep, strokes, treats, and what is new to it as far as it is bored.

Why lives and lessons are apart: a lesson a moment, given in the order lived, does not teach a
habit. The mother shows one habit for hundreds of moments on end (walking to the food, lying on
the bed). Each stretch carries the brain to that habit's answers, and afterwards it answers
every moment with the most recent ones. Plain learners fail the same way on the same rows in
that order, and learn them when the rows are mixed. So the rounds follow the order a school
does: live, then learn from everything lived. From the second round on the taught brain acts in
part of each life while the mother keeps answering, and the next classroom also teaches what she
would have done where the young one's own acts led.

What the mother shows: eating when hungry and leaving food when fed, walking back to food seen
earlier, begging at the empty bowl, lying down on the bed when tired, going to a new toy,
carrying toys to the bed, calling when lonely, and answering a stroke. With the hand she shows
what its trust allows: fleeing a hand it does not trust, watching it from a distance, coming
when called, bringing what it carries, seeking the hand when lonely. With a word she does what
its memory of words shows. A low mood makes her stay and call, a high one makes her hop along.
`battery.py` counts each of them in scripted scenes on a schooled brain, with a control beside
each count (the same scene fed, without the toy, with a word it never heard, at a low trust).
`battery.py --mother` gives her own counts on the same scenes.

Every life has a keeper with a temper (`keeper.py`). A kind keeper visits, calls, strokes,
names toys and gives treats. A rough one rushes its hand at the young one and hits it. A mixed
one does both. The hand is in the room for more than half of a life, as a player's pointer is:
it glides to a place by the young one, rests there, follows, and strokes a young one that stays
under it. Each life begins at a trust drawn between 0.05 and 0.95, so the rows hold a shy Mochi
with a kind keeper as well as a trusting one with a rough keeper. A schooling runs its lives
with `--start wide`: a life begins at a drawn mood and drawn needs, and half of its thousands of
moments begin so again at a drawn trust. The rows then hold a starving, a worn out and a low
Mochi finding its way back, and a shy one late in a life.

Every line of a life's log carries the brain's vitals (`vitals.py`): how far its synapses moved
since the life began, the critic's error, what its rests taught, what its memories hold and the
answers each slot gave.

### Mood and trust

Mochi keeps two numbers about its life, and its brain takes both as the sense `heart`
(spec `mind.heart`).

**Mood** follows its ease, which is how far its heaviest need is from full, and every pay moves
it: a treat lifts it, a fright lowers it.

**Trust** is what its player's hand and treats were to it. Strokes, treats and a calm hand near
it raise it. A hand that comes at it fast gives it a fright, and a fright or a hit with the
hand close lowers it. A hand that leaves fast, or that moves beside it, is no fright. A hand
that picks it up gives it a fright while its trust is under 0.5; from 0.5 on it lets itself be
carried. A new Mochi begins shy, at 0.3.

Both are born rules on lived events. What a Mochi does with them is learned from the mother.
At a low trust it flees the hand at a distance that shrinks as its trust grows, and watches the
hand from just outside that distance, so a hand that rests near a shy Mochi draws it closer
moment by moment. The gene `heart=False` of the mind holds both numbers still.

### Tricks and names

A word the player says leaves a trace, and a memory keeps what followed it (`recall.py`,
spec `mind.recall`). The brain takes what the memory holds for the word on the ear as the sense
`recall`.

**A trick.** When a treat comes within 3.6 seconds of a word, a trick is bound to the word: a
tape of six stretches of 0.4 seconds, the answer of each action slot in each. A treat marks
acts: a hop, a take, a let go, a sound of its own, lying down. Where the window holds such
acts, the trick is those acts on a resting body, from the first of them to the last. Where it
holds none, the trick is the way Mochi moved before the treat, its drive and its turn. The next
time the word is heard the sense shows the tape stretch by stretch from its first act, and a
brain schooled on the mother's rows does what it shows. One treat binds a tape. A treat for a
repetition deepens it, a repetition with no treat fades it, and a word paid twelve times is
kept for good.

A player teaches a word in two ways. The word comes first: Mochi does something within the
window and the treat binds it. Or the act comes first and the player names it: Mochi hops, the
player says a word and gives a treat. That word reaches the mind after the hop, since the player
speaks on seeing it and the ear waits for the word to end. So where a word with no tape was
followed by no act, its window begins 1.6 seconds ahead of the word. A word that shows its tape
is paid for what was done since it was heard.

**A name.** A word said while the hand shows Mochi a thing names that kind of thing. The hand
shows a thing where it is at it (within 0.35 m) and Mochi's eyes rest on the thing or on the
hand. The word counts for what was shown in the 1.2 seconds before it reached the mind, since a
spoken word arrives after it was begun and the eyes move on. After three such hearings the word
wants the thing: the sense shows the kind until a thing of it is reached, and the mother's
habit is to go to it and take what can be carried.

**A call.** A word that holds neither a tape nor a name wants the hand.

The memory is a born structure. What it holds is lived, and doing what it shows is learned in
the nursery, where every life holds words with tapes and names from its first moment. The gene
`recall=False` leaves the sense at "nothing recalled", for a brain that has the pay of its
treats alone to bind a word to an act. `python nursery/recall_check.py` checks the binding on
scripted moments: a hop named as it happens, a turn, a take that took nothing, a late treat.

### A living pet in the page's room

`python nursery/bridge.py --brain brain.npz` serves the page and runs the reference mind with a
brain of the library behind it, so a schooled brain lives in the room of the page before the
mind is ported. `--mother` lets the mother move the body, and the page says so in a label.
`web/README.md` describes the bridge, and `python nursery/bridge.py --check` checks its frame
and its readings against the room itself.

### Words

Mochi rarely takes up a word to say. Every utterance that reaches its ear leaves a trace, a
sound like an earlier one deepens that trace, and a trace becomes a word of its own with a small
chance that grows with how often the sound was heard (`repertoire.py`). When it speaks it says a sound it was
paid for, else a word of that repertoire, else its own call: a sound it is born with.

The keeper's words in the nursery come from `nursery/words/`: 160 made-up words, eight takes
each, said by the voice crate and coded by its ear, so the brain is schooled on codes like the
ones the page's microphone gives. Two different words lie close as the ear codes them (cosine
0.74 at the median), because a voice and a microphone lay a level on every band of every word.
The mind takes each band's mean over the utterance out before the brain hears the code
(`contract.adapted`): the takes of one word stay alike (0.89), two words lie apart (0.19), and
another microphone changes neither. Two utterances count as one word at a cosine of 0.75 with
each frame's mean taken out as well (`contract.keyed`): of 24 words heard 40 times each in
mixed order, 94 hearings of 100 fall into the largest trace of their word and 3 into a trace of
another word.

## Licence

GPL-3.0, as the Cadence library.
