//! The codes of the senses: how one reading is laid on cells.
//!
//! These are the functions of `nursery/contract.py` the mind uses, and the two codes of the
//! library the contract builds on: the tuned cells of a look (the library's sense for things)
//! and the code of one utterance (the library's ear). Each function gives the reference's
//! values to the last few bits: the arithmetic runs in the same order.

use crate::num::{atan2, clip, dot, exp, floor, floor_mod, linspace, log2, round_half_even, sqrt, sum, PI, TAU};
use crate::spec::{spec, BODY, RAYS, READINGS};

/// The low and the high end of every reading of a look.
pub const LOOK_RANGE: [f64; 2] = [0.0, 1.0];
/// A tuned cell of a look that answers under this reads zero (the library's floor).
pub const LOOK_FLOOR: f64 = 0.05;
/// How far below a frame's loudest band a band is heard, in nats (the library's ear).
pub const EAR_RANGE: f64 = 8.0;
/// The nearest distance the fields of `near` tell apart, in metres.
pub const NEAR_FROM: f64 = 0.06;
/// Octaves of distance between two neighbouring fields of `near`.
pub const NEAR_STEP: f64 = 0.75;
/// A made-up sound: rough frames it is drawn on, frames it is smoothed to, and its scale.
pub const MADE_UP_ROUGH: usize = 6;
pub const MADE_UP_FRAMES: usize = 24;
pub const MADE_UP_SCALE: f64 = 3.0;

/// An angle brought into the range from minus pi to pi.
pub fn wrap(angle: f64) -> f64 {
    floor_mod(angle + PI, TAU) - PI
}

/// An angle on `cells` bell-shaped fields around the circle, one field apart in width.
pub fn around(angle: f64, cells: usize) -> Vec<f64> {
    let width = TAU / cells as f64;
    (0..cells)
        .map(|k| {
            let centre = k as f64 * 2.0 * PI / cells as f64;
            let off = floor_mod(angle - centre + PI, TAU) - PI;
            let d = off / width;
            exp(-0.5 * (d * d))
        })
        .collect()
}

/// A number on `cells` bell-shaped fields from `low` to `high`, one field apart in width.
pub fn along(value: f64, cells: usize, low: f64, high: f64) -> Vec<f64> {
    let centres = linspace(low, high, cells);
    let width = centres[1] - centres[0];
    let value = clip(value, low, high);
    centres
        .iter()
        .map(|centre| {
            let d = (value - centre) / width;
            exp(-0.5 * (d * d))
        })
        .collect()
}

/// A distance on `cells` bell-shaped fields, each 1.68 times the last from 6 cm (6, 10, 17,
/// 29, 48, 81, 137 and 230 cm for eight): what lies within reach and what lies a step away
/// fall on different fields.
pub fn near(distance: f64, cells: usize) -> Vec<f64> {
    let octaves = log2(distance.max(NEAR_FROM) / NEAR_FROM);
    along(octaves, cells, 0.0, NEAR_STEP * (cells as f64 - 1.0))
}

/// Widths of the body's readings on tuned cells: speed ahead, turn rate, speed upward, the
/// five readings given as they are, the heading around the circle, x, z, and the last drive,
/// turn and voice answers.
pub const BODY_TUNED: [usize; 8] = [4, 3, 3, 5, 8, 6, 6, 7];

/// The room's 16 body readings on tuned cells (42).
pub fn body_tuned(body: &[f64; BODY]) -> Vec<f64> {
    let heading = atan2(body[9] - 0.5, body[10] - 0.5);
    // the last drive and turn answers are given as 0, 0.5 and 1: one cell of three each
    let answer = |v: f64| (round_half_even(v * 2.0).max(0.0) as usize).min(2);
    let mut last = [0.0; 7];
    last[answer(body[13])] = 1.0;
    last[3 + answer(body[14])] = 1.0;
    last[6] = body[15];
    let mut out = Vec::with_capacity(BODY_TUNED.iter().sum());
    out.extend(along(body[0], BODY_TUNED[0], 0.0, 1.0));
    out.extend(along(body[2], BODY_TUNED[1], 0.0, 1.0));
    out.extend(along(body[3], BODY_TUNED[2], 0.0, 1.0));
    out.extend_from_slice(&body[4..9]);
    out.extend(around(heading, BODY_TUNED[4]));
    out.extend(along(body[11], BODY_TUNED[5], 0.0, 1.0));
    out.extend(along(body[12], BODY_TUNED[6], 0.0, 1.0));
    out.extend_from_slice(&last);
    out
}

