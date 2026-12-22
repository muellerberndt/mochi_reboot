//! A table of word codes for the nursery, and how alike the codes of words are.
//!
//!     cargo run --release --example table -- <out_dir>
//!
//! Words: the first 160 different words of `word_of(seed)` for seeds 0, 1, 2, ... A seed whose
//! word was drawn before is left out. Takes: 8 a word. Each take is the word said by the
//! player's voice with a small variation of its own (`Speaker::varied`: pitch, speed, melody) at
//! a loudness of its own. Takes 0 to 3 are clean clips. Takes 4 to 7 are said in a quiet room.
//! Every take is cut by the streaming ear (`Ear::push` in blocks of 128 samples, then `flush`),
//! as a page hears it. A take that the ear does not give back as exactly one utterance is drawn
//! again, and the redraws are counted.
//!
//! Writes `words.bin` (little-endian f32, words x takes x 208) and `words.json` into `<out_dir>`,
//! and beside them the keys of the same takes at the ear's own frame rate (`key::key`):
//! `keys.bin`, `keys.json` and `alike.bin`, the likeness of every two takes (`key::likeness`).
//! Then prints the table's scale and the likeness of its codes under six measures: the cosine
//! of two codes, the cosine after the mean code of the table is taken out of both, the cosine
//! after a running mean is taken out of both (the mean starts at zero and moves 2 % of the way
//! to each heard code; it is read after 200 takes drawn at random from the table), the cosine
//! after each band's mean over the utterance's 16 frames is taken out of each code, the cosine
//! after the table's mean code and each frame's level (the mean of the frame's 13 values) are
//! taken out of both, and the cosine after each band's mean and each frame's level are taken
//! out of each code, which needs no mean of a table (the nursery's `contract.keyed`).
//!
//! After the measures it prints what a likeness rule does where it is used: a new word against
//! the traces of other words, one word said many times in a row while the mean follows, and the
//! nursery's repertoire rule (the nearest trace, at a threshold) on a stream of 12 words. Then
//! the rows in an order that keeps words apart (`spread` in `words.json`), the measures on
//! voices the table does not hold (a deeper and a higher voice, and the table's voice through
//! a microphone that lifts or lowers the sound below 1 kHz), one take heard through two
//! microphones, the keys of the sixth measure compared along a warped path, the key at the
//! ear's own frame rate with its numbers on the table (pairs, words that lie apart, one take
//! against kept takes, a stream), and the code a voice is given when a code is sounded again
//! from what a mean left of it. The record of these numbers and of the same measures on
//! recorded voices is `LIKENESS.md` for the 16-frame code and `KEYS.md` for the key at the
//! ear's own frame rate.

use std::f64::consts::PI;
use std::fs;
use std::path::Path;

use mochi_voice::ear::{Ear, FRAMES, WIDTH};
use mochi_voice::key;
use mochi_voice::mel::BANDS;
use mochi_voice::rng::Rng;
use mochi_voice::speak::{speak_syllables, Speaker, RATE};
use mochi_voice::words::{spell, word_of};

const WORDS: usize = 160;
const TAKES: usize = 8;
/// Takes 0 to `CLEAN - 1` are clean clips, the others are said in a room.
const CLEAN: usize = 4;
/// A word's peak at a loudness of 0 dB.
const PEAK: f64 = 0.4;
/// A take's loudness is drawn from this many dB below to this many dB above.
const LOUDNESS: f64 = 3.0;
/// The standard deviation of the room's noise: 40 dB under `PEAK`.
const ROOM: f64 = 0.004;
/// The room's noise is white noise through a one-pole low-pass. Its corner is drawn for each
/// take between these two (Hz), evenly on the log scale: from a rumble to a hiss.
const CORNER: (f64, f64) = (500.0, 8000.0);
/// Seconds of the room before the word (the ear learns a room in 2.7 s) and after it.
const LEAD: f64 = 3.5;
const TAIL: f64 = 0.6;
const BLOCK: usize = 128;
/// The running mean: its rate, the takes heard before it is read, and the streams measured.
const RATE_OF_MEAN: f64 = 0.02;
const HEARD: usize = 200;
const STREAMS: usize = 10;
const THRESHOLDS: [f64; 4] = [0.6, 0.7, 0.8, 0.9];
/// The threshold shown for the cosine with the table's mean code taken out of both codes.
const LIKE: f64 = 0.7;
/// The threshold shown for the cosine with the table's mean code and each frame's level taken
/// out of both codes.
const LEVEL_LIKE: f64 = 0.8;
/// The repertoire's rule on a stream: every trace's depth fades by this at each hearing.
const FADE: f64 = 0.995;
/// The threshold shown for the cosine with each band's mean taken out, beside the threshold
/// that calls as many different words alike as `LIKE` does.
const BAND_LIKE: f64 = 0.65;
/// The threshold shown for the cosine of two keys: a code with each band's mean and each
/// frame's level taken out (the nursery's `contract.keyed`).
const KEY_LIKE: f64 = 0.75;
/// The warped likeness of two 16-frame keys: its reach in frames of a key, and the threshold
/// shown for it.
const WARP_REACH: usize = 2;
const WARP_LIKE: f64 = 0.8;
/// The key at the ear's own frame rate (`key::key`): the level of `key::likeness` shown for two
/// keys that are alike, and the takes a trace keeps.
const FULL_LIKE: f64 = 0.75;
const KEPT: [usize; 3] = [1, 2, 4];
/// A second microphone lays a constant on each band of a code. The constants are drawn for each
/// take, uniform with one of these standard deviations.
const OFFSETS: [f64; 3] = [0.02, 0.05, 0.1];
/// One draw of a word heard through two microphones: the words (the table's first rows) and
/// the clean takes a word.
const PAIRED_WORDS: usize = 40;
const PAIRED_TAKES: usize = 2;
/// Voices the table does not hold: the words (the table's first rows) and the clean takes a
/// word, and the corner under which a microphone lifts or lowers the sound.
const OTHER_WORDS: usize = 40;
const OTHER_TAKES: usize = 4;
const SHELF: f64 = 1000.0;

type Code = [f64; WIDTH];
type Unit = [f32; WIDTH];
const ZERO: Code = [0.0; WIDTH];

/// The seed of a take's draws: its word's row, its place among the takes, and the attempt.
fn take_seed(row: usize, take: usize, attempt: usize) -> u32 {
    (1_000_000 + 1000 * row + 10 * take + attempt) as u32
}

/// What the streaming ear gives for a stream: the code, the length and the key of its one
/// utterance, or `None` when it gives no utterance or several.
fn heard_once(stream: &[f32]) -> Option<(Unit, f32, Vec<f32>)> {
    let mut ear = Ear::new(RATE);
    let mut heard = Vec::new();
    for block in stream.chunks(BLOCK) {
        heard.extend(ear.push(block));
    }
    heard.extend(ear.flush());
    if heard.len() == 1 {
        heard.pop().map(|u| (u.code, u.duration, u.key))
    } else {
        None
    }
}

/// One take as the streaming ear cuts it, or `None` when the ear gives no utterance or several.
/// The draws, from `Rng::new(seed ^ 0x5EED_7A4E)`: the loudness in dB `range(-3, 3)`; for a take
/// in a room the corner `500 * 16^unit()` Hz, then the noise.
fn take(word: &[u8], seed: u32, room: bool) -> Option<(Unit, f32, Vec<f32>)> {
    let sound = speak_syllables(word, &Speaker::varied(seed));
    let mut rng = Rng::new(seed ^ 0x5EED_7A4E);
    let gain = 10f64.powf(rng.range(-LOUDNESS, LOUDNESS) / 20.0) * PEAK / 0.8;
    let stream: Vec<f32> = if room {
        let corner = CORNER.0 * (CORNER.1 / CORNER.0).powf(rng.unit());
        let a = 1.0 - (-2.0 * PI * corner / RATE).exp();
        let scale = ROOM * ((2.0 - a) / a).sqrt();
        let lead = (LEAD * RATE) as usize;
        let mut low = 0.0;
        let mut stream: Vec<f32> = (0..lead + sound.len() + (TAIL * RATE) as usize)
            .map(|_| {
                low += a * (rng.noise() - low);
                (scale * low) as f32
            })
            .collect();
        for (i, &s) in sound.iter().enumerate() {
            stream[lead + i] += (gain * s as f64) as f32;
        }
        stream
    } else {
        sound.iter().map(|&s| (gain * s as f64) as f32).collect()
    };
    heard_once(&stream)
}

/// A voice the table does not hold, or the table's voice through a microphone that colours it.
struct Other {
    name: &'static str,
    /// Hz. The table's voice has 190.
    pitch: f32,
    /// The factor on the formants. The table's voice has 1.
    scale: f32,
    /// The gain on the sound below `SHELF`: 1 leaves the sound as it is.
    lows: f64,
}

const OTHERS: [Other; 9] = [
    Other { name: "the table's voice, new takes", pitch: 190.0, scale: 1.0, lows: 1.0 },
    Other { name: "a deeper voice: 125 Hz, formants times 0.88", pitch: 125.0, scale: 0.88, lows: 1.0 },
    Other { name: "a higher voice: 260 Hz, formants times 1.14", pitch: 260.0, scale: 1.14, lows: 1.0 },
    Other { name: "the table's voice, 6 dB more under 1 kHz", pitch: 190.0, scale: 1.0, lows: 2.0 },
    Other { name: "the table's voice, 6 dB less under 1 kHz", pitch: 190.0, scale: 1.0, lows: 0.5 },
    Other { name: "the table's voice, 12 dB more under 1 kHz", pitch: 190.0, scale: 1.0, lows: 4.0 },
    Other { name: "the table's voice, 12 dB less under 1 kHz", pitch: 190.0, scale: 1.0, lows: 0.25 },
    Other { name: "the table's voice, 24 dB more under 1 kHz", pitch: 190.0, scale: 1.0, lows: 16.0 },
    Other { name: "the table's voice, 24 dB less under 1 kHz", pitch: 190.0, scale: 1.0, lows: 0.0625 },
];

/// One clean take of a word in another voice, as the streaming ear cuts it: its code and its
/// key. The voice varies
/// from take to take as the table's does (`Speaker::varied`), around its own pitch and with its
/// own formants. The microphone is the sound plus `lows - 1` times the sound through a one-pole
/// low-pass at `SHELF`.
fn other_take(word: &[u8], seed: u32, other: &Other) -> Option<(Unit, Vec<f32>)> {
    let mut speaker = Speaker::varied(seed);
    speaker.pitch *= other.pitch / Speaker::player().pitch;
    speaker.scale = other.scale;
    let sound = speak_syllables(word, &speaker);
    let a = 1.0 - (-2.0 * PI * SHELF / RATE).exp();
    let mut low = 0.0;
    let coloured: Vec<f64> = sound
        .iter()
        .map(|&s| {
            low += a * (s as f64 - low);
            s as f64 + (other.lows - 1.0) * low
        })
        .collect();
    let peak = coloured.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
    let mut rng = Rng::new(seed ^ 0x5EED_7A4E);
    let gain = 10f64.powf(rng.range(-LOUDNESS, LOUDNESS) / 20.0) * PEAK / peak;
    let stream: Vec<f32> = coloured.iter().map(|&s| (gain * s) as f32).collect();
    heard_once(&stream).map(|(code, _, key)| (code, key))
}

/// The codes with `mean` taken out, each at unit length.
fn units(codes: &[Code], mean: &Code) -> Vec<Unit> {
    codes
        .iter()
        .map(|c| {
            let d: Vec<f64> = c.iter().zip(mean).map(|(v, m)| v - m).collect();
            let norm = d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
            std::array::from_fn(|i| (d[i] / norm) as f32)
        })
        .collect()
}

fn dot(a: &Unit, b: &Unit) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The cosines of all pairs of takes: of one word, and of two different words.
#[derive(Default)]
struct Pairs {
    same: Vec<f32>,
    different: Vec<f32>,
}

impl Pairs {
    /// Adds the pairs of `unit`, which holds `takes` takes a word, word after word.
    fn add(&mut self, unit: &[Unit], takes: usize) {
        for i in 0..unit.len() {
            for j in i + 1..unit.len() {
                let c = dot(&unit[i], &unit[j]);
                if i / takes == j / takes {
                    self.same.push(c);
                } else {
                    self.different.push(c);
                }
            }
        }
    }

    fn sort(&mut self) {
        self.same.sort_by(|a, b| a.total_cmp(b));
        self.different.sort_by(|a, b| a.total_cmp(b));
    }

    /// The share of takes of one word under `level`, and of two different words at or above it.
    fn wrong(&self, level: f64) -> (f64, f64) {
        (1.0 - at_or_above(&self.same, level), at_or_above(&self.different, level))
    }
}

/// The level that has `share` of the sorted values at or above it.
fn level_for(sorted: &[f32], share: f64) -> f64 {
    let n = sorted.len();
    let above = ((share * n as f64).round() as usize).max(1).min(n);
    sorted[n - above] as f64
}

/// `np.percentile` of sorted values.
fn quantile(sorted: &[f32], q: f64) -> f64 {
    let rank = q * (sorted.len() - 1) as f64;
    let low = rank.floor() as usize;
    let high = (low + 1).min(sorted.len() - 1);
    sorted[low] as f64 + (rank - low as f64) * (sorted[high] as f64 - sorted[low] as f64)
}

/// The share of sorted values at or above `level`.
fn at_or_above(sorted: &[f32], level: f64) -> f64 {
    let below = sorted.partition_point(|&v| (v as f64) < level);
    (sorted.len() - below) as f64 / sorted.len() as f64
}

/// The mean of codes.
fn mean_of<'a>(codes: impl Iterator<Item = &'a Code>) -> Code {
    let mut mean = [0.0; WIDTH];
    let mut n = 0.0;
    for c in codes {
        for (m, v) in mean.iter_mut().zip(c) {
            *m += v;
        }
        n += 1.0;
    }
    mean.map(|m| m / f64::max(n, 1.0))
}

/// A running mean after `HEARD` takes drawn at random from `codes`: it starts at `start` and
/// moves `rate` of the way to each take.
fn running_mean(codes: &[Code], start: &Code, rate: f64, rng: &mut Rng) -> Code {
    let mut mean = *start;
    for _ in 0..HEARD {
        let c = &codes[rng.below(codes.len())];
        for (m, v) in mean.iter_mut().zip(c) {
            *m += rate * (v - *m);
        }
    }
    mean
}

/// The distance between two codes.
fn distance(a: &Code, b: &Code) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>().sqrt()
}

