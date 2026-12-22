//! The key of an utterance: what a word memory compares.
//!
//! The ear's code spreads an utterance over 16 frames, whatever its length, and two takes of
//! one word that the ear cut a little apart land on different frames. A key keeps the
//! utterance at the ear's own frame rate, and `likeness` lays two keys on one another along a
//! path that may stretch either key and leave out the ends.
//!
//! `key` takes the utterance's log-mel frames (10 ms each, 13 bands) with `MARGIN` frames of
//! the stream before and after the ear's cut, and gives frames of `WIDTH` values:
//!
//! 1. `POOL` frames or more are pooled into one, so that a key has `MOST` frames at the most;
//! 2. each band of a pooled frame is floored `FLOOR` nats under the frame's loudest band: a
//!    band with next to no sound in it counts the same in a silent clip and in a room;
//! 3. each pooled frame is turned into its 13 cosine terms over the bands; the first term, the
//!    frame's level, gets the weight `LEVEL`, and term `k` after it the weight `sqrt(k)`;
//! 4. each term's mean over the frames is taken out: a level laid on a band, which is what a
//!    microphone or a voice lays on every frame alike, moves no value of a key whose bands all
//!    lie above the floor;
//! 5. beside the 13 terms stand their differences (the slope over two frames each side), scaled
//!    so that their squares sum to `MOVES * MOVES` of the terms' squares;
//! 6. the whole is scaled so that the mean square of a frame is 1.
//!
//! `likeness` is one less half the mean cost of the best path through the pairs of frames of
//! two keys: the squared distance of the two frames at each step, a step in one key counted
//! once and a step in both twice, the sum divided by the steps so counted. Frame `i` of one key
//! (of `n`) and frame `j` of the other (of `m`) may be partners when
//! `|i (m - 1) - j (n - 1)|` is at most `REACH / 1000` of `(n - 1) (m - 1)`, or one frame of
//! the longer key where that is more. The path may begin up to `ENDS / 1000` of a key's length
//! and `SPARE` frames inside either key and end as far inside: the frames of the stream kept
//! around the ear's cut are among them, and so is a part of the word that one take lacks. Each
//! pair of frames keeps the path of least cost to it (of two at one cost the one that began
//! earlier), and of the pairs a path may end at, the one with the least mean cost counts.
//!
//! The likeness of a key and itself is 1, and it is the same with the two keys changed over.
//! Two keys of one length on the straight path through all their frames give the cosine of the
//! two keys. A path that begins inside a key is divided by fewer steps, so the likeness of two
//! keys of one length can lie a little under their cosine.

use crate::mel::{Frame, BANDS};

/// Frames of the stream kept before and after the ear's cut for a key.
pub const MARGIN: usize = 4;
/// Frames of 10 ms pooled into one frame of a key, at the least.
pub const POOL: usize = 2;
/// The most frames of a key: a longer utterance pools more frames into one.
pub const MOST: usize = 50;
/// Values of a frame of a key: 13 terms and their 13 differences.
pub const WIDTH: usize = 2 * BANDS;
/// Nats under a pooled frame's loudest band at which its bands are floored.
pub const FLOOR: f64 = 12.0;
/// The weight of the first term, the frame's level.
pub const LEVEL: f64 = 0.3;
/// The size of the differences beside the terms.
pub const MOVES: f64 = 0.7;
/// The share of the length a frame may lie from its partner, in thousandths.
pub const REACH: usize = 500;
/// The share of a key's length a path may leave out at each end, in thousandths.
pub const ENDS: usize = 100;
/// Frames of a key a path may leave out at each end beside that share: the frames that
/// `MARGIN` frames of the stream make at a pool of `POOL`.
pub const SPARE: usize = 2;

/// The weight of cosine term `k` and its value on band `b`: the terms are at unit length and at
/// right angles to one another before the weights.
fn term(k: usize, b: usize) -> f64 {
    let angle = std::f64::consts::PI * k as f64 * (b as f64 + 0.5) / BANDS as f64;
    if k == 0 {
        LEVEL * (1.0 / BANDS as f64).sqrt()
    } else {
        (k as f64).sqrt() * (2.0 / BANDS as f64).sqrt() * angle.cos()
    }
}

/// Frames of 10 ms pooled into one frame of the key of an utterance of `frames` frames.
pub fn pool_of(frames: usize) -> usize {
    POOL.max(frames.div_ceil(MOST))
}

