# mochi-voice: Mochi's ear and voice

One small Rust crate with no dependencies. It builds natively and to `wasm32-unknown-unknown`,
and everything a page needs is a plain C function (no bindings generator).

Mochi's brain hears an utterance as one **ear code**: 208 numbers, 16 frames of 13 mel bands.
When Mochi speaks, the brain hands back an ear code it has stored. This crate makes the codes
and turns them back into sound:

- **The ear** takes microphone samples and gives utterances, each as one ear code.
- **The key** comes with each utterance beside its code: the utterance's own frames at the
  ear's frame rate, for the memories that tell one word from another ([KEYS.md](KEYS.md)). The
  brain gets the code alone.
- **The voice** takes an ear code and gives sound in the voice of one Mochi.
- **Words** are made-up words and a synthesizer that says them, for a player without a
  microphone.

The ear code is the one of the Cadence library, release 1.0.0rc1:
`cadence.speech.frontend.log_mel` with 13 bands, then `cadence.senses.Ear(frames=16,
bands=13).code`. `check/parity.py` runs the library and this crate side by side.

All sound in this crate and in its checks is synthesized by the crate. It holds no recording.

## Build and check

Run these in `voice/`.

```sh
cargo build --release                                  # the native library and the rlib
cargo build --release --target wasm32-unknown-unknown  # target/wasm32-unknown-unknown/release/mochi_voice.wasm
cargo test --release                                   # 16 tests: 12 of the parts against each other, 4 of the key
python check/parity.py                                 # the ear against the Cadence library
python check/key.py                                    # the key and its likeness against their Python reference
node check/wasm_smoke.mjs                              # the wasm build, end to end
cargo run --release --example roundtrip                # a code said and heard again: the cosines
cargo run --release --example words                    # how the ear tells made-up words apart
cargo run --release --example room                     # a word in a noisy room against the clean word
cargo run --release --example table -- <out_dir>       # a table of word codes, and how alike words are
cargo run --release --example samples -- <out_dir>     # WAV files to listen to
cargo run --release --example clips -- <clips_dir> <out_dir>   # recorded clips through the ear
python check/voices.py <out_dir> <words.json>          # the likeness measures on what `clips` wrote
cargo run --release --example keys -- <out_dir> <like_dir> <rules_file> --write   # keys at the ear's frame rate on what `clips` wrote
python check/keys.py <out_dir> <words.json> <like_dir> # the numbers of a key rule from what `keys` wrote
```

`check/parity.py` needs Python with `numpy` and the Cadence library 1.0.0rc1. It imports the
installed library, or a source tree given with `--cadence-src DIR` or the `CADENCE_SRC`
variable. It loads `target/release/libmochi_voice.{dylib,so}`, or the file given with
`--lib PATH` or the `MOCHI_VOICE_LIB` variable. With `--corrupt` it adds 1e-5 to one frame value
and 1e-8 to one code value before comparing, and that run must fail.

`check/key.py` needs `numpy` and the native library, found as `parity.py` finds it. With
`--corrupt` it moves one reference key value by 1e-4 and one reference likeness by 1e-5, and
that run must fail.

`parity.py`, `key.py`, `wasm_smoke.mjs` and the examples `roundtrip`, `words` and `room` exit
with status 1 when they fail. `roundtrip` takes under two minutes; `-- quick` runs a fifth of
it. `table` takes 86 s of processor time on a loaded laptop and exits with status 1 when the
ear does not give a take back as one utterance in ten draws.

`clips`, `keys`, `check/voices.py` and `check/keys.py` measure likeness on recorded voices:
the measures on the 16-frame code ([LIKENESS.md](LIKENESS.md)) and the key at the ear's own
frame rate ([KEYS.md](KEYS.md)). `clips` reads a folder of 16-bit mono WAV files at 16 kHz, one
folder a word, files named `<speaker>_<rest>.wav`, and writes the codes, the frames and the
keys of the utterances the ear cuts. `keys` reads those and a file of rules, a rule a line,
and writes the likeness of every pair of one speaker's utterances under each rule. The two
scripts need `numpy`. The repository holds no recordings.