/// The traces of the table's words: for each word the sum of its takes with `mean` taken out
/// of each (a cosine does not ask for a trace's length).
fn traces_of(codes: &[Code], mean: &Code) -> Vec<Code> {
    codes
        .chunks(TAKES)
        .map(|takes| {
            let mut sum = [0.0; WIDTH];
            for t in takes {
                for i in 0..WIDTH {
                    sum[i] += t[i] - mean[i];
                }
            }
            sum
        })
        .collect()
}

/// The rows in an order that keeps words apart. The likeness of two words is the cosine of
/// their traces, the table's mean code taken out. The first row is the word whose nearest
/// other word lies farthest. Each next row is the word whose nearest word among the rows
/// before it lies farthest.
fn spread_out(traces: &[Code]) -> Vec<usize> {
    let n = traces.len();
    let like: Vec<Vec<f64>> = (0..n).map(|x| (0..n).map(|y| if x == y { f64::NEG_INFINITY } else { cosine(&traces[x], &traces[y]) }).collect()).collect();
    spread_by(&like)
}

/// The rows in an order that keeps words apart under a likeness of two words (`like`, with
/// minus infinity for a word and itself): the first row is the word whose nearest other word
/// lies farthest, and each next row is the word whose nearest word among the rows before it
/// lies farthest.
fn spread_by(like: &[Vec<f64>]) -> Vec<usize> {
    let n = like.len();
    let nearest = |x: usize, among: &[usize]| among.iter().map(|&y| like[x][y]).fold(f64::NEG_INFINITY, f64::max);
    let all: Vec<usize> = (0..n).collect();
    let mut left = all.clone();
    let mut order: Vec<usize> = Vec::with_capacity(n);
    while !left.is_empty() {
        let among: &[usize] = if order.is_empty() { &all } else { &order };
        let mut best = (f64::INFINITY, 0);
        for (at, &x) in left.iter().enumerate() {
            let near = nearest(x, among);
            if near < best.0 {
                best = (near, at);
            }
        }
        order.push(left.remove(best.1));
    }
    order
}

/// The codes with `mean` taken out, at the length they have.
fn apart(codes: &[Code], mean: &Code) -> Vec<Code> {
    codes.iter().map(|c| std::array::from_fn(|i| c[i] - mean[i])).collect()
}

fn cosine(a: &Code, b: &Code) -> f64 {
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += x * y;
        aa += x * x;
        bb += y * y;
    }
    ab / (aa * bb).sqrt().max(1e-30)
}

/// The warped likeness of two keys: both at unit length, then one less a quarter of the least
/// sum of squared distances of frames along a path from the first frames of the two keys to
/// their last. A step in one key counts the distance once and a step in both twice, and no
/// frame of one key is paired with a frame more than `reach` frames from its own place. The
/// straight path gives the cosine, so a warped likeness is never under the cosine.
fn warped(a: &Code, b: &Code, reach: usize) -> f64 {
    let (na, nb) = (distance(a, &ZERO).max(1e-12), distance(b, &ZERO).max(1e-12));
    let (a, b) = (a.map(|v| v / na), b.map(|v| v / nb));
    let mut cost = [[f64::INFINITY; FRAMES]; FRAMES];
    for i in 0..FRAMES {
        for j in i.saturating_sub(reach)..(i + reach + 1).min(FRAMES) {
            let d: f64 = (0..BANDS).map(|k| (a[i * BANDS + k] - b[j * BANDS + k]).powi(2)).sum();
            cost[i][j] = if i == 0 && j == 0 {
                2.0 * d
            } else {
                let up = if i > 0 { cost[i - 1][j] + d } else { f64::INFINITY };
                let left = if j > 0 { cost[i][j - 1] + d } else { f64::INFINITY };
                let both = if i > 0 && j > 0 { cost[i - 1][j - 1] + 2.0 * d } else { f64::INFINITY };
                up.min(left).min(both)
            };
        }
    }
    1.0 - 0.25 * cost[FRAMES - 1][FRAMES - 1]
}

/// The likeness of two keys: their cosine, or with a reach their warped likeness.
fn likeness(a: &Code, b: &Code, reach: usize) -> f64 {
    if reach == 0 {
        cosine(a, b)
    } else {
        warped(a, b, reach)
    }
}

/// A new word against the traces of other words. A trace is the mean of a word's 8 takes.
/// Gives the share of takes whose nearest trace among all 160 words is another word's (their
/// own word's trace is the mean of its other 7 takes), and for each threshold and each count of
/// traces the share of takes that lie at or above the threshold to at least one of that many
/// traces of other words drawn at random.
fn against_traces(codes: &[Code], mean: &Code, levels: &[f64], counts: &[usize], rng: &mut Rng) -> (f64, Vec<Vec<f64>>) {
    against_traces_by(codes, mean, levels, counts, rng, 0)
}

/// `against_traces` with the likeness of a reach in place of the cosine.
fn against_traces_by(codes: &[Code], mean: &Code, levels: &[f64], counts: &[usize], rng: &mut Rng, reach: usize) -> (f64, Vec<Vec<f64>>) {
    let apart = apart(codes, mean);
    let trace = |takes: &mut dyn Iterator<Item = usize>| -> Code {
        let mut sum = [0.0; WIDTH];
        for t in takes {
            for (s, v) in sum.iter_mut().zip(&apart[t]) {
                *s += v;
            }
        }
        sum
    };
    let whole: Vec<Code> = (0..WORDS).map(|w| trace(&mut (w * TAKES..(w + 1) * TAKES))).collect();
    let mut strange = 0usize;
    let mut caught = vec![vec![0usize; counts.len()]; levels.len()];
    let draws = 5;
    for i in 0..apart.len() {
        let w = i / TAKES;
        let to_own = likeness(&apart[i], &trace(&mut (w * TAKES..(w + 1) * TAKES).filter(|&t| t != i)), reach);
        let to_others: Vec<f64> = (0..WORDS).map(|o| if o == w { f64::NEG_INFINITY } else { likeness(&apart[i], &whole[o], reach) }).collect();
        strange += usize::from(to_others.iter().any(|&c| c > to_own));
        for (k, &count) in counts.iter().enumerate() {
            for _ in 0..draws {
                // `count` other words, none twice, and the nearest of their traces
                let mut others: Vec<usize> = (0..WORDS).filter(|&o| o != w).collect();
                let mut nearest = f64::NEG_INFINITY;
                for n in 0..count.min(others.len()) {
                    let pick = n + rng.below(others.len() - n);
                    others.swap(n, pick);
                    nearest = nearest.max(to_others[others[n]]);
                }
                for (l, &level) in levels.iter().enumerate() {
                    caught[l][k] += usize::from(nearest >= level);
                }
            }
        }
    }
    let n = apart.len() as f64;
    (strange as f64 / n, caught.iter().map(|row| row.iter().map(|&c| c as f64 / (n * draws as f64)).collect()).collect())
}

/// One word said `said` times in a row and then once more. The trace is the mean of the first
/// `said` takes. The mean that is taken out starts at `start` and moves `rate` of the way to
/// each of those takes. Gives, over every word and every choice of the last take, the sorted
/// cosines between the last take and the trace, both with the mean taken out.
fn drilled(codes: &[Code], start: &Code, rate: f64, said: usize, rng: &mut Rng) -> Vec<f32> {
    let mut out = Vec::with_capacity(codes.len());
    for last in 0..codes.len() {
        let w = last / TAKES;
        let mut others: Vec<usize> = (w * TAKES..(w + 1) * TAKES).filter(|&t| t != last).collect();
        for n in 0..others.len() {
            let pick = n + rng.below(others.len() - n);
            others.swap(n, pick);
        }
        let mut mean = *start;
        let mut trace = [0.0; WIDTH];
        for n in 0..said {
            let c = &codes[others[n % others.len()]];
            for i in 0..WIDTH {
                mean[i] += rate * (c[i] - mean[i]);
                trace[i] += c[i] / said as f64;
            }
        }
        let a: Code = std::array::from_fn(|i| codes[last][i] - mean[i]);
        let b: Code = std::array::from_fn(|i| trace[i] - mean[i]);
        out.push(cosine(&a, &b) as f32);
    }
    out.sort_by(|a, b| a.total_cmp(b));
    out
}

/// How a rule takes the mean out: the mean it starts with and how far it moves to each code.
#[derive(Clone, Copy)]
struct Rule {
    name: &'static str,
    start: Code,
    rate: f64,
    level: f64,
}

/// What the nursery's repertoire does with a stream, for one rule. `vocabulary` words are drawn
/// from the table, or are the first of `given` when rows are given, and are said `hearings`
/// times in all, each hearing a take drawn at random. With `blocks` the words come one after
/// the other, each for its share of the hearings; without, in random order. At each hearing
/// every trace's depth fades by `FADE`. An utterance joins the nearest trace when their
/// cosine, the mean taken out of both, is at the rule's level or more:
/// the trace's depth grows by one and the trace moves one over its depth of the way to the
/// take. Otherwise the utterance begins a trace of its own at depth one. A trace is kept as the
/// codes are, with no mean taken out. A trace belongs to the word most of its takes are of.
/// Gives, as means over `trials` vocabularies: the traces a word ends with (1 is right), the
/// share of words that end with no trace of their own, the share of hearings that joined a
/// trace of another word, and the share that joined their word's largest trace.
#[allow(clippy::too_many_arguments)]
fn repertoire(codes: &[Code], rule: &Rule, vocabulary: usize, given: Option<&[usize]>, hearings: usize, blocks: bool, trials: usize, rng: &mut Rng) -> [f64; 4] {
    repertoire_by(codes, rule, vocabulary, given, hearings, blocks, trials, rng, 0)
}

/// `repertoire` with the likeness of a reach in place of the cosine.
#[allow(clippy::too_many_arguments)]
fn repertoire_by(codes: &[Code], rule: &Rule, vocabulary: usize, given: Option<&[usize]>, hearings: usize, blocks: bool, trials: usize, rng: &mut Rng, reach: usize) -> [f64; 4] {
    let mut out = [0.0; 4];
    for _ in 0..trials {
        let mut words: Vec<usize> = given.map_or_else(|| (0..WORDS).collect(), |rows| rows.to_vec());
        if given.is_none() {
            for n in 0..vocabulary {
                let pick = n + rng.below(words.len() - n);
                words.swap(n, pick);
            }
        }
        let mut mean = rule.start;
        let mut traces: Vec<(Code, f64, Vec<usize>)> = Vec::new();
        for h in 0..hearings {
            let v = if blocks { h * vocabulary / hearings } else { rng.below(vocabulary) };
            let code = &codes[words[v] * TAKES + rng.below(TAKES)];
            let apart: Code = std::array::from_fn(|i| code[i] - mean[i]);
            for t in traces.iter_mut() {
                t.1 *= FADE;
            }
            let mut best = (f64::NEG_INFINITY, 0);
            for (k, t) in traces.iter().enumerate() {
                let c = likeness(&apart, &std::array::from_fn(|i| t.0[i] - mean[i]), reach);
                if c > best.0 {
                    best = (c, k);
                }
            }
            if best.0 >= rule.level {
                let t = &mut traces[best.1];
                t.1 += 1.0;
                for i in 0..WIDTH {
                    t.0[i] += (code[i] - t.0[i]) / t.1;
                }
                t.2[v] += 1;
            } else {
                let mut count = vec![0; vocabulary];
                count[v] = 1;
                traces.push((*code, 1.0, count));
            }
            for i in 0..WIDTH {
                mean[i] += rule.rate * (code[i] - mean[i]);
            }
        }
        let owner: Vec<usize> = traces.iter().map(|t| (0..vocabulary).max_by_key(|&v| t.2[v]).unwrap()).collect();
        let mut none = 0usize;
        let (mut strange, mut main) = (0usize, 0usize);
        for v in 0..vocabulary {
            let own: Vec<usize> = (0..traces.len()).filter(|&k| owner[k] == v).collect();
            none += usize::from(own.is_empty());
            main += own.iter().map(|&k| traces[k].2[v]).max().unwrap_or(0);
            strange += (0..traces.len()).filter(|&k| owner[k] != v).map(|k| traces[k].2[v]).sum::<usize>();
        }
        out[0] += traces.len() as f64 / vocabulary as f64;
        out[1] += none as f64 / vocabulary as f64;
        out[2] += strange as f64 / hearings as f64;
        out[3] += main as f64 / hearings as f64;
    }
    out.map(|v| v / trials as f64)
}

/// A code with each band's mean over its frames taken out, at unit length, and the length of
/// what was left before it was brought to unit length. The level a voice and a microphone lay
/// on a band goes with the mean, and so does the word's own level in that band. A code whose
/// bands are all steady gives zeros.
fn band_centred(code: &Code) -> (Code, f64) {
    let mut out = *code;
    for b in 0..BANDS {
        let mean = (0..FRAMES).map(|f| code[f * BANDS + b]).sum::<f64>() / FRAMES as f64;
        for f in 0..FRAMES {
            out[f * BANDS + b] -= mean;
        }
    }
    let norm = out.iter().map(|v| v * v).sum::<f64>().sqrt();
    (if norm > 1e-9 { out.map(|v| v / norm) } else { ZERO }, norm)
}

/// A code with each frame's level taken out: the mean of the frame's 13 values. How far a frame
/// stands over the other frames follows how loud the word stands over the room and where the
/// ear cut it. The shape of the frame over its bands stays. Taking the level out of a sum of
/// codes gives the sum of the codes with their levels taken out, so a trace of such codes is
/// the trace of the codes as the ear gives them, with its frames' levels taken out.
fn frame_centred(code: &Code) -> Code {
    let mut out = *code;
    for f in 0..FRAMES {
        let mean = (0..BANDS).map(|b| code[f * BANDS + b]).sum::<f64>() / BANDS as f64;
        for b in 0..BANDS {
            out[f * BANDS + b] -= mean;
        }
    }
    out
}

/// A code with each band's mean over its frames and each frame's level taken out, at unit
/// length, and the length of what was left before it was brought to unit length. Nothing of a
/// table goes into it: a level that a voice or a microphone lays on a band goes with the band's
/// mean, and so does the word's own level in that band.
fn keyed(code: &Code) -> (Code, f64) {
    let mut out = frame_centred(code);
    for b in 0..BANDS {
        let mean = (0..FRAMES).map(|f| out[f * BANDS + b]).sum::<f64>() / FRAMES as f64;
        for f in 0..FRAMES {
            out[f * BANDS + b] -= mean;
        }
    }
    let norm = out.iter().map(|v| v * v).sum::<f64>().sqrt();
    (if norm > 1e-9 { out.map(|v| v / norm) } else { ZERO }, norm)
}