/// The key of an utterance from its log-mel frames, the kept frames of the stream before and
/// after it among them: `WIDTH` values a frame, frame after frame. No frames, or a value that
/// is not finite, give an empty key.
pub fn key(frames: &[Frame]) -> Vec<f32> {
    if frames.is_empty() || frames.iter().flatten().any(|v| !v.is_finite()) {
        return Vec::new();
    }
    let pool = pool_of(frames.len());
    let n = frames.len().div_ceil(pool);
    let mut table = [[0.0f64; BANDS]; BANDS];
    for (k, row) in table.iter_mut().enumerate() {
        for (b, v) in row.iter_mut().enumerate() {
            *v = term(k, b);
        }
    }
    // the terms of each pooled frame
    let mut terms = vec![[0.0f64; BANDS]; n];
    for (t, group) in frames.chunks(pool).enumerate() {
        let mut mean = [0.0f64; BANDS];
        for frame in group {
            for b in 0..BANDS {
                mean[b] += frame[b] / group.len() as f64;
            }
        }
        let top = mean.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        for v in mean.iter_mut() {
            *v = v.max(top - FLOOR);
        }
        for k in 0..BANDS {
            terms[t][k] = (0..BANDS).map(|b| table[k][b] * mean[b]).sum();
        }
    }
    // each term's mean over the frames out
    for k in 0..BANDS {
        let mean = terms.iter().map(|f| f[k]).sum::<f64>() / n as f64;
        for f in terms.iter_mut() {
            f[k] -= mean;
        }
    }
    // the differences: the slope over two frames each side, the ends held
    let at = |t: isize, k: usize| terms[t.clamp(0, n as isize - 1) as usize][k];
    let mut moves = vec![[0.0f64; BANDS]; n];
    for t in 0..n as isize {
        for k in 0..BANDS {
            moves[t as usize][k] = (at(t + 1, k) - at(t - 1, k) + 2.0 * (at(t + 2, k) - at(t - 2, k))) / 10.0;
        }
    }
    let square = |x: &[[f64; BANDS]]| x.iter().flatten().map(|v| v * v).sum::<f64>();
    let (steady, moving) = (square(&terms), square(&moves));
    let beside = if moving > 1e-12 { MOVES * (steady / moving).sqrt() } else { 0.0 };
    let whole = (steady + beside * beside * moving) / n as f64;
    let scale = if whole > 1e-18 { 1.0 / whole.sqrt() } else { 0.0 };
    let mut out = Vec::with_capacity(n * WIDTH);
    for t in 0..n {
        out.extend(terms[t].iter().map(|v| (v * scale) as f32));
        out.extend(moves[t].iter().map(|v| (v * beside * scale) as f32));
    }
    out
}

/// The likeness of two keys: 1 for a key and itself, about 0 for two keys with nothing in
/// common, never under -1. An empty key is like nothing: 0.
pub fn likeness(a: &[f32], b: &[f32]) -> f64 {
    let (n, m) = (a.len() / WIDTH, b.len() / WIDTH);
    if n == 0 || m == 0 {
        return 0.0;
    }
    let open_a = (ENDS * n / 1000 + SPARE).min(n - 1);
    let open_b = (ENDS * m / 1000 + SPARE).min(m - 1);
    let (across, along) = ((n - 1) as i64, (m - 1) as i64);
    let wide = (REACH as i64 * across * along / 1000).max(across.max(along));
    let inf = f64::INFINITY;
    // the least cost of a path to each pair of the row before and of this row, and where that
    // path began (its frame of `a` plus its frame of `b`)
    let (mut before, mut row) = (vec![inf; m], vec![inf; m]);
    let (mut before_from, mut row_from) = (vec![0usize; m], vec![0usize; m]);
    let mut best = inf;
    for i in 0..n {
        let (low, high) = if n > 1 {
            let centre = i as i64 * along;
            ((centre - wide + across - 1).div_euclid(across).max(0) as usize, (centre + wide).div_euclid(across).min(along) as usize)
        } else {
            (0, m - 1)
        };
        row.iter_mut().for_each(|c| *c = inf);
        let x = &a[i * WIDTH..(i + 1) * WIDTH];
        for j in low..=high {
            let y = &b[j * WIDTH..(j + 1) * WIDTH];
            let d: f64 = x.iter().zip(y).map(|(&p, &q)| (p as f64 - q as f64) * (p as f64 - q as f64)).sum();
            // of two paths at one cost the one that began earlier
            let (mut cost, mut from) = (inf, usize::MAX);
            let mut offer = |c: f64, f: usize| {
                if c < cost || (c == cost && f < from) {
                    cost = c;
                    from = f;
                }
            };
            if (j == 0 && i <= open_a) || (i == 0 && j <= open_b) {
                offer(2.0 * d, i + j);
            }
            if i > 0 {
                if j > 0 {
                    offer(before[j - 1] + 2.0 * d, before_from[j - 1]);
                }
                offer(before[j] + d, before_from[j]);
            }
            if j > 0 {
                offer(row[j - 1] + d, row_from[j - 1]);
            }
            row[j] = cost;
            row_from[j] = from;
            if cost < inf && ((i == n - 1 && j + open_b >= m - 1) || (j == m - 1 && i + open_a >= n - 1)) {
                best = best.min(cost / (i + j + 2 - from) as f64);
            }
        }
        std::mem::swap(&mut before, &mut row);
        std::mem::swap(&mut before_from, &mut row_from);
    }
    (1.0 - 0.5 * best).max(-1.0)
}

