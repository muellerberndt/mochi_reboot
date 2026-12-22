# The mind

What stands between the room and the brain of Mochi 2.0 at every moment, as a Rust crate. It
takes what the room senses, keeps the brain's map of the room, fills the senses the brain is
given, tells the room where the head turns and what curiosity pays, holds a heard utterance on
the ear and its own utterance on the voice, keeps a mood, a trust and a memory of heard words,
and gives the body the brain's six answers. It chooses no action and scripts no behaviour.

The crate is a port of the Python reference `../nursery/mind.py` with `contract.py`,
`repertoire.py` and `recall.py`, on version 3 of the contract `../spec/interface.json`.
Recorded lives of the reference are replayed through the crate and every value it makes is
compared (see [Checks](#checks)). `tests/fixtures/index.json` names each file of the reference
the record was made on by its digest.

One source builds two ways: a native library and a WebAssembly module with a plain C ABI, no
glue code and no imports. Dependencies: `serde_json` and `libm`.

**The exported module is not a pet.** The brain is behind the trait `BrainPort`, and the
functions of the C ABI are built on `PlaceholderBrain`, which answers `stay` at every moment,
holds an empty map and learns nothing. It is there so that every call of the interface can be
exercised from end to end. A pet needs a brain behind the trait.

## Files

| File | What it holds |
| --- | --- |
| `src/spec.rs` | The contract, read from `spec/interface.json` at first use |
| `src/coding.rs` | The codes of the senses: `wrap`, `around`, `along`, `near`, `bells`, `body_tuned`, `rays_tuned`, the tuned cells of a look, `adapted`, `keyed`, `sounded`, the ear's code, a made-up sound |
| `src/repertoire.rs` | The repertoire: the heard sounds taken up as words, and the likeness of two utterances |
| `src/recall.rs` | The memory of heard words: what was paid after a word, and what a word names |
| `src/mind.rs` | The moment: `sense`, `decide`, `hear`, `move_room`, the heart, the ear, the voice, the curiosity pay, the rests of a sleep |
| `src/brain.rs` | `BrainPort`: the calls the mind makes on the brain |
| `src/chance.rs` | `Chance`: where a rule draws a number, and the seeded generator of the shipped mind |
| `src/room.rs` | The adapter of the physical room: its four buffers in, the page's view out |
| `src/abi.rs` | The C ABI |
| `src/state.rs` | What a saved mind keeps, as named sections of bytes |
| `src/placeholder.rs` | `PlaceholderBrain` |
| `src/num.rs` | `libm` wrappers that follow NumPy's and Python's arithmetic step for step |
| `check/record.py` | Records the reference for the parity checks |
| `check/wasm_smoke.mjs` | Loads the WebAssembly module in Node and makes every call |
| `tests/` | The checks and the record they replay (`tests/fixtures/`) |

## One moment

`Mind::sense` and then `Mind::decide`, as in the reference:

1. the eye's reports go to the brain's map, each look on tuned cells;
2. the map's things, read in the body's frame, fill the sense `ring`;
3. the brain's focus fills `eyes` and `gaze` and gives the bearing the head turns to;
4. the pay is the room's (meal, treat, stroke, sleep, hit), the curiosity pay, and a fright
   where the hand comes at the body fast or lifts a Mochi that trusts it little;
5. the mood and the trust move with what the moment brought, and fill the sense `heart`;
6. the memory of heard words fills the sense `recall`;
7. the brain lives the moment (with the pay of the last act, and as a rest where the body
   sleeps) and answers its six slots. The pay it learns from is the moment's whole pay, or
   with the gene `taught_by` at `Player` what its player did to it alone: the treat, the
   stroke, the fright and the hit;
8. a spoken answer begins an utterance, the ear's utterance ages by one moment, the memory of
   words takes the moment's answers, and the view of the moment is kept for the page.

The caller tells the room three things after a moment: the six answers, the head's bearing
(`Mind::head_to`) and the curiosity pay (`Mind::curiosity_pay`). `Mind::hear` takes an
utterance's code as the ear gives it; the caller tells the room of the voice. `Mind::move_room`
empties the map for another room.

The mind acts in the reference's mode `alone`: the brain's own answers move the body. The
reference's modes `led` and `free` (a mother's answers move the body and the brain learns
them, or the brain acts with no learning) are no part of the crate.

The senses of a coding are laid out by a table (`Mind::FILLS`): the names and widths come from
the contract's order of senses, and each name has one fill function. A sense the contract
names and the table lacks stops the mind when it is made. A further sense is one entry and one
function. A brain is given the senses it was composed on (`BrainPort::has_sense`).

## Born and learned

Born, as fixed rules with their constants (from `spec/interface.json` where the contract names
them, else the reference's own):

| Rule | Constants |
| --- | --- |
| The ring by kind (tuned coding): for each of the 16 kinds the nearest thing's bearing on 12 fields, its distance on 8, whether it is in view | 336 values |
| The ring by bearing (plain coding): at each of 12 bearings the nearest thing's look, nearness `exp(-d)`, in view, the focus's gain less one | 132 values |
| The eyes: the look of the thing the eyes rest on, each reading on 6 tuned cells one fifth apart, a cell under 0.05 reading zero | 48 values |
| The thing the eyes rest on: the map's thing within `near` of the focus, else the nearest thing in view within `ahead` of the head's direction | 0.3 m, 0.26 rad |
| The tuned gaze: bearing on 12 fields, distance on 8, the head's turn on 3 fields over 1.31 rad each way, chosen by the focus, in view | 25 values |
| Distance fields: bells over log2 of the distance from 6 cm, 0.75 octaves apart | |
| The eye's own reading replaces the map's where the nearest report of the kind lies within 0.2 m | |
| The ear: an utterance stays `hold` moments and its echo fades in equal steps over `echo` more; the brain takes the code with each band's mean out, at the length `gain` | 3, 20, 1.0 |
| A word on the ear, or the louder half of its echo: the choice's temperature times `heat`, the arousal at `rouse` or more | 1.0, 0.0 |
| The voice: a spoken answer begins an utterance of `hold` moments, `gap` moments of silence follow | 4, 6 |
| What is said: a sound the records were paid for; else a word the records bring back, or with the chance `recite` a word drawn by its depth; else its own call | 0.15 |
| The call: a made-up sound drawn from the seed (6 rough frames smoothed to 24, scale 3) | |
| The repertoire: a trace deepens where a heard code is like it, every other trace fades by `fade`, a trace is taken up with the chance `take` times its depth squared, at most `most` words and `traces` traces | 0.995, 0.0001, 12, 64 |
| The likeness of two utterances: the cosine of their keys (`keyed`: band means out, then frame means out, unit length), alike at `agree` or more | 0.75 |
| Curiosity: the map's surprise at each thing's cells, cut at 3 and over 3, summed, times `gain`, at most `cap`; boredom falls by `relief` times that as far as there is boredom, and the pay is 4 times the fall | 0.25, 0.5, 0.2 |
| Sleep: one moment in `rest_every` is a rest of the brain, the first one at the moment it falls asleep | 50 |
| The pay the brain learns from (`taught_by`): every part of the moment's pay, or the player's parts alone (treat, stroke, fright, hit), summed in that order | every part |
| The mood: begins at `start`, follows its ease (1 less the heaviest weighted need) by `follow` a moment, and is moved by `lift` times every pay | 0.6, 0.003, 0.03, weights 1.0, 0.7, 0.6, 0.8, 1.0 |
| The trust: begins at `start`; a stroke, a treat and a calm hand near the body (slower than `slow` within `company_range`, `calm_after` moments after a fright) raise it by a share of what is missing; a fright and a hit with the hand within `hurt_range` take a share of it | 0.3; 0.02, 0.05, 0.002 (0.3 m/s, 1.0 m, 30); 0.06, 0.2 (0.35 m) |
| A fright: the hand in view at two moments one after the other, nearing the body faster than `speed` over the time the room ran between them, its later place within `range`, at most one in `every` moments; or the event `lifted` at a trust under `lift_trust`. It pays `pay` | 2.0 m/s, 0.7 m, 10; 0.5; -0.3 |
| The sense `heart`: the mood and the trust, each on 4 bells a third apart | 8 values |
| The memory of heard words: a tape of `bins` stretches of `bin` moments a trace; a treat within `pay_window` moments of a word binds the trick of the window, a window that begins `before` moments ahead of the word where the word showed no tape and no marked act followed it; the hold gains `gain` of the gap, a later window moves the tape by `rate`, a tape followed and not paid keeps `fade` of its hold over a floor of `floor_per_paid` a paid window, at most `floor_most`; a slot is shown at `show` or more | 6, 4, 36, 16, 0.6, 0.3, 0.85, 0.05, 0.6, 0.5 |
| What a word names: the kind the hand showed at the hearing or within `name_before` moments before it (the thing the eyes rest on with the hand in view within `show_range` of it, or the thing nearest the hand within `show_range` where the eyes rest on the hand); the tally of the kind moves toward 1 by `name_rate`, the others toward 0; at `name_show` or more the word wants the kind for `want` moments or until a thing of it lies within `arrive` | 12, 0.35 m, 0.3, 0.6, 80, 0.3 m |
| The sense `recall`: nothing recalled, how well the word is known (depth over depth plus `familiar`) on 3 fields, the tape's stretch times its hold on the 15 answers, the wanted kind on 16 | 35 values, 3.0 |

Learned: everything the brain holds (its map, its focus, its answers, its records of bound
moments), and in the mind the repertoire's traces, their depth and which of them are words, the
tape, the hold and the names of every heard word, and the mood and the trust as they stand.

**The likeness of two utterances is one function.** `repertoire::key` gives the key of a code
(the contract's `keyed`) and `repertoire::likeness` the cosine of a trace's key and a heard
key; `Repertoire::like` holds the bound `agree` from the contract against it. Another rule of
likeness changes these functions and the constant's name in `src/spec.rs`.

## The brain behind the trait

`BrainPort` holds the calls the reference makes on the library's brain, and no other.

| Method | The reference's call |
| --- | --- |
| `ring_width`, `has_sense` | `brain.senses`: the coding the brain was composed on, and the senses it takes |
| `temperature`, `retune` | `brain.learner.config.temperature`, `brain.retune(temperature=)` |
| `pending` | `brain.decision_id is not None` |
| `has_records`, `say` | `brain.bound is not None`, `brain.say(observation)` with `brain.bound.said_from` |
| `map_centers`, `map_moment`, `map_things`, `map_reset` | `space.centers`, `space.moment(seen=, lit=)`, `space.things()`, `space.reset()` |
| `map_surprise` | `space.surprise.last[0]` |
| `focus`, `gains` | `brain.focus`, `brain.orienting.gains(places)` |
| `arousal`, `set_arousal` | `brain.arousal.level`, read and written |
| `live` | `brain.live(observation, reward=, rest=)` |
| `save`, `load` | the brain's bytes in a saved mind |
| `view_surprise` | for the page's view alone: the most of `brain.surprise.moment` |

A call the brain refuses gives the refusal as text and ends the mind's moment with it. The
module's `mind_moment` stops with the refusal: a trap in WebAssembly.

## The room

`src/room.rs` turns the four buffers of the physical room (`../world`: `world_senses`,
`world_seen`, `world_lit`, `world_events`) into what the mind consumes, and gives the page the
mind's view in the room's own coordinates. It follows the adapter of the reference mind for
this room, `../nursery/bridge.py`. `tests/room.rs` holds each convention against the room.

**The frame.** The mind reads a place as two numbers of a plane in which a heading h points
along (cos h, sin h) and a bearing and a left turn count toward growing h, as the flat room of
the nursery gives them. In the physical room a heading h points along (sin h, cos h) in (x, z):
0 faces +z, counted to the left. A mirror of x carries the one onto the other:

```text
x' = floor - x      z' = z      heading' = heading + pi/2      handed = 1
```

| What | How the mind takes it |
| --- | --- |
| A place seen (`x`, `z` of a row of `world_seen`) | `[floor_x - x, z]` |
| The body's heading (`body[9]`, `body[10]`: 0.5 + 0.5 sin h, 0.5 + 0.5 cos h) | `body[9]` is the room's `body[10]`, `body[10]` is 1 less the room's `body[9]` |
| The body's x over the floor (`body[11]`) | 1 less the room's |
| The map cell (i, j) of the mask (bit `i + 32 j`) | the flag `(cells_x - 1 - i) * cells_z + j`, in the order of the map's centres |
| A bearing to the left, the head's turn, the turn rate, the speed to the left | the same number |
| The 16 rays and the 8 touch sectors, counted to the left from straight ahead | the same order |
| The six answers | the same |
| A place of the view (`at`, `believed`, `focus`) | back through the mirror: `[floor_x - x', z']` |
| The heading of the view | `heading' - pi/2` |

**Two readings** differ between the rooms beside the frame, and the adapter gives both as the
flat room does:

| Reading | The physical room | The flat room | The adapter |
| --- | --- | --- | --- |
| A ray's nearness | `exp(-d)`, d from the body's middle | `exp(-max(0, d - radius))` | times `exp(radius)`, at most 1 |
| A timer of `since` | bells over log10 of the seconds from 0.1 s | from 1 s | a timer under one second reads as one second |

**The clock.** The mind reads the hand's speed over the time the room ran between two moments
it was given. `room::clock` reads the room's clock (the sense float `time`, in seconds), and
`room::sensed` takes the clock of the last moment given and counts the room's moments since:
the difference over the contract's moment, rounded, and at least 1. A first moment counts as 1.

**Events.** The mind reads eight of the room's events by their names, in the room's order
(`room::EVENT_NAMES`): `hopped`, `took`, `dropped` (acts that took place, for the memory of
words), `treat`, `stroke`, `hit` (the trust), `slept` (the body fell asleep) and `lifted` (the
hand took the body off the floor). An event number past the room's names is refused.

**Not adapted.** These differences of the two rooms reach the mind as the physical room gives
them:

- the room tells `slept` whenever the body lies down on the ground; the flat room tells it
  where the body lies down with a tiredness above 0.1;
- `body[1]` holds the speed to the left; the flat room gives 0.5;
- the head turns at 5 rad/s; in the flat room at 4 rad/s;
- a heard voice lowers loneliness by 0.10; in the flat room by 0.02 (the caller tells the room
  of a voice, the mind does not);
- a stroke is paid by the loneliness it takes away in both rooms; the room pays one and tells
  the event `stroke` at most once a second, the flat room at every stroke;
- a thing's look is computed from its shape and material; the flat room holds a table a kind;
- the flat room tells no `lifted`: it has no hand that carries the body.

## The page's view

`mind_view` gives JSON with the contract's fields: `focus` (`{place, held, seen, salience}` or
null), `believed` (a list of `{kind, place, look, seen, age}`), `surprise` (the moment's and
the usual one), `pay` (the six parts, `fright` at a moment that held one, and `total`),
`answers`, `resting`, and at the moment an utterance begins `said` (`{code, what}`). Beside
them it holds what the reference's bridge gives the page: `at` and `heading` (the pose the mind
read), `attended` (the kind of the thing the eyes rest on), `mode`, `mood`, `trust`, `fright`
(whether the moment held one), `recall` and `shown`.

- Places are the room's: x and z on the floor, at 4 decimals.
- `focus.seen` tells whether the thing the focus chose is in view; where the focus chose no
  thing, whether the map cell that holds its place is in view.
- `surprise` is the brain's own surprise at the moment (`BrainPort::view_surprise`, 0 with
  none) and a running mean that takes 0.02 of each moment.