/// The key of a code under one of the measures that need no stream, at unit length: 0 the code
/// as it is, 1 the table's mean code taken out, 3 each band's mean taken out, 4 the table's mean
/// code and each frame's level taken out, 5 each band's mean and each frame's level taken out.
fn key_under(measure: usize, code: &Code, whole: &Code, level_mean: &Code) -> Unit {
    let out: Code = match measure {
        0 => *code,
        1 => std::array::from_fn(|i| code[i] - whole[i]),
        3 => band_centred(code).0,
        4 => {
            let levelled = frame_centred(code);
            std::array::from_fn(|i| levelled[i] - level_mean[i])
        }
        _ => keyed(code).0,
    };
    let norm = out.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
    std::array::from_fn(|i| (out[i] / norm) as f32)
}

/// A code through a second microphone: a constant on each band, then mean zero and unit length
/// again, as the ear's code has them. The same as the constant times the code's length laid on
/// each band of the frames before the ear takes their code, but for the floor of each frame.
fn through(code: &Code, lift: &[f64; BANDS]) -> Code {
    let mut out: Code = std::array::from_fn(|i| code[i] + lift[i % BANDS]);
    let mean = out.iter().sum::<f64>() / WIDTH as f64;
    for v in out.iter_mut() {
        *v -= mean;
    }
    let norm = out.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
    out.map(|v| v / norm)
}

/// For some rows of the table: the largest cosine of two of their traces, the largest cosine of
/// a take to the trace of another of their words, and the share of takes at `level` or more to
/// the trace of another of their words. `to_trace[take][word]` and `of_traces[word][word]` hold
/// the cosines.
fn among(rows: &[usize], to_trace: &[Vec<f64>], of_traces: &[Vec<f64>], level: f64) -> (f64, f64, f64) {
    let (mut pair, mut reach, mut caught) = (f64::NEG_INFINITY, f64::NEG_INFINITY, 0usize);
    for &x in rows {
        for &y in rows.iter().filter(|&&y| y != x) {
            pair = pair.max(of_traces[x][y]);
        }
        for t in 0..TAKES {
            let nearest = rows.iter().filter(|&&y| y != x).map(|&y| to_trace[x * TAKES + t][y]).fold(f64::NEG_INFINITY, f64::max);
            reach = reach.max(nearest);
            caught += usize::from(nearest >= level);
        }
    }
    (pair, reach, caught as f64 / (rows.len() * TAKES) as f64)
}

/// The likeness of every take's key to every take's key (`key::likeness`), row after row.
fn alike_square(keys: &[Vec<f32>]) -> Vec<f32> {
    let n = keys.len();
    let mut out = vec![0.0f32; n * n];
    for i in 0..n {
        for j in i..n {
            let c = key::likeness(&keys[i], &keys[j]) as f32;
            out[i * n + j] = c;
            out[j * n + i] = c;
        }
    }
    out
}

/// One take against the kept takes of words, the nearest counting. `vocabulary` words are drawn
/// from the table, or are the first of `given` when rows are given, and `kept` takes of each,
/// drawn at random, are its trace. Each other take of
/// those words is taken as its own word when the nearest kept take of all is its word's and the
/// likeness of the two is the level or more, and as another word when the nearest is another
/// word's at the level or more. One take of each of up to `vocabulary` words outside the
/// vocabulary is a stranger (words drawn from the others, or with `next` the rows that follow
/// the vocabulary in the given order): it is taken when its nearest kept take is at the level
/// or more.
/// `alike` holds the likeness of every pair of takes. Gives for each level the shares own word /
/// another word / strangers taken, over `trials` vocabularies. A level of minus infinity takes
/// every take.
fn against_takes(alike: &[f32], vocabulary: usize, given: Option<&[usize]>, next: bool, kept: usize, levels: &[f64], trials: usize, rng: &mut Rng) -> Vec<[f64; 3]> {
    let n = WORDS * TAKES;
    let mut counts = vec![[0usize; 3]; levels.len()];
    let (mut probes, mut strangers) = (0usize, 0usize);
    for _ in 0..trials {
        // the vocabulary first, then the other words: the strangers come from them, in a drawn
        // order or, with `next`, in the given one
        let mut words: Vec<usize> = given.map_or_else(|| (0..WORDS).collect(), |rows| rows.to_vec());
        let fixed = if given.is_none() {
            0
        } else if next {
            WORDS - 1
        } else {
            vocabulary
        };
        for k in fixed..WORDS - 1 {
            let pick = k + rng.below(WORDS - k);
            words.swap(k, pick);
        }
        // the takes of each word in a drawn order: the first `kept` are its trace
        let orders: Vec<Vec<usize>> = words
            .iter()
            .map(|&w| {
                let mut takes: Vec<usize> = (w * TAKES..(w + 1) * TAKES).collect();
                for k in 0..TAKES - 1 {
                    let pick = k + rng.below(TAKES - k);
                    takes.swap(k, pick);
                }
                takes
            })
            .collect();
        let nearest = |take: usize| -> (f64, usize) {
            let mut best = (f64::NEG_INFINITY, 0);
            for (v, order) in orders.iter().enumerate().take(vocabulary) {
                for &k in &order[..kept] {
                    let c = alike[take * n + k] as f64;
                    if c > best.0 {
                        best = (c, v);
                    }
                }
            }
            best
        };
        for (v, order) in orders.iter().enumerate().take(vocabulary) {
            for &take in &order[kept..] {
                let (c, to) = nearest(take);
                probes += 1;
                for (l, &level) in levels.iter().enumerate() {
                    if c >= level {
                        counts[l][usize::from(to != v)] += 1;
                    }
                }
            }
        }
        for order in orders.iter().skip(vocabulary).take(vocabulary) {
            let (c, _) = nearest(order[0]);
            strangers += 1;
            for (l, &level) in levels.iter().enumerate() {
                counts[l][2] += usize::from(c >= level);
            }
        }
    }
    counts.iter().map(|c| [c[0] as f64 / probes as f64, c[1] as f64 / probes as f64, c[2] as f64 / strangers.max(1) as f64]).collect()
}

