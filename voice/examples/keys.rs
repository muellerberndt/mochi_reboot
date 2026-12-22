//! Keys at the ear's own frame rate, compared along a warped path with open ends.
//!
//!     cargo run --release --example keys -- <heard_dir> <out_dir> <rules_file> [--edge] [--threads N] [--write]
//!                                           [--across N] [--many N]
//!
//! `<heard_dir>` holds `clips.tsv`, `frames.tsv`, `frames.bin` and `keys.bin` as
//! `examples/clips.rs` writes them: the utterances the ear cut from recorded clips, each with
//! its own log-mel frames and the key the ear handed over. No sound is read and none is written.
//!
//! A rule makes a key from an utterance's frames and compares two keys. `<rules_file>` holds one
//! rule a line: a name, then settings as `name=value`. A line that begins with `#` is passed
//! over. The settings and their values when a line leaves them out:
//!
//!     margin=0   frames of the stream kept before and after the ear's cut
//!     pool=1     frames of 10 ms pooled into one frame of the key (their mean)
//!     floor=8    nats under a frame's loudest band at which a band is floored; 0 for no floor
//!     terms=12   cosine terms of a frame kept after the first; 12 is every one
//!     first=0    the weight of the first cosine term, which is the frame's level; 0 leaves it out
//!     spread=0   1 divides each term by its spread over the utterance
//!     delta=0    the weight of the differences of neighbouring frames beside the terms; 0 for none
//!     unit=0     1 puts each frame at unit length; 0 puts the key's mean squared frame at 1
//!     reach=0.2  the share of the length a frame may lie from its partner (read to a thousandth)
//!     ends=0.1   the share of a key's length the path may leave out at each end (the same)
//!     skip=0     frames the path may leave out at each end beside that share
//!     mean=0     what is taken out of each term: 0 its mean over the utterance, 1 nothing, 2 its
//!                mean over the speaker's other utterances, 3 a mean that moves through the
//!                speaker's utterances in their order
//!     rate=0.1   the share of the way that moving mean goes to each utterance's mean
//!     lift=0     L puts the weight 1 + L/2 sin(pi k / L) on term k; 0 for none
//!     tilt=0     a puts the weight k to the power a on term k; 0 for none
//!     mask=-1    c floors each band c nats above the room's level in that band (the mean of
//!                the 10 frames of the stream before the ear's cut and the 10 after); below 0
//!                for no such floor
//!     sub=0      a takes a times the room's power out of each band's power, and `left` times
//!     left=0.3   the room's power is the least that stays; 0 takes nothing out
//!     cap=0      the most a pair of frames may cost; 0 for no cap
//!     step=0     the share by which a step in one key alone costs more than its distance
//!     lib=0      1 takes the key and the likeness of the crate (`key::key`, `key::likeness`)
//!                and passes over every other setting; 2 takes the key the ear handed over
//!                with the utterance (`keys.bin`) and the likeness of the crate
//!
//! A key's frame is the frame's cosine terms over its 13 bands with a mean taken out of each
//! term. With every term after the first kept and the first left out, the
//! distance of two frames is the distance of the two frames of band levels with each band's
//! mean over the utterance and each frame's level taken out: the cosine terms turn those 13
//! values and keep every distance.
//!
//! The likeness of two keys is one less half the least mean cost of a path: the squared
//! distance of two frames at each step, a step in one key counted once and a step in both
//! twice, the sum divided by the steps so counted. The path may begin up to `ends` of a key's
//! length inside either key and end as far inside. For two keys of one length on the straight
//! path this is the cosine of the two keys.
//!
//! For each rule the utterances of one speaker are compared pair by pair, and a line gives:
//! the pairs of one word and of two words (speakers with `MANY` utterances or more), the level
//! where as many pairs of one word fall under as pairs of two words stand at or above it with
//! that share, the share of pairs of one word called unlike at the level that calls two words
//! alike in 0.02, 0.01, 0.005 and 0.002 of pairs, the share of utterances whose nearest other
//! utterance of the speaker is a take of their word (of those that have such a take), and the
//! multiplications of one comparison at the mean and at the most.
//!
//! With `--write`, `<out_dir>/<rule>.bin` holds the likeness of every pair of each speaker's
//! utterances (a square of little-endian `f32` a speaker, in the order of `<out_dir>/index.tsv`,
//! which names for each speaker the lines of `frames.tsv` compared). `check/keys.py` reads them.
//! `--edge` takes the utterances an end of the clip cuts as well.
//!
//! With `--across N` the pairs are of two speakers: `N` utterances of every word are drawn from
//! the speakers with `MANY` utterances or more and every pair by two speakers is compared. The
//! line of a rule is followed by the shares of pairs of one word called unlike and of two
//! words called alike at the levels of `LEVELS`. `--many N` sets `MANY`.