/// Fields of one ray on tuned cells.
pub const RAY_TUNED: usize = 3;

/// Each of the 16 rays' nearness on 3 fields from 0 to 1 (48).
pub fn rays_tuned(rays: &[f64; RAYS]) -> Vec<f64> {
    let mut out = Vec::with_capacity(RAYS * RAY_TUNED);
    for v in rays {
        out.extend(along(*v, RAY_TUNED, 0.0, 1.0));
    }
    out
}

/// The preferred value of each tuned cell of a reading of a look.
pub fn look_preferred() -> Vec<f64> {
    linspace(LOOK_RANGE[0], LOOK_RANGE[1], spec().look_cells)
}

/// A look on tuned cells, reading by reading: what the map takes as values and the eyes as
/// their sense. One row a reading, in the order of the contract's readings.
pub fn look_rows(readings: &[f64; READINGS]) -> Vec<Vec<f64>> {
    let preferred = look_preferred();
    let spacing = (LOOK_RANGE[1] - LOOK_RANGE[0]) / (spec().look_cells as f64 - 1.0);
    readings
        .iter()
        .map(|reading| {
            let value = clip(*reading, LOOK_RANGE[0], LOOK_RANGE[1]);
            preferred
                .iter()
                .map(|p| {
                    let d = (value - p) / spacing;
                    let response = exp(-0.5 * (d * d));
                    if response < LOOK_FLOOR {
                        0.0
                    } else {
                        response
                    }
                })
                .collect()
        })
        .collect()
}

/// The 8 readings of a thing as the map holds it: in each group the preferred value of the
/// unit of most activity, 0 for a group the map holds nothing of.
pub fn look_read(values: &[Option<usize>; READINGS]) -> [f64; READINGS] {
    let preferred = look_preferred();
    let mut out = [0.0; READINGS];
    for (k, unit) in values.iter().enumerate() {
        if let Some(unit) = unit {
            out[k] = preferred[*unit];
        }
    }
    out
}

/// A code of the ear as the brain takes it: each band's mean over the utterance's frames taken
/// out, at unit length. A voice and a microphone lay a level a band on every word alike; with
/// it gone two words lie apart and one word said through two microphones reads alike. Silence
/// reads zeros.
pub fn adapted(code: &[f64]) -> Vec<f64> {
    let (frames, bands) = (spec().ear.frames, spec().ear.bands);
    assert_eq!(code.len(), frames * bands, "a code of the ear holds frames of bands");
    let mut x = code.to_vec();
    for band in 0..bands {
        let mut total = 0.0;
        for frame in 0..frames {
            total += code[frame * bands + band];
        }
        let mean = total / frames as f64;
        for frame in 0..frames {
            x[frame * bands + band] -= mean;
        }
    }
    let norm = sqrt(dot(&x, &x));
    if norm > 1e-9 {
        for v in x.iter_mut() {
            *v /= norm;
        }
    } else {
        x.iter_mut().for_each(|v| *v = 0.0);
    }
    x
}

/// What two utterances are compared by: the code as the brain takes it with each frame's mean
/// over its bands taken out as well, at unit length. A frame's level is what a room lays on the
/// first and last frames of a word; with it gone two words are taken for one less often.
pub fn keyed(code: &[f64]) -> Vec<f64> {
    let (frames, bands) = (spec().ear.frames, spec().ear.bands);
    assert_eq!(code.len(), frames * bands, "a code of the ear holds frames of bands");
    let mut x = code.to_vec();
    for band in 0..bands {
        let mut total = 0.0;
        for frame in 0..frames {
            total += code[frame * bands + band];
        }
        let mean = total / frames as f64;
        for frame in 0..frames {
            x[frame * bands + band] -= mean;
        }
    }
    for frame in x.chunks_exact_mut(bands) {
        let mean = sum(frame) / bands as f64;
        frame.iter_mut().for_each(|v| *v -= mean);
    }
    let norm = sqrt(dot(&x, &x));
    if norm > 1e-9 {
        for v in x.iter_mut() {
            *v /= norm;
        }
    } else {
        x.iter_mut().for_each(|v| *v = 0.0);
    }
    x
}

