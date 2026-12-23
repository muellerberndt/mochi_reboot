# The mind

What stands between the room and the brain of Mochi 2.0 at every moment, as a Rust crate. It
takes what the room senses, keeps the brain's map of the room, fills the senses the brain is
given, tells the room where the head turns and what curiosity pays, holds a heard utterance on
the ear and its own utterance on the voice, keeps a mood, a trust, a memory of heard words, a
memory of quirks at kinds of toys and tastes that move with what a toy brought, and gives the
body the brain's six answers. It chooses no action and scripts no behaviour. Two reflexes are
born with it: a fright stops the body for a few moments, whatever the brain answers, and
something sudden takes the head and the eyes (the gene `orient`). Each Mochi has traits of its
own, numbers drawn at its birth that move the rules of its mind.

The crate is a port of the Python reference `../nursery/mind.py` with `contract.py`,
`repertoire.py`, `recall.py` and `quirk.py`, on version 3 of the contract
`../spec/interface.json`.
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
| `src/quirk.rs` | The memory of quirks: what was paid at a kind of toy, shown through the sense `recall` where no word is on the ear |
| `src/mind.rs` | The moment: `sense`, `decide`, `hear`, `scold`, `knock`, `move_room`, the genes, the heart, the start at a fright, the orienting reflex, the search of the eyes, the liking and the fancy, the ear, the voice, the curiosity pay, the rests of a sleep |
| `src/traits.rs` | What a Mochi is born with: the traits of the standard Mochi and the draw of a seed's traits |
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
3. something sudden takes the head for some moments: a room event of a thing the eyes saw, an
   utterance on the ear (toward the hand) or a knock of the player's hand on the floor
   (`Mind::knock`), each wearing off as it comes again;
4. the eyes rest on the thing nearest what took the head, else on the nearest known thing of a
   kind a word or a fancy wants, else on the brain's focus; that thing fills `eyes` and `gaze`
   and gives the bearing the head turns to;
5. the pay is the room's (meal, treat, stroke, sleep, hit), the curiosity pay, and a fright:
   where the hand comes at the body fast, where it lifts a Mochi that trusts it little, or
   where a sharp sound reached the mind since its last moment;
6. a fright stops the body for some moments, this one among them, and binds a stop to a word
   heard a short while before it. The mood and the trust move with what the moment brought,
   and fill the sense `heart`;
7. a treat, a moment of its own delight and a fright move the taste for the toy the eyes rest
   on and bind a quirk to its kind where no word is on the ear; every taste moves back toward
   the born one; a bored Mochi comes to want the toy it likes best;
8. the memory of heard words fills the sense `recall`, and where no word is on the ear, the
   quirk of the toy the eyes rest on;
9. the brain lives the moment (with the pay of the last act, and as a rest at the moments of
   a sleep that the genes make one) and answers its six slots. The pay it learns from is the
   moment's whole pay, or with the gene `taught_by` at `Player` what its player did to it
   alone: the treat, the stroke, the fright and the hit;
10. while a fright stops the body, three of the six answers are replaced: the drive stays,
   the body does not hop and the mouth lets go. `Mind::own` keeps the brain's own answers;
11. a spoken answer begins an utterance, the ear's utterance ages by one moment, the memories
   of words and of quirks take the answers the body was given, and the view of the moment is
   kept for the page.

The caller tells the room three things after a moment: the six answers, the head's bearing
(`Mind::head_to`) and the curiosity pay (`Mind::curiosity_pay`). `Mind::hear` takes an
utterance's code as the ear gives it; the caller tells the room of the voice. `Mind::scold`
takes a sharp sound, as a shout is. The mind reads no loudness: the page's ear tells a sharp
sound, and an utterance that is one is told by both calls, the word first. `Mind::move_room`
empties the map for another room.