use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use mochi_voice::key::{key, likeness, work, MARGIN, WIDTH};
use mochi_voice::mel::{Frame, BANDS};
use mochi_voice::rng::Rng;

/// Utterances a speaker needs for the pairs that are counted.
const MANY: usize = 20;
/// A likeness falls into one of these, from -1 to 1.
const BINS: usize = 2000;
/// Nats above digital silence under which a room counts as digital silence.
const SILENT: f64 = 1.5;
/// The levels the pairs of two speakers are counted at.
const LEVELS: [f64; 7] = [0.65, 0.675, 0.7, 0.725, 0.75, 0.775, 0.8];

#[derive(Clone, Debug)]
struct Rule {
    name: String,
    margin: usize,
    pool: usize,
    floor: f32,
    terms: usize,
    first: f32,
    spread: bool,
    delta: f32,
    unit: bool,
    /// The reach and the open ends, in thousandths of the length.
    reach: usize,
    ends: usize,
    skip: usize,
    mean: usize,
    rate: f32,
    lift: f32,
    tilt: f32,
    mask: f32,
    cap: f32,
    step: f32,
    sub: f32,
    left: f32,
    lib: usize,
}

impl Rule {
    fn parse(line: &str) -> Rule {
        let mut parts = line.split_whitespace();
        let name = parts.next().unwrap_or("rule").to_string();
        let mut rule = Rule { name, margin: 0, pool: 1, floor: 8.0, terms: 12, first: 0.0, spread: false, delta: 0.0, unit: false, reach: 200, ends: 100, skip: 0, mean: 0, rate: 0.1, lift: 0.0, tilt: 0.0, mask: -1.0, cap: 0.0, step: 0.0, sub: 0.0, left: 0.3, lib: 0 };
        for part in parts {
            let (key, value) = part.split_once('=').unwrap_or_else(|| panic!("no value in {part}"));
            let number: f32 = value.parse().unwrap_or_else(|_| panic!("no number in {part}"));
            match key {
                "margin" => rule.margin = number as usize,
                "pool" => rule.pool = (number as usize).max(1),
                "floor" => rule.floor = number,
                "terms" => rule.terms = (number as usize).clamp(1, BANDS - 1),
                "first" => rule.first = number,
                "spread" => rule.spread = number != 0.0,
                "delta" => rule.delta = number,
                "unit" => rule.unit = number != 0.0,
                "reach" => rule.reach = (number * 1000.0).round() as usize,
                "ends" => rule.ends = (number * 1000.0).round() as usize,
                "skip" => rule.skip = number as usize,
                "mean" => rule.mean = number as usize,
                "rate" => rule.rate = number,
                "lift" => rule.lift = number,
                "tilt" => rule.tilt = number,
                "mask" => rule.mask = number,
                "cap" => rule.cap = number,
                "step" => rule.step = number,
                "sub" => rule.sub = number,
                "left" => rule.left = number,
                "lib" => rule.lib = number as usize,
                _ => panic!("no setting {key}"),
            }
        }
        rule
    }

    /// Values of a frame of the key.
    fn width(&self) -> usize {
        if self.lib != 0 {
            return WIDTH;
        }
        (self.terms + usize::from(self.first != 0.0)) * if self.delta != 0.0 { 2 } else { 1 }
    }
}

/// A key: `n` frames of `w` values.
struct Key {
    n: usize,
    w: usize,
    v: Vec<f32>,
}

/// The cosine terms of 13 values: row `k` gives term `k`, the rows at unit length and at right
/// angles to one another.
fn cosines() -> [[f32; BANDS]; BANDS] {
    let mut out = [[0.0; BANDS]; BANDS];
    for (k, row) in out.iter_mut().enumerate() {
        let scale = if k == 0 { (1.0 / BANDS as f64).sqrt() } else { (2.0 / BANDS as f64).sqrt() };
        for (b, v) in row.iter_mut().enumerate() {
            *v = (scale * (std::f64::consts::PI * k as f64 * (b as f64 + 0.5) / BANDS as f64).cos()) as f32;
        }
    }
    out
}