/// One number on bell-shaped fields: a field at each of `centres`, `width` wide.
pub fn bells(value: f64, centres: &[f64], width: f64) -> Vec<f64> {
    centres
        .iter()
        .map(|centre| {
            let d = (value - centre) / width;
            exp(-0.5 * (d * d))
        })
        .collect()
}

/// The centres of the fields a number from 0 to 1 lies on in the senses `needs` and `heart`,
/// and the width of each field.
pub const UNIT_CENTRES: [f64; 4] = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0];
pub const UNIT_WIDTH: f64 = 1.0 / 3.0;

/// A code the brain gives as the voice takes it: `adapted` undone up to the level a band,
/// which is the voice's own.
pub fn sounded(code: &[f64]) -> Vec<f64> {
    let ear = &spec().ear;
    assert_eq!(code.len(), ear.frames * ear.bands, "a code of the ear holds frames of bands");
    let norm = sqrt(dot(code, code));
    if norm < 1e-9 {
        return vec![0.0; code.len()];
    }
    code.iter()
        .enumerate()
        .map(|(k, v)| ear.tilt[k % ear.bands] + ear.depth * v / norm)
        .collect()
}

/// The code of one utterance's frames of band levels (`time` frames of the ear's bands, one
/// frame after the other), at unit length: the frames resampled to the ear's frames, each band
/// heard no further than `EAR_RANGE` below its frame's loudest band, the mean level taken out.
/// Silence (no frames, or frames of one level) reads zeros.
pub fn ear_code(frames: &[f64]) -> Vec<f64> {
    let (count, bands) = (spec().ear.frames, spec().ear.bands);
    assert_eq!(frames.len() % bands, 0, "an utterance is frames of the ear's bands");
    let time = frames.len() / bands;
    let mut out = vec![0.0; count * bands];
    if time < 1 {
        return out;
    }
    let at = linspace(0.0, time as f64 - 1.0, count);
    let mut x = vec![0.0; count * bands];
    for (frame, at) in at.iter().enumerate() {
        let low = floor(*at) as usize;
        let high = (low + 1).min(time - 1);
        let w = at - low as f64;
        let mut loudest = f64::NEG_INFINITY;
        for band in 0..bands {
            let v = frames[low * bands + band] * (1.0 - w) + frames[high * bands + band] * w;
            x[frame * bands + band] = v;
            loudest = loudest.max(v);
        }
        for band in 0..bands {
            let v = &mut x[frame * bands + band];
            *v = v.max(loudest - EAR_RANGE);
        }
    }
    let mean = sum(&x) / x.len() as f64;
    x.iter_mut().for_each(|v| *v -= mean);
    let norm = sqrt(dot(&x, &x));
    if norm > 1e-9 {
        for (o, v) in out.iter_mut().zip(&x) {
            *o = v / norm;
        }
    }
    out
}

/// A made-up sound: a smooth pattern of the ear's bands over `MADE_UP_FRAMES` frames, drawn
/// on `normals`, which holds `MADE_UP_ROUGH` rough frames of numbers from the standard normal
/// distribution.
pub fn made_up(normals: &[f64]) -> Vec<f64> {
    let bands = spec().ear.bands;
    assert_eq!(normals.len(), MADE_UP_ROUGH * bands, "a made-up sound is drawn on rough frames of bands");
    let at = linspace(0.0, MADE_UP_ROUGH as f64 - 1.0, MADE_UP_FRAMES);
    let mut out = Vec::with_capacity(MADE_UP_FRAMES * bands);
    for at in at {
        let low = (floor(at) as usize).min(MADE_UP_ROUGH - 2);
        let w = at - low as f64;
        for band in 0..bands {
            out.push(MADE_UP_SCALE * (normals[low * bands + band] * (1.0 - w) + normals[(low + 1) * bands + band] * w));
        }
    }
    out
}

/// Numbers a made-up sound is drawn on.
pub fn made_up_draws() -> usize {
    MADE_UP_ROUGH * spec().ear.bands
}