/// The most multiplications `likeness` makes for keys of `n` and `m` frames: the pairs of
/// frames inside the reach, `WIDTH` values each.
pub fn work(n: usize, m: usize) -> usize {
    if n == 0 || m == 0 {
        return 0;
    }
    let (across, along) = ((n - 1) as i64, (m - 1) as i64);
    let wide = (REACH as i64 * across * along / 1000).max(across.max(along));
    let mut pairs = 0;
    for i in 0..n as i64 {
        let (low, high) = if n > 1 {
            ((i * along - wide + across - 1).div_euclid(across).max(0), (i * along + wide).div_euclid(across).min(along))
        } else {
            (0, along)
        };
        pairs += (high - low + 1).max(0) as usize;
    }
    pairs * WIDTH
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// Frames that move like a word: a few slow waves over time and bands, and a little noise.
    fn word(seed: u32, frames: usize) -> Vec<Frame> {
        let mut rng = Rng::new(seed);
        let waves: Vec<(f64, f64, f64, f64)> = (0..5).map(|_| (rng.range(0.5, 3.0), rng.range(0.0, 6.3), rng.range(0.3, 2.5), rng.range(0.0, 6.3))).collect();
        (0..frames)
            .map(|t| {
                let at = t as f64 / frames as f64;
                let mut frame = [0.0; BANDS];
                for (b, v) in frame.iter_mut().enumerate() {
                    let across = b as f64 / BANDS as f64;
                    *v = -6.0 + waves.iter().map(|w| 1.5 * (6.3 * w.0 * at + w.1).sin() * (6.3 * w.2 * across + w.3).cos()).sum::<f64>() + 0.05 * rng.noise();
                }
                frame
            })
            .collect()
    }

    #[test]
    fn a_key_is_like_itself_and_both_orders_agree() {
        let (a, b) = (key(&word(1, 61)), key(&word(2, 47)));
        assert_eq!(a.len(), 31 * WIDTH);
        assert!((likeness(&a, &a) - 1.0).abs() < 1e-9);
        assert_eq!(likeness(&a, &b), likeness(&b, &a));
        assert!(likeness(&a, &b) < 0.6, "{}", likeness(&a, &b));
        assert_eq!(likeness(&a, &[]), 0.0);
    }

    #[test]
    fn a_level_on_each_band_and_a_gain_move_no_value() {
        let apart = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
        // a word whose bands all lie above the floor, and a level of its own on each band
        let frames: Vec<Frame> = word(3, 58).iter().map(|f| f.map(|v| -6.0 + 0.5 * (v + 6.0))).collect();
        let spread = frames.iter().map(|f| f.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - f.iter().cloned().fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
        assert!(spread + 1.5 < FLOOR, "{spread}");
        let lifted: Vec<Frame> = frames
            .iter()
            .map(|f| {
                let mut g = *f;
                for (b, v) in g.iter_mut().enumerate() {
                    *v += 2.0 + 0.4 * b as f64 - 0.03 * (b * b) as f64;
                }
                g
            })
            .collect();
        assert!(apart(&key(&frames), &key(&lifted)) < 1e-5);
        // a gain, the same on every band, moves no value of any key: the floor goes with it
        let mut loud = word(3, 58);
        for (t, f) in loud.iter_mut().enumerate() {
            if t % 3 == 0 {
                f[t % BANDS] -= 40.0;
            }
        }
        assert!(loud.iter().any(|f| f.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - f.iter().cloned().fold(f64::INFINITY, f64::min) > FLOOR));
        assert!(apart(&key(&loud), &key(&word(3, 58))) > 1e-3);
        let louder: Vec<Frame> = loud.iter().map(|f| f.map(|v| v + 3.0)).collect();
        assert!(apart(&key(&loud), &key(&louder)) < 1e-5);
    }

    #[test]
    fn a_take_cut_shorter_or_said_slower_stays_alike() {
        let frames = word(4, 64);
        let whole = key(&frames);
        // the first 4 frames and the last 6 not cut in
        let cut = key(&frames[4..58]);
        assert!(likeness(&whole, &cut) > 0.9, "{}", likeness(&whole, &cut));
        // said a fifth slower: each frame's place stretched
        let slow: Vec<Frame> = (0..77).map(|t| frames[(t * 64 / 77).min(63)]).collect();
        assert!(likeness(&whole, &key(&slow)) > 0.9, "{}", likeness(&whole, &key(&slow)));
        // another word of the same length is unlike
        assert!(likeness(&whole, &key(&word(5, 64))) < 0.6);
    }

    #[test]
    fn a_long_utterance_keeps_to_the_most_frames_and_the_work_to_its_bound() {
        assert_eq!(pool_of(2 * MOST), 2);
        assert_eq!(pool_of(2 * MOST + 1), 3);
        let long = key(&word(6, 308));
        assert_eq!(long.len() / WIDTH, 44);
        assert!(work(MOST, MOST) <= 50_000, "{}", work(MOST, MOST));
        assert_eq!(SPARE, MARGIN / POOL);
    }
}