/// The cosine terms of one utterance's frames before anything is taken out: `frames` holds its
/// log-mel frames, 13 values each, with `before` frames of the stream ahead of the ear's cut
/// and `after` behind it. Gives the frames of the key and their terms, frame after frame.
fn terms_of(rule: &Rule, table: &[[f32; BANDS]; BANDS], frames: &[f32], before: usize, after: usize) -> (usize, Vec<f32>) {
    let all = frames.len() / BANDS;
    let from = before - rule.margin.min(before);
    let to = all - after + rule.margin.min(after);
    let leads = usize::from(rule.first != 0.0);
    let own = rule.terms + leads;
    let mut v = Vec::with_capacity(((to - from) / rule.pool + 1) * own);
    // the room's level in each band, from the frames kept around the ear's cut
    let mut room = [f32::NEG_INFINITY; BANDS];
    let mut noise = [0.0f32; BANDS];
    if (rule.mask >= 0.0 || rule.sub > 0.0) && before + after > 0 {
        for b in 0..BANDS {
            let around = (0..before).chain(all - after..all).map(|f| frames[f * BANDS + b]).sum::<f32>() / (before + after) as f32;
            if rule.mask >= 0.0 {
                room[b] = around + rule.mask;
            }
            if rule.sub > 0.0 {
                noise[b] = around.exp();
            }
        }
    }
    // one band of one frame of the stream, with the room taken out of it
    let band = |f: usize, b: usize| -> f32 {
        let x = frames[f * BANDS + b];
        let x = if rule.sub > 0.0 { (x.exp() - rule.sub * noise[b]).max(rule.left * noise[b]).max(1e-12).ln() } else { x };
        x.max(room[b])
    };
    let weight = |term: usize| -> f32 {
        if term == 0 {
            return rule.first;
        }
        let lift = if rule.lift > 0.0 { 1.0 + 0.5 * rule.lift * (std::f32::consts::PI * term as f32 / rule.lift).sin() } else { 1.0 };
        let tilt = if rule.tilt != 0.0 { (term as f32).powf(rule.tilt) } else { 1.0 };
        lift * tilt
    };
    let mut at = from;
    while at < to {
        // one frame of the key: the mean of `pool` frames, floored
        let end = (at + rule.pool).min(to);
        let mut frame = [0.0f32; BANDS];
        for f in at..end {
            for b in 0..BANDS {
                frame[b] += band(f, b);
            }
        }
        let count = (end - at) as f32;
        let mut top = f32::NEG_INFINITY;
        for x in frame.iter_mut() {
            *x /= count;
            top = top.max(*x);
        }
        if rule.floor > 0.0 {
            for x in frame.iter_mut() {
                *x = x.max(top - rule.floor);
            }
        }
        for k in 0..own {
            let term = if leads == 1 { k } else { k + 1 };
            let mut sum = 0.0f32;
            for b in 0..BANDS {
                sum += table[term][b] * frame[b];
            }
            v.push(sum * weight(term));
        }
        at = end;
    }
    (v.len() / own, v)
}

/// Each term's mean over the frames of `terms_of`.
fn means_of(own: usize, terms: &[f32]) -> Vec<f64> {
    let n = (terms.len() / own).max(1) as f64;
    (0..own).map(|k| terms.iter().skip(k).step_by(own).map(|&x| x as f64).sum::<f64>() / n).collect()
}