- `said.code` is the utterance's code as the voice takes it (`sounded`), at 5 decimals, and
  `said.what` is `paid`, `word` or `call`.
- `mood` and `trust` are given at 5 decimals.
- `recall` holds `acts` (the answer the tape shows, by the slot's number), `wanted` (the kind
  the word on the ear wants, or null), `word` (whether a word's tape is on) and `event`
  (`bound`, `faded` or `named` at the moment the memory did so, else null).
- `shown` is the kind the hand shows at this moment, or null.
- `recalled` and `leader` are left out: the reference mind gives no such reading, and the
  bridge's `leader` tells of a mother, which this mind has none of.

## The C ABI

A mind is a handle from `mind_new` or `mind_load`, given back with `mind_drop`. Bytes go in and
out through buffers of the module: `mind_buffer(len)` gives `len` bytes to write into,
`mind_buffer_len` tells the length of a buffer the module gave, `mind_release` frees either.

| Call | What it does |
| --- | --- |
| `mind_buffer(len) -> ptr`, `mind_buffer_len(ptr) -> len`, `mind_release(ptr)` | Buffers |
| `mind_new(seed: u32) -> mind` | A mind around a newborn of the module's own; 0 where the module carries none |
| `mind_load(ptr, len) -> mind` | A mind from the bytes `mind_save` gave, or from the bytes of a brain alone (seed 0); 0 where they cannot be read |
| `mind_drop(mind)` | Gives a mind back |
| `mind_hear(mind, code: *f32, count)` | An utterance's 208 values as the ear gives them |
| `mind_moment(mind, senses: *f32, count, seen: *f32, things, lit: *u8, bytes, events: *f32, events_count)` | One moment on the room's four buffers |
| `mind_answer(mind, out: *f32, cap) -> written` | The six answers, the bearing the head turns to, the curiosity pay: 8 floats, none before the first moment |
| `mind_view(mind) -> ptr` | The view of the last moment, as a buffer of JSON |
| `mind_save(mind) -> ptr` | The mind and its brain, as a buffer of bytes |

The module keeps the room's clock of the last moment for each mind, so the page gives the four
buffers and nothing beside them.

A save is a run of named sections after a short head: `seed`, `call`, `chance`, `repertoire`
(each trace's code, depth and whether it is a word), `keys` (each trace's key), `heart` (the
mood and the trust), `recall` (each trace's tape, hold, paid windows and names) and `brain`. A
reader takes the sections it knows and passes over the others, and a section a save lacks is
made as for a mind born from the save's seed: a later mind adds a section and reads an earlier
save. What lasts a few moments is no part of a save: the utterance on the ear, a word's open
window, what the hand showed, the wait after a fright. The reference keeps no save of the
mind's own state, so the layout of the sections is the crate's.

## Checks

Rust 1.95 with the targets of the host and `wasm32-unknown-unknown`.

```sh
cd mind
cargo test                                               # every check below
cargo test --test replay -- --nocapture                  # with the largest differences printed
cargo build --release --target wasm32-unknown-unknown    # target/wasm32-unknown-unknown/release/mochi_mind.wasm
node check/wasm_smoke.mjs target/wasm32-unknown-unknown/release/mochi_mind.wasm
```

A module built so names the folder its dependencies were read from, in the messages of their
panics. A module for the page is built with that folder's path mapped away:

```sh
RUSTFLAGS="--remap-path-prefix=$HOME=~" cargo build --release --target wasm32-unknown-unknown
```

| Test | What it holds |
| --- | --- |
| `tests/coding.rs` | Each coding function against the reference's values on recorded arguments; the repertoire on three scripts of hearings, questions and draws |
| `tests/recall.rs` | The twelve lines of `nursery/recall_check.py`, the acceptance check of the memory of words, each with what the reference printed and what the memory holds after every hearing, treat and silence; windows by stretch and the trick a treat binds; three scripts of hearings, moments and treats |
| `tests/replay.rs` | Five recorded lives of the reference mind, replayed moment by moment: every row of the senses within 1e-9, everything discrete exactly, and the pay, the mood and the trust as the same numbers to the last digit |
| `tests/room.rs` | The adapter on the physical room: the layout, the mirror, the map cells, a thing ahead, to the left and to the right in the ring and the gaze, the head, a turn and a step, the two readings, the clock, the events, the view |
| `tests/abi.rs` | Every call of the C ABI on the placeholder with the room's buffers, and what a save keeps |

**The record.** `check/record.py` runs the reference in the flat room and writes
`tests/fixtures/`:

```sh
python mind/check/record.py                      # all seven parts, a few minutes
python mind/check/record.py --only led           # one part: coding, recall, led, alone, bare, made or made_plain
python mind/check/record.py --check              # tells whether the record is of this reference
python mind/check/record.py --root <tree>        # the reference of another tree
```

It needs a Python that holds the library the nursery composes its brains on (`cadence-net`
1.0.0rc1 and NumPy). The checks read the record from `tests/fixtures/`, or from the folder the
environment variable `MOCHI_MIND_RECORD` names.

| Part | What was recorded |
| --- | --- |
| `coding.json.z` | Arguments and values of the coding functions, the ear's code, a made-up sound, the key of a code, Python's sum, and the repertoire's three scripts |
| `recall.json.z` | The twelve lines of `nursery/recall_check.py` with the takes they hear and the memory after each step; windows of answers with their stretches and tricks; a script by chance of 320 steps and two scripts by rule (a trace that goes under an open window; the bounds of the rules) |
| `led.life` | 300 moments: a small brain on the tuned coding, the mother leading, a keeper whose hand visits, names and asks, three rooms, a sleep |
| `alone.life` | 120 moments: a small brain on the plain coding acting alone, with a word's heat, the rouse, another ear gain and other chances, and moments after which the room ran two and three of its own |
| `bare.life` | 40 moments: the tuned coding with the genes `ring`, `heart` and `recall` off |
| `made.life` | 72 moments: a made-up brain on the tuned coding, in a room of the other hand and then in one of this hand, with a hand that moves by rule and the gene `taught_by` at `Player` |
| `made_plain.life` | 24 moments: the made-up brain on the plain coding, with no arousal and no surprise, an act that awaits its outcome at the start, the gene `repertoire` off, composed without the senses `heart` and `recall` |

A life holds, for every moment, what the mind takes from outside (the room's sensed fields at
the precision of 32-bit floats, the heard codes, each answer of a call on the brain, the numbers
the reference's chance drew, what a keeper laid into the memory of words) and what the
reference mind made of it. The replay gives the Rust mind the same room, a brain that answers
from the record, and the recorded draws, and compares the map's things in the body's frame, the
eyes' thing, the head's bearing, the pay by part and in total, the pay the brain learns from,
the rest, each sense's row, the answers, what the brain was given, what was said and its code,
the mood, the trust and the wait after a fright, what the hand showed, the memory of words (its
window, what it wants, the moments it keeps, every tape, hold and name), the view, and the
state of the ear, the voice and the repertoire. The rows of the senses the mind makes are
recorded in full at one moment in eight (one in sixteen in the led life) and at every rest; a
weighted sum of each row is recorded at every moment.

**The led life.** The reference's mother leads it and the brain learns her answers. The replay
gives her answers as the brain's and runs the mind's own path: with the genes a mind is born
with, a word neither heats the choice nor rouses the brain, and everything the mind makes is
the same on both paths. What the reference does with the brain in that mode is no part of the
crate.

**The made-up brain and the hand by rule.** A small brain's short life leaves rules of the mind
unmet. `Made` in `check/record.py` is a brain of no learning that answers every call of the
reference mind by rule: its map holds what the eye reports in seven ways by turns (at the
report, beside it nearer and farther than one thing lies to its report, out of view, as another
kind, with a second of its kind in view or out of view) and things of its own beside them; its
focus, its arousal, its gains and what its records say go through their cases by the moment's
number, and its answers for the body are drawn. `Hand` moves the player's hand through a
script, so that each side of each bound of the heart is met (a fright, a fast hand too soon
after one, a hand that leaves, one that passes beside the body, one that stops out of range, a
calm hand before and after the wait, a hit with the hand close and with it a little farther),
and shows toys: with the eyes on the toy, with the eyes on the hand, with two things as near
the hand as each other, with the hand held out of view. The recorder says the word of the
thing shown at once, a few moments later, at the last moment the mind keeps what was shown, a
moment after that and after a change of room. At moments a life's plan names the room is said
to tell the event `lifted`, which the flat room has none of, or a hit with its pay, and the
player's button is pressed. The last moment of `made.life` holds a treat, a fright and a hard
hit: three of the player's parts pay at once, and their sum as Python adds them is another
number than the parts added one after another. The reference mind lives on all of it in the
flat room as it does on a brain of the library, and the replay is the same.

The mind's draws (the chance `recite`, the repertoire's take-up, the draw of a word, the call)
are behind `Chance`. The replay feeds the numbers the reference drew; the shipped mind draws
from its own seeded generator, whose streams are other numbers than NumPy's.

`tests/fixtures/index.json` names the reference each part was recorded on by the digest of each
file, and the contract by a hash the checks compare with the contract the crate is built with.
On a tree whose `spec/interface.json` is another one the checks stop and say so, and the mind
refuses a sense of the contract it has no fill for: `Mind::new` gives the refusal and
`mind_new` gives 0.

Each tree builds into a target folder of its own. The crate builds a `cdylib`, and Cargo writes
such a library under the crate's name alone: two trees that share one target folder
(`CARGO_TARGET_DIR`) are linked with one library, and the checks of one tree then run on the
other tree's contract.
