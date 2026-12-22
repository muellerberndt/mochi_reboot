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
what its trust allows: backing away from a hand it does not trust, watching it from a distance,
coming when called, bringing what it carries, seeking the hand when lonely. With a word she does what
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
since the life began, the critic's error, the lessons its recall memory gave its cortex, what
its memories hold and the answers each slot gave.

A Mochi that lives alone learns from its pay with the brain's actor, its critic and its
memories. Two parts of the library are held off in a life (spec `mind.sleep`, the genes
`consolidation` and `rest_every` of the mind): the recall memory's consolidation, and the rests
that teach through it. Both give the cortex a supervised lesson of a paid act that the brain
gives with its recall memory's read and does not give without it, and both read a positive pay
as the mark of an act worth keeping. A life's pay is the fall of a need, which is positive at
every moment of a sleep, a meal or a play, so the acts taught are whatever was sampled at
those moments. In lives of a schooled brain with the consolidation on, the mouth's answer went
from holding at 0.94 of moments to letting go at 0.93 after the sixteen lessons of one rest,
and the body starved. With the actor's own steps at zero the synapses moved at paid moments
all the same, about 300,000 of 392,640 at each lesson. With the consolidation at 0 none moved.

Lives of 10,000 moments from one schooled brain, five a setting, with no rests. With the
consolidation on, three of the five end with the mouth letting go at 0.91 of moments or more
and with 11 to 17 meals. With it off the five have 40 to 58 meals, and the lives of the same
brain that learns nothing have 30 to 39 meals in 8,000 to 9,500 moments.

What the brain's own learning makes of a player's answers, with no word in it: lives of 10,000
moments, four a setting, in which a player answers one thing Mochi does for the first 7,000
moments (`life.py --shape`). Each is read against two controls: the same brain learning
nothing, and a yoked player whose answers fall 4 to 20 s late, so as many fall and none
follows from what was done. Counts are in a thousand moments, over the answered stretch.

| the player's answer | learning | yoked | learning nothing |
|---|---|---|---|
| a treat after each call | 30 calls | 22 | 16 |
| a sharp sound after each call | 19 calls | 41 | 31 |
| a treat after each hop | 114 hops | 102 | 68 |
| a treat after each take | 2 takes | 2 | 2 |

A sharp sound after each call halves the calling against the yoked control, and the calls
come back within some thousand moments after the last one. A treat after each call raises it
by a third. Hops follow the mood, which every treat lifts, so a treat after a hop shows little
more than a treat at any time. Takes are too few to be met by a waiting player.

### Mood and trust

Mochi keeps two numbers about its life, and its brain takes both as the sense `heart`
(spec `mind.heart`).

**Mood** follows its ease, which is how far its heaviest need is from full, and every pay moves
it: a treat lifts it, a fright lowers it.

**Trust** is what its player's hand and treats were to it. Strokes, treats and a calm hand near
it raise it. A hand that comes at it fast gives it a fright, and a fright or a hit with the
hand close lowers it. A hand that leaves fast, or that moves beside it, is no fright. A hand
that picks it up gives it a fright while its trust is under 0.5; from 0.5 on it lets itself be
carried. A sharp sound is a fright with no hand in it: a word said at twice the usual level of
its player's voice or more (spec `mind.heart.fright.loud`). A new Mochi begins shy, at 0.3.

A fright stops the body for 0.6 seconds: it stays where it is, does not hop and lets go of
what it holds (gene `startle`, in moments). The start is born, as a reflex is. It makes a
fright an answer to what Mochi was doing: the act ends there, and the fright's pay falls on
it. With `startle=0` the brain alone decides what follows a fright. `bridge.py --check` holds
the scene: a sharp sound with no hand in the room at a trust of 0.6 gives one fright, a pay of
-0.3, a body at rest for the moments of the start, and a trust of 0.564 afterwards.

Both numbers are born rules on lived events. What a Mochi does with them is learned from the
mother. At a low trust it backs away from a hand that comes within a distance that shrinks as
its trust grows, with its eyes on the hand, and with a wall behind it it stays. It watches the
hand from just outside that distance, so a hand that rests near a shy Mochi draws it closer
moment by moment. The gene `heart=False` of the mind holds both numbers still.

The mother shows the fear in her drive: she backs away and keeps facing the hand. The fear
then lies in one answer that follows from trust and distance. Turning tail asks for a turn
whose side flips with trust and distance. A linear readout of the senses gives the turn toward
the hand in 0.89 of held-out rows and the turn away from it in 0.12, and a class on the hand
habits alone holds the agreement on such a turn at 0.30 after 1500 lessons. In the battery's
scene (`shy`: a hand comes at 0.3 m a second for 45 moments) the mother is touched in 0 of 6
trials at a trust of 0.1 and in 6 of 6 at a trust of 0.9.

### What a Mochi is born with

Every Mochi is born with numbers of its own, drawn from its seed and kept for its life
(spec `mind.traits`, `contract.born`). Each moves one rule of its mind.

| Trait | What it moves |
| --- | --- |
| `bold` | the trust its life begins at |
| `warm` | what a stroke, a treat and a calm hand near it add to its trust |
| `touchy` | what a fright and a hit take from its trust |
| `jumpy` | how slow a hand frightens it, and how long its start lasts |
| `sunny` | the ease its mood follows |
| `keen` | how readily a heard sound becomes a word of its own |
| `taste` | for each kind of toy, the curiosity a thing of that kind gives |

A trait is no sense of the brain. It shows in what a life pays and in how mood and trust move:
one Mochi warms to its player within a visit and another takes many, one finds balls dull and
bells a joy. The nursery schools the standard Mochi, every factor at 1, over lives that begin
at every mood, every need and every trust, which are what a trait moves. `bridge.py` gives
each Mochi of the page the traits of its seed, and `life.py --traits born` does so in the
nursery. `bridge.py --check` holds lines for the traits of a seed and for `bold`, `jumpy`, `touchy` and `taste`.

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

**A stop.** A word that comes with a fright holds a stop. A shouted word is a word and a fright
in one, so one shout binds it: its tape is a body at rest in every stretch. Said calmly
afterwards, the word shows that tape for 2.4 seconds. A stop fades as every tape does where it
was followed and nothing came, so a shout carries a few calm stops, and a stop bound often
enough is kept as a trick is. A second shout or a treat for a stop that was followed deepens
it.

Whether Mochi stays depends on how deep the stop is bound and on how hungry it is. The
battery's scene (`stopped`) puts food 1.8 m ahead and says the word on Mochi's way to it,
eight times a case, and counts the metres moved in the 2.4 s after the word:

| | A stop bound deep | A stop of one shout | A word never heard | No word |
| --- | --- | --- | --- | --- |
| Fed | 0.2 to 0.3 | 0.2 to 0.3 | 1.0 to 1.7 | 1.0 to 1.6 |
| Hungry | 0.2 to 0.6 | 0.2 to 1.2 | 1.1 to 1.6 | 1.1 to 1.5 |
| Fed, with little trust | 0.2 to 0.5 | 0.2 to 0.7 | 1.1 to 1.5 | 1.0 to 1.3 |

A fed Mochi stays for a word shouted once. A hungry one walks on to its food after one shout
in most askings (its drive stays in 0.68 of the moments, against 0.40 with no word) and stays
for a stop bound deep (0.94). The mother of the nursery does what a tape shows ahead of her
hunger, at a trust of 0.35 or more and at every hold a tape shows at. The brain's weighing of
a faint tape against its hunger is its own, and so is its staying at little trust.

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