/// The key from the terms of `terms_of`, with `out` taken from each term.
fn key_of(rule: &Rule, n: usize, terms: &[f32], out: &[f64]) -> Key {
    let own = rule.terms + usize::from(rule.first != 0.0);
    let w = rule.width();
    let mut v = vec![0.0f32; n * w];
    for t in 0..n {
        for k in 0..own {
            v[t * w + k] = (terms[t * own + k] as f64 - out[k]) as f32;
        }
    }
    if rule.spread {
        for k in 0..own {
            let spread = ((0..n).map(|t| (v[t * w + k] as f64).powi(2)).sum::<f64>() / n.max(1) as f64).sqrt();
            if spread > 1e-6 {
                for t in 0..n {
                    v[t * w + k] /= spread as f32;
                }
            }
        }
    }
    if rule.delta != 0.0 {
        // the differences of neighbouring frames: the slope over the two frames each side
        let at = |t: isize, k: usize| v[(t.clamp(0, n as isize - 1) as usize) * w + k];
        let mut slopes = vec![0.0f32; n * own];
        for t in 0..n as isize {
            for k in 0..own {
                slopes[t as usize * own + k] = (at(t + 1, k) - at(t - 1, k) + 2.0 * (at(t + 2, k) - at(t - 2, k))) / 10.0;
            }
        }
        let terms: f64 = (0..n).flat_map(|t| v[t * w..t * w + own].iter()).map(|a| (*a as f64).powi(2)).sum();
        let moves: f64 = slopes.iter().map(|a| (*a as f64).powi(2)).sum();
        let scale = if moves > 1e-12 { rule.delta as f64 * (terms / moves).sqrt() } else { 0.0 };
        for t in 0..n {
            for k in 0..own {
                v[t * w + own + k] = (slopes[t * own + k] as f64 * scale) as f32;
            }
        }
    }
    if rule.unit {
        for t in 0..n {
            let norm = v[t * w..(t + 1) * w].iter().map(|a| (*a as f64).powi(2)).sum::<f64>().sqrt();
            if norm > 1e-9 {
                for a in v[t * w..(t + 1) * w].iter_mut() {
                    *a /= norm as f32;
                }
            }
        }
    } else {
        let mean = (v.iter().map(|a| (*a as f64).powi(2)).sum::<f64>() / n.max(1) as f64).sqrt();
        if mean > 1e-9 {
            for a in v.iter_mut() {
                *a /= mean as f32;
            }
        }
    }
    Key { n, w, v }
}

/// The keys of one speaker's utterances under a rule, in the order of that speaker's lines.
/// What is taken out of each term (`rule.mean`): 0 its mean over the utterance, 1 nothing, 2
/// its mean over the speaker's other utterances (the mean of their means), 3 a mean that moves:
/// it starts at the first utterance's mean and goes `rule.rate` of the way to each later
/// utterance's mean before that utterance's key is made.
fn keys_of(rule: &Rule, table: &[[f32; BANDS]; BANDS], frames: &[f32], ear_keys: &[f32], heard: &[Heard]) -> Vec<Key> {
    if rule.lib == 2 {
        return heard.iter().map(|h| Key { n: h.key_frames, w: WIDTH, v: ear_keys[h.key_at * WIDTH..(h.key_at + h.key_frames) * WIDTH].to_vec() }).collect();
    }
    if rule.lib != 0 {
        return heard
            .iter()
            .map(|h| {
                let (from, to) = (h.at + h.before - MARGIN.min(h.before), h.at + h.frames - h.after + MARGIN.min(h.after));
                let own: Vec<Frame> = (from..to).map(|f| std::array::from_fn(|b| frames[f * BANDS + b] as f64)).collect();
                let v = key(&own);
                Key { n: v.len() / WIDTH, w: WIDTH, v }
            })
            .collect();
    }
    let own = rule.terms + usize::from(rule.first != 0.0);
    let terms: Vec<(usize, Vec<f32>)> = heard.iter().map(|h| terms_of(rule, table, &frames[h.at * BANDS..(h.at + h.frames) * BANDS], h.before, h.after)).collect();
    let means: Vec<Vec<f64>> = terms.iter().map(|(_, t)| means_of(own, t)).collect();
    let sum: Vec<f64> = (0..own).map(|k| means.iter().map(|m| m[k]).sum()).collect();
    let mut moving: Vec<f64> = means.first().cloned().unwrap_or_default();
    terms
        .iter()
        .enumerate()
        .map(|(u, (n, t))| {
            let out: Vec<f64> = match rule.mean {
                1 => vec![0.0; own],
                2 if heard.len() > 1 => (0..own).map(|k| (sum[k] - means[u][k]) / (heard.len() - 1) as f64).collect(),
                3 => {
                    for k in 0..own {
                        moving[k] += rule.rate as f64 * (means[u][k] - moving[k]);
                    }
                    moving.clone()
                }
                _ => means[u].clone(),
            };
            key_of(rule, *n, t, &out)
        })
        .collect()
}

#[derive(Default)]
struct Scratch {
    prev: Vec<f32>,
    cur: Vec<f32>,
    prev_from: Vec<u32>,
    cur_from: Vec<u32>,
}