/// What a repertoire of kept takes does with a stream. `vocabulary` words are drawn from the
/// table, or are the first of `given` when rows are given, and every one of their takes is heard
/// once, in a drawn order. An utterance joins the
/// trace that holds the nearest kept take when the likeness of the two is `level` or more, and
/// a trace keeps the last `kept` takes that joined it. Otherwise the utterance begins a trace of
/// its own. A trace belongs to the word most of its takes are of. `alike` holds the likeness of
/// every pair of takes. Gives what `repertoire` gives, as means over `trials` vocabularies.
fn repertoire_of_takes(alike: &[f32], level: f64, kept: usize, vocabulary: usize, given: Option<&[usize]>, trials: usize, rng: &mut Rng) -> [f64; 4] {
    let n = WORDS * TAKES;
    let mut out = [0.0; 4];
    for _ in 0..trials {
        let mut words: Vec<usize> = given.map_or_else(|| (0..WORDS).collect(), |rows| rows.to_vec());
        if given.is_none() {
            for k in 0..vocabulary {
                let pick = k + rng.below(WORDS - k);
                words.swap(k, pick);
            }
        }
        let mut heard: Vec<(usize, usize)> = (0..vocabulary).flat_map(|v| (0..TAKES).map(move |t| (v, t))).collect();
        for k in 0..heard.len() - 1 {
            let pick = k + rng.below(heard.len() - k);
            heard.swap(k, pick);
        }
        // a trace: its kept takes, the newest last, and the hearings of each word that joined it
        let mut traces: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
        for &(v, t) in &heard {
            let take = words[v] * TAKES + t;
            let mut best = (f64::NEG_INFINITY, 0);
            for (k, trace) in traces.iter().enumerate() {
                for &other in &trace.0 {
                    let c = alike[take * n + other] as f64;
                    if c > best.0 {
                        best = (c, k);
                    }
                }
            }
            if best.0 >= level {
                let trace = &mut traces[best.1];
                if trace.0.len() == kept {
                    trace.0.remove(0);
                }
                trace.0.push(take);
                trace.1[v] += 1;
            } else {
                let mut count = vec![0; vocabulary];
                count[v] = 1;
                traces.push((vec![take], count));
            }
        }
        let owner: Vec<usize> = traces.iter().map(|t| (0..vocabulary).max_by_key(|&v| t.1[v]).unwrap()).collect();
        let mut none = 0usize;
        let (mut strange, mut main) = (0usize, 0usize);
        for v in 0..vocabulary {
            let own: Vec<usize> = (0..traces.len()).filter(|&k| owner[k] == v).collect();
            none += usize::from(own.is_empty());
            main += own.iter().map(|&k| traces[k].1[v]).max().unwrap_or(0);
            strange += (0..traces.len()).filter(|&k| owner[k] != v).map(|k| traces[k].1[v]).sum::<usize>();
        }
        out[0] += traces.len() as f64 / vocabulary as f64;
        out[1] += none as f64 / vocabulary as f64;
        out[2] += strange as f64 / heard.len() as f64;
        out[3] += main as f64 / heard.len() as f64;
    }
    out.map(|v| v / trials as f64)
}

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: table <out_dir>");
        std::process::exit(2);
    });
    let dir = Path::new(&dir);
    fs::create_dir_all(dir)?;

    // the words: the first of each spelling
    let mut words: Vec<Vec<u8>> = Vec::new();
    let mut seeds: Vec<u32> = Vec::new();
    let mut seed = 0u32;
    while words.len() < WORDS {
        let w = word_of(seed);
        if !words.contains(&w) {
            words.push(w);
            seeds.push(seed);
        }
        seed += 1;
    }
    let left_out = seed as usize - WORDS;

    // the takes
    let mut table: Vec<[f32; WIDTH]> = Vec::with_capacity(WORDS * TAKES);
    let mut seconds: Vec<f32> = Vec::with_capacity(WORDS * TAKES);
    let mut full_keys: Vec<Vec<f32>> = Vec::with_capacity(WORDS * TAKES);
    let mut redrawn = [0usize; 2];
    for (row, word) in words.iter().enumerate() {
        for t in 0..TAKES {
            let room = t >= CLEAN;
            let mut attempt = 0;
            let (code, length, full_key) = loop {
                if let Some(taken) = take(word, take_seed(row, t, attempt), room) {
                    break taken;
                }
                redrawn[usize::from(room)] += 1;
                attempt += 1;
                if attempt > 9 {
                    eprintln!("the ear gives no single utterance for \"{}\", take {t}", spell(word));
                    std::process::exit(1);
                }
            };
            table.push(code);
            seconds.push(length);
            full_keys.push(full_key);
        }
    }

    // the scale of the table
    let entries: Vec<f64> = table.iter().flatten().map(|&v| v as f64).collect();
    let count = entries.len() as f64;
    let mean = entries.iter().sum::<f64>() / count;
    let sigma = (entries.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / count).sqrt();
    let least = entries.iter().cloned().fold(f64::INFINITY, f64::min);
    let most = entries.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let norms: Vec<f64> = table.iter().map(|c| c.iter().map(|&v| v as f64 * v as f64).sum::<f64>().sqrt()).collect();
    let norm = norms.iter().sum::<f64>() / norms.len() as f64;
    let deviation = |values: &[f64]| {
        let m = values.iter().sum::<f64>() / values.len() as f64;
        (m, (values.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / values.len() as f64).sqrt())
    };
    let bands: Vec<(f64, f64)> = (0..BANDS)
        .map(|b| deviation(&table.iter().flat_map(|c| (0..FRAMES).map(move |f| c[f * BANDS + b] as f64)).collect::<Vec<_>>()))
        .collect();
    let places: Vec<(f64, f64)> = (0..WIDTH).map(|i| deviation(&table.iter().map(|c| c[i] as f64).collect::<Vec<_>>())).collect();
    let stillest = places.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);

    // the two files
    let mut bytes = Vec::with_capacity(table.len() * WIDTH * 4);
    for code in &table {
        for v in code {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
    }
    fs::write(dir.join("words.bin"), &bytes)?;
    let spelling: Vec<String> = words.iter().map(|w| format!("\"{}\"", spell(w))).collect();
    let codes: Vec<Code> = table.iter().map(|c| c.map(|v| v as f64)).collect();
    let whole = mean_of(codes.iter());
    let traces = traces_of(&codes, &whole);
    let order = spread_out(&traces);
    let json = format!(
        concat!(
            "{{\n",
            "  \"words\": {words},\n",
            "  \"takes\": {takes},\n",
            "  \"width\": {width},\n",
            "  \"frames\": {frames},\n",
            "  \"bands\": {bands},\n",
            "  \"file\": \"words.bin: little-endian f32, words x takes x width; a code is 16 frames of 13 bands, frame after frame; mean_code is the mean of all its codes, seconds the length of each take as the ear cut it, and spread the rows in an order whose first n rows are n words that lie far from each other\",\n",
            "  \"takes_vary\": \"each take is the word said by the player's voice with its own draw of pitch (0.94 to 1.06 of 190 Hz), speed (0.92 to 1.08 of 4.6 syllables a second), melody and loudness (3 dB down to 3 dB up); takes 0 to 3 are clean clips and takes 4 to 7 are said in a quiet room (white noise through a one-pole low-pass with its corner between 500 Hz and 8 kHz, 37 to 43 dB under the word's peak); every take is cut by the streaming ear\",\n",
            "  \"room\": [{room}],\n",
            "  \"redrawn\": {redrawn},\n",
            "  \"scale\": {{\"mean\": {mean:.6}, \"std\": {std:.6}, \"min\": {min:.6}, \"max\": {max:.6}, \"norm\": {norm:.6}}},\n",
            "  \"mean_code\": [{mean_code}],\n",
            "  \"seeds\": [{seeds}],\n",
            "  \"spelling\": [{spelling}],\n",
            "  \"spread\": [{spread}],\n",
            "  \"seconds\": [{seconds}]\n",
            "}}\n"
        ),
        words = WORDS,
        takes = TAKES,
        width = WIDTH,
        frames = FRAMES,
        bands = BANDS,
        room = (0..TAKES).map(|t| if t >= CLEAN { "true" } else { "false" }).collect::<Vec<_>>().join(", "),
        redrawn = redrawn[0] + redrawn[1],
        mean = mean,
        std = sigma,
        min = least,
        max = most,
        norm = norm,
        mean_code = whole.iter().map(|v| format!("{v:.6}")).collect::<Vec<_>>().join(", "),
        seeds = seeds.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", "),
        spelling = spelling.join(", "),
        spread = order.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(", "),
        seconds = seconds.chunks(TAKES).map(|row| format!("[{}]", row.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", "),
    );
    fs::write(dir.join("words.json"), json)?;

    // the keys of the takes, and how alike every two of them are
    let square = alike_square(&full_keys);
    let key_frames: Vec<usize> = full_keys.iter().map(|k| k.len() / key::WIDTH).collect();
    let mut key_bytes = Vec::with_capacity(key_frames.iter().sum::<usize>() * key::WIDTH * 4);
    for v in full_keys.iter().flatten() {
        key_bytes.extend_from_slice(&v.to_le_bytes());
    }
    fs::write(dir.join("keys.bin"), &key_bytes)?;
    let mut alike_bytes = Vec::with_capacity(square.len() * 4);
    for v in &square {
        alike_bytes.extend_from_slice(&v.to_le_bytes());
    }
    fs::write(dir.join("alike.bin"), &alike_bytes)?;
    // the likeness of two words under the key: that of their two nearest takes
    let word_like: Vec<Vec<f64>> = (0..WORDS)
        .map(|x| {
            (0..WORDS)
                .map(|y| {
                    if x == y {
                        return f64::NEG_INFINITY;
                    }
                    let takes = (x * TAKES..(x + 1) * TAKES).flat_map(|i| (y * TAKES..(y + 1) * TAKES).map(move |j| (i, j)));
                    takes.map(|(i, j)| square[i * WORDS * TAKES + j] as f64).fold(f64::NEG_INFINITY, f64::max)
                })
                .collect()
        })
        .collect();
    let key_order = spread_by(&word_like);
    let keys_json = format!(
        concat!(
            "{{\n",
            "  \"words\": {words},\n",
            "  \"takes\": {takes},\n",
            "  \"width\": {width},\n",
            "  \"file\": \"keys.bin: little-endian f32, the keys of the takes of words.bin in its order (word after word, take after take), one after another; a key is its count of frames in frames, each of width values, frame after frame. alike.bin: little-endian f32, a square of words x takes rows and as many columns: the likeness of the keys of every two takes; spread: the rows in an order whose first n rows are n words that lie far from each other under that likeness (the likeness of two words is that of their two nearest takes)\",\n",
            "  \"rule\": {{\"margin\": {margin}, \"pool\": {pool}, \"most\": {most}, \"floor\": {floor}, \"level\": {level}, \"moves\": {moves}, \"reach\": {reach}, \"ends\": {ends}, \"spare\": {spare}}},\n",
            "  \"spread\": [{spread}],\n",
            "  \"frames\": [{frames}]\n",
            "}}\n"
        ),
        words = WORDS,
        takes = TAKES,
        width = key::WIDTH,
        spread = key_order.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(", "),
        margin = key::MARGIN,
        pool = key::POOL,
        most = key::MOST,
        floor = key::FLOOR,
        level = key::LEVEL,
        moves = key::MOVES,
        reach = key::REACH,
        ends = key::ENDS,
        spare = key::SPARE,
        frames = key_frames.chunks(TAKES).map(|row| format!("[{}]", row.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", "),
    );
    fs::write(dir.join("keys.json"), keys_json)?;

    println!("the table: {WORDS} words, {TAKES} takes a word, {WIDTH} values a take, {} bytes in words.bin", bytes.len());
    println!("words: seeds 0 to {}, {left_out} seeds left out because their word was drawn before", seed - 1);
    println!("takes drawn again because the ear did not give exactly one utterance: {} of {} clean, {} of {} in a room", redrawn[0], WORDS * CLEAN, redrawn[1], WORDS * (TAKES - CLEAN));
    println!();
    println!("the scale of the codes");
    println!("  an entry: mean {mean:.6}  standard deviation {sigma:.5}  least {least:.4}  most {most:.4}");
    println!("  the norm of a code: mean {norm:.6}  least {:.6}  most {:.6}", norms.iter().cloned().fold(f64::INFINITY, f64::min), norms.iter().cloned().fold(0.0, f64::max));
    println!("  band (lowest first)   {}", (0..BANDS).map(|b| format!("{b:>7}")).collect::<String>());
    println!("  mean of its entries   {}", bands.iter().map(|b| format!("{:>7.3}", b.0)).collect::<String>());
    println!("  standard deviation    {}", bands.iter().map(|b| format!("{:>7.3}", b.1)).collect::<String>());
    println!("  the least standard deviation of one of the {WIDTH} places over the takes: {stillest:.4} (0 would be a place that never moves)");
    let apart_norms: Vec<f64> = codes.iter().map(|c| distance(c, &whole)).collect();
    println!(
        "  with the table's mean code taken out, the norm of a code: mean {:.3}  least {:.3}  most {:.3}",
        apart_norms.iter().sum::<f64>() / apart_norms.len() as f64,
        apart_norms.iter().cloned().fold(f64::INFINITY, f64::min),
        apart_norms.iter().cloned().fold(0.0, f64::max)
    );
    println!();

    // the likeness of two takes under the six measures
    let banded: Vec<Code> = codes.iter().map(|c| band_centred(c).0).collect();
    let band_norms: Vec<f64> = codes.iter().map(|c| band_centred(c).1).collect();
    // the codes and the table's mean code with each frame's level taken out
    let levelled: Vec<Code> = codes.iter().map(frame_centred).collect();
    let level_mean = frame_centred(&whole);
    let level_norms: Vec<f64> = levelled.iter().map(|c| distance(c, &level_mean)).collect();
    // the codes with each band's mean and each frame's level taken out, at unit length
    let keys: Vec<Code> = codes.iter().map(|c| keyed(c).0).collect();
    let key_norms: Vec<f64> = codes.iter().map(|c| keyed(c).1).collect();
    let syllables: Vec<usize> = words.iter().map(|w| w.len()).collect();
    let mut rng = Rng::new(2026);
    let mut band_rng = Rng::new(2029);
    let mut level_rng = Rng::new(2030);
    let mut key_rng = Rng::new(2033);
    let running: Vec<Code> = (0..STREAMS).map(|_| running_mean(&codes, &ZERO, RATE_OF_MEAN, &mut rng)).collect();
    let names = [
        "the cosine of two codes",
        "the table's mean code taken out",
        "a running mean taken out",
        "each band's mean taken out",
        "the mean code and frame levels taken out",
        "band means and frame levels taken out",
    ];
    let mut measures: [Pairs; 6] = std::array::from_fn(|_| Pairs::default());
    measures[0].add(&units(&codes, &ZERO), TAKES);
    measures[1].add(&units(&codes, &whole), TAKES);
    for mean in &running {
        measures[2].add(&units(&codes, mean), TAKES);
    }
    measures[3].add(&units(&banded, &ZERO), TAKES);
    measures[4].add(&units(&levelled, &level_mean), TAKES);
    measures[5].add(&units(&keys, &ZERO), TAKES);
    for m in measures.iter_mut() {
        m.sort();
    }
    // the thresholds at which the other measures call as many different words alike as `LIKE`
    // does with the table's mean taken out
    let matched = level_for(&measures[0].different, measures[1].wrong(LIKE).1);
    let matched_band = level_for(&measures[3].different, measures[1].wrong(LIKE).1);
    let matched_level = level_for(&measures[4].different, measures[1].wrong(LIKE).1);
    let matched_key = level_for(&measures[5].different, measures[1].wrong(LIKE).1);
    let far: f64 = running.iter().map(|m| distance(m, &whole)).sum::<f64>() / STREAMS as f64;
    let size = distance(&whole, &ZERO);
    println!("the mean code of the table has norm {size:.3}; a running mean after {HEARD} takes lies {far:.3} from it (mean of {STREAMS} streams)");
    println!();
    println!("{:42}  one word, two takes              two different words", "");
    println!("{:42}  least    5 %   median            median   95 %   most", "");
    for (name, m) in names.iter().zip(&measures) {
        println!(
            "{:42}  {:.3}  {:.3}  {:.3}             {:.3}  {:.3}  {:.3}",
            name,
            m.same[0],
            quantile(&m.same, 0.05),
            quantile(&m.same, 0.5),
            quantile(&m.different, 0.5),
            quantile(&m.different, 0.95),
            m.different[m.different.len() - 1]
        );
    }
    println!("(pairs of takes of one word: {}; of two different words: {}; the running mean over {STREAMS} streams)", measures[0].same.len(), measures[0].different.len());
    println!();
    println!("the share of pairs at or above a threshold (one word / two different words)");
    println!("{:42}  {}", "", THRESHOLDS.iter().map(|t| format!("{:^19}", format!("{t:.1}"))).collect::<String>());
    for (name, m) in names.iter().zip(&measures) {
        println!(
            "{:42}  {}",
            name,
            THRESHOLDS.iter().map(|&t| format!("{:^19}", format!("{:.4} / {:.4}", at_or_above(&m.same, t), at_or_above(&m.different, t)))).collect::<String>()
        );
    }
    println!();
    println!("pairs a threshold gets wrong (takes of one word under it / two different words at or above it)");
    let scan = [0.3, 0.4, 0.5, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9];
    println!("{:42}  {}", "", scan.iter().map(|t| format!("{:^19}", format!("{t:.2}"))).collect::<String>());
    for (name, m) in names.iter().zip(&measures) {
        println!("{:42}  {}", name, scan.iter().map(|&t| format!("{:^19}", format!("{:.4} / {:.4}", m.wrong(t).0, m.wrong(t).1))).collect::<String>());
    }
    println!();
    println!("each measure at the threshold of its own that calls a given share of two different words alike");
    println!("(that share at the head; then the threshold: the share of takes of one word under it)");
    let shares = [0.02, 0.01, measures[1].wrong(LIKE).1, measures[4].wrong(LEVEL_LIKE).1, 0.002];
    println!("{:42}  {}", "", shares.iter().map(|s| format!("{:^19}", format!("{s:.4}"))).collect::<String>());
    for (name, m) in names.iter().zip(&measures) {
        println!(
            "{:42}  {}",
            name,
            shares
                .iter()
                .map(|&s| {
                    let level = level_for(&m.different, s);
                    format!("{:^19}", format!("{level:.3}: {:.4}", m.wrong(level).0))
                })
                .collect::<String>()
        );
    }
    println!();

    // what is left of a code when a mean is taken out of it
    println!("what is left of a code with a mean taken out: its norm (mean, least), by the syllables of the word");
    let counted = |s: usize| syllables.iter().filter(|&&n| n == s).count();
    println!("{:42}  {}{:^18}", "", (1..=4).map(|s| format!("{:^18}", format!("{s} ({} words)", counted(s)))).collect::<String>(), "all");
    for (name, norms) in [(names[1], &apart_norms), (names[3], &band_norms), (names[4], &level_norms), (names[5], &key_norms)] {
        let cell = |pick: &dyn Fn(usize) -> bool| {
            let v: Vec<f64> = norms.iter().enumerate().filter(|(i, _)| pick(syllables[i / TAKES])).map(|(_, &n)| n).collect();
            format!("{:^18}", format!("{:.3}, {:.3}", v.iter().sum::<f64>() / v.len() as f64, v.iter().cloned().fold(f64::INFINITY, f64::min)))
        };
        println!("{name:42}  {}{}", (1..=4).map(|s| cell(&|n| n == s)).collect::<String>(), cell(&|_| true));
    }
    println!();

    // the pairs by the kind of their two takes, each measure at its threshold
    let clean_mean = mean_of(codes.iter().enumerate().filter(|(i, _)| i % TAKES < CLEAN).map(|(_, c)| c));
    let room_mean = mean_of(codes.iter().enumerate().filter(|(i, _)| i % TAKES >= CLEAN).map(|(_, c)| c));
    println!(
        "the mean code of the clean takes lies {:.3} from the table's mean code, that of the takes in a room {:.3}, and the two {:.3} from each other",
        distance(&clean_mean, &whole),
        distance(&room_mean, &whole),
        distance(&clean_mean, &room_mean)
    );
    // where the two kinds of take differ: the level of each frame, and what is left without it
    let level_of = |c: &Code, f: usize| (0..BANDS).map(|b| c[f * BANDS + b]).sum::<f64>() / BANDS as f64;
    println!(
        "the level of each frame (the mean of its {BANDS} values) in the mean code of the clean takes, less that in the mean code of the takes in a room:\n  {}",
        (0..FRAMES).map(|f| format!("{:.3}", level_of(&clean_mean, f) - level_of(&room_mean, f))).collect::<Vec<_>>().join("  ")
    );
    println!(
        "with each frame's level taken out the two mean codes lie {:.3} from each other",
        distance(&frame_centred(&clean_mean), &frame_centred(&room_mean))
    );
    // a measure at a threshold: its name, the codes it reads, the mean it takes out, the threshold
    let shown: [(&str, &[Code], Code, f64); 9] = [
        (names[0], &codes, ZERO, matched),
        (names[1], &codes, whole, LIKE),
        (names[2], &codes, running[0], LIKE),
        (names[3], &banded, ZERO, BAND_LIKE),
        (names[3], &banded, ZERO, matched_band),
        (names[4], &levelled, level_mean, LEVEL_LIKE),
        (names[4], &levelled, level_mean, matched_level),
        (names[5], &keys, ZERO, KEY_LIKE),
        (names[5], &keys, ZERO, matched_key),
    ];
    println!("pairs by the kind of their two takes, each measure at a threshold");
    println!("(one word: least / 5 % / median, then the share called unlike; then the share of two different words called alike)");
    println!("{:52}  {:^42}{:^42}{:^42}", "", "both clean", "one in a room", "both in a room");
    let mut by_kind = [[(0.0, 0.0); 3]; 9];
    for (k, (name, set, mean, level)) in shown.iter().enumerate() {
        let unit = units(set, mean);
        let mut kinds = [Pairs::default(), Pairs::default(), Pairs::default()];
        for i in 0..unit.len() {
            for j in i + 1..unit.len() {
                let kind = &mut kinds[usize::from(i % TAKES >= CLEAN) + usize::from(j % TAKES >= CLEAN)];
                let c = dot(&unit[i], &unit[j]);
                if i / TAKES == j / TAKES {
                    kind.same.push(c);
                } else {
                    kind.different.push(c);
                }
            }
        }
        let cells: String = kinds
            .iter_mut()
            .enumerate()
            .map(|(at, kind)| {
                kind.sort();
                by_kind[k][at] = kind.wrong(*level);
                format!(
                    "{:^42}",
                    format!("{:.3} / {:.3} / {:.3}  {:.4}   {:.4}", kind.same[0], quantile(&kind.same, 0.05), quantile(&kind.same, 0.5), by_kind[k][at].0, by_kind[k][at].1)
                )
            })
            .collect();
        println!("{:52}  {cells}", format!("{name}, at {level:.3}"));
    }
    println!();

    // the pairs by the syllables of the word
    println!("pairs by the syllables of the word (takes of one word called unlike / two different words of that many syllables called alike)");
    println!("{:52}  {}", "", (1..=4).map(|s| format!("{:^19}", s)).collect::<String>());
    for (name, set, mean, level) in shown.iter() {
        let unit = units(set, mean);
        let cells: String = (1..=4)
            .map(|s| {
                let of_that_many: Vec<Unit> = (0..WORDS).filter(|&w| syllables[w] == s).flat_map(|w| unit[w * TAKES..(w + 1) * TAKES].iter().cloned()).collect();
                let mut p = Pairs::default();
                p.add(&of_that_many, TAKES);
                p.sort();
                format!("{:^19}", format!("{:.4} / {:.4}", p.wrong(*level).0, p.wrong(*level).1))
            })
            .collect();
        println!("{:52}  {cells}", format!("{name}, at {level:.3}"));
    }
    println!();

    // the lengths of the takes, and likeness with the lengths as a second condition
    let unit = units(&codes, &whole);
    let (mut close, mut alike, mut both, mut pairs, mut same_far, mut same_pairs) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    for i in 0..unit.len() {
        for j in i + 1..unit.len() {
            let ratio = (seconds[i] / seconds[j]).max(seconds[j] / seconds[i]);
            if i / TAKES == j / TAKES {
                same_pairs += 1;
                same_far += usize::from(ratio > 1.3);
            } else {
                pairs += 1;
                let like = dot(&unit[i], &unit[j]) as f64 >= LIKE;
                close += usize::from(ratio <= 1.3);
                alike += usize::from(like);
                both += usize::from(like && ratio <= 1.3);
            }
        }
    }
    let shortest = seconds.iter().cloned().fold(f32::INFINITY, f32::min);
    let longest = seconds.iter().cloned().fold(0.0f32, f32::max);
    println!("the lengths of the takes: {shortest:.2} to {longest:.2} s");
    println!(
        "two takes of one word differ in length by more than 30 % in {:.4} of the pairs; two different words lie within 30 % in {:.4}",
        same_far as f64 / same_pairs as f64,
        close as f64 / pairs as f64
    );
    println!(
        "two different words alike at {LIKE:.1} (the table's mean taken out): {:.4} of the pairs; alike and within 30 % in length: {:.4}",
        alike as f64 / pairs as f64,
        both as f64 / pairs as f64
    );
    println!();

    // a new word against the traces of other words
    let counts = [12, 64];
    println!("a new word against traces of other words (a trace is the mean of a word's 8 takes)");
    println!("{:52}  nearest trace is    like one of 12    like one of 64", "");
    println!("{:52}  another word's      other traces      other traces", "");
    for (name, mean, levels) in [(names[0], ZERO, vec![0.8, 0.9, 0.95]), (names[1], whole, vec![0.5, 0.6, 0.7, 0.8])] {
        let (strange, caught) = against_traces(&codes, &mean, &levels, &counts, &mut rng);
        for (level, row) in levels.iter().zip(&caught) {
            println!("{:52}  {:^17}  {:^16}  {:^16}", format!("{name}, at {level:.2}"), format!("{strange:.4}"), format!("{:.4}", row[0]), format!("{:.4}", row[1]));
        }
    }
    {
        let levels = [0.6, BAND_LIKE, 0.7, 0.8];
        let (strange, caught) = against_traces(&banded, &ZERO, &levels, &counts, &mut band_rng);
        for (level, row) in levels.iter().zip(&caught) {
            println!("{:52}  {:^17}  {:^16}  {:^16}", format!("{}, at {level:.2}", names[3]), format!("{strange:.4}"), format!("{:.4}", row[0]), format!("{:.4}", row[1]));
        }
    }
    {
        let levels = [0.7, 0.75, 0.8, 0.85];
        let (strange, caught) = against_traces(&levelled, &level_mean, &levels, &counts, &mut level_rng);
        for (level, row) in levels.iter().zip(&caught) {
            println!("{:52}  {:^17}  {:^16}  {:^16}", format!("{}, at {level:.2}", names[4]), format!("{strange:.4}"), format!("{:.4}", row[0]), format!("{:.4}", row[1]));
        }
    }
    {
        let levels = [0.5, 0.6, 0.7, KEY_LIKE];
        let (strange, caught) = against_traces(&keys, &ZERO, &levels, &counts, &mut key_rng);
        for (level, row) in levels.iter().zip(&caught) {
            println!("{:52}  {:^17}  {:^16}  {:^16}", format!("{}, at {level:.2}", names[5]), format!("{strange:.4}"), format!("{:.4}", row[0]), format!("{:.4}", row[1]));
        }
    }
    println!();

    // one word said many times in a row, with a mean that stays and with means that follow
    let said = [1, 2, 3, 5, 10, 20, 50, 100];
    println!("one word said n times in a row, then once more: the last take against the trace of the n takes");
    println!("(the share of last takes under the threshold; a mean starts at the table's mean code)");
    println!("{:52}  {}", "n", said.iter().map(|n| format!("{n:>8}")).collect::<String>());
    for level in [0.6, 0.7] {
        for (name, rate) in [("the mean stays", 0.0), ("the mean moves 0.5 % a take", 0.005), ("the mean moves 2 % a take", 0.02)] {
            let cells: String = said.iter().map(|&n| format!("{:>8.4}", 1.0 - at_or_above(&drilled(&codes, &whole, rate, n, &mut rng), level))).collect();
            println!("{:52}  {cells}", format!("{name}, under {level:.1}"));
        }
    }
    for (name, rate) in [("the mean stays", 0.0), ("the mean moves 0.5 % a take", 0.005), ("the mean moves 2 % a take", 0.02)] {
        let cells: String = said.iter().map(|&n| format!("{:>8.3}", quantile(&drilled(&codes, &whole, rate, n, &mut rng), 0.5))).collect();
        println!("{:52}  {cells}", format!("{name}, median cosine"));
    }
    for level in [BAND_LIKE, 0.7] {
        let cells: String = said.iter().map(|&n| format!("{:>8.4}", 1.0 - at_or_above(&drilled(&banded, &ZERO, 0.0, n, &mut band_rng), level))).collect();
        println!("{:52}  {cells}", format!("each band's mean taken out, under {level:.2}"));
    }
    let cells: String = said.iter().map(|&n| format!("{:>8.3}", quantile(&drilled(&banded, &ZERO, 0.0, n, &mut band_rng), 0.5))).collect();
    println!("{:52}  {cells}", "each band's mean taken out, median cosine");
    // the mean code and frame levels taken out: the mean code stays, or follows the takes
    for (name, rate) in [("frame levels too, the mean stays", 0.0), ("frame levels too, the mean moves 0.5 %", 0.005)] {
        let cells: String = said.iter().map(|&n| format!("{:>8.4}", 1.0 - at_or_above(&drilled(&levelled, &level_mean, rate, n, &mut level_rng), LEVEL_LIKE))).collect();
        println!("{:52}  {cells}", format!("{name}, under {LEVEL_LIKE:.2}"));
    }
    let cells: String = said.iter().map(|&n| format!("{:>8.3}", quantile(&drilled(&levelled, &level_mean, 0.0, n, &mut level_rng), 0.5))).collect();
    println!("{:52}  {cells}", "frame levels too, the mean stays, median cosine");
    // each band's mean and each frame's level taken out: no mean to follow
    for level in [0.6, KEY_LIKE] {
        let cells: String = said.iter().map(|&n| format!("{:>8.4}", 1.0 - at_or_above(&drilled(&keys, &ZERO, 0.0, n, &mut key_rng), level))).collect();
        println!("{:52}  {cells}", format!("band means and frame levels out, under {level:.2}"));
    }
    let cells: String = said.iter().map(|&n| format!("{:>8.3}", quantile(&drilled(&keys, &ZERO, 0.0, n, &mut key_rng), 0.5))).collect();
    println!("{:52}  {cells}", "band means and frame levels out, median cosine");
    println!();

    // the repertoire's rule on a stream of a small vocabulary
    let rules = [
        Rule { name: "the cosine of two codes, at 0.8", start: ZERO, rate: 0.0, level: 0.8 },
        Rule { name: "the cosine of two codes, at 0.9", start: ZERO, rate: 0.0, level: 0.9 },
        Rule { name: "the cosine of two codes, at 0.93", start: ZERO, rate: 0.0, level: 0.93 },
        Rule { name: "the table's mean taken out, at 0.6", start: whole, rate: 0.0, level: 0.6 },
        Rule { name: "the table's mean taken out, at 0.7", start: whole, rate: 0.0, level: 0.7 },
        Rule { name: "the table's mean taken out, at 0.8", start: whole, rate: 0.0, level: 0.8 },
        Rule { name: "a mean from zero, 2 % a take, at 0.7", start: ZERO, rate: 0.02, level: 0.7 },
        Rule { name: "a mean from the table's, 2 % a take, at 0.7", start: whole, rate: 0.02, level: 0.7 },
        Rule { name: "a mean from the table's, 0.5 % a take, at 0.7", start: whole, rate: 0.005, level: 0.7 },
    ];
    // the same rule on the codes with each band's mean taken out; its traces are means of those
    let band_rules = [
        Rule { name: "each band's mean taken out, at 0.6", start: ZERO, rate: 0.0, level: 0.6 },
        Rule { name: "each band's mean taken out, at 0.65", start: ZERO, rate: 0.0, level: BAND_LIKE },
        Rule { name: "each band's mean taken out, at 0.7", start: ZERO, rate: 0.0, level: 0.7 },
        Rule { name: "each band's mean taken out, at 0.75", start: ZERO, rate: 0.0, level: 0.75 },
    ];
    // the same rule on the codes with each frame's level taken out. That is the rule on the codes
    // as they are, with the levels taken out of the utterance and of the trace for the comparison
    let level_rules = [
        Rule { name: "the mean code and frame levels taken out, at 0.7", start: level_mean, rate: 0.0, level: 0.7 },
        Rule { name: "the mean code and frame levels taken out, at 0.75", start: level_mean, rate: 0.0, level: 0.75 },
        Rule { name: "the mean code and frame levels taken out, at 0.8", start: level_mean, rate: 0.0, level: 0.8 },
        Rule { name: "the mean code and frame levels taken out, at 0.85", start: level_mean, rate: 0.0, level: 0.85 },
        Rule { name: "frame levels too, the mean moves 0.5 % a take, at 0.8", start: level_mean, rate: 0.005, level: 0.8 },
    ];
    // the same rule on the codes with each band's mean and each frame's level taken out, at unit
    // length: the nursery's rule, whose traces are means of such keys
    let key_rules = [
        Rule { name: "band means and frame levels taken out, at 0.5", start: ZERO, rate: 0.0, level: 0.5 },
        Rule { name: "band means and frame levels taken out, at 0.6", start: ZERO, rate: 0.0, level: 0.6 },
        Rule { name: "band means and frame levels taken out, at 0.7", start: ZERO, rate: 0.0, level: 0.7 },
        Rule { name: "band means and frame levels taken out, at 0.75", start: ZERO, rate: 0.0, level: KEY_LIKE },
        Rule { name: "band means and frame levels taken out, at 0.8", start: ZERO, rate: 0.0, level: 0.8 },
    ];
    for (title, blocks, given) in [
        ("12 words drawn from the table, in random order", false, None),
        ("12 words drawn from the table, one word after the other, 40 hearings each", true, None),
        ("the first 12 rows of `spread`, in random order", false, Some(&order[..12])),
    ] {
        println!("the repertoire's rule on 12 words heard 480 times: {title} (means over 100 streams)");
        println!("{:54}  traces    words with no     hearings in a trace    hearings in their", "");
        println!("{:54}  a word    trace of their own   of another word      word's largest trace", "");
        let row = |rule: &Rule, r: [f64; 4]| println!("{:54}  {:>6.2}    {:^18}   {:^19}    {:^20}", rule.name, r[0], format!("{:.4}", r[1]), format!("{:.4}", r[2]), format!("{:.4}", r[3]));
        for rule in &rules {
            row(rule, repertoire(&codes, rule, 12, given, 480, blocks, 100, &mut rng));
        }
        for rule in &band_rules {
            row(rule, repertoire(&banded, rule, 12, given, 480, blocks, 100, &mut band_rng));
        }
        for rule in &level_rules {
            row(rule, repertoire(&levelled, rule, 12, given, 480, blocks, 100, &mut level_rng));
        }
        for rule in &key_rules {
            row(rule, repertoire(&keys, rule, 12, given, 480, blocks, 100, &mut key_rng));
        }
        println!();
    }
    // a vocabulary of 24 words, for one rule of each measure
    {
        println!("the repertoire's rule on 24 words heard 960 times: 24 words drawn from the table, in random order (means over 50 streams)");
        println!("{:54}  traces    words with no     hearings in a trace    hearings in their", "");
        println!("{:54}  a word    trace of their own   of another word      word's largest trace", "");
        let row = |rule: &Rule, r: [f64; 4]| println!("{:54}  {:>6.2}    {:^18}   {:^19}    {:^20}", rule.name, r[0], format!("{:.4}", r[1]), format!("{:.4}", r[2]), format!("{:.4}", r[3]));
        let mut many_rng = Rng::new(2032);
        for rule in [&rules[0], &rules[2], &rules[4]] {
            row(rule, repertoire(&codes, rule, 24, None, 960, false, 50, &mut many_rng));
        }
        row(&band_rules[1], repertoire(&banded, &band_rules[1], 24, None, 960, false, 50, &mut many_rng));
        for rule in &level_rules[1..4] {
            row(rule, repertoire(&levelled, rule, 24, None, 960, false, 50, &mut many_rng));
        }
        let mut many_key_rng = Rng::new(2034);
        for rule in &key_rules {
            row(rule, repertoire(&keys, rule, 24, None, 960, false, 50, &mut many_key_rng));
        }
        println!();
    }

    // the rows in an order that keeps words apart, against rows drawn at random
    let takes_apart = apart(&codes, &whole);
    let to_trace: Vec<Vec<f64>> = takes_apart.iter().map(|a| traces.iter().map(|t| cosine(a, t)).collect()).collect();
    let of_traces: Vec<Vec<f64>> = traces.iter().map(|a| traces.iter().map(|b| cosine(a, b)).collect()).collect();
    let band_traces = traces_of(&banded, &ZERO);
    let band_to_trace: Vec<Vec<f64>> = banded.iter().map(|a| band_traces.iter().map(|t| cosine(a, t)).collect()).collect();
    let band_of_traces: Vec<Vec<f64>> = band_traces.iter().map(|a| band_traces.iter().map(|b| cosine(a, b)).collect()).collect();
    let level_traces = traces_of(&levelled, &level_mean);
    let level_to_trace: Vec<Vec<f64>> = apart(&levelled, &level_mean).iter().map(|a| level_traces.iter().map(|t| cosine(a, t)).collect()).collect();
    let level_of_traces: Vec<Vec<f64>> = level_traces.iter().map(|a| level_traces.iter().map(|b| cosine(a, b)).collect()).collect();
    let key_traces = traces_of(&keys, &ZERO);
    let key_to_trace: Vec<Vec<f64>> = keys.iter().map(|a| key_traces.iter().map(|t| cosine(a, t)).collect()).collect();
    let key_of_traces: Vec<Vec<f64>> = key_traces.iter().map(|a| key_traces.iter().map(|b| cosine(a, b)).collect()).collect();
    let draws = 200;
    let mut pick = Rng::new(2027);
    // for each n: the first n rows and the drawn rows under each of four measures
    let seen = |rows: &[usize]| {
        [
            among(rows, &to_trace, &of_traces, LIKE),
            among(rows, &band_to_trace, &band_of_traces, BAND_LIKE),
            among(rows, &level_to_trace, &level_of_traces, LEVEL_LIKE),
            among(rows, &key_to_trace, &key_of_traces, KEY_LIKE),
        ]
    };
    let mut lines = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for n in [12, 20, 40, 80, 160] {
        let first = seen(&order[..n]);
        let mut any = [0usize; 4];
        let mut share = [0.0; 4];
        for _ in 0..draws {
            let mut rows: Vec<usize> = (0..WORDS).collect();
            for k in 0..n {
                let p = k + pick.below(rows.len() - k);
                rows.swap(k, p);
            }
            let drawn = seen(&rows[..n]);
            for m in 0..4 {
                any[m] += usize::from(drawn[m].2 > 0.0);
                share[m] += drawn[m].2;
            }
        }
        for m in 0..4 {
            lines[m].push(format!(
                "{n:>4}  {:^18}  {:^20}  {:^18}    {:^20}  {:^20}",
                format!("{:.3}", first[m].0),
                format!("{:.3}", first[m].1),
                format!("{:.4}", first[m].2),
                format!("{:.3}", any[m] as f64 / draws as f64),
                format!("{:.4}", share[m] / draws as f64)
            ));
        }
    }
    println!("words that lie apart: the first n rows of `spread`, against n rows drawn at random ({draws} draws)");
    let spreads = [
        ("the table's mean taken out", LIKE),
        ("each band's mean taken out", BAND_LIKE),
        ("the mean code and frame levels taken out", LEVEL_LIKE),
        ("band means and frame levels taken out", KEY_LIKE),
    ];
    for (m, (what, level)) in spreads.iter().enumerate() {
        println!("{what}: a take is like another word when its cosine to that word's trace is {level:.2} or more");
        println!("{:>4}  {:^60}    {:^42}", "", "the first n rows of `spread`", "n rows at random");
        println!("{:>4}  {:^18}  {:^20}  {:^18}    {:^20}  {:^20}", "n", "largest cosine of", "largest cosine of a", "takes like", "draws with a take", "takes like");
        println!("{:>4}  {:^18}  {:^20}  {:^18}    {:^20}  {:^20}", "", "two traces", "take to a trace", "another word", "like another word", "another word");
        for line in &lines[m] {
            println!("{line}");
        }
    }
    println!("the first 20 rows of `spread`: {}", order[..20].iter().map(|&r| spell(&words[r])).collect::<Vec<_>>().join(" "));
    let mut pairs_of_words: Vec<(f64, usize, usize)> = (0..WORDS).flat_map(|x| (x + 1..WORDS).map(move |y| (x, y))).map(|(x, y)| (of_traces[x][y], x, y)).collect();
    pairs_of_words.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!(
        "the nearest words by the cosine of their traces: {}",
        pairs_of_words[..8].iter().map(|&(c, x, y)| format!("{} / {} {c:.3}", spell(&words[x]), spell(&words[y]))).collect::<Vec<_>>().join(", ")
    );
    for level in [0.6, LIKE, 0.8] {
        let twins = (0..WORDS).filter(|&x| (0..WORDS).any(|y| y != x && of_traces[x][y] >= level)).count();
        println!("words with the trace of another word at {level:.1} or more: {twins} of {WORDS}");
    }
    println!();

    // voices the table does not hold
    println!("voices the table does not hold: the table's first {OTHER_WORDS} words, {OTHER_TAKES} clean takes each, cut by the streaming ear");
    println!("(takes of one word called unlike / two different words called alike, at {LIKE:.1} with a mean taken out, at {matched:.3} for the cosine of two codes,");
    println!(" which calls the same share of the table's different words alike, and at {BAND_LIKE:.2} with each band's mean taken out;");
    println!(" a mean that follows is read after {HEARD} takes of that voice, over {STREAMS} streams;");
    println!(" first column: how far the voice's mean code lies from the table's / from that of the table's voice on these words;");
    println!(" last column: the share of takes whose nearest trace of the table is their word's, with the table's mean taken out /");
    println!(" with the voice's own mean taken out of the takes / with each band's mean taken out)");
    let heads = [
        ["its mean code", "lies"],
        ["the cosine of", "two codes"],
        ["the table's mean", "taken out"],
        ["a mean from the", "table's, 0.5 %"],
        ["a mean from", "zero, 2 %"],
        ["the voice's own", "mean taken out"],
        ["each band's mean", "taken out"],
        ["nearest trace is", "the word's"],
    ];
    for line in 0..2 {
        println!("{:46}{}", "", heads.iter().map(|h| format!("  {:^21}", h[line])).collect::<String>());
    }
    let mut follow_rng = Rng::new(2028);
    let mut level_follow_rng = Rng::new(2031);
    let mut level_lines: Vec<String> = Vec::new();
    let mut first: Option<Code> = None;
    let mut other_keys: Vec<Vec<Vec<f32>>> = Vec::with_capacity(OTHERS.len());
    for (k, other) in OTHERS.iter().enumerate() {
        let mut theirs: Vec<Code> = Vec::with_capacity(OTHER_WORDS * OTHER_TAKES);
        let mut their_keys: Vec<Vec<f32>> = Vec::with_capacity(OTHER_WORDS * OTHER_TAKES);
        for (row, word) in words.iter().enumerate().take(OTHER_WORDS) {
            for t in 0..OTHER_TAKES {
                let mut attempt = 0;
                let (code, full_key) = loop {
                    let seed = (2_000_000 + 100_000 * k + 1000 * row + 10 * t + attempt) as u32;
                    if let Some(heard) = other_take(word, seed, other) {
                        break heard;
                    }
                    attempt += 1;
                    if attempt > 9 {
                        eprintln!("the ear gives no single utterance for \"{}\" in another voice", spell(word));
                        std::process::exit(1);
                    }
                };
                theirs.push(code.map(|v| v as f64));
                their_keys.push(full_key);
            }
        }
        other_keys.push(their_keys);
        let own = mean_of(theirs.iter());
        let base = *first.get_or_insert(own);
        let their_bands: Vec<Code> = theirs.iter().map(|c| band_centred(c).0).collect();
        let under = |set: &[Code], mean: &Code, level: f64| {
            let mut p = Pairs::default();
            p.add(&units(set, mean), OTHER_TAKES);
            p.sort();
            p.wrong(level)
        };
        let mut follow = |start: &Code, rate: f64| {
            let mut p = Pairs::default();
            for _ in 0..STREAMS {
                p.add(&units(&theirs, &running_mean(&theirs, start, rate, &mut follow_rng)), OTHER_TAKES);
            }
            p.sort();
            p.wrong(LIKE)
        };
        // the share of takes whose nearest of the table's traces is their own word's
        let nearest = |set: &[Code], mean: &Code, of_table: &[Code]| {
            let hits = apart(set, mean)
                .iter()
                .enumerate()
                .filter(|(i, a)| {
                    let row = i / OTHER_TAKES;
                    let to_its_word = cosine(a, &of_table[row]);
                    (0..WORDS).all(|o| o == row || cosine(a, &of_table[o]) < to_its_word)
                })
                .count();
            hits as f64 / set.len() as f64
        };
        let pair = |w: (f64, f64)| format!("{:.4} / {:.4}", w.0, w.1);
        let cells = [
            format!("{:.3} / {:.3}", distance(&own, &whole), distance(&own, &base)),
            pair(under(&theirs, &ZERO, matched)),
            pair(under(&theirs, &whole, LIKE)),
            pair(follow(&whole, 0.005)),
            pair(follow(&ZERO, RATE_OF_MEAN)),
            pair(under(&theirs, &own, LIKE)),
            pair(under(&their_bands, &ZERO, BAND_LIKE)),
            format!("{:.3} / {:.3} / {:.3}", nearest(&theirs, &whole, &traces), nearest(&theirs, &own, &traces), nearest(&their_bands, &ZERO, &band_traces)),
        ];
        println!("{:46}{}", other.name, cells.iter().map(|c| format!("  {c:^21}")).collect::<String>());
        // the same voice with the mean code and each frame's level taken out
        let their_levels: Vec<Code> = theirs.iter().map(frame_centred).collect();
        let own_level = frame_centred(&own);
        let mut followed = Pairs::default();
        for _ in 0..STREAMS {
            followed.add(&units(&their_levels, &running_mean(&their_levels, &level_mean, 0.005, &mut level_follow_rng)), OTHER_TAKES);
        }
        followed.sort();
        let their_keys: Vec<Code> = theirs.iter().map(|c| keyed(c).0).collect();
        let cells = [
            pair(under(&their_levels, &level_mean, LEVEL_LIKE)),
            pair(followed.wrong(LEVEL_LIKE)),
            pair(under(&their_levels, &own_level, LEVEL_LIKE)),
            format!("{:.3} / {:.3}", nearest(&their_levels, &level_mean, &level_traces), nearest(&their_levels, &own_level, &level_traces)),
            pair(under(&their_keys, &ZERO, KEY_LIKE)),
            format!("{:.3}", nearest(&their_keys, &ZERO, &key_traces)),
        ];
        level_lines.push(format!("{:46}{}", other.name, cells.iter().map(|c| format!("  {c:^21}")).collect::<String>()));
    }
    println!();
    println!("the same voices with the mean code and each frame's level taken out, at {LEVEL_LIKE:.2}");
    println!("(the mean code is the table's, a mean that starts at the table's and moves 0.5 % a take, read after {HEARD} takes of the voice,");
    println!(" or the voice's own; fourth column: the share of takes whose nearest trace of the table is their word's, with the table's");
    println!(" mean code / with the voice's own mean code taken out of the takes; last two columns: each band's mean and each frame's");
    println!(" level taken out, at {KEY_LIKE:.2}, and the share of takes whose nearest trace of the table is their word's under it)");
    let heads = [
        ["the table's", "mean code"],
        ["a mean from the", "table's, 0.5 %"],
        ["the voice's own", "mean code"],
        ["nearest trace is", "the word's"],
        ["band means and", "frame levels out"],
        ["nearest trace is", "the word's"],
    ];
    for line in 0..2 {
        println!("{:46}{}", "", heads.iter().map(|h| format!("  {:^21}", h[line])).collect::<String>());
    }
    for line in &level_lines {
        println!("{line}");
    }
    println!();

    // one take through two microphones: a constant on each band of the code
    let through_names = [(0, matched), (1, LIKE), (3, BAND_LIKE), (4, LEVEL_LIKE), (5, KEY_LIKE)];
    println!("one take through two microphones: each take of the table against takes through a second microphone, which lays a constant");
    println!("on each band of the code (drawn for each take, uniform with the standard deviation at the head; the code is then brought to");
    println!("mean zero and unit length again). For each: the cosine of a take and the same take through the second microphone, median / 5 %;");
    println!("then takes of one word, one through each microphone, called unlike / two different words, one through each, called alike");
    println!("{:52}  {}", "", OFFSETS.iter().map(|sd| format!("{:^38}", format!("{sd:.2}"))).collect::<String>());
    let mut mic_rng = Rng::new(2035);
    let seconds_through: Vec<Vec<Code>> = OFFSETS
        .iter()
        .map(|&sd| {
            codes
                .iter()
                .map(|c| {
                    let lift: [f64; BANDS] = std::array::from_fn(|_| sd * mic_rng.noise());
                    through(c, &lift)
                })
                .collect()
        })
        .collect();
    for (measure, level) in through_names {
        let first: Vec<Unit> = codes.iter().map(|c| key_under(measure, c, &whole, &level_mean)).collect();
        let cells: String = seconds_through
            .iter()
            .map(|second| {
                let second: Vec<Unit> = second.iter().map(|c| key_under(measure, c, &whole, &level_mean)).collect();
                let mut own: Vec<f32> = first.iter().zip(&second).map(|(a, b)| dot(a, b)).collect();
                own.sort_by(|a, b| a.total_cmp(b));
                let (mut unlike, mut same, mut alike, mut different) = (0usize, 0usize, 0usize, 0usize);
                for (i, a) in first.iter().enumerate() {
                    for (j, b) in second.iter().enumerate() {
                        if i == j {
                            continue;
                        }
                        let c = dot(a, b) as f64;
                        if i / TAKES == j / TAKES {
                            same += 1;
                            unlike += usize::from(c < level);
                        } else {
                            different += 1;
                            alike += usize::from(c >= level);
                        }
                    }
                }
                format!(
                    "{:^38}",
                    format!("{:.3} / {:.3}   {:.4} / {:.4}", quantile(&own, 0.5), quantile(&own, 0.05), unlike as f64 / same as f64, alike as f64 / different as f64)
                )
            })
            .collect();
        println!("{:52}  {cells}", format!("{}, at {level:.3}", names[measure]));
    }
    println!();

    // one draw of a word heard through a flat microphone and through one that colours it
    let coloured_ones = [3, 4, 5, 6, 7, 8];
    let mut flat: Vec<Code> = Vec::new();
    let mut coloured: Vec<Vec<Code>> = vec![Vec::new(); coloured_ones.len()];
    let mut flat_keys: Vec<Vec<f32>> = Vec::new();
    let mut coloured_keys: Vec<Vec<Vec<f32>>> = vec![Vec::new(); coloured_ones.len()];
    for (row, word) in words.iter().enumerate().take(PAIRED_WORDS) {
        for t in 0..PAIRED_TAKES {
            let mut attempt = 0;
            let heard = loop {
                let seed = (3_000_000 + 1000 * row + 10 * t + attempt) as u32;
                let all: Vec<Option<(Unit, Vec<f32>)>> = std::iter::once(0).chain(coloured_ones).map(|k| other_take(word, seed, &OTHERS[k])).collect();
                if all.iter().all(|c| c.is_some()) {
                    break all.into_iter().flatten().collect::<Vec<_>>();
                }
                attempt += 1;
                if attempt > 9 {
                    eprintln!("the ear gives no single utterance for \"{}\" through a microphone", spell(word));
                    std::process::exit(1);
                }
            };
            flat.push(heard[0].0.map(|v| v as f64));
            flat_keys.push(heard[0].1.clone());
            for (k, set) in coloured.iter_mut().enumerate() {
                set.push(heard[k + 1].0.map(|v| v as f64));
                coloured_keys[k].push(heard[k + 1].1.clone());
            }
        }
    }
    println!("one word said once and heard through two microphones: the table's first {PAIRED_WORDS} words, {PAIRED_TAKES} clean takes each, every take");
    println!("heard as it is and through a microphone that lifts or lowers the sound below 1 kHz (the cosine of the two codes under each");
    println!("measure: median / 5 %, then the share of takes under the measure's threshold)");
    println!("{:52}  {}", "", coloured_ones.iter().map(|&k| format!("{:^26}", OTHERS[k].name.trim_start_matches("the table's voice, ").trim_end_matches(" under 1 kHz"))).collect::<String>());
    for (measure, level) in through_names {
        let first: Vec<Unit> = flat.iter().map(|c| key_under(measure, c, &whole, &level_mean)).collect();
        let cells: String = coloured
            .iter()
            .map(|set| {
                let mut own: Vec<f32> = first.iter().zip(set).map(|(a, c)| dot(a, &key_under(measure, c, &whole, &level_mean))).collect();
                own.sort_by(|a, b| a.total_cmp(b));
                format!("{:^26}", format!("{:.3} / {:.3}  {:.4}", quantile(&own, 0.5), quantile(&own, 0.05), 1.0 - at_or_above(&own, level)))
            })
            .collect();
        println!("{:52}  {cells}", format!("{}, at {level:.3}", names[measure]));
    }
    println!();

    // the keys of the sixth measure compared along a warped path
    {
        println!("band means and frame levels taken out, the two keys compared along a warped path. The warped likeness of two keys is one less a");
        println!("quarter of the least sum of squared distances of frames along a path from the first frames of the two keys to their last, a step");
        println!("in one key counted once and a step in both twice, no frame of one key paired with a frame more than the reach from its own");
        println!("place. The straight path gives the cosine (a reach of 0), so a warped likeness is never under the cosine.");
        let levels = [0.7, 0.75, 0.8, 0.85, 0.9];
        println!("{:8}  one word, two takes       two different words        pairs a threshold gets wrong (takes of one word under it / two different words at or above it)", "");
        println!("{:8}  least    5 %   median     median   95 %   most       {}", "", levels.iter().map(|t| format!("{:^19}", format!("{t:.2}"))).collect::<String>());
        let mut ruled = Pairs::default();
        for reach in 0..=3 {
            let mut p = Pairs::default();
            for i in 0..keys.len() {
                for j in i + 1..keys.len() {
                    let c = likeness(&keys[i], &keys[j], reach) as f32;
                    if i / TAKES == j / TAKES {
                        p.same.push(c);
                    } else {
                        p.different.push(c);
                    }
                }
            }
            p.sort();
            println!(
                "reach {reach}   {:.3}  {:.3}  {:.3}      {:.3}  {:.3}  {:.3}      {}",
                p.same[0],
                quantile(&p.same, 0.05),
                quantile(&p.same, 0.5),
                quantile(&p.different, 0.5),
                quantile(&p.different, 0.95),
                p.different[p.different.len() - 1],
                levels.iter().map(|&t| format!("{:^19}", format!("{:.4} / {:.4}", p.wrong(t).0, p.wrong(t).1))).collect::<String>()
            );
            if reach == WARP_REACH {
                ruled = p;
            }
        }
        println!();
        println!("with a reach of {WARP_REACH}: pairs by the syllables of the word (takes of one word called unlike / two different words of that many syllables called alike)");
        println!("{:12}  {}{:^19}", "", (1..=4).map(|s| format!("{:^19}", s)).collect::<String>(), "all");
        let by_syllables: Vec<Pairs> = (1..=4)
            .map(|s| {
                let rows: Vec<usize> = (0..keys.len()).filter(|i| syllables[i / TAKES] == s).collect();
                let mut p = Pairs::default();
                for (n, &i) in rows.iter().enumerate() {
                    for &j in &rows[n + 1..] {
                        let c = likeness(&keys[i], &keys[j], WARP_REACH) as f32;
                        if i / TAKES == j / TAKES {
                            p.same.push(c);
                        } else {
                            p.different.push(c);
                        }
                    }
                }
                p.sort();
                p
            })
            .collect();
        for level in [0.75, WARP_LIKE, 0.85] {
            println!(
                "at {level:<9.2}  {}{:^19}",
                by_syllables.iter().map(|p| format!("{:^19}", format!("{:.4} / {:.4}", p.wrong(level).0, p.wrong(level).1))).collect::<String>(),
                format!("{:.4} / {:.4}", ruled.wrong(level).0, ruled.wrong(level).1)
            );
        }
        println!();
        let mut warp_rng = Rng::new(2036);
        let trace_levels = [0.75, WARP_LIKE, 0.85];
        let counts = [12, 64];
        let (strange, caught) = against_traces_by(&keys, &ZERO, &trace_levels, &counts, &mut warp_rng, WARP_REACH);
        println!("with a reach of {WARP_REACH}: a new word against the traces of other words (a trace: the mean of the keys of a word's {TAKES} takes)");
        println!("the nearest trace of a take, its own word's trace made of its other {} takes, is another word's: {strange:.4}", TAKES - 1);
        println!("{:12}  like one of 12 traces   like one of 64 traces", "");
        for (level, row) in trace_levels.iter().zip(&caught) {
            println!("at {level:<9.2}  {:^21}   {:^21}", format!("{:.4}", row[0]), format!("{:.4}", row[1]));
        }
        println!();
        println!("with a reach of {WARP_REACH}: the repertoire's rule on 24 words heard 960 times, 24 words drawn from the table, in random order (means over 50 streams)");
        println!("{:12}  traces    words with no     hearings in a trace    hearings in their", "");
        println!("{:12}  a word    trace of their own   of another word      word's largest trace", "");
        for level in [0.75, WARP_LIKE, 0.85] {
            let rule = Rule { name: "", start: ZERO, rate: 0.0, level };
            let r = repertoire_by(&keys, &rule, 24, None, 960, false, 50, &mut warp_rng, WARP_REACH);
            println!("at {level:<9.2}  {:>6.2}    {:^18}   {:^19}    {:^20}", r[0], format!("{:.4}", r[1]), format!("{:.4}", r[2]), format!("{:.4}", r[3]));
        }
        println!();
        // a constant on each band goes out with the band's mean: the key stays as it is
        let moved = seconds_through
            .iter()
            .flat_map(|second| second.iter().zip(&codes))
            .map(|(second, first)| {
                let (a, b) = (keyed(second).0, keyed(first).0);
                (0..WIDTH).map(|i| (a[i] - b[i]).abs()).fold(0.0, f64::max)
            })
            .fold(0.0, f64::max);
        println!("through a second microphone that lays a constant on each band the key of a take stays as it is (the largest difference of one");
        println!("value of a key over the takes above: {moved:.1e}), so its numbers are those of one microphone. One word said once and heard");
        println!("through a microphone that lifts or lowers the sound below 1 kHz, as above, with a reach of {WARP_REACH}: the warped likeness of the two");
        println!("keys, median / 5 %, then the share of takes under {WARP_LIKE:.2}");
        let first: Vec<Code> = flat.iter().map(|c| keyed(c).0).collect();
        let cells: String = coloured
            .iter()
            .map(|set| {
                let mut own: Vec<f32> = first.iter().zip(set).map(|(a, c)| warped(a, &keyed(c).0, WARP_REACH) as f32).collect();
                own.sort_by(|a, b| a.total_cmp(b));
                format!("{:^26}", format!("{:.3} / {:.3}  {:.4}", quantile(&own, 0.5), quantile(&own, 0.05), 1.0 - at_or_above(&own, WARP_LIKE)))
            })
            .collect();
        println!("{:12}  {}", "", coloured_ones.iter().map(|&k| format!("{:^26}", OTHERS[k].name.trim_start_matches("the table's voice, ").trim_end_matches(" under 1 kHz"))).collect::<String>());
        println!("{:12}  {cells}", "");
        println!();
        println!(
            "the warped rule: an utterance is like an earlier one when the warped likeness of their keys, with a reach of {WARP_REACH}, is {WARP_LIKE:.1} or more. A key"
        );
        println!("is the code with each band's mean over its {FRAMES} frames and each frame's level (the mean of its {BANDS} values) taken out, at unit length.");
        println!(
            "Of the pairs of takes of one word it calls {:.4} unlike, and of the pairs of takes of two different words it calls {:.4} alike.",
            ruled.wrong(WARP_LIKE).0,
            ruled.wrong(WARP_LIKE).1
        );
        println!(
            "The nursery's rule, the cosine of the two keys with a threshold of {KEY_LIKE:.2}, gives {:.4} and {:.4}.",
            measures[5].wrong(KEY_LIKE).0,
            measures[5].wrong(KEY_LIKE).1
        );
        println!();
    }

    // the key at the ear's own frame rate
    {
        let n = full_keys.len();
        let clean = |i: usize| i % TAKES < CLEAN;
        // the pairs of the table under a likeness: all of them, then by the rooms of the two
        // takes (both clean, one of each, both in a room), then by the syllables of the word
        // (words of 1 to 4 syllables: every pair, then the pairs of two takes in a room)
        let gather = |like: &dyn Fn(usize, usize) -> f32| -> Vec<Pairs> {
            let mut sets: Vec<Pairs> = (0..12).map(|_| Pairs::default()).collect();
            for i in 0..n {
                for j in i + 1..n {
                    let c = like(i, j);
                    let same = i / TAKES == j / TAKES;
                    let rooms = usize::from(!clean(i)) + usize::from(!clean(j));
                    let (s, t) = (syllables[i / TAKES], syllables[j / TAKES]);
                    let of_syllables = if s == t && (1..=4).contains(&s) { [Some(3 + s), (rooms == 2).then_some(7 + s)] } else { [None, None] };
                    for set in [Some(0), Some(1 + rooms)].into_iter().chain(of_syllables).flatten() {
                        if same {
                            sets[set].same.push(c);
                        } else {
                            sets[set].different.push(c);
                        }
                    }
                }
            }
            sets.iter_mut().for_each(Pairs::sort);
            sets
        };
        let sets = gather(&|i, j| square[i * n + j]);
        let all = &sets[0];
        let (mut work_sum, mut work_most) = (0usize, 0usize);
        for i in 0..n {
            for j in i + 1..n {
                let work = key::work(key_frames[i], key_frames[j]);
                work_sum += work;
                work_most = work_most.max(work);
            }
        }
        println!("the key at the ear's own frame rate (`key::key`): the frames of an utterance with {} frames of the stream before and after the ear's cut,", key::MARGIN);
        println!("{} or more of them pooled into one so that a key holds {} frames at the most, each band floored {} nats under the pooled frame's loudest.", key::POOL, key::MOST, key::FLOOR);
        println!("A frame of a key has {} values: 13 cosine terms over the bands and their differences, each term's mean over the key taken out.", key::WIDTH);
        println!("`key::likeness` is one less half the least mean cost of a path through the pairs of frames of two keys; a frame may lie up to {} % of the", key::REACH / 10);
        println!("length from its partner, and the path may leave out up to {} % of a key and {} frames at each end.", key::ENDS / 10, key::SPARE);
        println!(
            "a key of the table: {:.1} frames at the mean, {} at the least, {} at the most; keys.bin holds {} bytes and alike.bin {} bytes;",
            key_frames.iter().sum::<usize>() as f64 / n as f64,
            key_frames.iter().min().unwrap(),
            key_frames.iter().max().unwrap(),
            key_bytes.len(),
            alike_bytes.len()
        );
        println!("one comparison makes {:.0} multiplications at the mean and {work_most} at the most", work_sum as f64 / (n * (n - 1) / 2) as f64);
        let levels = [0.65, 0.7, FULL_LIKE, 0.8, 0.85, 0.9];
        println!("{:30}  one word, two takes       two different words        pairs a level gets wrong (takes of one word under it / two different words at or above it)", "");
        println!("{:30}  least    5 %   median     median   95 %   most       {}", "", levels.iter().map(|t| format!("{:^19}", format!("{t:.2}"))).collect::<String>());
        let line = |name: &str, p: &Pairs| {
            println!(
                "{name:30}  {:.3}  {:.3}  {:.3}      {:.3}  {:.3}  {:.3}      {}",
                p.same[0],
                quantile(&p.same, 0.05),
                quantile(&p.same, 0.5),
                quantile(&p.different, 0.5),
                quantile(&p.different, 0.95),
                p.different[p.different.len() - 1],
                levels.iter().map(|&t| format!("{:^19}", format!("{:.4} / {:.4}", p.wrong(t).0, p.wrong(t).1))).collect::<String>()
            );
        };
        let names = [
            "all pairs",
            "two clean takes",
            "a clean take and one in a room",
            "two takes in a room",
            "words of 1 syllable",
            "words of 2 syllables",
            "words of 3 syllables",
            "words of 4 syllables",
            "1 syllable, two in a room",
            "2 syllables, two in a room",
            "3 syllables, two in a room",
            "4 syllables, two in a room",
        ];
        for (name, p) in names.iter().zip(&sets) {
            line(name, p);
        }
        let point = (300..1000)
            .map(|k| k as f64 / 1000.0)
            .min_by(|a, b| (all.wrong(*a).0 - all.wrong(*a).1).abs().total_cmp(&(all.wrong(*b).0 - all.wrong(*b).1).abs()))
            .unwrap();
        println!("the level at which as large a share of the pairs of one word is called unlike as of the pairs of two words alike: {point:.3}, where the shares are {:.4} and {:.4}", all.wrong(point).0, all.wrong(point).1);
        println!("the same pairs under the nursery's rule, the cosine of two 16-frame keys:");
        let unit_keys: Vec<Unit> = keys.iter().map(|k| k.map(|v| v as f32)).collect();
        for (name, p) in names.iter().zip(&gather(&|i, j| dot(&unit_keys[i], &unit_keys[j]))) {
            line(name, p);
        }
        println!();

        // words that lie apart under the key
        println!("words that lie apart under the key: the first n rows of `spread` in keys.json, against the first n rows of `spread` in words.json and n rows");
        println!("drawn at random (the largest likeness of two takes of two different words, then the share of such pairs of takes at {FULL_LIKE:.2} or more and at 0.85 or more)");
        let mut key_rng = Rng::new(2041);
        let among = |rows: &[usize]| -> (f64, f64, f64) {
            let mut likes: Vec<f32> = Vec::new();
            for (k, &x) in rows.iter().enumerate() {
                for &y in &rows[k + 1..] {
                    for i in x * TAKES..(x + 1) * TAKES {
                        likes.extend((y * TAKES..(y + 1) * TAKES).map(|j| square[i * n + j]));
                    }
                }
            }
            likes.sort_by(|a, b| a.total_cmp(b));
            (likes[likes.len() - 1] as f64, at_or_above(&likes, FULL_LIKE), at_or_above(&likes, 0.85))
        };
        println!("{:>4}  {:^30}  {:^30}  {:^30}", "n", "by the key", "by the code", "at random, the mean of 20 draws");
        for count in [12, 14, 24, 64] {
            let mut drawn = (0.0, 0.0, 0.0);
            for _ in 0..20 {
                let mut rows: Vec<usize> = (0..WORDS).collect();
                for k in 0..count {
                    let pick = k + key_rng.below(WORDS - k);
                    rows.swap(k, pick);
                }
                let got = among(&rows[..count]);
                drawn = (drawn.0 + got.0 / 20.0, drawn.1 + got.1 / 20.0, drawn.2 + got.2 / 20.0);
            }
            let cell = |v: (f64, f64, f64)| format!("{:^30}", format!("{:.3}  {:.4}  {:.4}", v.0, v.1, v.2));
            println!("{count:>4}  {}  {}  {}", cell(among(&key_order[..count])), cell(among(&order[..count])), cell(drawn));
        }
        println!("the first 20 rows of `spread` in keys.json: {}", key_order[..20].iter().map(|&r| spell(&words[r])).collect::<Vec<_>>().join(" "));
        println!();

        let trace_levels = [f64::NEG_INFINITY, 0.65, 0.7, 0.725, FULL_LIKE, 0.775, 0.8, 0.825, 0.85, 0.875, 0.9];
        println!("one take against the kept takes of words, the nearest counting: 1, 2 or 4 takes of each word kept as its trace, each other take of those");
        println!("words heard once; a stranger is a take of a word that has no trace (taken as its own word / as another word / strangers taken, at each");
        println!("level; with no level every take goes to its nearest trace)");
        for (what, vocabulary, given, next, trials) in [
            ("14 words drawn from the table", 14, None, false, 200),
            ("the first 14 rows of `spread` in keys.json; the strangers are drawn from the other rows", 14, Some(&key_order[..]), false, 200),
            ("the first 14 rows of `spread` in keys.json; the strangers are the next 14 rows", 14, Some(&key_order[..]), true, 200),
            ("the first 14 rows of `spread` in words.json; the strangers are the next 14 rows", 14, Some(&order[..]), true, 200),
            ("64 words drawn from the table", 64, None, false, 50),
            ("the first 64 rows of `spread` in keys.json; the strangers are drawn from the other rows", 64, Some(&key_order[..]), false, 50),
            ("the first 64 rows of `spread` in keys.json; the strangers are the next 64 rows", 64, Some(&key_order[..]), true, 50),
            ("the first 64 rows of `spread` in words.json; the strangers are the next 64 rows", 64, Some(&order[..]), true, 50),
        ] {
            let cells: Vec<Vec<[f64; 3]>> = KEPT.iter().map(|&kept| against_takes(&square, vocabulary, given, next, kept, &trace_levels, trials, &mut key_rng)).collect();
            println!("{what}");
            println!("{:12}  {}", "", KEPT.iter().map(|k| format!("{:^28}", format!("{k} kept"))).collect::<String>());
            for (l, level) in trace_levels.iter().enumerate() {
                let name = if level.is_finite() { format!("at {level:.3}") } else { "no level".to_string() };
                println!("{name:12}  {}", cells.iter().map(|c| format!("{:^28}", format!("{:.4} / {:.4} / {:.4}", c[l][0], c[l][1], c[l][2]))).collect::<String>());
            }
        }
        println!();

        println!("a repertoire of kept takes on a stream: 24 words, each of their {TAKES} takes heard once in a drawn order ({} hearings). An utterance joins the", 24 * TAKES);
        println!("trace that holds the nearest kept take at the level or more, a trace keeps the last takes that joined it, and an utterance like no kept");
        println!("take begins a trace (traces a word / words with no trace of their own / hearings in a trace of another word / hearings in their word's");
        println!("largest trace; means over 50 streams)");
        for (what, given) in [("24 words drawn from the table", None), ("the first 24 rows of `spread` in keys.json", Some(&key_order[..])), ("the first 24 rows of `spread` in words.json", Some(&order[..]))] {
            println!("{what}");
            println!("{:12}  {}", "", KEPT.iter().map(|k| format!("{:^36}", format!("{k} kept"))).collect::<String>());
            for level in [0.7, 0.725, FULL_LIKE, 0.775, 0.8, 0.825, 0.85, 0.875, 0.9] {
                let cells: String = KEPT
                    .iter()
                    .map(|&kept| {
                        let r = repertoire_of_takes(&square, level, kept, 24, given, 50, &mut key_rng);
                        format!("{:^36}", format!("{:.2} / {:.4} / {:.4} / {:.4}", r[0], r[1], r[2], r[3]))
                    })
                    .collect();
                println!("{:12}  {cells}", format!("at {level:.3}"));
            }
        }
        let by_cosine = repertoire_by(&keys, &Rule { name: "", start: ZERO, rate: 0.0, level: KEY_LIKE }, 24, None, 24 * TAKES, false, 50, &mut key_rng, 0);
        let by_warp = repertoire_by(&keys, &Rule { name: "", start: ZERO, rate: 0.0, level: WARP_LIKE }, 24, None, 24 * TAKES, false, 50, &mut key_rng, WARP_REACH);
        println!("for comparison, a trace the mean of what joined it and a take drawn at random at each of as many hearings: the cosine of two 16-frame keys at");
        println!(
            "{KEY_LIKE:.2} gives {:.2} / {:.4} / {:.4} / {:.4}, and their warped likeness with a reach of {WARP_REACH} at {WARP_LIKE:.1} gives {:.2} / {:.4} / {:.4} / {:.4}",
            by_cosine[0], by_cosine[1], by_cosine[2], by_cosine[3], by_warp[0], by_warp[1], by_warp[2], by_warp[3]
        );
        println!();

        println!("one word said once and heard through two microphones, as above: the likeness of the two keys, median / 5 %, then the share of takes under {FULL_LIKE:.2}.");
        println!("A constant on each band of every frame, which is what a microphone with another response lays on the frames, goes out with the means of the");
        println!("terms and moves no value of a key whose bands lie above the floor (a test of the crate holds this); these microphones also move the place");
        println!("where the ear cuts and the bands that lie at the floor.");
        let cells: String = coloured_keys
            .iter()
            .map(|set| {
                let mut own: Vec<f32> = flat_keys.iter().zip(set).map(|(a, b)| key::likeness(a, b) as f32).collect();
                own.sort_by(|a, b| a.total_cmp(b));
                format!("{:^26}", format!("{:.3} / {:.3}  {:.4}", quantile(&own, 0.5), quantile(&own, 0.05), 1.0 - at_or_above(&own, FULL_LIKE)))
            })
            .collect();
        println!("{:12}  {}", "", coloured_ones.iter().map(|&k| format!("{:^26}", OTHERS[k].name.trim_start_matches("the table's voice, ").trim_end_matches(" under 1 kHz"))).collect::<String>());
        println!("{:12}  {cells}", "");
        println!();

        println!("voices the table does not hold: the table's first {OTHER_WORDS} words, {OTHER_TAKES} clean takes each (takes of one word called unlike / two different words called");
        println!("alike at {FULL_LIKE:.2}: two takes in that voice, then one take in that voice and one take of the table)");
        for (k, theirs) in other_keys.iter().enumerate().take(3) {
            let (mut within, mut across) = (Pairs::default(), Pairs::default());
            for i in 0..theirs.len() {
                for j in i + 1..theirs.len() {
                    let c = key::likeness(&theirs[i], &theirs[j]) as f32;
                    if i / OTHER_TAKES == j / OTHER_TAKES {
                        within.same.push(c);
                    } else {
                        within.different.push(c);
                    }
                }
                for j in 0..OTHER_WORDS * TAKES {
                    let c = key::likeness(&theirs[i], &full_keys[j]) as f32;
                    if i / OTHER_TAKES == j / TAKES {
                        across.same.push(c);
                    } else {
                        across.different.push(c);
                    }
                }
            }
            within.sort();
            across.sort();
            println!(
                "{:46}  {:^19}  {:^19}",
                OTHERS[k].name,
                format!("{:.4} / {:.4}", within.wrong(FULL_LIKE).0, within.wrong(FULL_LIKE).1),
                format!("{:.4} / {:.4}", across.wrong(FULL_LIKE).0, across.wrong(FULL_LIKE).1)
            );
        }
        println!();
        println!(
            "at {FULL_LIKE:.2}: of the pairs of takes of one word the likeness of two keys calls {:.4} unlike, and of the pairs of takes of two different words {:.4} alike.",
            all.wrong(FULL_LIKE).0,
            all.wrong(FULL_LIKE).1
        );
        println!(
            "The nursery's rule, the cosine of two 16-frame keys with a threshold of {KEY_LIKE:.2}, gives {:.4} and {:.4}.",
            measures[5].wrong(KEY_LIKE).0,
            measures[5].wrong(KEY_LIKE).1
        );
        println!();
    }

    // what a voice is given when a code is sounded again from what is left of it
    let band_depth = band_norms.iter().sum::<f64>() / band_norms.len() as f64;
    let mean_depth = apart_norms.iter().sum::<f64>() / apart_norms.len() as f64;
    // by bands: the table's level of each band, the same in every frame, plus the unit code
    let by_bands = |unit: &Code| -> Code { std::array::from_fn(|i| bands[i % BANDS].0 + band_depth * unit[i]) };
    // by the mean code: the table's mean code plus the unit code
    let by_mean = |unit: &Code| -> Code { std::array::from_fn(|i| whole[i] + mean_depth * unit[i]) };
    let unit_length = |c: &Code| -> Code {
        let norm = distance(c, &ZERO).max(1e-12);
        c.map(|v| v / norm)
    };
    let centred: Vec<Code> = takes_apart.iter().map(unit_length).collect();
    // by frame levels: the table's mean code, which holds the table's level of each frame, plus
    // the unit code
    let level_depth = level_norms.iter().sum::<f64>() / level_norms.len() as f64;
    let by_levels = |unit: &Code| -> Code { std::array::from_fn(|i| whole[i] + level_depth * unit[i]) };
    let level_units: Vec<Code> = apart(&levelled, &level_mean).iter().map(unit_length).collect();
    println!("what a voice is given when a code is sounded again from what is left of it: the cosine of a take's code as the ear gave it");
    println!("and the code the voice is given (mean, 5 %, least over the takes; then mean, least by the syllables of the word)");
    println!("by bands: the table's level of each band plus {band_depth:.4} times the take with each band's mean taken out, at unit length");
    println!("by the mean code: the table's mean code plus {mean_depth:.4} times the take with that mean taken out, at unit length");
    println!("by the mean code and frame levels: the table's mean code plus {level_depth:.4} times the take with that mean and each frame's level taken out, at unit length");
    println!("{:36}  {:^24}{}", "", "all takes", (1..=4).map(|s| format!("{:^18}", format!("{s} syllables"))).collect::<String>());
    for (name, given) in [
        ("by bands", banded.iter().map(&by_bands).collect::<Vec<Code>>()),
        ("by the mean code", centred.iter().map(&by_mean).collect::<Vec<Code>>()),
        ("by the mean code and frame levels", level_units.iter().map(&by_levels).collect::<Vec<Code>>()),
    ] {
        let near: Vec<f32> = given.iter().zip(&codes).map(|(g, c)| cosine(g, c) as f32).collect();
        let mut sorted = near.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let by_syllables: String = (1..=4)
            .map(|s| {
                let v: Vec<f64> = near.iter().enumerate().filter(|(i, _)| syllables[i / TAKES] == s).map(|(_, &c)| c as f64).collect();
                format!("{:^18}", format!("{:.3}, {:.3}", v.iter().sum::<f64>() / v.len() as f64, v.iter().cloned().fold(f64::INFINITY, f64::min)))
            })
            .collect();
        println!(
            "{name:36}  {:^24}{by_syllables}",
            format!("{:.3}, {:.3}, {:.3}", near.iter().map(|&c| c as f64).sum::<f64>() / near.len() as f64, quantile(&sorted, 0.05), sorted[0])
        );
    }
    // a word's trace sounded again, against the mean codes of the words as the ear gives them
    let word_means: Vec<Code> = codes.chunks(TAKES).map(|takes| mean_of(takes.iter())).collect();
    let its_own = |given: &[Code]| {
        (0..WORDS)
            .filter(|&w| {
                let to_its_word = cosine(&given[w], &word_means[w]);
                (0..WORDS).all(|o| o == w || cosine(&given[w], &word_means[o]) < to_its_word)
            })
            .count()
    };
    let band_given: Vec<Code> = band_traces.iter().map(|t| by_bands(&unit_length(t))).collect();
    let mean_given: Vec<Code> = traces_of(&centred, &ZERO).iter().map(|t| by_mean(&unit_length(t))).collect();
    let level_given: Vec<Code> = traces_of(&level_units, &ZERO).iter().map(|t| by_levels(&unit_length(t))).collect();
    println!(
        "a word's trace sounded again is nearer to that word's mean code than to the mean code of any other word: by bands {} of {WORDS}, by the mean code {} of {WORDS}, by the mean code and frame levels {} of {WORDS}",
        its_own(&band_given),
        its_own(&mean_given),
        its_own(&level_given)
    );
    println!();

    println!("with a mean code taken out: the cosine of the two codes, each with the table's mean code and then each frame's level taken");
    println!(
        "out, with a threshold of {LEVEL_LIKE:.1} calls {:.4} of the pairs of takes of one word unlike and {:.4} of the pairs of two different words alike.",
        measures[4].wrong(LEVEL_LIKE).0,
        measures[4].wrong(LEVEL_LIKE).1
    );
    println!(
        "Of two clean takes the shares are {:.4} and {:.4}, of two takes in a room {:.4} and {:.4}, of a clean take and a take in a room {:.4} and {:.4}.",
        by_kind[5][0].0, by_kind[5][0].1, by_kind[5][2].0, by_kind[5][2].1, by_kind[5][1].0, by_kind[5][1].1
    );
    println!(
        "With the table's mean code alone taken out and a threshold of {LIKE:.1} the shares over all pairs are {:.4} and {:.4},",
        measures[1].wrong(LIKE).0,
        measures[1].wrong(LIKE).1
    );
    println!(
        "and with each band's mean taken out and a threshold of {BAND_LIKE:.2} they are {:.4} and {:.4}.",
        measures[3].wrong(BAND_LIKE).0,
        measures[3].wrong(BAND_LIKE).1
    );
    Ok(())
}
