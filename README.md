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
   meals, sleep, strokes, treats, and its curiosity.

Why lives and lessons are apart: a lesson a moment, given in the order lived, does not teach a
habit. The mother shows one habit for hundreds of moments on end (walking to the food, lying on
the bed). Each stretch carries the brain to that habit's answers, and afterwards it answers
every moment with the most recent ones. Plain learners fail the same way on the same rows in
that order, and learn them when the rows are mixed. So the rounds follow the order a school
does: live, then learn from everything lived. From the second round on the taught brain acts in
part of each life while the mother keeps answering, and the next classroom also teaches what she
would have done where the young one's own acts led.

What the mother shows: eating when hungry and leaving food when fed, walking back to food seen
earlier, begging at the empty bowl, lying down on the bed when tired, going to a new toy and to
the hand, carrying toys to the bed, calling when lonely, and answering a stroke. `battery.py`
counts each of them in scripted scenes on a schooled brain, with a control beside each count
(the same scene fed, without the toy, without the hand). Tricks are not taught in the nursery.
A trick is a word the player says and a treat when the right act follows, and the battery
measures how fast a schooled brain picks one up, against a word that is never paid.

### Words

Mochi rarely takes up a word. Every utterance that reaches its ear leaves a trace, a sound like
an earlier one deepens that trace, and a trace becomes a word of its own with a small chance that
grows with how often the sound was heard (`repertoire.py`). When it speaks it says a sound it was
paid for, else a word of that repertoire, else its own call: a sound it is born with.

The keeper's words in the nursery come from `nursery/words/`: 160 made-up words, eight takes
each, said by the voice crate and coded by its ear, so the brain is schooled on codes like the
ones the page's microphone gives. Two different words lie close as the ear codes them (cosine
0.74 at the median), because a voice and a microphone lay a level on every band of every word.
The mind takes each band's mean over the utterance out before the brain hears the code
(`contract.adapted`): the takes of one word stay alike (0.89), two words lie apart (0.19), and
another microphone changes neither.

## Licence

GPL-3.0, as the Cadence library.
