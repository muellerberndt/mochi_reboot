# A key at the ear's own frame rate

The proposal for what the mind's word memories compare. With each utterance the ear hands over
the 208-value code, which is the brain's `ear` sense and stays as it is, and a key made from
the utterance's own frames. Two keys are compared along a warped path with open ends, and a
trace keeps takes as they are. The measurements are on recorded voices and on the table of
made-up words. The record of the measures on the 16-frame code is [LIKENESS.md](LIKENESS.md).

| part | |
|---|---|
| [The finding](#the-finding) | the rule against the target, in numbers |
| [What the ear hands over](#what-the-ear-hands-over) | the code for the brain, the key for the mind |
| [The key](#the-key) | |
| [The likeness](#the-likeness) | |
| [Traces](#traces) | kept takes, the level |
| [Functions](#functions) | Rust, C, the Python reference and its check |
| [The word table](#the-word-table) | the files beside `words.bin`, the level for the table, the vocabulary |
| [What the nursery and the page change](#what-the-nursery-and-the-page-change) | |
| [Recorded voices](#recorded-voices) | the measurements |
| [The made-up words](#the-made-up-words) | the measurements |
| [What was not measured](#what-was-not-measured) | |

## The finding

The code spreads an utterance over 16 frames, whatever its length, and two takes of one word
that the ear cut a little apart land on different frames. Under the nursery's rule, the cosine
of two 16-frame keys at 0.75, a speaker's take of a word is taken for the trace of that word in
30 of 100 cases. The best rule measured on those keys takes 64 of 100 and sends 4 of 100 to a
wrong word. A spoken command needs about 85 of 100, with 2 to 3 of 100 takes or fewer sent to a
wrong word among about 15 words.

One take of a speaker against kept takes of that speaker's words, on recorded voices: taken for
its own word / taken for another word / a take of a word that has no trace taken for a known
word. The level is 0.75 and the nearest kept take counts ([every
level](#one-take-against-kept-takes)).

| utterances | speakers | words a speaker | 16-frame keys: the cosine at 0.75, a trace of 1 take | 16-frame keys: warped at 0.8, the nearest of 2 kept (of 4 with the cut clips) | the rule at 0.75: 1 kept take | 2 kept | 4 kept |
|---|---|---|---|---|---|---|---|
| complete, every room | 56 | 14.6 | 0.298 / 0.030 / 0.056 | 0.639 / 0.039 / 0.160 | 0.677 / 0.012 / 0.050 | 0.794 / 0.007 / 0.075 |  |
| complete, 6 nats or more over the room | 36 | 11.9 |  |  | 0.812 / 0.005 / 0.042 | 0.902 / 0.003 / 0.067 |  |
| complete, 7 nats or more over the room | 30 | 10.3 |  |  | 0.840 / 0.005 / 0.043 | 0.921 / 0.003 / 0.074 |  |
| complete, speakers with 5 takes of 5 words or more | 6 | 8.3 |  |  | 0.690 / 0.000 / 0.007 | 0.777 / 0.000 / 0.015 | 0.858 / 0.000 / 0.018 |
| complete and cut by an end of the clip, every room | 185 | 14.0 | 0.137 / 0.013 / 0.018 | 0.512 / 0.022 / 0.111 | 0.444 / 0.003 / 0.013 | 0.568 / 0.003 / 0.021 | 0.666 / 0.002 / 0.031 |
| complete and cut, 6 nats or more over the room | 40 | 13.7 |  |  | 0.665 / 0.006 / 0.028 | 0.795 / 0.007 / 0.042 | 0.887 / 0.004 / 0.061 |
| complete and cut, 7 nats or more over the room | 25 | 11.5 |  |  | 0.765 / 0.008 / 0.038 | 0.869 / 0.007 / 0.055 | 0.938 / 0.002 / 0.073 |

Read against the target:

- **Above 6 nats.** Where an utterance stands 6 nats (26 dB) or more over its room, a
  repetition is taken for its word in 90 of 100 takes against two kept takes, and 0.3 of 100 go
  to a wrong word among 12 words. With the clips that an end cuts counted in it is 89 of 100
  against four kept takes, and 0.4 of 100 go to a wrong word among 14 words. Half of the
  recorded utterances stand that high.
- **Every room of the recordings.** 79 of 100 against two kept takes and 68 against one, with
  0.7 and 1.2 of 100 sent to a wrong word. With the cut clips counted in, 67 of 100 against
  four kept takes. The takes that are turned away are the quiet ones: of the fifth of the takes
  that stand lowest over their room (under 4.6 nats) 55 of 100 are taken, of the highest fifth
  (7.8 nats or more) 95 of 100 ([by the level over the room](#by-the-level-over-the-room)).
- **Short words.** yes, no, up, go, on, off and stop are taken about as often as the other
  words: 77 of 100 over every room and 92 of 100 above 6 nats, against two kept takes. "up" is
  the hardest of them: 43 of 100 over every room, 83 of 100 above 6 nats ([the short
  words](#the-short-words)).
- **A new word.** A take of a word that has no trace is taken for a known word in 1 to 8 of 100
  cases, more often the more takes are kept.
- **Two voices.** One word said by two speakers is one word in fewer than 1 of 100 pairs. Each
  voice of a household gets traces of its own, as under every rule measured.

The target is met for a voice that stands 26 dB over the room at the microphone, and missed for
quieter takes. The ear knows which of the two an utterance is: its level and the room's level
come with it ([what the ear hands over](#what-the-ear-hands-over)).

On the table of made-up words the rule needs another level. The synthesized takes of one word
are far more alike than a person's repetitions, and two made-up words lie nearer than two
recorded words: [the word table](#the-word-table) gives 0.85 for the table and says how its
words are chosen.

## What the ear hands over

| | what | size | for |
|---|---|---|---|
| `code` | 16 frames of 13 bands, at unit length | 208 values | the brain's `ear` sense, unchanged |
| `key` | frames of 26 values, [the key](#the-key) | 50 frames at the most: 1,300 values | the mind's word memories: the repertoire's traces, the word memory's tapes, the naming tallies |
| `level`, `duration`, `frames` | the mean level of the utterance's frames in nats, its seconds, its 10 ms frames | | unchanged |

Both come from one cut of the stream, and the key changes no value of the code: of 91,689
utterances cut from the recorded clips every code equals the code of its span of the stream
within 2.88e-8, and the table example writes `words.bin` and `words.json` byte for byte as they
lie in `nursery/words/`.

The key takes the frames of the cut and up to 4 frames of the stream on each side of it: before
the run of sound that leads to the onset, and after the last loud frame. The ear keeps such a
frame only in an unbroken run of frames that hold sound next to the cut. A frame of digital
silence, and one that reaches into it, ends the run. With a microphone whose stream holds no
digital silence a page's key has 4 frames on each side.

A key of 50 frames is 5.2 kB as `f32`. A repertoire of 64 traces of 4 takes holds 1.3 MB of
keys at the most.

The tables of this file sort utterances by "nats over the room": the utterance's mean level
(`Utterance.level`, `ear_level`) less the room's level as the ear tracked it at the utterance's
first frame (`Ear::floor`, `ear_floor`), both in nats of log power. 6 nats are 26 dB.

## The key

`key::key(frames)` in `src/key.rs`, with the constants there:

```
frames  the utterance's log-mel frames, 13 bands every 10 ms, with up to MARGIN = 4 frames
        of the stream before the ear's cut and after it
pool    p = max(POOL, ceil(frames / MOST)), POOL = 2 and MOST = 50: every p frames become
        one, their mean (the last group may hold fewer)
floor   each band of a pooled frame is at least the frame's loudest band less FLOOR = 12 nats
terms   the 13 cosine terms of a pooled frame over its bands (the DCT-II at unit length);
        term 0, the frame's level, times LEVEL = 0.3, and term k times sqrt(k)
means   each term's mean over the frames of the key is taken out
moves   beside each term its slope, (x[t+1] - x[t-1] + 2 (x[t+2] - x[t-2])) / 10 with the
        ends held; one factor for all slopes sets the sum of their squares to
        MOVES * MOVES = 0.49 of the sum of the squares of the terms
scale   one factor for the whole sets the mean squared frame to 1
key     n frames of WIDTH = 26 values, 13 terms and 13 slopes, n <= 50
```

What each step does, with its measured effect in [the rule's parts](#the-rules-parts):

- **The frames around the cut.** The ear cuts where the sound stands clear of the room, and the
  soft beginning and end of a word fall on one side of the cut in one take and on the other in
  the next. With 4 frames on each side both takes hold them. Without them the share of
  utterances whose nearest other utterance is a take of their word falls from 0.964 to 0.936.
- **20 ms.** Frames of 10 ms part the takes as well as frames of 20 ms and cost four times the
  work.
- **The floor.** A band with next to no sound in it holds the room's noise in one take and
  nothing in another. On recorded voices the floor changes little. On the made-up words, where
  a clean take meets a take in a room, the floor and the spare frames of the likeness halve the
  pairs that are told wrong, from 0.094 to 0.046 ([the floor and the spare
  frames](#the-floor-and-the-spare-frames)).
- **Cosine terms weighted by sqrt(k).** The higher terms hold the fine shape across the bands,
  which tells one vowel or consonant from another. Unweighted, the broad tilt of the spectrum
  rules the distance.
- **The means out.** A level that a microphone or a voice lays on a band lies on every frame
  alike and goes out with the mean. A key whose bands all lie above the floor has the same
  values through any such microphone, and a gain moves no value of any key (tests of the crate
  hold both).
- **The level term.** Where a word is loud and where it is quiet is part of the word. At the
  weight 0.3 the term takes the pairs wrong from 0.060 to 0.055. At the weight 1 it counts for
  too much: on a form of the rule with a reach of 30 % and no slopes the pairs wrong rise from
  0.095 without the term to 0.159.
- **The slopes.** The way the terms move tells a rising sound from a falling one in frames that
  read alike.

## The likeness

`key::likeness(a, b)`:

```
a, b      two keys, of n and of m frames
d(i, j)   the squared distance of frame i of a and frame j of b: 26 values
partners  i and j with |i (m - 1) - j (n - 1)| <= max(REACH (n - 1)(m - 1) / 1000, n - 1, m - 1),
          REACH = 500, in whole numbers
open(n)   min(ENDS n / 1000 + SPARE, n - 1) in whole numbers, ENDS = 100 and SPARE = 2
begin     c(i, 0) = 2 d(i, 0) for i <= open(n), and c(0, j) = 2 d(0, j) for j <= open(m)
step      c(i, j) = the least of c(i-1, j) + d(i, j), c(i, j-1) + d(i, j) and
          c(i-1, j-1) + 2 d(i, j), and of the beginning where the pair may begin a path;
          a pair keeps the frames (i0, j0) its path began at, and of two paths at one cost
          the one with the smaller i0 + j0
end       a pair (n - 1, j) with j >= m - 1 - open(m), or (i, m - 1) with i >= n - 1 - open(n)
mean      c(i, j) / (i + j + 2 - i0 - j0) at an end
likeness  max(1 - (the least mean over the ends) / 2, -1), and 0 where a key is empty
```

A path lays the frames of one key on the frames of the other. A step in one key counts the
distance once and a step in both counts it twice, so a path through all of two keys of n and m
frames counts n + m distances, however it bends. The reach lets a frame lie up to half the
length from its partner: a take said slower, or with its first sound drawn out, finds its
frames. The open ends let a path leave out a tenth of a key and 2 frames at each end at no
cost: the frames around the ear's cut are among them (`SPARE` is `MARGIN / POOL`, the 4 frames
beside the cut as frames of a key), and so is a beginning or an end that one take lacks.

- The likeness of a key and itself is 1, and `likeness(a, b)` equals `likeness(b, a)` exactly:
  the band of partners and the open ends are set in whole numbers.
- Two keys of one length on the straight path through all their frames give the cosine of the
  two keys. Each pair keeps the path of least cost, and a path that begins inside a key is
  divided by fewer steps, so the likeness can lie under that cosine: by 0.02 at the most for
  keys with a cosine of 0.8 or more among 6,000 drawn pairs, and by more for keys of 2 to 5
  frames with little in common.
- The work is the pairs inside the reach times 26 (`key::work(n, m)`): 48,100 multiplications
  for two keys of 50 frames, which is the most, 21,823 at the mean over the recorded complete
  utterances, 27,674 with the cut ones, and 13,498 over the table's takes. On the build machine
  the native crate takes 21 microseconds for two keys of 30 frames and 61 to 73 for two of 50;
  a heard word against 64 traces of 4 takes is 256 comparisons, 5 to 19 ms. In the wasm build
  under Node on the same machine one comparison took 12 microseconds for keys of 20 and 22
  frames and 114 for keys of 40 and 43 (`check/wasm_smoke.mjs` prints it): 256 comparisons of
  keys of 40 frames are about 30 ms.

## Traces

A trace is takes as they are: the keys of the last `KEPT` utterances that joined it. The
likeness of an utterance and a trace is the largest likeness of its key and a kept key.

```
hear(key):
    best = the trace with the largest likeness to key
    if likeness(key, best) >= agree:  best keeps key, and drops its oldest key past KEPT
    else:                             a trace begins with key
```

`KEPT` = 4 and `agree` = 0.75 on a page. A mean of keys has no meaning here, since two keys
differ in length. On the 16-frame keys, where a mean can be taken, kept takes did better too:
under the warped likeness with the cut clips the nearest of four kept takes took 0.512 of the
repetitions and their mean 0.325 ([LIKENESS.md](LIKENESS.md#one-take-against-traces)).

The level sets the trade between repetitions taken and new words taken for known ones. Against
two kept takes, complete utterances:

| `agree` | every room: own word / another word / a new word taken | 6 nats or more over the room |
|---|---|---|
| 0.70 | 0.914 / 0.015 / 0.254 | 0.973 / 0.006 / 0.246 |
| 0.725 | 0.867 / 0.012 / 0.157 | 0.950 / 0.006 / 0.147 |
| 0.75 | 0.794 / 0.007 / 0.075 | 0.902 / 0.003 / 0.067 |
| 0.775 | 0.687 / 0.005 / 0.032 | 0.820 / 0.002 / 0.020 |
| 0.80 | 0.528 / 0.003 / 0.010 | 0.681 / 0.001 / 0.004 |

At 0.75, 0.3 to 0.7 of 100 takes go to a wrong word and a new word is taken for a known one in
7 to 8 of 100 cases. A lower level takes more repetitions and more new words: at 0.70 every
fourth new word joins the trace of a known one. On a stream of one speaker's takes in mixed
order the level 0.75 puts 4 of 100 hearings or fewer into a trace of another word ([a stream of
one speaker](#a-stream-of-one-speaker)).

More kept takes take more repetitions: 0.444, 0.568 and 0.666 of them for 1, 2 and 4 kept takes
over every room with the cut clips, 0.665, 0.795 and 0.887 above 6 nats. A word a page hears
for the first time has one kept take, and its trace fills as the word is said again.

## Functions

| | |
|---|---|
| Rust | `mochi_voice::key::key(frames: &[Frame]) -> Vec<f32>`, `key::likeness(a: &[f32], b: &[f32]) -> f64`, `key::work(n, m)`, `key::pool_of(frames)`, and the constants `MARGIN`, `POOL`, `MOST`, `WIDTH`, `FLOOR`, `LEVEL`, `MOVES`, `REACH`, `ENDS`, `SPARE`. `Ear::push` and `Ear::flush` give `Utterance { code, key, level, duration, frames }`. |
| C, for a page and for `ctypes` | `ear_key_len(ear)` and `ear_key(ear, out)`: the key of the utterance last taken with `ear_take`. `key_likeness(a, a_len, b, b_len)`: lengths in values. `key_of_frames(frames, count, out_ptr, out_len)`: the key of log-mel frames, for a clip (`ear_log_mel` gives its frames). `key_width()`: 26. |
| Python | `check/key.py`: `key_of(frames)`, `likeness(a, b)` and `likeness_to(key, others)`, which compares one key with many at once. Plain numpy, the reference for `nursery/contract.py`. |

`python check/key.py` draws 27 words of 1 to 308 frames with stretches of bands that lie at the
floor, and takes of three of them said slower or faster, cut apart and with a level on each
band. It compares the reference with the crate:

```
27 keys of 1 to 50 frames from 1 to 308 frames of sound
a key value: the largest difference to the crate 0.00e+00 (allowed 1e-05)
a likeness, 261 pairs from 0.015 to 1.000: the largest difference to the crate 2.93e-08 (allowed 1e-06)
one key against many at once: the largest difference to one by one 0.00e+00
the reference and the crate agree
```

With `--corrupt` one reference key value moves by 1e-4 and one reference likeness by 1e-5, and
the run ends with "the reference and the crate DIFFER" and status 1. The run also fails with
any one of `FLOOR`, `SPARE`, `REACH` and `MOST` changed in the reference.

The reference walks one path in 1.6 ms and one key against 256 in 86 ms on the build machine. A
nursery that hears takes of the word table needs no path at school time: [the word
table](#the-word-table) carries the likeness of every two takes.

## The word table

`cargo run --release --example table -- <out_dir>` writes three files beside `words.bin` and
`words.json`, for the same 160 words and 8 takes in the same order:

| file | holds | bytes |
|---|---|---|
| `keys.bin` | the keys of the 1280 takes as the ear handed them over, one after another, little-endian `f32`, 26 values a frame | 3,542,448 |
| `keys.json` | `frames`: the frames of each take's key, word by word; `width`; `rule`: the constants of `src/key.rs`; `spread`: the rows in an order whose first n rows are n words that lie far apart under the key | 6,835 |
| `alike.bin` | the likeness of every two takes: 1280 rows of 1280 little-endian `f32`, take `8 w + t` of word `w` | 6,553,600 |

A key of the table holds 26.6 frames at the mean, 8 at the least and 48 at the most. Take `k`'s
key begins at the sum of the frames of the takes before it, times 26 values. A nursery that
says a take of the table knows its row and take, so the likeness of a heard take and a kept
take is one read of `alike.bin`, and `keys.bin` is for a mind that walks the paths itself.
`words.bin` and `words.json` come out byte for byte as they lie in `nursery/words/`.

**The level for the table: 0.85.** At the page's 0.75 the table's words run together. Words
drawn at random as a keeper draws them, four kept takes ([one take against kept
takes](#one-take-against-kept-takes-of-made-up-words)):

| level | 14 words: own word / another word / a new word taken | 64 words |
|---|---|---|
| 0.75 | 0.9769 / 0.0048 / 0.3354 | 0.9744 / 0.0115 / 0.7347 |
| 0.80 | 0.9728 / 0.0044 / 0.1614 | 0.9705 / 0.0106 / 0.4744 |
| 0.85 | 0.9649 / 0.0035 / 0.0464 | 0.9634 / 0.0088 / 0.1981 |
| 0.875 | 0.9559 / 0.0031 / 0.0282 | 0.9552 / 0.0079 / 0.1116 |
| 0.90 | 0.9184 / 0.0022 / 0.0121 | 0.9199 / 0.0056 / 0.0503 |

At 0.85 a repetition of a table word is taken in 96 of 100 cases, 0.4 of 100 go to a wrong word
and a new word is taken for a known one in 5 of 100. The last two shares are near those of
recorded voices at 0.75 above 6 nats (0.3 and 7 of 100). On a stream of 24 words drawn at
random, at 0.85 with four kept takes, 3 of 100 hearings fall into a trace of another word and a
word has 1.4 traces; at 0.75 it is 18 of 100, and 13 of 100 words have no trace of their own.

The reason is in the pairs. Two takes of a made-up word in a room have a likeness of 0.935 at
the median and 0.842 at the least, where a speaker's two takes of a recorded word have 0.79 at
the median and 0.63 at 5 %. Two different made-up words in a room reach 0.72 in 5 of 100 pairs,
two recorded words of a speaker 0.64. The words of one syllable lie nearest: at 0.75 two of
them in a room are taken for one word in 22 of 100 pairs, at 0.85 in 8 of 100. The likely
reason: a key takes each term's mean over the utterance out, and with one vowel in the word
that mean is most of the vowel.

**The vocabulary.** The table holds enough words that lie apart, and no new words are needed if
they are taken in the right order ([words that lie apart](#words-that-lie-apart)):

- Among 14 words drawn at random, two takes of two different words reach a likeness of 0.845
  (the mean of 20 draws), and 1.3 of 100 such pairs stand at 0.75 or more.
- Among the first 14 rows of `spread` in `keys.json` the largest likeness of two takes of two
  different words is 0.650, among the first 24 rows 0.704 and among the first 64 rows 0.794.
- With the first 14 rows as the vocabulary and the next 14 as new words, the page's level 0.75
  works on the table: 0.9996 of the repetitions are taken against four kept takes, none goes to
  a wrong word and no new word is taken for a known one. A new word drawn from the rest of the
  table is taken for a known one in 28 of 100 cases at 0.75 and in 4 of 100 at 0.85, so the new
  words come from the head of `spread` too. With 64 rows and the next 64 as new words, 0.85
  gives 0.987 / 0.000 / 0.060 and 0.875 gives 0.982 / 0.000 / 0.007.
- The first rows of `spread` in `words.json`, which sets the words apart by their codes, serve
  at 0.85 as well: 14 rows give 0.997 / 0.000 / 0.000, and 64 rows 0.978 / 0.0005 / 0.151.

So a keeper that draws its words from all 160 rows needs 0.85, and words that lie further apart
come from the head of `spread` in `keys.json`. A clean take and a take in a room of one word
are less alike than two takes in a room (unlike in 37 of 100 pairs at 0.85, where two takes in
a room are unlike in 1 of 1000). A trace that keeps four takes holds both kinds, and with one
kept take 77 of 100 repetitions are taken at 0.85 among 14 words drawn at random.

## What the nursery and the page change

The nursery (`nursery/contract.py`, `nursery/repertoire.py`, the word memory and the naming
tallies, the keeper's words):

1. `contract.py` takes `key_of`, `likeness` and `likeness_to` of `check/key.py` with their
   constants, and the level: 0.75 for a microphone, 0.85 for the word table.
2. A take the keeper says carries its row and take beside its code, or its key from `keys.bin`.
3. A trace keeps the keys of the last 4 takes that joined it in place of a mean key, and the
   likeness of an utterance and a trace is that of the nearest kept key. On the table it is
   read from `alike.bin`.
4. The trace's code for the brain and the voice (the mean of the codes that joined) stays as it
   is: the brain sees no key.
5. Every memory that asks whether two utterances are one word (the repertoire, the word
   memory's tapes, the naming tallies) asks through the same likeness.
6. The keeper draws its words from all rows at the level 0.85, or from the first rows of
   `spread` in `keys.json`.
7. `nursery/words/` gets `keys.bin`, `keys.json` and `alike.bin` from a run of the table
   example: 10.1 MB beside the 1.1 MB of `words.bin`.

The table's takes are taken for their word more often than a person's: 96 to 100 of 100 at the
table's levels, against 67 to 90 of 100 on recorded voices at 0.75. A brain schooled on the
table meets more turned-away repetitions on a page than at school, unless the keeper passes
over a share of its hearings.

The page (`web/`):

1. After `ear_take` it reads `ear_key_len` and `ear_key` and keeps the key with the utterance,
   beside the code that goes to the brain.
2. The mind's memories compare keys with `key_likeness` and keep 4 keys a trace, with the level
   0.75.
3. It reads `ear_level` and `ear_floor` with each utterance. A take under 5.7 nats over its
   room is taken in 55 to 76 of 100 cases against two kept takes, a take above that in 84 to
   95; a page can ask for a louder or nearer voice there.
4. For a clip heard whole (`ear_hear`), `ear_log_mel` and `key_of_frames` give the key.

## Recorded voices

### The recordings and how they were heard

The Speech Commands dataset, version 0.02: P. Warden, "Speech Commands: A Dataset for
Limited-Vocabulary Speech Recognition", arXiv:1804.03209 (2018), published under the Creative
Commons Attribution 4.0 licence. 105,829 clips of one second by 2,618 speakers, each one word
of 35. Nothing of the dataset is in this repository: no sound, no codes and no keys. This file
holds numbers measured on it.

The clips were heard as [LIKENESS.md](LIKENESS.md#how-the-clips-were-heard) describes: each
clip in a stream of its own with a room made of its quietest frames, pushed to `Ear::push` 10
ms at a time by `examples/clips.rs`. A clip the ear gave back as no utterance, as several, or
in a room of digital silence is left out and counted there. The utterances compared are the
same: 23,963 complete utterances of 1,901 speakers, and 77,918 of 2,434 speakers with the
utterances that an end of the clip cuts or touches. The complete utterances are the main
population, since no clip's end cuts a word in a page's stream. They stand 6.0 nats over their
room at the median (3.0 at 5 %, 9.8 at 95 %); 0.85, 0.69, 0.51, 0.33 and 0.19 of them stand 4,
5, 6, 7 and 8 nats or more over it.

The keys are those the ear handed over with the utterances (`keys.bin` of the clips example).
For 1,417 of the 77,918 compared utterances that key differs from the key of the utterance's
frames with 4 frames of the stream on each side: the ear keeps a frame beside its cut only in
an unbroken run of frames that hold sound. The last row of each of the next two tables gives
the numbers of the other key. The squares of likenesses come from `examples/keys.rs` with the
rule `lib=2`, and the statistics from `check/keys.py`, which takes the speakers, pairs, takes
and streams of `check/voices.py`.

### Pairs of one speaker

Every pair of a speaker's utterances, speakers with 20 utterances or more: 11,343 pairs of
takes of one word and 336,955 pairs of two words among the complete utterances. The level point
is the level at which as large a share of the pairs of one word falls under it as of the pairs
of two words stands at or above it. "Nearest" is the share of utterances whose nearest other
utterance of the speaker is a take of their word, of those that have one.

| rule | level point: share wrong (level) | one word unlike where two words are alike in 0.02 | in 0.01 | in 0.005 | nearest is a take of the word | multiplications: mean / most |
|---|---|---|---|---|---|---|
| the cosine of two 16-frame keys (`contract.keyed`) | 0.2218 (0.360) | 0.5117 | 0.5832 | 0.6480 |  | 208 |
| the warped likeness of two 16-frame keys, reach 2 | 0.1606 (0.614) | 0.3963 | 0.4793 | 0.5616 |  | 962 / 962 |
| the frames at 10 ms, band means and frame levels out, reach 20 % | 0.1436 (0.718) | 0.3517 | 0.4357 | 0.5229 | 0.8396 | 14,919 / 36,744 |
| the same pooled to 20 ms, reach 30 % | 0.1250 (0.725) | 0.3286 | 0.4197 | 0.5065 | 0.8588 | 5,307 / 12,720 |
| cosine terms with differences, 20 ms, reach 30 % | 0.1139 (0.650) | 0.2758 | 0.3569 | 0.4373 | 0.8807 | 10,614 / 25,440 |
| the terms weighted, with differences | 0.0845 (0.553) | 0.1898 | 0.2550 | 0.3341 | 0.9119 | 10,614 / 25,440 |
| with the level term, 4 frames of margin, no floor, reach 30 % | 0.0632 (0.627) | 0.1301 | 0.1925 | 0.2777 | 0.9511 | 14,768 / 32,240 |
| **the rule**: the key the ear hands over, `key::likeness` | 0.0540 (0.637) | 0.1117 | 0.1759 | 0.2584 | 0.9643 | 21,823 / 48,100 |
| the crate's key of the frames around the ear's cut | 0.0546 (0.638) | 0.1119 | 0.1757 | 0.2580 | 0.9643 | 21,835 / 48,100 |

With the utterances that an end of the clip cuts, 74,272 and 2,317,798 pairs:

| rule | level point: share wrong (level) | one word unlike where two words are alike in 0.02 | in 0.01 | in 0.005 | nearest is a take of the word | multiplications: mean / most |
|---|---|---|---|---|---|---|
| the cosine of two 16-frame keys (`contract.keyed`) | 0.3541 (0.195) | 0.6959 | 0.7489 | 0.7914 |  | 208 |
| the warped likeness of two 16-frame keys, reach 2 | 0.2896 (0.511) | 0.5874 | 0.6510 | 0.7108 |  | 962 / 962 |
| the frames at 10 ms, band means and frame levels out, reach 20 % | 0.2647 (0.654) | 0.5231 | 0.5938 | 0.6621 | 0.7470 | 25,141 / 178,104 |
| the same pooled to 20 ms, reach 30 % | 0.2255 (0.670) | 0.4921 | 0.5690 | 0.6456 | 0.7763 | 8,942 / 63,036 |
| cosine terms with differences, 20 ms, reach 30 % | 0.2105 (0.586) | 0.4438 | 0.5155 | 0.5853 | 0.8085 | 17,883 / 126,072 |
| the terms weighted, with differences | 0.1813 (0.489) | 0.3579 | 0.4229 | 0.4903 | 0.8466 | 17,883 / 126,072 |
| with the level term, 4 frames of margin, no floor, reach 30 % | 0.1579 (0.550) | 0.3089 | 0.3692 | 0.4389 | 0.8933 | 23,149 / 40,976 |
| **the rule**: the key the ear hands over, `key::likeness` | 0.1110 (0.579) | 0.2513 | 0.3237 | 0.3992 | 0.9270 | 27,674 / 48,100 |
| the crate's key of the frames around the ear's cut | 0.1118 (0.580) | 0.2507 | 0.3232 | 0.3988 | 0.9272 | 27,685 / 48,100 |

Each row down to the rule adds one part: the frames at their own rate in place of 16 spread
ones, pooling, cosine terms with their slopes, the weights, then the level term with the frames
around the cut, and last the longer reach with the floor and the spare frames. The rule gets a
quarter of the pairs wrong that the cosine of two 16-frame keys gets wrong (0.054 against 0.222
at the level point), and a third with the cut clips (0.111 against 0.354).

The rule over its levels, complete utterances and then complete and cut:

| level | 0.600 | 0.650 | 0.700 | 0.725 | 0.750 | 0.775 | 0.800 | 0.825 | 0.850 |
|---|---|---|---|---|---|---|---|---|---|
| takes of one word called unlike | 0.0282 | 0.0659 | 0.1530 | 0.2263 | 0.3177 | 0.4397 | 0.5784 | 0.7140 | 0.8314 |
| two different words called alike | 0.1047 | 0.0413 | 0.0125 | 0.0065 | 0.0030 | 0.0013 | 0.0004 | 0.0001 | 0.0000 |

| level | 0.600 | 0.650 | 0.700 | 0.725 | 0.750 | 0.775 | 0.800 | 0.825 | 0.850 |
|---|---|---|---|---|---|---|---|---|---|
| takes of one word called unlike | 0.1371 | 0.2215 | 0.3472 | 0.4315 | 0.5306 | 0.6361 | 0.7440 | 0.8401 | 0.9119 |
| two different words called alike | 0.0765 | 0.0276 | 0.0079 | 0.0038 | 0.0017 | 0.0007 | 0.0002 | 0.0001 | 0.0000 |

A speaker's two takes of one word have a likeness of 0.79 at the median (0.63 at 5 %, 0.90 at
95 %), and two words of a speaker 0.47 at the median, 0.64 at 95 % and 0.71 at 99 %. Over the
119 speakers with 20 pairs of takes of one word or more, the rule at 0.75 calls 0.19 / 0.33 /
0.55 of a speaker's pairs of one word unlike (lower quartile, median, upper quartile).

### One take against kept takes

A speaker's words with enough takes each get a trace of 1, 2 or 4 takes drawn from them, and
every other take of those words is heard once: taken for its own word when the nearest kept
take of all is its word's at the level or more, for another word when the nearest is another
word's at the level or more. A take of each word of the speaker with no trace is a stranger:
taken when its nearest kept take stands at the level or more. Each cell: own word / another
word / strangers taken.

Complete utterances, 56 speakers with 10 words of 3 takes or more (14.6 words a speaker):

| level | 1 kept | 2 kept |
|---|---|---|
| none | 0.950 / 0.050 / 1.000 | 0.975 / 0.025 / 1.000 |
| 0.650 | 0.911 / 0.037 / 0.443 | 0.957 / 0.022 / 0.532 |
| 0.700 | 0.837 / 0.025 / 0.189 | 0.914 / 0.015 / 0.254 |
| 0.725 | 0.770 / 0.018 / 0.107 | 0.867 / 0.012 / 0.157 |
| 0.750 | 0.677 / 0.012 / 0.050 | 0.794 / 0.007 / 0.075 |
| 0.775 | 0.548 / 0.007 / 0.020 | 0.687 / 0.005 / 0.032 |
| 0.800 | 0.403 / 0.004 / 0.008 | 0.528 / 0.003 / 0.010 |

Complete utterances 6 nats or more over their room, 36 speakers with 8 such words (11.9):

| level | 1 kept | 2 kept |
|---|---|---|
| none | 0.984 / 0.016 / 1.000 | 0.992 / 0.008 / 1.000 |
| 0.650 | 0.977 / 0.015 / 0.446 | 0.990 / 0.008 / 0.522 |
| 0.700 | 0.938 / 0.010 / 0.187 | 0.973 / 0.006 / 0.246 |
| 0.725 | 0.891 / 0.008 / 0.104 | 0.950 / 0.006 / 0.147 |
| 0.750 | 0.812 / 0.005 / 0.042 | 0.902 / 0.003 / 0.067 |
| 0.775 | 0.692 / 0.001 / 0.009 | 0.820 / 0.002 / 0.020 |
| 0.800 | 0.535 / 0.000 / 0.001 | 0.681 / 0.001 / 0.004 |

Complete utterances 7 nats or more over their room, 30 speakers with 6 such words (10.3):

| level | 1 kept | 2 kept |
|---|---|---|
| none | 0.983 / 0.017 / 1.000 | 0.995 / 0.005 / 1.000 |
| 0.650 | 0.973 / 0.013 / 0.439 | 0.992 / 0.004 / 0.514 |
| 0.700 | 0.948 / 0.009 / 0.194 | 0.983 / 0.004 / 0.254 |
| 0.725 | 0.901 / 0.007 / 0.104 | 0.961 / 0.004 / 0.151 |
| 0.750 | 0.840 / 0.005 / 0.043 | 0.921 / 0.003 / 0.074 |
| 0.775 | 0.734 / 0.001 / 0.010 | 0.857 / 0.002 / 0.023 |
| 0.800 | 0.587 / 0.000 / 0.001 | 0.742 / 0.001 / 0.002 |

Complete utterances, the 6 speakers with 5 words of 5 takes or more (8.3 words a speaker):

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.971 / 0.029 / 1.000 | 0.996 / 0.004 / 1.000 | 1.000 / 0.000 / 1.000 |
| 0.650 | 0.938 / 0.015 / 0.274 | 0.993 / 0.004 / 0.325 | 0.996 / 0.000 / 0.391 |
| 0.700 | 0.828 / 0.004 / 0.091 | 0.912 / 0.000 / 0.128 | 0.964 / 0.000 / 0.172 |
| 0.725 | 0.763 / 0.004 / 0.040 | 0.843 / 0.000 / 0.062 | 0.938 / 0.000 / 0.073 |
| 0.750 | 0.690 / 0.000 / 0.007 | 0.777 / 0.000 / 0.015 | 0.858 / 0.000 / 0.018 |
| 0.775 | 0.580 / 0.000 / 0.000 | 0.686 / 0.000 / 0.004 | 0.807 / 0.000 / 0.004 |
| 0.800 | 0.460 / 0.000 / 0.000 | 0.599 / 0.000 / 0.000 | 0.734 / 0.000 / 0.000 |

Complete and cut, 185 speakers with 10 words of 5 takes or more (14.0 words a speaker):

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.893 / 0.107 / 1.000 | 0.942 / 0.058 / 1.000 | 0.965 / 0.035 / 1.000 |
| 0.650 | 0.752 / 0.029 / 0.227 | 0.831 / 0.017 / 0.297 | 0.881 / 0.012 / 0.362 |
| 0.700 | 0.631 / 0.013 / 0.070 | 0.737 / 0.009 / 0.100 | 0.805 / 0.006 / 0.136 |
| 0.725 | 0.543 / 0.007 / 0.033 | 0.663 / 0.005 / 0.048 | 0.747 / 0.004 / 0.069 |
| 0.750 | 0.444 / 0.003 / 0.013 | 0.568 / 0.003 / 0.021 | 0.666 / 0.002 / 0.031 |
| 0.775 | 0.337 / 0.001 / 0.005 | 0.455 / 0.002 / 0.009 | 0.563 / 0.001 / 0.014 |
| 0.800 | 0.227 / 0.000 / 0.002 | 0.328 / 0.001 / 0.003 | 0.439 / 0.000 / 0.005 |

Complete and cut, 6 nats or more over the room, 40 speakers with 10 such words (13.7):

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.953 / 0.047 / 1.000 | 0.977 / 0.023 / 1.000 | 0.987 / 0.013 / 1.000 |
| 0.650 | 0.912 / 0.031 / 0.329 | 0.957 / 0.017 / 0.403 | 0.977 / 0.009 / 0.481 |
| 0.700 | 0.838 / 0.017 / 0.112 | 0.917 / 0.013 / 0.160 | 0.958 / 0.007 / 0.205 |
| 0.725 | 0.765 / 0.011 / 0.062 | 0.870 / 0.010 / 0.088 | 0.932 / 0.006 / 0.121 |
| 0.750 | 0.665 / 0.006 / 0.028 | 0.795 / 0.007 / 0.042 | 0.887 / 0.004 / 0.061 |
| 0.775 | 0.539 / 0.002 / 0.010 | 0.681 / 0.004 / 0.019 | 0.806 / 0.002 / 0.029 |
| 0.800 | 0.404 / 0.001 / 0.003 | 0.542 / 0.003 / 0.007 | 0.700 / 0.001 / 0.009 |

Complete and cut, 7 nats or more over the room, 25 speakers with 8 such words (11.5):

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.966 / 0.034 / 1.000 | 0.983 / 0.017 / 1.000 | 0.992 / 0.008 / 1.000 |
| 0.650 | 0.951 / 0.025 / 0.339 | 0.975 / 0.014 / 0.409 | 0.990 / 0.005 / 0.465 |
| 0.700 | 0.901 / 0.018 / 0.122 | 0.953 / 0.012 / 0.179 | 0.980 / 0.005 / 0.223 |
| 0.725 | 0.853 / 0.013 / 0.072 | 0.929 / 0.008 / 0.108 | 0.968 / 0.004 / 0.138 |
| 0.750 | 0.765 / 0.008 / 0.038 | 0.869 / 0.007 / 0.055 | 0.938 / 0.002 / 0.073 |
| 0.775 | 0.637 / 0.002 / 0.010 | 0.774 / 0.003 / 0.019 | 0.879 / 0.001 / 0.029 |
| 0.800 | 0.493 / 0.001 / 0.004 | 0.645 / 0.002 / 0.007 | 0.792 / 0.001 / 0.010 |

With no level every take goes to its nearest kept take: 95 of 100 to a take of their word
against one kept take of each of 14.6 words, 97.5 against two, and 96.5 against four with the
cut clips. The words taken for one another there are words that sound alike: go and no, nine
and no, off and up, on and one, forward and four, left and yes.

### The short words

Pairs of a speaker's takes of each of the ten short words, complete utterances, every speaker
(1,611 speakers): called unlike at 0.75, and two different words with one of them called alike.

| | yes | no | up | go | on | off | stop | dog | cat | bed | together |
|---|---|---|---|---|---|---|---|---|---|---|---|
| takes of one word called unlike | 0.14 | 0.34 | 0.60 | 0.37 | 0.33 | 0.42 | 0.30 | 0.18 | 0.36 | 0.42 | 0.36 |
| two different words called alike | 0.0012 | 0.0056 | 0.0032 | 0.0056 | 0.0056 | 0.0035 | 0.0025 | 0.0025 | 0.0007 | 0.0022 | 0.0036 |

At 0.70:

| | yes | no | up | go | on | off | stop | dog | cat | bed | together |
|---|---|---|---|---|---|---|---|---|---|---|---|
| takes of one word called unlike | 0.05 | 0.18 | 0.40 | 0.18 | 0.17 | 0.19 | 0.12 | 0.05 | 0.17 | 0.22 | 0.19 |
| two different words called alike | 0.0051 | 0.0260 | 0.0138 | 0.0244 | 0.0257 | 0.0151 | 0.0132 | 0.0188 | 0.0048 | 0.0099 | 0.0166 |

Under the cosine of two 16-frame keys at 0.75 the ten words together are called unlike in 0.70
of the pairs, and under the warped likeness of those keys at 0.8 in 0.54.

One take against two kept takes at 0.75 (dog, cat and bed have too few takes a speaker):

| | yes | no | up | go | on | off | stop |
|---|---|---|---|---|---|---|---|
| taken for its own word | 0.96 | 0.75 | 0.43 | 0.80 | 0.86 | 0.77 | 0.80 |
| taken for another word | 0.000 | 0.013 | 0.007 | 0.007 | 0.014 | 0.000 | 0.008 |

The same 6 nats or more over the room:

| | yes | no | up | go | on | off | stop |
|---|---|---|---|---|---|---|---|
| taken for its own word | 0.98 | 0.86 | 0.83 | 0.86 | 0.95 | 0.92 | 0.97 |
| taken for another word | 0.000 | 0.011 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 |

Complete and cut, 6 nats or more over the room, against four kept takes:

| | yes | no | up | go | on | off | stop |
|---|---|---|---|---|---|---|---|
| taken for its own word | 0.97 | 0.91 | 0.79 | 0.81 | 0.80 | 0.92 | 0.91 |
| taken for another word | 0.000 | 0.013 | 0.000 | 0.000 | 0.007 | 0.000 | 0.000 |

### A stream of one speaker

A repertoire on the takes of one speaker: every take of the speaker's words with enough takes
once, in a drawn order. An utterance joins the trace that holds the nearest kept take at the
level or more, the trace keeps its last 1, 2 or 4 takes, and an utterance like no kept take
begins a trace. Each cell: traces a word / words with no trace of their own / hearings in a
trace of another word / hearings in their word's largest trace.

Complete utterances, 56 speakers, 54 hearings of 14.6 words a stream:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| 0.650 | 1.01 / 0.120 / 0.175 / 0.787 | 0.92 / 0.185 / 0.219 / 0.750 | 0.84 / 0.253 / 0.262 / 0.710 |
| 0.700 | 1.28 / 0.035 / 0.066 / 0.841 | 1.21 / 0.059 / 0.084 / 0.838 | 1.16 / 0.092 / 0.110 / 0.817 |
| 0.725 | 1.47 / 0.019 / 0.038 / 0.815 | 1.39 / 0.029 / 0.047 / 0.829 | 1.37 / 0.044 / 0.060 / 0.819 |
| 0.750 | 1.73 / 0.008 / 0.021 / 0.759 | 1.63 / 0.012 / 0.029 / 0.784 | 1.61 / 0.028 / 0.040 / 0.776 |
| 0.775 | 2.04 / 0.002 / 0.009 / 0.686 | 1.94 / 0.004 / 0.012 / 0.718 | 1.91 / 0.010 / 0.019 / 0.716 |
| 0.800 | 2.43 / 0.001 / 0.004 / 0.587 | 2.36 / 0.001 / 0.003 / 0.609 | 2.35 / 0.001 / 0.003 / 0.612 |

Complete utterances 6 nats or more over their room, 36 speakers, 43 hearings of 11.9 words:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| 0.650 | 0.91 / 0.110 / 0.166 / 0.828 | 0.82 / 0.191 / 0.216 / 0.780 | 0.75 / 0.252 / 0.248 / 0.750 |
| 0.700 | 1.09 / 0.042 / 0.058 / 0.902 | 1.02 / 0.070 / 0.080 / 0.893 | 0.99 / 0.095 / 0.093 / 0.883 |
| 0.725 | 1.21 / 0.015 / 0.030 / 0.899 | 1.14 / 0.032 / 0.040 / 0.906 | 1.11 / 0.055 / 0.056 / 0.892 |
| 0.750 | 1.39 / 0.002 / 0.011 / 0.866 | 1.32 / 0.007 / 0.017 / 0.881 | 1.30 / 0.019 / 0.024 / 0.877 |
| 0.775 | 1.66 / 0.000 / 0.003 / 0.792 | 1.57 / 0.000 / 0.006 / 0.820 | 1.55 / 0.009 / 0.011 / 0.820 |
| 0.800 | 2.04 / 0.000 / 0.001 / 0.689 | 1.95 / 0.000 / 0.002 / 0.716 | 1.94 / 0.003 / 0.003 / 0.717 |

Complete and cut, 185 speakers, 75 hearings of 14.0 words:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| 0.650 | 1.75 / 0.025 / 0.080 / 0.747 | 1.60 / 0.054 / 0.108 / 0.755 | 1.51 / 0.091 / 0.136 / 0.737 |
| 0.700 | 2.25 / 0.007 / 0.025 / 0.700 | 2.10 / 0.012 / 0.033 / 0.734 | 2.05 / 0.022 / 0.042 / 0.734 |
| 0.725 | 2.59 / 0.002 / 0.012 / 0.642 | 2.43 / 0.004 / 0.014 / 0.685 | 2.38 / 0.008 / 0.018 / 0.691 |
| 0.750 | 2.98 / 0.000 / 0.005 / 0.574 | 2.83 / 0.001 / 0.007 / 0.614 | 2.78 / 0.003 / 0.009 / 0.622 |
| 0.775 | 3.42 / 0.000 / 0.002 / 0.494 | 3.29 / 0.000 / 0.003 / 0.530 | 3.25 / 0.001 / 0.004 / 0.536 |
| 0.800 | 3.91 / 0.000 / 0.000 / 0.408 | 3.80 / 0.000 / 0.001 / 0.433 | 3.78 / 0.000 / 0.001 / 0.439 |

Complete and cut, 6 nats or more over the room, 40 speakers, 78 hearings of 13.7 words:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| 0.650 | 1.17 / 0.056 / 0.126 / 0.817 | 1.04 / 0.100 / 0.159 / 0.806 | 0.95 / 0.165 / 0.201 / 0.772 |
| 0.700 | 1.47 / 0.016 / 0.046 / 0.833 | 1.33 / 0.034 / 0.062 / 0.852 | 1.26 / 0.065 / 0.083 / 0.840 |
| 0.725 | 1.74 / 0.005 / 0.025 / 0.793 | 1.55 / 0.011 / 0.036 / 0.834 | 1.47 / 0.032 / 0.052 / 0.832 |
| 0.750 | 2.07 / 0.002 / 0.012 / 0.735 | 1.91 / 0.004 / 0.017 / 0.775 | 1.86 / 0.010 / 0.021 / 0.781 |
| 0.775 | 2.56 / 0.000 / 0.004 / 0.641 | 2.37 / 0.000 / 0.006 / 0.690 | 2.33 / 0.000 / 0.007 / 0.698 |
| 0.800 | 3.08 / 0.000 / 0.002 / 0.540 | 2.95 / 0.000 / 0.002 / 0.575 | 2.90 / 0.000 / 0.002 / 0.588 |

On the first of these streams the cosine of two 16-frame keys at 0.75 with a mean trace gives
2.46 / 0.012 / 0.045 / 0.532, and their warped likeness at 0.8 gives 1.92 / 0.035 / 0.077 /
0.647. A stream holds 4 to 6 takes of a word, so a trace seldom fills: 1, 2 and 4 kept takes
differ little here, and the tables of one take against kept takes show what a filled trace
gives.

### By the level over the room

One take against two kept takes at 0.75, complete utterances of the 56 speakers, in fifths of
the takes: by the level over the room (the lower of the take's and its nearest kept take's),
and by the frames of the take.

| | the lowest fifth of the takes | | | | the highest fifth |
|---|---|---|---|---|---|
| nats over the room, the lower of the take and its trace | 1.8 to 4.6 | 4.6 to 5.7 | 5.7 to 6.5 | 6.5 to 7.8 | 7.8 to 12 |
| taken for its own word | 0.554 | 0.764 | 0.842 | 0.866 | 0.947 |
| taken for another word | 0.015 | 0.010 | 0.003 | 0.005 | 0.000 |
| frames of the take | 17 to 45 | 45 to 54 | 54 to 62 | 62 to 71 | 71 to 92 |
| taken for its own word | 0.724 | 0.810 | 0.830 | 0.834 | 0.768 |
| taken for another word | 0.021 | 0.009 | 0.002 | 0.001 | 0.000 |

The same with no level, where every take goes to its nearest kept take:

| | the lowest fifth of the takes | | | | the highest fifth |
|---|---|---|---|---|---|
| nats over the room, the lower of the take and its trace | 1.8 to 4.6 | 4.6 to 5.7 | 5.7 to 6.5 | 6.5 to 7.8 | 7.8 to 12 |
| taken for its own word | 0.922 | 0.980 | 0.987 | 0.987 | 1.000 |
| taken for another word | 0.078 | 0.020 | 0.013 | 0.013 | 0.000 |
| frames of the take | 17 to 45 | 45 to 54 | 54 to 62 | 62 to 71 | 71 to 92 |
| taken for its own word | 0.948 | 0.975 | 0.983 | 0.980 | 0.987 |
| taken for another word | 0.052 | 0.025 | 0.017 | 0.020 | 0.013 |

Complete and cut, against four kept takes at 0.75:

| | the lowest fifth of the takes | | | | the highest fifth |
|---|---|---|---|---|---|
| nats over the room, the lower of the take and its trace | 1.8 to 4.2 | 4.2 to 5 | 5 to 5.8 | 5.8 to 6.9 | 6.9 to 13.1 |
| taken for its own word | 0.355 | 0.583 | 0.700 | 0.800 | 0.891 |
| taken for another word | 0.001 | 0.001 | 0.003 | 0.003 | 0.003 |
| frames of the take | 10 to 62 | 62 to 74 | 74 to 84 | 84 to 94 | 94 to 204 |
| taken for its own word | 0.781 | 0.781 | 0.724 | 0.586 | 0.453 |
| taken for another word | 0.003 | 0.002 | 0.003 | 0.002 | 0.001 |

The level over the room decides more than anything else measured. A take in the lowest fifth
finds its word among the kept takes in 92 of 100 cases and stands at 0.75 or more to it in 55.
An utterance of 94 frames or more is one that fills the clip: the clip's ends cut it, and 45 of
100 are taken.

### Two speakers

60 utterances of every word drawn from the speakers with 20 utterances or more, every pair by
two speakers: takes of one word called unlike / two different words called alike.

| utterances | pairs of one word, of two words | level point: share wrong (level) | at 0.65 | at 0.70 | at 0.75 | at 0.80 |
|---|---|---|---|---|---|---|
| complete | 61,825, 2,138,882 | 0.2309 (0.447) | 0.9158 / 0.0007 | 0.9759 / 0.0001 | 0.9965 / 0.0000 | 0.9997 / 0.0000 |
| complete and cut | 61,887, 2,140,050 | 0.2700 (0.430) | 0.9492 / 0.0005 | 0.9879 / 0.0000 | 0.9983 / 0.0000 | 0.9999 / 0.0000 |

### The rule's parts

The rule in its general form (`examples/keys.rs`, a key of a long utterance holds more than 50
frames) with one part changed. Pairs as in [pairs of one speaker](#pairs-of-one-speaker).

| | complete: level point | unlike where alike in 0.01 | nearest | complete and cut: level point | unlike where alike in 0.01 | nearest | multiplications, complete: mean |
|---|---|---|---|---|---|---|---|
| the rule | 0.0546 | 0.1757 | 0.9643 | 0.1124 | 0.3215 | 0.9293 | 21,835 |
| no floor | 0.0551 | 0.1836 | 0.9639 | 0.1132 | 0.3288 | 0.9289 | 21,835 |
| no spare frames at the ends | 0.0545 | 0.1787 | 0.9632 | 0.1131 | 0.3271 | 0.9276 | 21,835 |
| closed ends: no share and no spare frames | 0.0571 | 0.1904 | 0.9607 | 0.1183 | 0.3409 | 0.9224 | 21,835 |
| a reach of 100 % | 0.0543 | 0.1756 | 0.9649 | 0.1084 | 0.3193 | 0.9323 | 29,634 |
| a reach of 30 % | 0.0620 | 0.1889 | 0.9533 | 0.1565 | 0.3605 | 0.8947 | 14,768 |
| a reach of 20 % | 0.0860 | 0.2240 | 0.9266 | 0.2146 | 0.4211 | 0.8466 | 10,421 |
| a reach of 10 % | 0.1430 | 0.3223 | 0.8585 | 0.2977 | 0.5410 | 0.7465 | 5,499 |
| no differences | 0.0629 | 0.2291 | 0.9547 | 0.1238 | 0.3704 | 0.9131 | 10,917 |
| no weights on the terms | 0.0712 | 0.2641 | 0.9518 | 0.1353 | 0.4097 | 0.9029 | 21,835 |
| no level term | 0.0599 | 0.2063 | 0.9584 | 0.1144 | 0.3384 | 0.9220 | 20,155 |
| no frames of the stream around the cut | 0.0713 | 0.2168 | 0.9361 | 0.1359 | 0.3655 | 0.8943 | 17,012 |
| no frames around the cut and no spare frames | 0.0717 | 0.2109 | 0.9367 | 0.1371 | 0.3664 | 0.8927 | 17,012 |
| frames of 10 ms (4 spare frames) | 0.0582 | 0.1978 | 0.9631 | 0.1126 | 0.3291 | 0.9296 | 86,803 |

The reach is the largest part: 0.143, 0.086, 0.062 and 0.055 of the pairs of complete
utterances wrong at a reach of 10, 20, 30 and 50 %. A reach of 100 % gives 0.054, and 0.108
against 0.112 with the cut clips, at 65,000 multiplications for two keys of 50 frames, which is
over the bound of 50,000. Then come the weights on the terms, the frames around the cut, and
the slopes. The floor and the open ends give little on recorded voices; on the made-up words
they halve the pairs told wrong ([the floor and the spare
frames](#the-floor-and-the-spare-frames)). The cap of 50 frames on a key changes the third
decimal: 0.1118 against 0.1124 with the cut clips, and no complete utterance is that long.

Three more variants were measured with a reach of 30 % and no floor, where the rule's form gets
0.0632 of the pairs of complete utterances wrong: each term's mean over the speaker's other
utterances taken out in place of the utterance's own 0.0563, a mean that moves through the
speaker's utterances 0.0588, and 8 terms in place of 13 0.0644. A mean over other utterances
needs a state that follows the voice and the microphone, and a key with the utterance's own
mean out needs none.

### A decision by the lead

A take can be asked to stand at the level or more to its nearest trace and also to lead the
next trace by a margin. One take against kept takes, with the bound on strangers taken held:

| | by the likeness alone | by the likeness and the lead |
|---|---|---|
| complete, two kept takes, strangers taken 0.05 or less | at 0.7625: 0.745 / 0.006 | at 0.75 with a lead of 0.05: 0.756 / 0.001 |
| complete and cut, 6 nats or more, four kept takes, 0.05 or less | at 0.7625: 0.847 / 0.003 | at 0.75 with a lead of 0.05: 0.865 / 0.000 |
| complete and cut, every room, four kept takes, 0.05 or less | at 0.7375: 0.709 / 0.003 | at 0.725 with a lead of 0.04: 0.733 / 0.001 |
| complete and cut, every room, four kept takes, 0.03 or less | at 0.7625: 0.617 / 0.002 | at 0.725 with a lead of 0.08: 0.685 / 0.000 |
| complete, two kept takes, 0.10 or less | at 0.75: 0.794 / 0.007 | at 0.725 with a lead of 0.05: 0.814 / 0.001 |
| complete and cut, 6 nats or more, four kept takes, 0.10 or less | at 0.7375: 0.911 / 0.005 | at 0.725 with a lead of 0.03: 0.922 / 0.001 |
| complete and cut, every room, four kept takes, 0.10 or less | at 0.725: 0.747 / 0.004 | at 0.65 with a lead of 0.07: 0.800 / 0.001 |

The lead brings 1 to 7 of 100 more repetitions at one share of strangers taken, and takes the
wrong words to 1 of 1000 or fewer. The rule of this file does without it; it is one more
constant where the gain is wanted.

## The made-up words

`cargo run --release --example table -- <out_dir>`: 160 made-up words, 8 takes each, 4 clean
and 4 in a quiet room, cut by the streaming ear. The keys are those the ear handed over. One
comparison of two keys of the table makes 13,498 multiplications at the mean and 44,304 at the
most.

### Pairs

All 818,560 pairs of the 1280 takes. Takes of one word called unlike / two different words
called alike:

| pairs | one word: least / 5 % / median | two words: median / 95 % / most | at 0.65 | at 0.70 | at 0.75 | at 0.80 | at 0.85 | at 0.90 |
|---|---|---|---|---|---|---|---|---|
| all pairs | -0.007 / 0.694 / 0.902 | 0.463 / 0.676 / 0.962 | 0.0371 / 0.0714 | 0.0522 / 0.0358 | 0.0810 / 0.0166 | 0.1254 / 0.0065 | 0.2232 / 0.0017 | 0.4877 / 0.0003 |
| two clean takes | -0.007 / 0.833 / 0.949 | 0.443 / 0.670 / 0.962 | 0.0198 / 0.0645 | 0.0271 / 0.0352 | 0.0385 / 0.0186 | 0.0448 / 0.0077 | 0.0573 / 0.0024 | 0.1219 / 0.0005 |
| a clean take and one in a room | 0.177 / 0.637 / 0.868 | 0.452 / 0.647 / 0.886 | 0.0574 / 0.0481 | 0.0813 / 0.0214 | 0.1273 / 0.0073 | 0.2027 / 0.0018 | 0.3688 / 0.0002 | 0.7754 / 0.0000 |
| two takes in a room | 0.842 / 0.893 / 0.935 | 0.506 / 0.720 / 0.949 | 0.0000 / 0.1247 | 0.0000 / 0.0654 | 0.0000 / 0.0332 | 0.0000 / 0.0145 | 0.0010 / 0.0040 | 0.0865 / 0.0006 |
| words of 1 syllable | -0.007 / 0.350 / 0.775 | 0.494 / 0.800 / 0.957 | 0.2088 / 0.1685 | 0.2830 / 0.1197 | 0.4313 / 0.0784 | 0.5755 / 0.0499 | 0.6168 / 0.0240 | 0.6731 / 0.0057 |
| words of 2 syllables | 0.561 / 0.781 / 0.893 | 0.468 / 0.718 / 0.962 | 0.0089 / 0.0940 | 0.0179 / 0.0600 | 0.0312 / 0.0344 | 0.0842 / 0.0168 | 0.2532 / 0.0055 | 0.5491 / 0.0010 |
| words of 3 syllables | 0.766 / 0.843 / 0.913 | 0.482 / 0.690 / 0.923 | 0.0000 / 0.0948 | 0.0000 / 0.0420 | 0.0000 / 0.0175 | 0.0045 / 0.0065 | 0.0631 / 0.0013 | 0.3744 / 0.0000 |
| words of 4 syllables | 0.784 / 0.836 / 0.910 | 0.491 / 0.665 / 0.811 | 0.0000 / 0.0664 | 0.0000 / 0.0239 | 0.0000 / 0.0057 | 0.0065 / 0.0002 | 0.0893 / 0.0000 | 0.4010 / 0.0000 |
| 1 syllable, two in a room | 0.842 / 0.887 / 0.933 | 0.583 / 0.869 / 0.949 | 0.0000 / 0.3683 | 0.0000 / 0.2935 | 0.0000 / 0.2219 | 0.0000 / 0.1608 | 0.0064 / 0.0779 | 0.1282 / 0.0169 |
| 2 syllables, two in a room | 0.857 / 0.889 / 0.933 | 0.520 / 0.767 / 0.935 | 0.0000 / 0.1575 | 0.0000 / 0.0978 | 0.0000 / 0.0611 | 0.0000 / 0.0321 | 0.0000 / 0.0102 | 0.1250 / 0.0017 |
| 3 syllables, two in a room | 0.865 / 0.905 / 0.938 | 0.512 / 0.719 / 0.882 | 0.0000 / 0.1478 | 0.0000 / 0.0688 | 0.0000 / 0.0288 | 0.0000 / 0.0093 | 0.0000 / 0.0011 | 0.0268 / 0.0000 |
| 4 syllables, two in a room | 0.871 / 0.891 / 0.931 | 0.513 / 0.689 / 0.795 | 0.0000 / 0.0939 | 0.0000 / 0.0371 | 0.0000 / 0.0065 | 0.0000 / 0.0000 | 0.0000 / 0.0000 | 0.0909 / 0.0000 |

The level at which as large a share of the pairs of one word is called unlike as of the pairs
of two words alike is 0.682, where the shares are 0.046. The same pairs under the cosine of two
16-frame keys, the nursery's rule at its level 0.75:

| pairs | one word: least / 5 % / median | two words: median / 95 % / most | at 0.65 | at 0.70 | at 0.75 | at 0.80 | at 0.85 | at 0.90 |
|---|---|---|---|---|---|---|---|---|
| all pairs | -0.819 / 0.629 / 0.921 | 0.063 / 0.491 / 0.963 | 0.0547 / 0.0110 | 0.0667 / 0.0060 | 0.0879 / 0.0030 | 0.1270 / 0.0013 | 0.2103 / 0.0005 | 0.3770 / 0.0001 |
| a clean take and one in a room | -0.395 / 0.554 / 0.893 | 0.048 / 0.477 / 0.932 | 0.0781 / 0.0092 | 0.0930 / 0.0049 | 0.1223 / 0.0025 | 0.1781 / 0.0009 | 0.2961 / 0.0003 | 0.5375 / 0.0000 |
| two takes in a room | 0.214 / 0.769 / 0.943 | 0.111 / 0.516 / 0.933 | 0.0188 / 0.0132 | 0.0292 / 0.0072 | 0.0448 / 0.0035 | 0.0656 / 0.0016 | 0.1188 / 0.0006 | 0.2073 / 0.0001 |
| 1 syllable, two in a room | 0.214 / 0.512 / 0.864 | 0.234 / 0.703 / 0.912 | 0.1090 / 0.0792 | 0.1538 / 0.0517 | 0.2179 / 0.0350 | 0.3077 / 0.0217 | 0.4679 / 0.0079 | 0.5705 / 0.0013 |
| 2 syllables, two in a room | 0.628 / 0.835 / 0.940 | 0.178 / 0.630 / 0.933 | 0.0030 / 0.0408 | 0.0089 / 0.0237 | 0.0208 / 0.0123 | 0.0298 / 0.0058 | 0.0685 / 0.0021 | 0.1935 / 0.0005 |

Two takes in a room are told from two different words better under the key (at 0.85, 0.001 of
the first kind and 0.004 of the second are wrong, against 0.045 and 0.0035 at the cosine's
0.75). A clean take against a take in a room is the hard pair for both rules.

### Words that lie apart

For n words: the largest likeness of two takes of two different words among them, then the
share of such pairs of takes at 0.75 or more and at 0.85 or more.

| words | the first rows of `spread` in `keys.json` | the first rows of `spread` in `words.json` | drawn at random, the mean of 20 draws |
|---|---|---|---|
| 12 | 0.627 / 0.0000 / 0.0000 | 0.721 / 0.0000 / 0.0000 | 0.852 / 0.0158 / 0.0018 |
| 14 | 0.650 / 0.0000 / 0.0000 | 0.741 / 0.0000 / 0.0000 | 0.845 / 0.0133 / 0.0009 |
| 24 | 0.704 / 0.0000 / 0.0000 | 0.799 / 0.0014 / 0.0000 | 0.902 / 0.0165 / 0.0019 |
| 64 | 0.794 / 0.0025 / 0.0000 | 0.900 / 0.0106 / 0.0002 | 0.938 / 0.0167 / 0.0016 |

The first 20 rows of `spread` in `keys.json`: wobonarru lishie rreligumi tesa powe atodo
dobiwoshu ki no litarroke feseti gidesho gapi goyasa noshoseyi pawa sapebamu selurro shewe
duponu.

### One take against kept takes of made-up words

1, 2 or 4 takes of each word are kept as its trace and every other take of those words is heard
once. A stranger is a take of a word with no trace. Each cell: own word / another word /
strangers taken.

14 words drawn from the table:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.9450 / 0.0550 / 1.0000 | 0.9705 / 0.0295 / 1.0000 | 0.9906 / 0.0094 / 1.0000 |
| 0.700 | 0.9255 / 0.0316 / 0.3864 | 0.9591 / 0.0198 / 0.4704 | 0.9821 / 0.0050 / 0.5500 |
| 0.750 | 0.9055 / 0.0256 / 0.2054 | 0.9455 / 0.0163 / 0.2704 | 0.9769 / 0.0048 / 0.3354 |
| 0.800 | 0.8689 / 0.0183 / 0.0850 | 0.9274 / 0.0127 / 0.1129 | 0.9728 / 0.0044 / 0.1614 |
| 0.850 | 0.7744 / 0.0090 / 0.0243 | 0.8883 / 0.0071 / 0.0343 | 0.9649 / 0.0035 / 0.0464 |
| 0.875 | 0.6641 / 0.0051 / 0.0096 | 0.8351 / 0.0049 / 0.0139 | 0.9559 / 0.0031 / 0.0282 |
| 0.900 | 0.5123 / 0.0030 / 0.0036 | 0.7295 / 0.0024 / 0.0043 | 0.9184 / 0.0022 / 0.0121 |

the first 14 rows of `spread` in keys.json; the strangers are drawn from the other rows:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 1.0000 / 0.0000 / 1.0000 | 1.0000 / 0.0000 / 1.0000 | 1.0000 / 0.0000 / 1.0000 |
| 0.700 | 0.9954 / 0.0000 / 0.3193 | 0.9995 / 0.0000 / 0.4146 | 1.0000 / 0.0000 / 0.5175 |
| 0.750 | 0.9711 / 0.0000 / 0.1404 | 0.9932 / 0.0000 / 0.2139 | 0.9995 / 0.0000 / 0.2800 |
| 0.800 | 0.9124 / 0.0000 / 0.0543 | 0.9627 / 0.0000 / 0.0939 | 0.9969 / 0.0000 / 0.1164 |
| 0.850 | 0.8424 / 0.0000 / 0.0118 | 0.9354 / 0.0000 / 0.0257 | 0.9939 / 0.0000 / 0.0414 |
| 0.875 | 0.7711 / 0.0000 / 0.0046 | 0.9027 / 0.0000 / 0.0100 | 0.9866 / 0.0000 / 0.0143 |
| 0.900 | 0.6140 / 0.0000 / 0.0011 | 0.8194 / 0.0000 / 0.0018 | 0.9504 / 0.0000 / 0.0046 |

the first 14 rows of `spread` in keys.json; the strangers are the next 14 rows:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 1.0000 / 0.0000 / 1.0000 | 1.0000 / 0.0000 / 1.0000 | 1.0000 / 0.0000 / 1.0000 |
| 0.700 | 0.9943 / 0.0000 / 0.0089 | 0.9997 / 0.0000 / 0.0150 | 1.0000 / 0.0000 / 0.0375 |
| 0.750 | 0.9717 / 0.0000 / 0.0000 | 0.9931 / 0.0000 / 0.0000 | 0.9996 / 0.0000 / 0.0000 |
| 0.800 | 0.9130 / 0.0000 / 0.0000 | 0.9615 / 0.0000 / 0.0000 | 0.9972 / 0.0000 / 0.0000 |
| 0.850 | 0.8447 / 0.0000 / 0.0000 | 0.9321 / 0.0000 / 0.0000 | 0.9939 / 0.0000 / 0.0000 |
| 0.875 | 0.7742 / 0.0000 / 0.0000 | 0.8957 / 0.0000 / 0.0000 | 0.9865 / 0.0000 / 0.0000 |
| 0.900 | 0.6148 / 0.0000 / 0.0000 | 0.8158 / 0.0000 / 0.0000 | 0.9472 / 0.0000 / 0.0000 |

the first 14 rows of `spread` in words.json; the strangers are the next 14 rows:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 1.0000 / 0.0000 / 1.0000 | 1.0000 / 0.0000 / 1.0000 | 1.0000 / 0.0000 / 1.0000 |
| 0.700 | 0.9856 / 0.0000 / 0.2289 | 0.9958 / 0.0000 / 0.3118 | 1.0000 / 0.0000 / 0.3864 |
| 0.750 | 0.9592 / 0.0000 / 0.0618 | 0.9776 / 0.0000 / 0.0707 | 0.9989 / 0.0000 / 0.0746 |
| 0.800 | 0.9298 / 0.0000 / 0.0271 | 0.9692 / 0.0000 / 0.0486 | 0.9988 / 0.0000 / 0.0625 |
| 0.850 | 0.8439 / 0.0000 / 0.0000 | 0.9349 / 0.0000 / 0.0000 | 0.9966 / 0.0000 / 0.0000 |
| 0.875 | 0.7713 / 0.0000 / 0.0000 | 0.9098 / 0.0000 / 0.0000 | 0.9946 / 0.0000 / 0.0000 |
| 0.900 | 0.6259 / 0.0000 / 0.0000 | 0.8385 / 0.0000 / 0.0000 | 0.9827 / 0.0000 / 0.0000 |

64 words drawn from the table:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.8860 / 0.1140 / 1.0000 | 0.9368 / 0.0632 / 1.0000 | 0.9828 / 0.0172 / 1.0000 |
| 0.700 | 0.8773 / 0.0971 / 0.7975 | 0.9314 / 0.0543 / 0.8569 | 0.9779 / 0.0126 / 0.8950 |
| 0.750 | 0.8670 / 0.0895 / 0.5816 | 0.9244 / 0.0510 / 0.6806 | 0.9744 / 0.0115 / 0.7347 |
| 0.800 | 0.8404 / 0.0713 / 0.3006 | 0.9134 / 0.0439 / 0.3972 | 0.9705 / 0.0106 / 0.4744 |
| 0.850 | 0.7609 / 0.0401 / 0.0975 | 0.8832 / 0.0290 / 0.1437 | 0.9634 / 0.0088 / 0.1981 |
| 0.875 | 0.6581 / 0.0240 / 0.0413 | 0.8382 / 0.0196 / 0.0759 | 0.9552 / 0.0079 / 0.1116 |
| 0.900 | 0.5096 / 0.0120 / 0.0169 | 0.7341 / 0.0103 / 0.0291 | 0.9199 / 0.0056 / 0.0503 |

the first 64 rows of `spread` in keys.json; the strangers are drawn from the other rows:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.9864 / 0.0136 / 1.0000 | 0.9933 / 0.0067 / 1.0000 | 0.9979 / 0.0021 / 1.0000 |
| 0.700 | 0.9825 / 0.0057 / 0.8716 | 0.9911 / 0.0036 / 0.9097 | 0.9965 / 0.0008 / 0.9309 |
| 0.750 | 0.9704 / 0.0018 / 0.6594 | 0.9875 / 0.0019 / 0.7731 | 0.9959 / 0.0005 / 0.8431 |
| 0.800 | 0.9394 / 0.0000 / 0.3122 | 0.9730 / 0.0000 / 0.4397 | 0.9952 / 0.0000 / 0.5391 |
| 0.850 | 0.8669 / 0.0000 / 0.0866 | 0.9441 / 0.0000 / 0.1388 | 0.9892 / 0.0000 / 0.1822 |
| 0.875 | 0.7633 / 0.0000 / 0.0347 | 0.9035 / 0.0000 / 0.0587 | 0.9827 / 0.0000 / 0.0925 |
| 0.900 | 0.5894 / 0.0000 / 0.0119 | 0.8110 / 0.0000 / 0.0213 | 0.9570 / 0.0000 / 0.0359 |

the first 64 rows of `spread` in keys.json; the strangers are the next 64 rows:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.9872 / 0.0128 / 1.0000 | 0.9924 / 0.0076 / 1.0000 | 0.9979 / 0.0021 / 1.0000 |
| 0.700 | 0.9826 / 0.0063 / 0.8784 | 0.9904 / 0.0040 / 0.9341 | 0.9964 / 0.0009 / 0.9584 |
| 0.750 | 0.9688 / 0.0026 / 0.6084 | 0.9851 / 0.0022 / 0.7497 | 0.9959 / 0.0007 / 0.8375 |
| 0.800 | 0.9371 / 0.0000 / 0.2313 | 0.9711 / 0.0000 / 0.3403 | 0.9940 / 0.0000 / 0.4637 |
| 0.850 | 0.8628 / 0.0000 / 0.0213 | 0.9442 / 0.0000 / 0.0428 | 0.9873 / 0.0000 / 0.0603 |
| 0.875 | 0.7631 / 0.0000 / 0.0019 | 0.9036 / 0.0000 / 0.0034 | 0.9819 / 0.0000 / 0.0066 |
| 0.900 | 0.5965 / 0.0000 / 0.0000 | 0.8080 / 0.0000 / 0.0000 | 0.9560 / 0.0000 / 0.0000 |

the first 64 rows of `spread` in words.json; the strangers are the next 64 rows:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| none | 0.9655 / 0.0345 / 1.0000 | 0.9812 / 0.0188 / 1.0000 | 0.9969 / 0.0031 / 1.0000 |
| 0.700 | 0.9570 / 0.0199 / 0.8231 | 0.9772 / 0.0105 / 0.8834 | 0.9952 / 0.0008 / 0.9184 |
| 0.750 | 0.9440 / 0.0171 / 0.5813 | 0.9684 / 0.0092 / 0.6681 | 0.9907 / 0.0006 / 0.7497 |
| 0.800 | 0.9213 / 0.0120 / 0.2747 | 0.9587 / 0.0069 / 0.3644 | 0.9851 / 0.0005 / 0.4412 |
| 0.850 | 0.8403 / 0.0040 / 0.0669 | 0.9257 / 0.0040 / 0.1125 | 0.9781 / 0.0005 / 0.1512 |
| 0.875 | 0.7402 / 0.0006 / 0.0203 | 0.8827 / 0.0014 / 0.0428 | 0.9730 / 0.0002 / 0.0500 |
| 0.900 | 0.5687 / 0.0000 / 0.0084 | 0.7894 / 0.0000 / 0.0187 | 0.9484 / 0.0000 / 0.0209 |

### A stream of made-up words

24 words, each of their 8 takes heard once in a drawn order: 192 hearings. Each cell: traces a
word / words with no trace of their own / hearings in a trace of another word / hearings in
their word's largest trace, means over 50 streams.

24 words drawn from the table:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| 0.700 | 1.01 / 0.1225 / 0.2115 / 0.7552 | 0.94 / 0.1692 / 0.2456 / 0.7310 | 0.80 / 0.2675 / 0.3134 / 0.6686 |
| 0.725 | 1.09 / 0.0700 / 0.1580 / 0.7969 | 0.98 / 0.1342 / 0.2073 / 0.7634 | 0.91 / 0.1950 / 0.2448 / 0.7298 |
| 0.750 | 1.19 / 0.0342 / 0.1014 / 0.8417 | 1.08 / 0.0883 / 0.1585 / 0.7988 | 1.03 / 0.1325 / 0.1775 / 0.7842 |
| 0.775 | 1.22 / 0.0208 / 0.0804 / 0.8511 | 1.16 / 0.0442 / 0.0895 / 0.8515 | 1.10 / 0.0800 / 0.1174 / 0.8294 |
| 0.800 | 1.34 / 0.0075 / 0.0519 / 0.8464 | 1.23 / 0.0333 / 0.0782 / 0.8419 | 1.17 / 0.0558 / 0.0928 / 0.8404 |
| 0.825 | 1.46 / 0.0042 / 0.0353 / 0.8210 | 1.34 / 0.0092 / 0.0366 / 0.8504 | 1.28 / 0.0300 / 0.0596 / 0.8387 |
| 0.850 | 1.65 / 0.0017 / 0.0185 / 0.7671 | 1.52 / 0.0067 / 0.0299 / 0.8002 | 1.39 / 0.0150 / 0.0311 / 0.8250 |
| 0.875 | 1.92 / 0.0017 / 0.0130 / 0.6799 | 1.75 / 0.0067 / 0.0166 / 0.7172 | 1.67 / 0.0067 / 0.0159 / 0.7373 |
| 0.900 | 2.42 / 0.0000 / 0.0057 / 0.5572 | 2.20 / 0.0017 / 0.0095 / 0.6045 | 2.08 / 0.0000 / 0.0032 / 0.6301 |

the first 24 rows of `spread` in keys.json:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| 0.700 | 1.06 / 0.0000 / 0.0008 / 0.9790 | 1.02 / 0.0000 / 0.0003 / 0.9925 | 1.01 / 0.0058 / 0.0072 / 0.9836 |
| 0.725 | 1.08 / 0.0000 / 0.0000 / 0.9685 | 1.04 / 0.0000 / 0.0000 / 0.9804 | 1.04 / 0.0000 / 0.0000 / 0.9784 |
| 0.750 | 1.15 / 0.0000 / 0.0000 / 0.9417 | 1.08 / 0.0000 / 0.0000 / 0.9625 | 1.07 / 0.0000 / 0.0000 / 0.9661 |
| 0.775 | 1.16 / 0.0000 / 0.0000 / 0.9269 | 1.14 / 0.0000 / 0.0000 / 0.9373 | 1.12 / 0.0000 / 0.0000 / 0.9396 |
| 0.800 | 1.22 / 0.0000 / 0.0000 / 0.8998 | 1.18 / 0.0000 / 0.0000 / 0.9148 | 1.16 / 0.0000 / 0.0000 / 0.9212 |
| 0.825 | 1.30 / 0.0000 / 0.0000 / 0.8678 | 1.23 / 0.0000 / 0.0000 / 0.8927 | 1.20 / 0.0000 / 0.0000 / 0.8994 |
| 0.850 | 1.43 / 0.0000 / 0.0000 / 0.8365 | 1.33 / 0.0000 / 0.0000 / 0.8606 | 1.29 / 0.0000 / 0.0000 / 0.8704 |
| 0.875 | 1.77 / 0.0000 / 0.0000 / 0.7285 | 1.56 / 0.0000 / 0.0000 / 0.7782 | 1.47 / 0.0000 / 0.0000 / 0.8053 |
| 0.900 | 2.25 / 0.0000 / 0.0000 / 0.5818 | 1.96 / 0.0000 / 0.0000 / 0.6652 | 1.87 / 0.0000 / 0.0000 / 0.6814 |

the first 24 rows of `spread` in words.json:

| level | 1 kept | 2 kept | 4 kept |
|---|---|---|---|
| 0.700 | 1.02 / 0.0142 / 0.0517 / 0.9344 | 0.96 / 0.0650 / 0.0994 / 0.8897 | 0.87 / 0.1408 / 0.1529 / 0.8404 |
| 0.725 | 1.04 / 0.0017 / 0.0172 / 0.9629 | 1.02 / 0.0242 / 0.0403 / 0.9403 | 0.97 / 0.0608 / 0.0641 / 0.9186 |
| 0.750 | 1.04 / 0.0000 / 0.0044 / 0.9748 | 1.04 / 0.0017 / 0.0098 / 0.9694 | 1.03 / 0.0142 / 0.0161 / 0.9630 |
| 0.775 | 1.05 / 0.0000 / 0.0007 / 0.9740 | 1.04 / 0.0000 / 0.0019 / 0.9765 | 1.04 / 0.0025 / 0.0043 / 0.9745 |
| 0.800 | 1.11 / 0.0000 / 0.0000 / 0.9511 | 1.08 / 0.0000 / 0.0000 / 0.9641 | 1.07 / 0.0000 / 0.0000 / 0.9658 |
| 0.825 | 1.23 / 0.0000 / 0.0000 / 0.9097 | 1.14 / 0.0000 / 0.0000 / 0.9375 | 1.12 / 0.0000 / 0.0000 / 0.9422 |
| 0.850 | 1.36 / 0.0000 / 0.0000 / 0.8515 | 1.25 / 0.0000 / 0.0000 / 0.8843 | 1.19 / 0.0000 / 0.0000 / 0.9058 |
| 0.875 | 1.58 / 0.0000 / 0.0000 / 0.7592 | 1.43 / 0.0000 / 0.0000 / 0.8098 | 1.35 / 0.0000 / 0.0000 / 0.8303 |
| 0.900 | 2.04 / 0.0000 / 0.0000 / 0.6105 | 1.76 / 0.0000 / 0.0000 / 0.6893 | 1.64 / 0.0000 / 0.0000 / 0.7197 |

For comparison, a trace that is the mean of what joined it and a take drawn at random at each
of as many hearings: the cosine of two 16-frame keys at 0.75 gives 1.17 / 0.028 / 0.024 /
0.925.

### The floor and the spare frames

The table run again with the floor, the spare frames at the ends, or both taken out of the rule
(`FLOOR` without bound, `SPARE` = 0). The cells of one take against kept takes: own word /
another word / strangers taken. The cells of the stream: traces a word / words with no trace of
their own / hearings in a trace of another word / hearings in their word's largest trace.

| | pairs wrong at the level point | a clean take and one in a room of one word, unlike at 0.75 | at 0.85 | 14 words drawn, one kept take, at 0.85 | four kept takes, at 0.85 | a stream of 24 words drawn, four kept takes, at 0.85 |
|---|---|---|---|---|---|---|
| the rule | 0.0458 | 0.1273 | 0.3688 | 0.7744 / 0.0090 / 0.0243 | 0.9649 / 0.0035 / 0.0464 | 1.39 / 0.0150 / 0.0311 / 0.8250 |
| no spare frames at the ends | 0.0835 | 0.2125 | 0.5047 | 0.6932 / 0.0104 / 0.0204 | 0.9605 / 0.0035 / 0.0450 | 1.53 / 0.0133 / 0.0311 / 0.7550 |
| no floor | 0.0607 | 0.2980 | 0.9262 | 0.4607 / 0.0133 / 0.0264 | 0.9588 / 0.0034 / 0.0532 | 1.90 / 0.0167 / 0.0411 / 0.5323 |
| no floor and no spare frames | 0.0942 | 0.4031 | 0.9563 | 0.4441 / 0.0129 / 0.0236 | 0.9577 / 0.0029 / 0.0500 | 1.94 / 0.0167 / 0.0404 / 0.5123 |

A clean take of the table is heard in digital silence, where the ear keeps no frame beside its
cut. A take in a room has 4 frames on each side, which are 2 frames of its key, and the spare
frames let a path leave those out at no cost. The floor takes the room's noise out of the bands
that a clean take holds nothing in. With both, a clean take and a take in a room of one word
are unlike at 0.85 in 37 of 100 pairs, against 96 of 100 with neither, and one kept take takes
77 of 100 repetitions against 44. With four kept takes a trace holds both kinds of take, and
the four rules differ by less than a point.

### Two microphones and other voices

One word said once and heard through two microphones, the second lifting or lowering the sound
below 1 kHz:

| below 1 kHz | 6 dB more | 6 dB less | 12 dB more | 12 dB less | 24 dB more | 24 dB less |
|---|---|---|---|---|---|---|
| likeness of the two keys: median / 5 % | 0.991 / 0.976 | 0.991 / 0.981 | 0.976 / 0.937 | 0.976 / 0.951 | 0.958 / 0.917 | 0.962 / 0.922 |
| takes under 0.75 | 0.0000 | 0.0000 | 0.0000 | 0.0000 | 0.0125 | 0.0000 |

A level on each band moves no value of a key whose bands lie above the floor. These microphones
also move the place where the ear cuts and the bands that lie at the floor.

Voices the table does not hold, the table's first 40 words in 4 clean takes each: takes of one
word called unlike / two different words called alike at 0.75.

| | two takes in that voice | one take in that voice and one of the table |
|---|---|---|
| the table's voice, new takes | 0.0125 / 0.0236 | 0.0648 / 0.0150 |
| a deeper voice: 125 Hz, formants times 0.88 | 0.0125 / 0.0232 | 0.1656 / 0.0052 |
| a higher voice: 260 Hz, formants times 1.14 | 0.0375 / 0.0145 | 0.3648 / 0.0020 |

A key holds the voice: a deeper or a higher voice saying a word of the table is the table's
word in 83 and 64 of 100 pairs. That is the two-speaker finding of the recordings in small.

## What was not measured

- A microphone in a room with a player in front of it. The recordings are one-second clips made
  by many people on their own devices, heard in a room made from each clip's quietest frames.
  Words in running speech, a child's voice, music or talk in the room, and languages other than
  English are outside them.
- The page: the time of a comparison in a browser (the wasm build was timed under Node), and
  the rule inside the mind's memories. The nursery's memories were not run with the rule.
- The level over the room as a page reads it. The tables use the room's level at the
  utterance's first frame; `ear_floor` read when the utterance is taken comes 0.3 s after the
  word and holds some of the word's frames in its 3 s.
- The 16-frame rules by the level over the room.
- A trace that keeps takes by another policy than the last 4, and more than 4 takes.
- A microphone whose stream holds digital silence between words, as a noise gate in a browser's
  sound path may give. The ear keeps no frame beside its cut there, as with the table's clean
  takes.
- A key made to stand against the room's noise beyond the floor. Two such keys were measured on
  forms of the rule with a reach of 30 % and are no part of it. A floor on each band at the
  room's level in that band (the mean of the 10 frames before the cut and the 10 after) took
  the pairs wrong at the level point from 0.070 to 0.067, and raised the share of takes of one
  word called unlike where two words are alike in 0.002 of pairs. The room's power taken out of
  each band's power took the pairs wrong from 0.085 to 0.094.