/// The likeness of two keys along the warped path with open ends, and the pairs of frames
/// compared on the way. Frame `i` of `a` and frame `j` of `b` may be partners when
/// `|i (m - 1) - j (n - 1)|` is at most `reach (n - 1) (m - 1)`, or at most the larger of
/// `n - 1` and `m - 1` where that is more: one frame of the longer key. The result is the same
/// with the two keys changed over.
fn warped(a: &Key, b: &Key, rule: &Rule, s: &mut Scratch) -> (f32, usize) {
    let (n, m, w) = (a.n, b.n, a.w);
    if n == 0 || m == 0 {
        return (0.0, 0);
    }
    let inf = f32::INFINITY;
    for row in [&mut s.prev, &mut s.cur] {
        row.clear();
        row.resize(m, inf);
    }
    for row in [&mut s.prev_from, &mut s.cur_from] {
        row.clear();
        row.resize(m, 0);
    }
    let open_a = (rule.ends * n / 1000 + rule.skip).min(n - 1);
    let open_b = (rule.ends * m / 1000 + rule.skip).min(m - 1);
    let (across, along) = ((n - 1) as i64, (m - 1) as i64);
    let wide = (rule.reach as i64 * across * along / 1000).max(across.max(along));
    let (mut best, mut cells) = (inf, 0);
    for i in 0..n {
        let (low, high) = if n > 1 {
            let centre = i as i64 * along;
            // the least j with j (n - 1) >= centre - wide, the most with j (n - 1) <= centre + wide
            (((centre - wide + across - 1).div_euclid(across)).max(0) as usize, ((centre + wide).div_euclid(across)).min(along) as usize)
        } else {
            (0, m - 1)
        };
        s.cur.iter_mut().for_each(|c| *c = inf);
        let x = &a.v[i * w..(i + 1) * w];
        for j in low..=high {
            let y = &b.v[j * w..(j + 1) * w];
            let mut d = 0.0f32;
            for k in 0..w {
                let t = x[k] - y[k];
                d += t * t;
            }
            if rule.cap > 0.0 {
                d = d.min(rule.cap);
            }
            let alone = d * (1.0 + rule.step);
            cells += 1;
            // the least cost of a path to this pair; of two paths at one cost the one that began earlier
            let (mut cost, mut from) = (inf, u32::MAX);
            let mut offer = |c: f32, f: u32| {
                if c < cost || (c == cost && f < from) {
                    cost = c;
                    from = f;
                }
            };
            if (j == 0 && i <= open_a) || (i == 0 && j <= open_b) {
                offer(2.0 * d, (i + j) as u32);
            }
            if i > 0 {
                if j > 0 {
                    offer(s.prev[j - 1] + 2.0 * d, s.prev_from[j - 1]);
                }
                offer(s.prev[j] + alone, s.prev_from[j]);
            }
            if j > 0 {
                offer(s.cur[j - 1] + alone, s.cur_from[j - 1]);
            }
            s.cur[j] = cost;
            s.cur_from[j] = from;
            if cost < inf && ((i == n - 1 && j + open_b >= m - 1) || (j == m - 1 && i + open_a >= n - 1)) {
                let steps = (i + j + 2) as f32 - from as f32;
                best = best.min(cost / steps);
            }
        }
        std::mem::swap(&mut s.prev, &mut s.cur);
        std::mem::swap(&mut s.prev_from, &mut s.cur_from);
    }
    ((1.0 - 0.5 * best).max(-1.0), cells)
}

/// One utterance the ear cut from a clip.
struct Heard {
    word: usize,
    whole: bool,
    /// Where its frames begin in `frames.bin`, in frames, and how many there are.
    at: usize,
    frames: usize,
    before: usize,
    after: usize,
    /// Its line in `frames.tsv`, from 0.
    line: usize,
    /// Where the key the ear handed over begins in `keys.bin`, in frames of a key, and how many
    /// there are.
    key_at: usize,
    key_frames: usize,
}

struct Speaker {
    name: String,
    /// Utterances heard as one or edge outside a room of digital silence.
    heard: Vec<Heard>,
}

fn bin_of(likeness: f32) -> usize {
    (((likeness as f64 + 1.0) * (BINS as f64 / 2.0)) as isize).clamp(0, BINS as isize - 1) as usize
}