`Genes` holds the reference's genes, which a caller gives by name (`Genes::given` reads them
from JSON, `Mind::set_genes` gives them to a mind): the switches `ring`, `repertoire`, `heart`,
`recall`, `quirks`, `liking`, `fancy`, `search` and `orient`; the counts of moments `ear_hold`, `ear_echo`, `voice_hold`, `voice_gap`,
`rest_every` and `startle`; the numbers `curiosity`, `curiosity_cap`, `curiosity_relief`,
`ear_gain`, `word_heat`, `lie_heat`, `sleep_calm`, `rouse`, `recite`, `near` and `ahead`; `consolidation`, a number or
none for the brain's own; and `taught_by`, `all` or `player`. `Genes::born` gives the genes a
mind is born with. A name that is no gene is refused, as the reference refuses it. `lie_heat`
(the contract's `mind.posture`, 0.3) is the factor on the lie slot's temperature where the
brain draws its answers: the mind gives it to the brain at its making and with new genes
(`Brain::set_slot_heat`, the core's `slot_heat` of `live`). `sleep_calm` (the contract's
`mind.sleep.calm`, 1.0) is the arousal threshold the brain lives at while the body lies: the
mind sets it when the body lies down and gives the brain its own threshold back when it is up
and in `calm`, before a save (`Brain::threshold`, `Brain::set_threshold`, the core's `status`
and `retune` of `arousal_threshold`). At 0 the brain keeps its own threshold.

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
| The repertoire: a trace deepens where a heard code is like it, every other trace fades by `fade`, a trace is taken up with the chance `take` times the trait `keen` times its depth squared, at most `most` words and `traces` traces | 0.995, 0.0001, 12, 64 |
| The likeness of two utterances: the cosine of their keys (`keyed`: band means out, then frame means out, unit length), alike at `agree` or more | 0.75 |
| Curiosity: the map's surprise at each thing's cells, cut at 3 and over 3, times the trait `taste` for the thing's kind, summed, times `gain`, at most `cap`; boredom falls by `relief` times that as far as there is boredom, and the pay is 4 times the fall | 0.25, 0.5, 0.2 |
| Sleep: the mind sets the consolidation of the brain's recall memory to the gene `consolidation` when it takes the brain; a gene of none leaves the brain's own. A life holds rests where the gene is positive or none: while the body sleeps, a moment is a rest of the brain where the count of moments asleep leaves 1 over `rest_every`, the first one and every `rest_every`th after it. `rest_every` at 0 or 1 gives no rest | 0, 0.0 |
| The pay the brain learns from (`taught_by`): every part of the moment's pay, or the player's parts alone (treat, stroke, fright, hit), summed in that order | every part |
| The mood: begins at `start`, follows its ease (1 less the heaviest weighted need, plus the trait `sunny`) by `follow` a moment, and is moved by `lift` times every pay | 0.6, 0.003, 0.03, weights 1.0, 0.7, 0.6, 0.8, 1.0 |
| The trust: begins at `start` times the trait `bold`, at most 1; a stroke, a treat and a calm hand near the body (slower than `slow` within `company_range`, `calm_after` moments after a fright) raise it by a share of what is missing, the share times the trait `warm`; a fright and a hit with the hand within `hurt_range` take a share of it, the share times the trait `touchy`; a share is at most the whole | 0.3; 0.02, 0.05, 0.002 (0.3 m/s, 1.0 m, 30); 0.06, 0.2 (0.35 m) |
| A fright: the hand in view at two moments one after the other, nearing the body over the time the room ran between them faster than `speed` over the trait `jumpy`, its later place within `range`, at most one in `every` moments; or the event `lifted` at a trust under `lift_trust`; or a sharp sound since the last moment, `every` moments or more after the last fright. It pays `pay` | 2.0 m/s, 0.7 m, 10; 0.5; -0.3 |
| The start: a fright of any kind stops the body for `startle` times the trait `jumpy` moments (rounded, a half to the even number), the moment of the fright among them: the drive stays, the body does not hop, the mouth lets go. A fright while the body is stopped begins the count again. The gene `heart` off leaves the start, and `startle` at 0 gives none | 6 |
| The sense `heart`: the mood and the trust, each on 4 bells a third apart | 8 values |
| The memory of heard words: a tape of `bins` stretches of `bin` moments a trace; a treat within `pay_window` moments of a word binds the trick of the window, a window that begins `before` moments ahead of the word where the word showed no tape and no marked act followed it; the hold gains `gain` of the gap, a later window moves the tape by `rate`, a tape followed and not paid keeps `fade` of its hold over a floor of `floor_per_paid` a paid window, at most `floor_most`; a slot is shown at `show` or more | 6, 4, 36, 16, 0.6, 0.3, 0.85, 0.05, 0.6, 0.5 |
| A stop: a fright within `pay_window` moments of a word, in a window that neither a treat nor a fright paid, binds the tape of a body at rest (drive stay, turn none, no hop, mouth hold, quiet, up) to the word. The tape of a word that shows no act is emptied first; an empty stretch takes the rest as it is, and a stretch that holds a trick moves toward it by `rate`. The hold and the count of paid windows move as at a treat, the word's tally of kinds is emptied and it wants no kind. A word that names a kind takes no stop, and the gene `recall` off leaves a fright with none. A shouted word is a word and a fright in one: it holds a stop from its first shout on | |
| What a word names: the kind the hand showed at the hearing or within `name_before` moments before it (the thing the eyes rest on with the hand in view within `show_range` of it, or the thing nearest the hand within `show_range` where the eyes rest on the hand); the tally of the kind moves toward 1 by `name_rate`, the others toward 0; at `name_show` or more the word wants the kind for `want` moments or until a thing of it lies within `arrive` | 12, 0.35 m, 0.3, 0.6, 80, 0.3 m |
| The sense `recall`: nothing recalled, how well the word is known (depth over depth plus `familiar`) on 3 fields, the tape's stretch times its hold on the 15 answers, the wanted kind on 16. Where no word is on the ear and a quirk shows, the quirk's stretch in place of the tape's | 35 values, 3.0 |
| The search of the eyes (`search`): while a kind is wanted and a thing of it is known, the eyes rest on the nearest known thing of it ahead of the brain's focus; the gaze's held cell is 1 | on |
| A quirk: a treat with no word on the ear, while the eyes rest on a toy within `range` or rested on one within `name_before` moments, binds the trick of the last `before` moments to its kind with the gain, the rate and the tape of the memory of words; a moment of its own delight (a curiosity pay of `delight` or more) binds with `own_gain`, once in `again` moments; a fright with no word binds a stop. A quirk shows for 6 stretches when the eyes come to rest on a toy of its kind within `range`, `again` moments or more after the last began; a treat or a delight in its window pays it, and one followed and not paid fades as a word does. The kinds are the toys and the hand | 1.0 m, 150, 0.35, 0.15 |
| The liking: a treat for a toy moves the taste for its kind toward `most` by `treat` of the gap, a delight there by `delight`, a fright toward `least` by `fright`; at every moment each taste moves back toward the born one by `back` of the gap | 0.08, 0.02, 0.15, 0.25, 3.0, 2e-05 |
| The fancy: with boredom at `bored` or more, awake, nothing in the mouth, no word on the ear and nothing wanted, `every` moments or more after the last: the kind of the highest taste, `least` or more, among the kinds of toys it knows a thing of and none within `arrive`, is wanted as a named kind is; of two kinds of one taste the earlier in the table | 0.6, 300, 1.0 |
| The orienting reflex (`orient`): a room event of `events` from a thing the eyes saw turns the head to where they saw it last, an utterance to the nearest hand the map holds, a knock to its place; a sound within `own` of the body turns nothing. A source's habit grows by 1 at each turn and keeps `fade` of itself a moment; a source orients where 1 / (1 + habit) is `least` or more. For `hold` moments the head turns to it and the eyes rest on the thing nearest it within `near`. The brain's focus turning to a thing of its map is named too (`BrainPort::focus_turned`) and turns nothing | rang, pressed, switched, sound, ran; 8, 0.35 m, 0.97, 0.34 |

Learned: everything the brain holds (its map, its focus, its answers, its records of bound
moments), and in the mind the repertoire's traces, their depth and which of them are words, the
tape, the hold and the names of every heard word, the tape, the hold and the paid windows of
every quirk, the tastes, and the mood and the trust as they stand.

**The likeness of two utterances is one function.** `repertoire::key` gives the key of a code
(the contract's `keyed`) and `repertoire::likeness` the cosine of a trace's key and a heard
key; `Repertoire::like` holds the bound `agree` from the contract against it. Another rule of
likeness changes these functions and the constant's name in `src/spec.rs`.

## The traits

A Mochi is born with numbers of its own (`src/traits.rs`, the contract's table `mind.traits`),
drawn once from its seed and kept with it for its life. Each moves one rule of the table above
for this Mochi:

| Trait | Drawn between | What it moves |
| --- | --- | --- |
| `bold` | 0.5 and 1.6 | times the trust a life begins at |
| `warm` | 0.6 and 1.7 | times what a stroke, a treat and a calm hand near it add to its trust |
| `touchy` | 0.6 and 1.7 | times what a fright and a hit take from its trust |
| `jumpy` | 0.7 and 1.4 | the speed of a hand that frightens it is `speed` over this, and its start lasts `startle` times this |
| `sunny` | -0.08 and 0.08 | added to the ease its mood follows |
| `keen` | 0.5 and 3.0 | times the chance that a heard sound becomes a word of its own |
| `taste` | 0.5 and 1.8 | one number for each of the ten kinds of toy: times the curiosity a thing of that kind gives. A thing of another kind gives its whole curiosity. The taste a Mochi is born with moves through its life (the liking) and is what a bored Mochi goes for (the fancy) |

`Traits::standard()` has every factor at 1 and `sunny` at 0: the Mochi the nursery schools, and
the traits of `Mind::new`. `Mind::with_traits` takes the traits of another Mochi, and the mind
takes any numbers it is given: the bounds are those of the draw.

`Traits::born(seed)` is the contract's draw (`mind.traits.draw`), one rule for every
implementation, so a seed gives the same Mochi in each: the crate's generator
(`chance::Seeded`, splitmix64 on 64 bits) on the stream 9 of the seed, one number u a trait in
the order of the table, then one a kind of toy in the order of the contract's `kinds`. A
factor is exp(ln low + u (ln high - ln low)), and `sunny` is low + u (high - low). The crate
names the six traits in the table's order (`spec::TRAITS`), and `tests/coding.rs` holds that
order against the reference's and against the order of the names in the contract's text.

The generator's states and numbers are the reference's exactly. A trait is the reference's
within 1e-9: the logarithm and the exponential are the crate's own (`libm`), and the last
digit of a trait may differ. For the seed 7 the generator begins at the state
0xeddc5b273420a910, its first three numbers are 0.6948055334939435, 0.8955167882576233 and
0.8509143658493749, and the Mochi has `bold` 1.1218918795065198, `sunny` 0.03353306676179635
and the last taste 0.8647668300165491.

Traits are no sense of the brain and no gene. They show in what a life pays and in how the
mood and the trust move. A save keeps them, and the view tells them to the page (see
[The page's view](#the-pages-view) and [The C ABI](#the-c-abi)).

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
| `consolidation`, `retune_consolidation` | `brain.recall.consolidation`, `brain.retune(recall_consolidation=)` |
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
`answers` (the six the body was given: the stopped ones while a fright stops it), `mood`,
`trust`, `fright` (whether the moment held one), `recall`, `quirk`, `shown`, `fancied`,
`orient`, `resting`, at the moment an utterance begins `said` (`{code, what}`), and in some
views `born` and `likes`. Beside them it holds what
the reference's bridge gives the page: `at` and `heading` (the pose the mind read), `attended`
(the kind of the thing the eyes rest on) and `mode`.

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
  (`bound`, `stopped`, `faded` or `named` at the moment the memory did so, else null).
- `quirk` is null with the gene `quirks` or `recall` off, else `kind` (the kind of toy whose
  quirk shows, or null), `event` (`bound`, `own`, `stopped` or `faded` at the moment the
  memory of quirks did so, else null) and `at` (the kind it did it to, with an event).
- `shown` is the kind the hand shows at this moment, or null.
- `fancied` is the kind its liking made it want at this moment, or null.
- `orient` names what took the head at this moment: a room event's name, `word`, `knock` or
  `new`, else null.
- `born` tells what the Mochi was born with, as the bridge tells it: the six traits by their
  names and `taste` as a number by the name of each kind of toy, none of them rounded. It is
  in the view of the first moment after a mind is made or loaded and of every 50th after it
  (`abi::BORN_EVERY`). The module has no other call for the traits. `likes` is told with it:
  the taste for each kind of toy as it stands, by the kind's name, at 4 decimals.
- `recalled` and `leader` are left out: the reference mind gives no such reading, and the
  bridge's `leader` tells of a mother, which this mind has none of.

## The C ABI

A mind is a handle from `mind_new`, `mind_born` or `mind_load`, given back with `mind_drop`.
Bytes go in and out through buffers of the module: `mind_buffer(len)` gives `len` bytes to
write into, `mind_buffer_len` tells the length of a buffer the module gave, `mind_release`
frees either. The module exports 16 calls.

| Call | What it does |
| --- | --- |
| `mind_buffer(len) -> ptr`, `mind_buffer_len(ptr) -> len`, `mind_release(ptr)` | Buffers |
| `mind_new(seed: u32) -> mind` | A mind around a newborn of the module's own, with the call, the draws and the traits of the seed; 0 where the module carries none |
| `mind_born(ptr, len, seed: u32) -> mind` | A mind around the brain of these bytes, born from the seed as `mind_new` bears one; 0 where the bytes are a save of a mind or no brain's |
| `mind_load(ptr, len) -> mind` | A mind from the bytes `mind_save` gave, with the traits it was saved with, or from the bytes of a brain alone, born from the seed 0; 0 where they cannot be read |
| `mind_drop(mind)` | Gives a mind back |
| `mind_hear(mind, code: *f32, count)` | An utterance's 208 values as the ear gives them |
| `mind_scold(mind)` | A sharp sound, as a shout is: a fright with no hand in it at the next moment, `every` moments or more after the last fright. An utterance that is a sharp sound is told with `mind_hear` and then with this |
| `mind_genes(mind, text: *u8, len) -> 1 or 0` | Sets genes from JSON, an object of gene names and values (`{"startle": 0, "taught_by": "player", "consolidation": null}`); 0 with no gene changed where the text cannot be read, names no gene, gives a value of another kind, or the brain refuses its consolidation |
| `mind_knock(mind, x: f32, z: f32)` | The player's hand knocks on the floor at `x`, `z` of the room: something sudden for the orienting reflex at the next moment |
| `mind_move(mind)` | Another room: the map is emptied and keeps what it learned, and the next moment is the first on the new room's clock |
| `mind_moment(mind, senses: *f32, count, seen: *f32, things, lit: *u8, bytes, events: *f32, events_count)` | One moment on the room's four buffers |
| `mind_answer(mind, out: *f32, cap) -> written` | The six answers, the bearing the head turns to, the curiosity pay: 8 floats, none before the first moment |
| `mind_view(mind) -> ptr` | The view of the last moment, as a buffer of JSON |
| `mind_save(mind) -> ptr` | The mind and its brain, as a buffer of bytes |

The module keeps the room's clock of the last moment for each mind, so the page gives the four
buffers and nothing beside them.

A save is a run of named sections after a short head: `seed`, `traits` (the six traits and
the taste), `call`, `chance`, `repertoire` (each trace's code, depth and whether it is a word),
`keys` (each trace's key), `heart` (the mood and the trust), `fright` (the moments since the
last fright, the moments the body is stopped for, and whether a sharp sound waits for the next
moment), `recall` (each trace's tape, hold, paid windows and names), `quirks` (each kind's
tape, hold and paid windows, then the moments since a quirk began to show and since its own
delight bound one), `likes` (the tastes as they stand), `fancy` (the moments since the last
fancy) and `brain`. A reader
takes the sections it knows and passes over the others, and a section a save lacks is made as
for a mind born from the save's seed: a later mind adds a section and reads an earlier save.
The head names the save's version: 3 for a save with the sections `quirks`, `likes` and
`fancy`, 2 for one with `traits` and `fright` and none of those, 1 for one with neither, and
each is read. A save with no `quirks` holds no quirk, one with no `likes` has the tastes its
traits give, and one with no `fancy` is `every` moments from its last fancy.

A loaded mind has the traits its save holds and draws none. A save with no `traits` is read as
the standard Mochi, every factor at 1, and one with no `fright` as a mind made around its
brain: its body free, no sharp sound waiting. Genes are no part of a save: a loaded mind has
the genes a mind is born with, and a caller sets others with `mind_genes`. What lasts a few
moments apart from a fright is no part of a save either: the utterance on the ear, a word's
open window, a quirk that shows, what the hand showed, the toy the eyes last rested on, whether
a wanted kind drew them, the kind fancied at the last moment, what holds the head and the
habits of sudden things, the count of moments asleep. The reference keeps no save
of the mind's own state, so the layout of the sections is the crate's.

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
panics. A module for the page is built with those paths mapped away, the home folder and the
repository's own root (the last mapping that matches a path is the one taken):

```sh
RUSTFLAGS="--remap-path-prefix=$HOME=~ --remap-path-prefix=$(cd .. && pwd)=mochi_reboot" \
  cargo build --release --target wasm32-unknown-unknown
```

| Test | What it holds |
| --- | --- |
| `tests/coding.rs` | Each coding function against the reference's values on recorded arguments; the repertoire on three scripts of hearings, questions and draws; the born traits: the order of the table, the generator's states and numbers, the traits of ten seeds, and traits given by name |
| `tests/quirk.rs` | The twelve lines of `nursery/quirk_check.py`, the acceptance check of the memory of quirks, each with what the reference printed and what the memory holds after every stretch of moments, treat, delight, fright, showing and reading of a tape |
| `tests/recall.rs` | The nineteen lines of `nursery/recall_check.py`, the acceptance check of the memory of words, each with what the reference printed and what the memory holds after every hearing, treat, fright and silence; windows by stretch and the trick a treat binds; three scripts of hearings, moments, treats and frights |
| `tests/replay.rs` | Eight recorded lives of the reference mind, replayed moment by moment: every row of the senses within 1e-9, everything discrete exactly, and the pay, the mood, the trust and the tastes as the same numbers to the last digit |
| `tests/room.rs` | The adapter on the physical room: the layout, the mirror, the map cells, a thing ahead, to the left and to the right in the ring and the gaze, the head, a turn and a step, the two readings, the clock, the events and those the orienting reflex reads, the view with and without `born`, the brain's arousal threshold while the body lies (`sleep_calm`), up and before a save |
| `tests/abi.rs` | Every call of the C ABI on the placeholder with the room's buffers: a sharp sound and the start, the genes, a change of room, what a Mochi is born with and when the view tells it, what a save keeps (the quirks, the likes and the fancy among it) and how a save of each version loads, the rest and the consolidation, and the trust under traits that give a share of more than the whole |

The five files hold 39 tests.

**The record.** `check/record.py` runs the reference in the flat room and writes
`tests/fixtures/`:

```sh
python mind/check/record.py                      # every part, a few minutes
python mind/check/record.py --only led           # one part
python mind/check/record.py --check              # tells whether the record is of this reference
python mind/check/record.py --root <tree>        # the reference of another tree
```

The parts are `coding`, `recall`, `quirk`, `led`, `alone`, `bare`, `made`, `made_plain`,
`born`, `toys` and `sudden`. The
recorder needs a Python that holds the library the nursery composes its brains on
(`cadence-net` 1.0.0rc1 and NumPy). The checks read the record from `tests/fixtures/`, or from
the folder the environment variable `MOCHI_MIND_RECORD` names.

| Part | What was recorded |
| --- | --- |
| `coding.json.z` | Arguments and values of the coding functions, the ear's code, a made-up sound, the key of a code, Python's sum, the repertoire's three scripts, and the born traits: the order of their table, the generator on six pairs of a seed and a stream, the traits of ten seeds |
| `recall.json.z` | The nineteen lines of `nursery/recall_check.py` with the takes they hear and the memory after each step; windows of answers with their stretches and tricks; a script by chance of 360 steps and two scripts by rule (a trace that goes under an open window; the bounds of the rules), with frights among their steps |
| `quirk.json.z` | The twelve lines of `nursery/quirk_check.py` with the take they hear, what each line gave and the memories after every step |
| `led.life` | 300 moments: a small brain on the tuned coding, the mother leading, a keeper whose hand visits, names and asks, three rooms, a sleep with no rest, and six sharp sounds: the start comes over the mother's answers. A word is shouted, which binds a stop to it, and said calmly later, when the sense shows a body at rest |
| `alone.life` | 120 moments: a small brain on the plain coding acting alone, with a word's heat, the rouse, another ear gain and other chances, a start of three moments, sharp sounds, a `rest_every` of 7 that the consolidation of 0 leaves with no rest, and moments after which the room ran two and three of its own |
| `bare.life` | 40 moments: the tuned coding with the genes `ring`, `heart` and `recall` off: a fright stops the body all the same, and binds no stop |
| `made.life` | 110 moments: a made-up brain on the tuned coding, in a room of the other hand and then in one of this hand, with a hand that moves by rule, the gene `taught_by` at `Player` and the gene `search` off. After the hand's script: sharp sounds on each side of the bound of a fright, a shouted word, frights in the windows of words that hold a trick and a stop, a toy held until a fright opens the mouth, and a sleep. The one life with the gene `consolidation` at none: the brain's own 1.5 stays, and one moment in three of the sleep is a rest |
| `made_plain.life` | 24 moments: the made-up brain on the plain coding, with no arousal and no surprise, an act that awaits its outcome at the start, the gene `repertoire` off and the gene `startle` at 0, composed without the senses `heart` and `recall` |
| `born.life` | 70 moments: the made-up brain on the tuned coding and a mind with the traits of the life's seed. The hand's script, then a hand that nears the body at a speed between the bound of a fright for the standard Mochi and the bound for this one, then a faster one. Each trait moves a number of the life |
| `toys.life` | 300 moments: the made-up brain on the plain coding with a map of what the eye reports, three toys laid behind the body, a ball at the mouth, a keeper who treats. A treat with no word binds a quirk, two delights make one, a fright binds a stop, a quirk shows and one fades; a wanted kind draws the eyes from the focus; a treat, a delight and a fright move a taste, and every taste is pulled back; a fancy fires on a tie of two kinds, and none where the body is calm, holds a toy, hears a word or has the best kind within reach |
| `sudden.life` | 120 moments: the made-up brain on the plain coding with the gene `orient`: a bell rung where the eyes saw it and at the body, four knocks on the floor one a moment, words with the keeper's hand about, and a focus that turns to what is new |

A life holds, for every moment, what the mind takes from outside (the room's sensed fields at
the precision of 32-bit floats, the heard codes, the sharp sounds, each answer of a call on the
brain, the numbers the reference's chance drew, what a keeper laid into the memory of words)
and what the reference mind made of it. A life's record names the traits its mind was made
with and the recall consolidation its brain held before and after the mind was made. The
replay gives the Rust mind the same traits, the same room, a brain that answers from the
record, and the recorded draws, and compares the map's things in the body's frame, the eyes'
thing, the head's bearing, the pay by part and in total, the pay the brain learns from, the
rest, each sense's row, the answers the body is given beside those the brain gave, what the
brain was given, what was said and its code, the mood, the trust, the wait after a fright and
the moments the body is stopped for, what the hand showed, the memory of words (its window,
what it wants, the moments it keeps, every tape, hold and name, and what it did at the
moment), the memory of quirks (the quirk that shows, its window, its counts, every tape, hold
and paid window, and what it did), the toy the eyes last rested on, the tastes, the fancy,
what took the head and what holds it, the view, and the state of the ear, the voice and the
repertoire. The rows of the
senses the mind makes are recorded in full at one moment in eight (one in sixteen in the led
life) and at every rest; a weighted sum of each row is recorded at every moment.

Each life is written for cases its plan names (`meets`), and the recorder writes no life that
leaves one of them unmet. The record holds a tally of every case, and the replay asserts the
cases of each life from it.

**The led life.** The reference's mother leads it and the brain learns her answers. The replay
gives her answers as the brain's and runs the mind's own path: with the genes a mind is born
with, a word neither heats the choice nor rouses the brain, and everything the mind makes is
the same on both paths. The start at a fright comes over her answers in the reference as it
comes over the brain's here. What the reference does with the brain in that mode is no part
of the crate.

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
player's button is pressed. The moment 71 of `made.life` holds a treat, a fright and a hard
hit: three of the player's parts pay at once, and their sum as Python adds them is another
number than the parts added one after another. After the hand's script a plan names sharp
sounds, words said and shouted, answers the made-up brain is told to give (a take, a hold, a
lying down) and a toy laid at the body's mouth, so that a fright meets a word's window, a
full mouth and a sleeping body. The reference mind lives on all of it in the flat room as it
does on a brain of the library, and the replay is the same.

**The life with traits.** `born.life` gives the reference mind the traits the contract draws
for the life's seed, and the replay holds the crate's own draw for that seed against them.
The hand nears the body at 2.2 metres a second, which frightens the standard Mochi and not
this one, and then at 2.5, which frightens both; the start lasts 5 moments where the gene says
6; the trust begins at another number and rises and falls by other shares; the mood follows
another ease; a toy in view pays another curiosity than with every taste at 1; and a heard
sound is taken up or left at a chance the trait `keen` moved.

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