The wasm file is 165,872 bytes (64,795 gzipped). It imports nothing and exports `memory` and
the functions listed under [C functions](#c-functions).

## Files

| file | what it holds |
|---|---|
| `src/mel.rs` | the log-mel front end, whole clip and stream |
| `src/ear.rs` | the code of an utterance, the cutter, `Ear`, `hear` |
| `src/key.rs` | the key of an utterance at the ear's own frame rate, and the likeness of two keys |
| `src/resample.rs` | sample rate conversion, whole clip and stream |
| `src/voice.rs` | `Voice`, `say`, `hear_own`: the channel vocoder |
| `src/words.rs` | syllables, `word_of`, `spell`, `syllables_of` |
| `src/speak.rs` | `speak_word`: the formant synthesizer of the player's voice |
| `src/abi.rs` | the C functions |
| `src/fft.rs`, `src/filter.rs`, `src/rng.rs` | a radix-2 transform, a band-pass filter, the random source |
| `tests/loop.rs` | the tests |
| `examples/` | `roundtrip`, `words`, `room`, `table`, `samples`, `clips`, `keys` |
| `check/` | `parity.py`, `key.py`, `wasm_smoke.mjs`, `voices.py`, `keys.py` |
| `KEYS.md` | the proposal for the word memories: the key, its likeness and kept takes, with the measurements on recorded voices and on the table |
| `LIKENESS.md` | the measurement record of the likeness measures on the 16-frame code: recorded voices and the table |

## The ear

### Front end

`mel::log_mel` is the library's `log_mel` for 13 bands. Sound at any sample rate is first
brought to 16 kHz (`resample`: a Kaiser-windowed sinc, 24 zero crossings a side, cutoff at
0.475 of the lower rate).

| value | |
|---|---|
| sample rate | 16,000 a second |
| frame | 400 samples (25 ms), symmetric Hann window |
| hop | 160 samples (10 ms) |
| spectrum | 512 points |
| bands | 13 triangular filters, evenly spaced on the mel scale from 0 Hz to 8 kHz |
| band centres | 138, 303, 501, 738, 1021, 1361, 1768, 2255, 2838, 3537, 4374, 5377, 6577 Hz |
| value | `ln(power in the band + 1e-6)` |

`mel::Stream` gives the same frames from samples as they arrive.

### The code

`ear::code(frames)` is the library's `Ear.code`: the frames are resampled to 16 frames by
straight lines, each frame is floored 8 nats under its loudest band, the mean of all 208 values
is taken out and the whole is scaled to unit length. Frames of one level give zeros.

### Parity with the library

`check/parity.py` on eight synthesized sounds (a sweep, white noise, a vowel, clicks in near
silence, digital silence, one frame exactly, an odd length, a clipped loud sound) and on random
frames of 11 lengths from 1 to 451:

| | largest difference | allowed |
|---|---|---|
| log-mel frames, Rust stream against the library | 2.0e-12 | 1e-6 |
| code, Rust against the library on the same frames | 4.7e-16 | 1e-9 |

### Cutting utterances

`Ear` follows the rule of the parrot demo that came before this crate. A frame's level is the
log of its summed band powers. The room's level is the 10th percentile of the last 3 seconds of
frame levels.

| constant | value | meaning |
|---|---|---|
| `ONSET` | 2.5 nats | an utterance begins at a frame this far above the room |
| `STAY` | 1.5 nats | it goes on while frames stand this far above the room |
| `END_QUIET` | 30 frames | it ends after 0.3 s of frames that do not |
| `SHORTEST` | 8 frames | it is dropped when fewer of its frames were loud |
| `LONGEST` | 300 frames | it ends at 3 s |
| `STANDS` | 2.0 nats | it is dropped when its loudest 80 ms stand less than this above the room that followed it |
| `PRE` | 8 frames | the most frames of its soft start |
| `ROOM` | 300 frames | the frames the room's level is read from |

An utterance's frames run from its soft start to its last loud frame. The soft start is the
unbroken run of frames `STAY` above the room that leads to the onset. No frame of the room is
kept at either end. The parrot kept 8 frames before the onset and 6 after the last loud frame
whatever their level. `examples/room.rs` measures the difference on five words in white noise
46 dB under the word's peak: with those 14 room frames the cosine between the word heard in the
room and the word heard clean is 0.42 to 0.68, and cut by the rule here it is 0.86 to 0.94. The
code's mean and length are taken over all frames, so a few frames at the room's level move every
value.

In rooms 66, 46 and 32 dB under the word's peak the same five words give 0.80 to 0.90, 0.86 to
0.94 and 0.95 to 0.99, each word is heard as one utterance, and its code is nearer to its own
clean code than to that of any of the other four (15 of 15).

The code is made from the frames of the cut alone. The key takes them and up to 4 frames of the
stream on each side of the cut, which the open ends of its likeness can leave out
([KEYS.md](KEYS.md#what-the-ear-hands-over)).

### Digital silence, and a microphone's first seconds

A sample at or below 1e-4 (80 dB under full scale) is digital silence. A frame whose first or
last 2.5 ms hold nothing else counts as a frame of digital silence.

Digital silence is a room of its own. A new ear begins in it, and frames of digital silence
that arrive later count at that level. A clip shorter than 2.7 s pushed into the ear between
digital silence is therefore heard whole, from its first frame to its last, and `flush` ends it.

A microphone's room takes the place of the silence after 2.7 s of sound. Until then the room's
own sound stands above the silence and is heard as one long utterance. At the frame where the
room's level leaves digital silence that utterance is dropped. **What is said in the first
3 seconds after a microphone opens is lost.**

### Rust

```rust
use mochi_voice::{Ear, Utterance, hear};

let mut ear = Ear::new(48000.0);              // the device's sample rate
let heard: Vec<Utterance> = ear.push(&pcm);   // f32 mono, any number of samples
ear.mute(0.9);                                // gate the ear for 0.9 s of its own input
let last: Vec<Utterance> = ear.flush();       // hear 0.4 s of digital silence: ends a clip
let one: Option<Utterance> = hear(&clip, 24000.0);  // one whole clip as one utterance
```

`Utterance` holds `code: [f32; 208]`, `duration` in seconds, `level` (the mean level of its
frames, in nats), `frames` (its 10 ms frames) and `key: Vec<f32>`, the utterance's key: 26
values a frame of the key, 50 frames at the most.

```rust
use mochi_voice::key;

let alike: f64 = key::likeness(&heard[0].key, &kept);   // 1 for a key and itself
let of_frames: Vec<f32> = key::key(&frames);            // the key of log-mel frames
```

The code is for the brain. The key is for the memories that tell one word from another, and
[KEYS.md](KEYS.md) gives the rule and its measurements.

`mute(seconds)` gates the ear for that much of its own input: frames in that time begin and
extend no utterance and leave the room's level as it was, and an utterance being heard is
dropped. A page calls it when it plays a sound of its own.

`hear` takes a clip as it is, in a room of digital silence: all frames from the first to the
last that stands `STAY` above digital silence. It is for sound the page made itself (a word
chip, Mochi's own voice). A microphone's stream goes to `Ear::push`, which knows the room. A
clip that a gate outside the crate cut from a microphone carries frames of the room at its
ends, and `hear` keeps them.

The streaming ear takes about 1 % of real time: 10 s of sound at 48 kHz in blocks of 128 samples
pass through the wasm build in about 0.1 s (Node, on a loaded laptop).

## The voice

`say(code, voice)` renders one ear code as 0.52 to 0.74 s of sound at 24 kHz. The same code and
voice give the same samples.

### The sweet voice

`say` speaks in the sweet voice (`Tuning::default()`). The vocoder it replaced
(`Tuning::vocoder()`, voices from `VOCODER_LIMITS`) filled every band its harmonics left empty
with noise, and a high voice leaves most of the bands under its pitch empty: 45 % of its energy
was hiss under the tone, which sounds like a whisper. Its melody fell at the end of a word and
its vibrato reached 0.6 semitones at 5 Hz. The sweet voice changes four things:

- under 2 kHz a band keeps a tenth of that noise (`hush`), and the harmonics that reach the
  band carry the rest;
- the harmonics start at spread phases (Schroeder's), which gives a round tone where a pulse
  train buzzes;
- the melody rises, falls a little and rises again over the last 30 % of the word, and a loud
  stretch lifts it more (`stress` 0.45, `fall` 0.1, `lilt` 0.45);
- the voices are quicker, with a wider melody, little breath, a light vibrato and a mouth no
  larger than a person's (`LIMITS`).

`examples/sweet.rs` compares the two. Fifteen words in the player's voice are said back by the
voices of seeds 1 to 12 and heard by the ear; a word counts as heard when its code comes back
nearest to its own word's code:

| | heard as its word | cosine to the word | pulse train's share of the energy | a word |
|---|---|---|---|---|
| sweet voice | 93.3 % | 0.949 | 85 % | 0.65 s |
| vocoder | 93.3 % | 0.979 | 55 % | 0.72 s |

The noise in the low bands carries the code's levels where a high voice has no harmonic. With
none of it (`hush` 0) the sweet voice is 99 % tone and its words are heard as theirs in 56 % of
the cases at pitches of 300 to 500 Hz, 86 % at 240 to 380 Hz; a tenth of it restores 93.3 % at
every pitch range tried up to 270 to 440 Hz. The spread phases and the melody change neither
number. The example also writes listening samples of both voices, with a page that plays them
side by side.

### A voice's parameters

`Voice::from_seed(seed)` draws seven numbers from `Rng::new(seed)` in the order of the table.
Each draw is `u = unit()`, a number from 0 to 1.

| # | field | range | draw | what it is |
|---|---|---|---|---|
| 0 | `pitch` | 270 to 440 Hz | `270 * (440 / 270)^u` | base pitch |
| 1 | `range` | 3 to 7 semitones | `3 + 4 u` | how far the pitch moves over a word |
| 2 | `breath` | 0.02 to 0.12 | `0.02 + 0.1 u` | the share of noise in a band that holds harmonics |
| 3 | `vibrato_rate` | 5.5 to 8 Hz | `5.5 + 2.5 u` | |
| 4 | `vibrato_depth` | 0.05 to 0.25 semitones | `0.05 + 0.2 u` | |
| 5 | `formant` | 1 to 1.25 | `1 + 0.25 u` | the factor on the band edges: above 1 a smaller mouth |
| 6 | `speed` | 0.95 to 1.35 | `0.95 + 0.4 u` | a word lasts `0.70 s / speed` |

These are `LIMITS`. The vocoder's voices (`VOCODER_LIMITS`) range over pitch 280 to 520 Hz,
range 1.5 to 6 semitones, breath 0.05 to 0.35, vibrato 5 to 9 Hz and 0.1 to 0.6 semitones,
formant 0.9 to 1.25 and speed 0.8 to 1.3, drawn the same way (`Voice::from_seed_within`).

`Voice::params()` gives the seven as `[f32; 7]` and `Voice::from_params` reads them back, each
held inside its range of `LIMITS`. An eighth field, `thin` (0 to 1), is drawn by no seed and is 0 unless a
caller sets it. See [Thinness](#thinness).

The random source is mulberry32 (`src/rng.rs`). A page can repeat the draws:

```js
function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {                       // unit()
    a = (a + 0x6D2B79F5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
```

### From a code to sound

1. **Levels.** The code's largest value becomes level 0 and its smallest 6.5 nats (28 dB) below.
   The 16 frames are stretched over the word's 10 ms frames (52 to 74 of them) by straight
   lines.
2. **Pitch.** `pitch * 2^(semitones / 12)` with `semitones = range * (arc + 0.45 * stress) +
   vibrato`. The arc, `(0.5 sin(PI u^0.7) - 0.1 u + 0.45 e) / 0.75` over the word's span `u`
   from 0 to 1, rises, falls and rises again: `e` grows smoothly from 0 to 1 over the last 30 %
   of the word. The stress follows the word's loudness, and the vibrato sets in over the first
   120 ms.
3. **Sources.** The harmonics of the pitch, the k-th at `1 / k` and starting at the phase
   `-PI k (k - 1) / K` of the K harmonics up to 0.42 of the sample rate, and white noise. The
   noise's draw is read from the code and the voice.
4. **Filter bank.** 13 bands on the ear's band centres times `formant`, each two band-pass
   filters in a row, every other band turned over so that neighbours add where they cross.
5. **Shares.** A band between two harmonics of a high voice, or below its pitch, holds little
   of the harmonics. With `filled = fill / (fill + 0.05)` each band takes the harmonics at the
   share `1 - breath_b * filled - empty * (1 - filled)` and noise for the rest. `fill` is read
   from where the harmonics lie in the band (1 for one harmonic at its centre),
   `breath_b = min(0.95, breath * (0.5 + centre / 4000 Hz))`, and `empty` is 0.1 for a band
   centred under 2 kHz and 1 above.
6. **A loop over the levels.** The sound is rendered, measured by the ear's front end on the
   voice's own band edges, and each band's gain is corrected frame by frame, three times.
7. **Envelope.** A fade in over 10 ms and out over 25 ms, the peak at 0.7.

`voice::render(code, voice, &Tuning)` is `say` with the values of steps 1 to 6 and the voices'
limits open (`Tuning::default()` holds those above, `Tuning::vocoder()` the vocoder's: a pulse
train, a melody `(0.5 sin(PI u^0.7) - 0.35 u) / 0.75` with stress 0.2, `empty` 1 in every band)
and gives the pulse train's share of the energy beside the samples.

### The round trip

Mochi hears itself: the brain binds what it says to what it hears. `examples/roundtrip.rs` says
a code with `say`, hears the sound with the ear and takes the cosine between the code that went
in and the code that came back. Codes: 50 random smooth codes and the codes of 30 made-up words
in the player's voice. Voices: seeds 1 to 10.

| codes | mean | worst | at 0.8 or above |
|---|---|---|---|
| random smooth codes | 0.759 | 0.524 | 155 of 500 |
| word codes | 0.947 | 0.886 | 300 of 300 |
| all | 0.830 | 0.524 | 455 of 800 |

The vocoder (`Tuning::vocoder()` with `VOCODER_LIMITS`) gave 0.917, 0.979 and 0.940, with 795
of 800 at 0.8 or above. The sweet voice gives up the random codes: the hush below 2 kHz takes
the noise out of bands that hold no harmonic, and a random code puts level there. Words keep
their energy where the harmonics are, and every word code stays above 0.8.

The clip pushed through a new streaming ear and cut by it (`Ear::push`, `flush`) gives the same
numbers to the third decimal, and each of the 800 clips comes back as exactly one utterance. A
word said by a Mochi voice is heard nearest to its own code among the 30 words in 300 of 300
cases. The Cadence library's bound records take two sounds at a cosine of 0.8 or more for one
sound, which is why that count is in the table.

The formant shift decides how far the round trip holds. With `formant` 1 the ear hears the
levels it gave. With a larger value it hears them moved up the frequency axis, as a smaller
mouth would move them. One voice with the other parameters in the middle of their ranges
(mean cosine; the sweet voice's formant starts at 1):

| `formant` | 1.00 | 1.10 | 1.15 | 1.20 | 1.25 |
|---|---|---|---|---|---|
| random smooth codes | 0.855 | 0.764 | 0.708 | 0.646 | 0.590 |
| word codes | 0.977 | 0.953 | 0.941 | 0.930 | 0.918 |

In the vocoder the other values of the tuning moved the mean by about 0.01: the dynamic range
from 5 to 8 nats, the filters' width from 0.7 to 1.4, 2 to 7 rounds of the loop, `noise_fill`
from 0.01 to 0.15.

### The voice's own ear

`hear_own(pcm, sample_rate, voice)` hears a voice's sound through the ear's front end on that
voice's band edges. It undoes the formant shift, so a Mochi that hears its own word this way
gets the code it said whatever its mouth:

| codes | mean | worst | at 0.8 or above |
|---|---|---|---|
| random smooth codes | 0.826 | 0.638 | 338 of 500 |
| word codes | 0.968 | 0.931 | 300 of 300 |

The vocoder gave 0.953 and 0.989 here.

`hear` is the ear every other sound is heard with, and the numbers of the round trip above are
its numbers.

### Thinness

A band below the voice's pitch holds no harmonic. The vocoder filled it with noise at the
code's level, and over the round trip's codes its pulse train carried 0.61 of the energy for
random codes and 0.52 for word codes. The sweet voice hushes that noise, and the pulse train
carries 0.86 and 0.84.

`Voice::thin` from 0 to 1 lowers the bands below the pitch: at 1 a band more than half an octave
below the pitch is lowered by 2 nats an octave, 2 nats (9 dB) at most. The pulse train's share
rises to 0.88 and 0.89:

| codes, `thin` 1 | mean | worst | at 0.8 or above |
|---|---|---|---|
| random smooth codes | 0.780 | 0.571 | 196 of 500 |
| word codes | 0.917 | 0.823 | 300 of 300 |
| all | 0.831 | 0.571 | 496 of 800 |

Through the voice's own ear the thin voice gives 0.908 for random codes and 0.980 for words. A
word said thin is heard nearest to its own code among the 30 words in 290 of 300 cases.

`say` takes the thinness from the voice, and `from_seed` gives 0. The `samples` example writes
every Mochi file at 0 and at 1 (`-thin`) so that a listener can choose.

## Words

A word is one to four syllables. A syllable is one of 17 consonants (`""`, b, d, g, p, t, k, m,
n, s, sh, f, l, w, y, `!`, rr) with one of 5 vowels (a, e, i, o, u): 85 syllables, numbered
`consonant * 5 + vowel`. `!` is a click and `rr` a trill.

- `word_of(seed)` draws from `Rng::new(seed)`: the syllable count
  `[1, 2, 2, 3, 3, 4][floor(unit() * 6)]`, then each syllable `floor(unit() * 85)`. The words of
  a seed are this crate's own: an earlier Python generator with the same table drew from another
  random source.
- `spell(&word)` writes a word in letters: `[7, 49]` is "bisu".
- `syllables_of(text)` reads letters back. Letters outside the table are folded onto it: "ch"
  reads as "sh", c, q and x as k, v as f, z as s, j as y, a single r as rr. Upper case reads as
  lower case. A consonant with no vowel after it and any other character are left out: "Mochi"
  reads as "moshi" and "ball" as "ba".
- `speak_word(text, &speaker)` and `speak_syllables(&word, &speaker)` say a word at 24 kHz with
  a formant synthesizer: one voice source through five resonances (the vowel's three formants
  and two fixed ones at 3500 and 4500 Hz), stops as a closure and a burst of noise, fricatives
  as shaped noise, nasals and glides as moving formants, the trill as a voice beaten 26 times a
  second.

`Speaker::player()` is the player's voice: a pitch of 190 Hz, adult formants, 4.6 syllables a
second. A Mochi voice lies half an octave to an octave and a half above it and speaks through a
filter bank.
`Speaker::varied(seed)` is that voice on another day: seed 0 is the player's voice itself, any
other seed draws the pitch times 0.94 to 1.06, the speed times 0.92 to 1.08 and the word's
melody, and its own consonant noise.

### How the ear tells words apart

`examples/words.rs`: thirty words, each said twice with two variation seeds, heard by the ear.

| cosine between | n | min | 5 % | median | mean | 95 % | max |
|---|---|---|---|---|---|---|---|
| one word, said twice | 30 | 0.980 | 0.982 | 0.991 | 0.990 | 0.996 | 0.998 |
| two different words | 870 | 0.353 | 0.571 | 0.743 | 0.737 | 0.877 | 0.977 |

A word's second saying is the nearest of the thirty to its first in 30 of 30 cases. Two
different words reach 0.8 or more in 215 of 870 pairs and 0.9 or more in 21. The closest pairs
differ in one consonant or share a vowel: ge / ke 0.977, wu / du 0.970, !u / du 0.962. The code
stretches every word to 16 frames and all words share the shape of speech, so the cosine
between two words starts high. A reader that asks which stored word is nearest tells the thirty
apart; a fixed threshold of 0.8 takes a quarter of the pairs for one word. The two sections
that follow measure this on 160 words and give a rule.

### A table of word codes

`examples/table.rs` writes the ear's codes and keys of 160 words, 8 takes a word, for a reader
outside the crate, and prints the numbers of this section, of [LIKENESS.md](LIKENESS.md) and of
[KEYS.md](KEYS.md). The table is made for the nursery, which needs the codes and the keys of
words as a page's ear gives them.

```sh
cargo run --release --example table -- ../nursery/words
```

| file | what it holds |
|---|---|
| `words.bin` | 160 x 8 x 208 little-endian `f32`, 1,064,960 bytes: word after word, take after take, a code as 16 frames of 13 bands |
| `words.json` | the table's shape and what a reader needs beside the codes |
| `keys.bin` | the keys of the 1280 takes in the same order, one after another, little-endian `f32`, 26 values a frame of a key: 3,542,448 bytes |
| `keys.json` | `frames` (the frames of each take's key, word by word), `width` (26), `rule` (the constants of `src/key.rs`) and `spread` (the rows in an order whose first n rows are n words that lie far apart under the key) |
| `alike.bin` | the likeness of every two takes under the key: 1280 rows of 1280 little-endian `f32`, take `8 w + t` of word `w`, 6,553,600 bytes |

| key of `words.json` | |
|---|---|
| `words`, `takes`, `width`, `frames`, `bands` | 160, 8, 208, 16, 13 |
| `spelling` | the words in letters, row by row |
| `seeds` | each word's seed for `word_of` |
| `takes_vary` | one line on how the takes vary |
| `room` | for each of the 8 takes, whether it is said in a room |
| `seconds` | the length of every take as the ear cut it: 160 rows of 8 |
| `mean_code` | the mean of the 1280 codes: 208 values |
| `spread` | the rows in an order whose first n rows are n words that lie far from each other |
| `scale` | the mean, the standard deviation, the least and the largest entry of the codes, and the mean norm of a code |
| `redrawn` | the number of takes drawn again |
| `file` | one line on the layout of `words.bin` |

Every run writes the same bytes to `words.bin`, `words.json`, `keys.json` and `alike.bin`, on
the two machines the table was run on (an ARM laptop and an x86-64 server). In `keys.bin` one
of the 885,612 values differs between the two machines, by 2e-12. The keys' part of the table
is described in [KEYS.md](KEYS.md#the-word-table).

**Words.** The first 160 different words of `word_of(seed)` for seeds 0, 1, 2 and on. Seeds 0
to 163 give them: four of these seeds repeat the word of a lower seed and are left out.

**Takes.** A take is the word said by the player's voice with its own draw of pitch (0.94 to
1.06 of 190 Hz), speed (0.92 to 1.08 of 4.6 syllables a second) and melody (`Speaker::varied`),
at a loudness of its own from 3 dB under to 3 dB over a peak of 0.4. Takes 0 to 3 are clean
clips. Takes 4 to 7 are said in a quiet room: white noise through a one-pole low-pass whose
corner is drawn for each take between 500 Hz and 8 kHz, at a standard deviation of 0.004. That
is 40 dB under the word's peak at the middle loudness and 37 to 43 dB under it over the draws.
The room sounds for 3.5 s before the word, so the ear has learned it, and for 0.6 s after it.
Every take is pushed through a new `Ear` in blocks of 128 samples and flushed. A take that does
not come back as exactly one utterance is drawn again, which happened for none of the 1280
takes. The takes last 0.17 to 0.89 s.

**Scale.** Over the 266,240 entries of the table:

| | |
|---|---|
| an entry | mean 0.000000, standard deviation 0.06934, least -0.1789, most 0.1603 |
| the norm of a code | 1.000000 for every take |
| the norm of `mean_code` | 0.855 |
| the norm of a code with `mean_code` taken out | mean 0.511, from 0.289 to 0.722 |

The mean and the standard deviation follow from the code itself: every code has mean 0 and
unit length, which gives a standard deviation of `1 / sqrt(208)`.

| band, lowest first | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| mean of its entries | 0.088 | 0.093 | 0.085 | 0.053 | 0.015 | -0.018 | -0.026 | -0.024 | -0.032 | -0.050 | -0.060 | -0.061 | -0.063 |
| standard deviation | 0.037 | 0.037 | 0.036 | 0.052 | 0.056 | 0.050 | 0.041 | 0.039 | 0.034 | 0.031 | 0.026 | 0.025 | 0.025 |

No band is constant, and no single place of the 208 is: the least standard deviation of one
place over the 1280 takes is 0.0117. The mean code of the clean takes and the mean code of the
takes in a room each lie 0.100 from `mean_code` and 0.200 from each other.

### When two utterances are one word

The nursery's repertoire gathers the utterances of one word: an utterance joins the trace it
is like, or begins a trace of its own. Its rule is the cosine of two keys at 0.75, a key being
the code with each band's mean over its 16 frames and each frame's mean over its 13 bands
taken out, at unit length (`contract.keyed`), and a trace the mean of its keys. On a speaker's
repetitions that rule is too strict, and no measure on the 16-frame code does well enough
([LIKENESS.md](LIKENESS.md)). The proposal that answers it is the key at the ear's own frame
rate (`src/key.rs`): the utterance's frames every 20 ms as weighted cosine terms with their
slopes, two keys compared along a warped path with open ends, a trace that keeps its last 4
takes with the nearest counting, and the level 0.75 ([KEYS.md](KEYS.md)).

| | the nursery's rule | the key |
|---|---|---|
| the table, all pairs: takes of one word called unlike / two different words called alike | 0.0879 / 0.0030 | 0.0810 / 0.0166, and 0.2232 / 0.0017 at 0.85 |
| recorded voices, one speaker's complete utterances, the same | 0.6818 / 0.0032 | 0.3177 / 0.0030 |
| recorded voices, a take against kept takes of about 15 words: own word / another word / a new word taken | 0.298 / 0.030 / 0.056, a trace of 1 take | 0.794 / 0.007 / 0.075, 2 kept takes |
| the same 26 dB or more over the room | | 0.902 / 0.003 / 0.067 |
| with the utterances that a clip's end cuts | 0.137 / 0.013 / 0.018, a trace of 1 take | 0.666 / 0.002 / 0.031, 4 kept takes |
| the table, 14 words drawn, 4 kept takes, at 0.85 | | 0.965 / 0.004 / 0.046 |

Recorded voices are the utterances the ear cuts from the Speech Commands dataset 0.02 (Warden
2018, CC BY 4.0). The table's takes are far more alike than a person's, and its level under the
key is 0.85. A spoken command needs about 85 of 100 repetitions taken: the key reaches 90 where
the voice stands 26 dB over the room, and 79 over every room of the recordings.

## C functions

Samples, codes and keys cross as `f32`. `usize` is 32 bits in the wasm build. A buffer the crate
hands out (`voice_say`, `voice_say_thin`, `word_speak`, `ear_log_mel`, `key_of_frames`) is
released with `buf_release` and its size in bytes. In the wasm build a view on `memory.buffer`
is made anew after every call, because the memory may have grown.

**Buffers**

| function | |
|---|---|
| `buf_alloc(bytes: usize) -> *mut u8` | a buffer of `bytes` bytes, aligned to 8; null when there is no room |
| `buf_release(ptr: *mut u8, bytes: usize)` | releases a buffer of exactly `bytes` bytes that the crate allocated |

**The ear on a stream**

| function | |
|---|---|
| `ear_new(sample_rate: f32) -> *mut Handle` | a new ear for samples at `sample_rate` a second |
| `ear_push(handle, ptr: *const f32, len: u32) -> u32` | takes `len` mono samples; returns the number of finished utterances that wait to be taken |
| `ear_take(handle, out_code_ptr: *mut f32) -> u32` | copies the oldest waiting utterance's code (208 `f32`) and returns its duration in ms; returns 0 and writes nothing when none waits |
| `ear_mute(handle, seconds: f32)` | gates the ear for `seconds` of its own input from here |
| `ear_flush(handle) -> u32` | hears 0.4 s of digital silence, which ends a clip pushed whole; returns the number of utterances that wait |
| `ear_level(handle) -> f32` | the mean level (nats) of the utterance last taken |
| `ear_floor(handle) -> f32` | the room's level as the ear tracks it (nats) |
| `ear_drop(handle)` | releases the ear |

**Keys**

| function | |
|---|---|
| `ear_key_len(handle) -> u32` | values of the key of the utterance last taken with `ear_take`: 26 a frame of the key, 1,300 at the most; 0 before the first utterance is taken |
| `ear_key(handle, out_key_ptr: *mut f32)` | copies that key: `ear_key_len` `f32` |
| `key_likeness(a_ptr: *const f32, a_len: u32, b_ptr: *const f32, b_len: u32) -> f32` | the likeness of two keys, their lengths in values: 1 for a key and itself, 0 where a key is empty |
| `key_of_frames(frames_ptr: *const f64, frames: u32, out_ptr_ptr: *mut *mut f32, out_len_ptr: *mut u32)` | the key of `frames * 13` `f64` log-mel frames, as `ear_log_mel` gives them: a new buffer of `f32`, its address and its length in values to the two outputs (release with `length * 4` bytes) |
| `key_width() -> u32` | values of a frame of a key: 26 |

**The ear on a whole clip**

| function | |
|---|---|
| `ear_hear(ptr: *const f32, len: u32, sample_rate: f32, out_code_ptr: *mut f32) -> u32` | one clip heard as one utterance in a room of digital silence: its code (208 `f32`), its duration in ms returned; 0 and nothing written for a clip with no sound |
| `ear_hear_own(ptr, len, sample_rate, voice_params_ptr: *const f32, out_code_ptr) -> u32` | a sound from `voice_say` heard by that voice's own ear (7 `f32` of the voice); returns as `ear_hear` |
| `ear_width() -> u32` | values of an ear code: 208 |

**The voice**

| function | |
|---|---|
| `voice_from_seed(seed: u32, out_params_ptr: *mut f32)` | the voice of a seed: 7 `f32` in the order of the table above |
| `voice_say(code_ptr: *const f32, voice_params_ptr: *const f32, out_ptr_ptr: *mut *mut f32, out_len_ptr: *mut u32)` | one code (208 `f32`) said in a voice (7 `f32`, each held inside its range): a new buffer of samples at 24 kHz, its address and its length in samples to the two outputs; length 0 for a code that cannot be said (a value that is no number, or all values equal) |
| `voice_say_thin(code_ptr, voice_params_ptr, thin: f32, out_ptr_ptr, out_len_ptr)` | `voice_say` at a thinness from 0 to 1 |
| `voice_rate() -> u32` | samples a second of the sound from `voice_say` and `word_speak`: 24000 |

**Words**

| function | |
|---|---|
| `word_of(seed: u32, out_text_ptr: *mut u8, max: u32) -> u32` | the made-up word of a seed in ASCII letters with no end mark: at most `max` bytes written, the number returned; a word is at most 12 bytes |
| `word_speak(text_ptr: *const u8, len: u32, variation_seed: u32, out_ptr_ptr: *mut *mut f32, out_len_ptr: *mut u32)` | a word in letters (UTF-8) said in the player's voice: a new buffer of samples at 24 kHz; `variation_seed` 0 is the player's voice itself; length 0 for a text with no syllable |

**For the parity check**

| function | |
|---|---|
| `ear_log_mel(ptr: *const f32, len: u32, sample_rate: f32, out_ptr_ptr: *mut *mut f64, out_frames_ptr: *mut u32)` | the log-mel frames of a clip through the streaming front end: a new buffer of `frames * 13` `f64` (release with `frames * 13 * 8` bytes) |
| `ear_code(frames_ptr: *const f64, frames: u32, out_code_ptr: *mut f64)` | the code of `frames * 13` `f64`: 208 `f64` |

## Use from a page

The page captures and plays samples. Everything between is in the module.

```js
const { instance } = await WebAssembly.instantiate(bytes, {});
const x = instance.exports;
const f32 = (ptr, n) => new Float32Array(x.memory.buffer, ptr, n);

// the microphone: every block of samples from the audio worklet goes in as it is
const ear = x.ear_new(audioContext.sampleRate);
const code = x.buf_alloc(208 * 4);
function onBlock(block) {                         // a Float32Array of any length
  const ptr = x.buf_alloc(block.length * 4);
  f32(ptr, block.length).set(block);
  let waiting = x.ear_push(ear, ptr, block.length);
  x.buf_release(ptr, block.length * 4);
  while (waiting-- > 0) {
    const ms = x.ear_take(ear, code);
    const n = x.ear_key_len(ear);                 // the key of the utterance just taken
    const key = x.buf_alloc(n * 4);
    x.ear_key(ear, key);
    // the code to the brain's ear sense, the key to the memories that tell words apart
    onUtterance(Float32Array.from(f32(code, 208)), Float32Array.from(f32(key, n)), ms);
    x.buf_release(key, n * 4);
  }
}

// two utterances, one word or two: their keys are compared, never their codes
function likeness(a, b) {                         // two keys as Float32Arrays
  const pa = x.buf_alloc(a.length * 4), pb = x.buf_alloc(b.length * 4);
  f32(pa, a.length).set(a);
  f32(pb, b.length).set(b);
  const like = x.key_likeness(pa, a.length, pb, b.length);
  x.buf_release(pa, a.length * 4);
  x.buf_release(pb, b.length * 4);
  return like;                                    // one word at 0.75 or more
}

// Mochi says a code the brain handed back
const voice = x.buf_alloc(7 * 4);
x.voice_from_seed(mochiSeed, voice);
const out = x.buf_alloc(8);                       // an address and a length
function say(values) {
  f32(code, 208).set(values);
  x.voice_say(code, voice, out, out + 4);
  const [ptr, len] = new Uint32Array(x.memory.buffer, out, 2);
  const samples = Float32Array.from(f32(ptr, len));       // 24 kHz
  x.ear_mute(ear, len / 24000 + 0.3);             // its own sound comes back from the speakers
  x.ear_hear(ptr, len, 24000, code);              // and Mochi hears itself: the code is in `code`
  x.buf_release(ptr, len * 4);
  return samples;
}
```

- The worklet forwards raw blocks. The cutting, the room's level and the gate are in the
  module, so the page needs no loudness gate of its own. A clip that a gate in the page cut
  with some of the room before and after it gives another code when it goes to `ear_hear`: that
  function keeps every frame above digital silence.
- A word chip: `word_speak` gives the samples, `ear_hear` their code, and `ear_mute` covers the
  time the page plays them. Its key comes from `ear_log_mel` and `key_of_frames`.
- A memory of words keeps the keys of the last 4 takes of each word and compares a heard key
  with every kept key: the nearest counts, and at 0.75 or more the utterance is that word. One
  comparison took 12 to 114 microseconds in the wasm build under Node, by the keys' lengths.
  `ear_level` less `ear_floor` tells how far the utterance stands over the room: under about 6
  nats a repetition is turned away more often ([KEYS.md](KEYS.md)).
- Over four runs of the wasm build in Node on a loaded laptop, `voice_say` took 41 to 72 ms and
  `word_speak` 22 to 43 ms.
- Mochi's own sound can be heard with `ear_hear_own` in place of `ear_hear` when the brain
  should get back the code it said whatever the voice's formant shift.

## Listening samples

`cargo run --release --example sweet -- <out_dir>` writes five words and three made-up codes
said back by the voices of seeds 1 to 6, in the sweet voice and in the vocoder, with an
`index.html` that plays them side by side, and prints the comparison of
[The sweet voice](#the-sweet-voice).

`cargo run --release --example samples -- <out_dir>` writes 16-bit mono WAV files at 24 kHz:
three made-up words of two, three and four syllables in the player's voice, and each said back
by the Mochi voices of seeds 3, 6 and 9 through the whole loop (the word's sound, the ear's code
of it, the vocoder), at thinness 0 and at thinness 1. It prints each file's round-trip cosine
and the pulse train's share of its energy. The files belong outside the repository.

## Limits

- The numbers here are of codes and energies. How the voices sound to a person is for a
  listener to judge, with the files of the `samples` and `sweet` examples.
- The sweet voice returns random smooth codes at a mean cosine of 0.76 through the standard ear
  and 0.83 through `hear_own` (0.59 at formant 1.25). Word codes hold at 0.95 and 0.97. A
  Mochi that binds what it says to what it hears does so on word-like codes; babble with level
  in the hushed bands comes back changed.
- `thin` lowers the bands below the pitch at the cost of 0.03 of mean round-trip cosine on
  word codes.
- The ear code does not keep a word's length, and two different words lie at a median cosine
  of 0.74. A cosine of 0.8 calls a quarter of the pairs of different words one word. The
  nursery's rule takes each band's mean and each frame's level out of the code and compares
  the cosine at 0.75: on the table it calls 0.30 % of the pairs of different words one word and
  8.8 % of the pairs of takes of one word two words, 33 % for words of one syllable.
- On recorded voices that rule takes two takes of one word by one speaker for one word in 32 %
  of the pairs of complete utterances, and a take for the trace of its word in 30 of 100 cases.
  The key at the ear's own frame rate takes a take for its word in 79 of 100 cases against two
  kept takes, and in 90 of 100 where the voice stands 26 dB over the room. Quiet takes are
  turned away more often, and one word said by two speakers is one word in fewer than 1 of 100
  pairs: each voice gets traces of its own ([KEYS.md](KEYS.md)).
- The table of word codes holds one synthesized voice. Its takes of a word vary less than a
  person's do: the median cosine of the 16-frame keys of two takes is 0.921 on the table and
  0.635 among a speaker's complete utterances. Under the key at the ear's own frame rate the
  table needs the level 0.85 where a microphone needs 0.75.
- Made-up words hold near twins: 97 of the table's 160 words have another word whose trace
  lies at 0.7 or more to their own with the mean code taken out.
- A word heard in a room and the same word heard clean lie at 0.80 to 0.99, lowest in the
  quietest room, where the frames at the word's edges stand above the room and are kept.
- What is said in the first 3 seconds after a microphone opens is lost, and so is an utterance
  that is heard while the ear is gated.
- The front end reads up to 8 kHz. The voice leaves a band centred above 7 kHz at the gain it
  was given, without the loop's correction.