/// The level where as many pairs of one word fall under as pairs of two words stand at or
/// above, with the share of pairs of one word under it.
fn level_point(same: &[u64], other: &[u64]) -> (f64, f64) {
    let (all_same, all_other) = (same.iter().sum::<u64>().max(1) as f64, other.iter().sum::<u64>().max(1) as f64);
    let mut under = 0u64;
    let mut over: u64 = other.iter().sum();
    for k in 0..=BINS {
        if under as f64 / all_same >= over as f64 / all_other {
            return (-1.0 + 2.0 * k as f64 / BINS as f64, under as f64 / all_same);
        }
        if k < BINS {
            under += same[k];
            over -= other[k];
        }
    }
    (1.0, 1.0)
}

/// The lowest level at which two words are called alike in `share` of pairs or fewer, and the
/// share of pairs of one word under it.
fn matched(same: &[u64], other: &[u64], share: f64) -> (f64, f64) {
    let (all_same, all_other) = (same.iter().sum::<u64>().max(1) as f64, other.iter().sum::<u64>().max(1) as f64);
    let mut under = 0u64;
    let mut over: u64 = other.iter().sum();
    for k in 0..=BINS {
        if over as f64 / all_other <= share {
            return (-1.0 + 2.0 * k as f64 / BINS as f64, under as f64 / all_same);
        }
        if k < BINS {
            under += same[k];
            over -= other[k];
        }
    }
    (1.0, 1.0)
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut plain: Vec<&str> = Vec::new();
    let (mut edge, mut write, mut threads) = (false, false, 1usize);
    let (mut across, mut many) = (0usize, MANY);
    let mut k = 0;
    while k < args.len() {
        match args[k].as_str() {
            "--edge" => edge = true,
            "--write" => write = true,
            "--threads" => {
                k += 1;
                threads = args.get(k).and_then(|v| v.parse().ok()).unwrap_or(1).max(1);
            }
            "--across" => {
                k += 1;
                across = args.get(k).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "--many" => {
                k += 1;
                many = args.get(k).and_then(|v| v.parse().ok()).unwrap_or(MANY);
            }
            other => plain.push(other),
        }
        k += 1;
    }
    if plain.len() != 3 {
        eprintln!("usage: keys <heard_dir> <out_dir> <rules_file> [--edge] [--threads N] [--write] [--across N] [--many N]");
        std::process::exit(2);
    }
    let (from, to) = (Path::new(plain[0]), Path::new(plain[1]));
    fs::create_dir_all(to)?;
    let rules: Vec<Rule> = fs::read_to_string(plain[2])?.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(Rule::parse).collect();

    // the utterances, speaker by speaker
    let clips = fs::read_to_string(from.join("clips.tsv"))?;
    let spans = fs::read_to_string(from.join("frames.tsv"))?;
    let mut spans = spans.lines().skip(1);
    let mut words: Vec<String> = clips.lines().skip(1).filter_map(|l| l.split('\t').nth(1)).map(str::to_string).collect();
    words.sort();
    words.dedup();
    let mut speakers: Vec<Speaker> = Vec::new();
    let (mut at, mut line, mut key_at) = (0usize, 0usize, 0usize);
    for row in clips.lines().skip(1) {
        let cells: Vec<&str> = row.split('\t').collect();
        if cells[4] != "one" && cells[4] != "edge" {
            continue;
        }
        let span: Vec<usize> = spans.next().expect("a line of frames.tsv for every utterance").split('\t').map(|v| v.parse().expect("a count")).collect();
        let all = span[0] + span[1] + span[2];
        let key_frames = span.get(3).copied().unwrap_or(0);
        let room: f64 = cells[7].parse().expect("the room's level");
        if room > SILENT {
            if speakers.last().map_or(true, |s| s.name != cells[0]) {
                speakers.push(Speaker { name: cells[0].to_string(), heard: Vec::new() });
            }
            let word = words.binary_search_by(|w| w.as_str().cmp(cells[1])).expect("a word");
            let heard = Heard { word, whole: cells[4] == "one", at, frames: all, before: span[1], after: span[2], line, key_at, key_frames };
            speakers.last_mut().expect("a speaker").heard.push(heard);
        }
        at += all;
        key_at += key_frames;
        line += 1;
    }
    let bytes = fs::read(from.join("frames.bin"))?;
    assert_eq!(bytes.len(), at * BANDS * 4, "frames.bin holds the frames frames.tsv counts");
    let frames: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    drop(bytes);
    // the keys the ear handed over, for a rule that takes them
    let ear_keys: Vec<f32> = if rules.iter().any(|r| r.lib == 2) {
        let bytes = fs::read(from.join("keys.bin"))?;
        assert_eq!(bytes.len(), key_at * WIDTH * 4, "keys.bin holds the frames of the keys frames.tsv counts");
        bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect()
    } else {
        Vec::new()
    };

    // the utterances compared, by speaker
    let taken: Vec<Vec<usize>> = speakers.iter().map(|s| (0..s.heard.len()).filter(|&u| s.heard[u].whole || edge).collect()).collect();
    if write {
        let mut index = BufWriter::new(fs::File::create(to.join("index.tsv"))?);
        writeln!(index, "speaker\tutterances\tlines")?;
        for (s, rows) in speakers.iter().zip(&taken) {
            let lines: Vec<String> = rows.iter().map(|&u| s.heard[u].line.to_string()).collect();
            writeln!(index, "{}\t{}\t{}", s.name, rows.len(), lines.join(","))?;
        }
    }
    let count: usize = taken.iter().map(Vec::len).sum();
    println!("{} utterances of {} speakers are compared, {} rules, {} threads", count, taken.iter().filter(|t| !t.is_empty()).count(), rules.len(), threads);
    println!("rule | pairs of one word, of two words | level point: level, share | one word unlike where two words are alike in 0.02, 0.01, 0.005, 0.002 of pairs: level share | nearest is a take of the word | multiplications: mean, most");

    let table = cosines();
    if across > 0 {
        // utterances of every word, drawn from the speakers with `many` or more
        let mut rng = Rng::new(1);
        let mut by_word: Vec<Vec<(usize, usize)>> = vec![Vec::new(); words.len()];
        for (s, speaker) in speakers.iter().enumerate() {
            if speaker.heard.len() >= many {
                for &u in &taken[s] {
                    by_word[speaker.heard[u].word].push((s, u));
                }
            }
        }
        let mut drawn: Vec<(usize, usize)> = Vec::new();
        for list in by_word.iter_mut() {
            for i in (1..list.len()).rev() {
                list.swap(i, rng.below(i + 1));
            }
            drawn.extend(list.iter().take(across));
        }
        drawn.sort();
        println!("{} utterances are drawn, {} a word at the most; each pair is by two speakers", drawn.len(), across);
        for rule in &rules {
            let mut keys: Vec<Key> = Vec::with_capacity(drawn.len());
            let mut at = 0;
            while at < drawn.len() {
                let s = drawn[at].0;
                let mut every = keys_of(rule, &table, &frames, &ear_keys, &speakers[s].heard);
                while at < drawn.len() && drawn[at].0 == s {
                    keys.push(std::mem::replace(&mut every[drawn[at].1], Key { n: 0, w: 0, v: Vec::new() }));
                    at += 1;
                }
            }
            let next = AtomicUsize::new(0);
            let run = |_: usize| {
                let mut scratch = Scratch::default();
                let (mut same, mut other) = (vec![0u64; BINS], vec![0u64; BINS]);
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= drawn.len() {
                        break;
                    }
                    for j in i + 1..drawn.len() {
                        if drawn[i].0 == drawn[j].0 {
                            continue;
                        }
                        let value = if rule.lib != 0 { likeness(&keys[i].v, &keys[j].v) as f32 } else { warped(&keys[i], &keys[j], rule, &mut scratch).0 };
                        let word = |d: (usize, usize)| speakers[d.0].heard[d.1].word;
                        let hist = if word(drawn[i]) == word(drawn[j]) { &mut same } else { &mut other };
                        hist[bin_of(value)] += 1;
                    }
                }
                (same, other)
            };
            let run = &run;
            let (mut same, mut other) = (vec![0u64; BINS], vec![0u64; BINS]);
            std::thread::scope(|scope| {
                let handles: Vec<_> = (0..threads).map(|t| scope.spawn(move || run(t))).collect();
                for handle in handles {
                    let (a, b) = handle.join().expect("a worker");
                    for k in 0..BINS {
                        same[k] += a[k];
                        other[k] += b[k];
                    }
                }
            });
            let (level, share) = level_point(&same, &other);
            let at: Vec<String> = [0.02, 0.01, 0.005, 0.002].iter().map(|&q| matched(&same, &other, q)).map(|(l, u)| format!("{l:.3} {u:.4}")).collect();
            println!("{} | {} {} | {:.3} {:.4} | {}", rule.name, same.iter().sum::<u64>(), other.iter().sum::<u64>(), level, share, at.join(" | "));
            let (all_same, all_other) = (same.iter().sum::<u64>().max(1) as f64, other.iter().sum::<u64>().max(1) as f64);
            let shares: Vec<String> = LEVELS
                .iter()
                .map(|&l| {
                    let k = ((l + 1.0) * (BINS as f64 / 2.0)).round() as usize;
                    format!("{:.3}: {:.4}/{:.4}", l, same[..k].iter().sum::<u64>() as f64 / all_same, other[k..].iter().sum::<u64>() as f64 / all_other)
                })
                .collect();
            println!("  one word unlike / two words alike at {}", shares.join("  "));
            std::io::stdout().flush()?;
        }
        return Ok(());
    }
    for rule in &rules {
        let next = AtomicUsize::new(0);
        let run = |_: usize| {
            let mut scratch = Scratch::default();
            let mut done: Vec<(usize, Vec<f32>, u64, u64)> = Vec::new();
            loop {
                let s = next.fetch_add(1, Ordering::Relaxed);
                if s >= speakers.len() {
                    break;
                }
                let rows = &taken[s];
                let every = keys_of(rule, &table, &frames, &ear_keys, &speakers[s].heard);
                let keys: Vec<&Key> = rows.iter().map(|&u| &every[u]).collect();
                let n = rows.len();
                let mut square = vec![1.0f32; n * n];
                let (mut cells, mut most) = (0u64, 0u64);
                for i in 0..n {
                    for j in i + 1..n {
                        let (likeness, c) = if rule.lib != 0 {
                            (likeness(&keys[i].v, &keys[j].v) as f32, work(keys[i].n, keys[j].n) / WIDTH)
                        } else {
                            warped(keys[i], keys[j], rule, &mut scratch)
                        };
                        square[i * n + j] = likeness;
                        square[j * n + i] = likeness;
                        cells += c as u64;
                        most = most.max(c as u64);
                    }
                }
                done.push((s, square, cells, most));
            }
            done
        };
        let run = &run;
        let mut squares: Vec<(usize, Vec<f32>, u64, u64)> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..threads).map(|t| scope.spawn(move || run(t))).collect();
            handles.into_iter().flat_map(|h| h.join().expect("a worker")).collect()
        });
        squares.sort_by_key(|q| q.0);

        let (mut same, mut other) = (vec![0u64; BINS], vec![0u64; BINS]);
        let (mut asked, mut right) = (0u64, 0u64);
        let (mut cells, mut most, mut pairs) = (0u64, 0u64, 0u64);
        for (s, square, c, m) in &squares {
            let rows = &taken[*s];
            let n = rows.len();
            cells += c;
            most = most.max(*m);
            pairs += (n * n.saturating_sub(1) / 2) as u64;
            if speakers[*s].heard.len() < many {
                continue;
            }
            let word = |i: usize| speakers[*s].heard[rows[i]].word;
            for i in 0..n {
                let mut nearest = (f32::NEG_INFINITY, usize::MAX);
                let mut has = false;
                for j in 0..n {
                    if j == i {
                        continue;
                    }
                    has |= word(j) == word(i);
                    if square[i * n + j] > nearest.0 {
                        nearest = (square[i * n + j], j);
                    }
                    if j > i {
                        let hist = if word(i) == word(j) { &mut same } else { &mut other };
                        hist[bin_of(square[i * n + j])] += 1;
                    }
                }
                if has {
                    asked += 1;
                    right += u64::from(word(nearest.1) == word(i));
                }
            }
        }
        let (level, share) = level_point(&same, &other);
        let at: Vec<String> = [0.02, 0.01, 0.005, 0.002].iter().map(|&q| matched(&same, &other, q)).map(|(l, u)| format!("{l:.3} {u:.4}")).collect();
        println!(
            "{} | {} {} | {:.3} {:.4} | {} | {:.4} | {:.0} {}",
            rule.name,
            same.iter().sum::<u64>(),
            other.iter().sum::<u64>(),
            level,
            share,
            at.join(" | "),
            right as f64 / asked.max(1) as f64,
            cells as f64 / pairs.max(1) as f64 * rule.width() as f64,
            most * rule.width() as u64
        );
        std::io::stdout().flush()?;
        if write {
            let mut out = BufWriter::new(fs::File::create(to.join(format!("{}.bin", rule.name)))?);
            for (_, square, _, _) in &squares {
                out.write_all(&square.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>())?;
            }
            out.flush()?;
        }
    }
    Ok(())
}
