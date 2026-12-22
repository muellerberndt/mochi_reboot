//! The ear: samples in, utterances out, each as one code.
//!
//! `code` is the Cadence library's `Ear(frames=16, bands=13).code`: an utterance's log-mel frames
//! resampled to 16 frames, each frame floored 8 nats under its loudest band, the mean taken out
//! and the whole scaled to unit length (208 values, frame after frame).
//!
//! `Ear` cuts utterances from a stream of frames by the rule of the parrot demo that came before
//! this crate. A frame's level is the log of its summed band powers. The room's level is the 10th
//! percentile of the last 3 seconds of frames. An utterance begins at a frame `ONSET` above the
//! room, goes on while frames stand `STAY` above it, and ends after `END_QUIET` frames that do
//! not. It is dropped when fewer than `SHORTEST` of its frames were loud, or when its loudest
//! frames stand less than `STANDS` above the room that followed it. An utterance that reaches
//! `LONGEST` frames ends there.
//!
//! The frames of an utterance run from its soft start to its last loud frame. The soft start is
//! the unbroken run of frames `STAY` above the room that leads to the onset, `PRE` frames at
//! most. No frame of the room is kept at either end. The parrot kept 8 frames before the onset
//! and 6 after the last loud frame whatever their level. Measured on five words in white room
//! noise 46 dB under the word's peak (`examples/room.rs`), those 14 room frames put the cosine
//! between the word heard in the room and the word heard clean at 0.42 to 0.68, and cut by the
//! rule here it is 0.86 to 0.94: the code's mean and length are taken over all frames, so a few
//! frames at the room's level move every value.
//!
//! Digital silence is a room of its own. A new ear begins in it: its 3 seconds start as frames
//! of digital silence, and frames of digital silence that arrive later count at that level. A
//! clip shorter than 2.7 seconds pushed into the ear between digital silence is therefore heard
//! whole, from its first frame to its last. A microphone's room takes the place of the silence
//! after 2.7 seconds of sound: until then the room's own sound stands above the silence and is
//! heard as one long utterance. At the frame where the room's level leaves digital silence, the
//! utterance being heard is dropped: it is that room, with or without a word in it. What is
//! said in the first 3 seconds after a microphone opens is therefore lost.
//!
//! With its code an utterance carries its key (`key::key`): its frames at the ear's own rate,
//! with the `key::MARGIN` frames of the stream before its first frame and after its last where
//! those frames hold sound. The code is for the brain. The key is for the memories that tell
//! one word from another.

use std::collections::VecDeque;

use crate::key;
use crate::mel::{log_mel_with, reaches_silence, Frame, Frontend, Stream, BANDS, FRAME, HOP, LOG_FLOOR, RATE};
use crate::resample::{resample, Resampler};

/// Frames of a code.
pub const FRAMES: usize = 16;
/// Values of a code: 16 frames of 13 bands.
pub const WIDTH: usize = FRAMES * BANDS;
/// Nats below a frame's loudest band at which a band is floored.
pub const RANGE: f64 = 8.0;

/// Nats above the room's level at which an utterance begins.
pub const ONSET: f64 = 2.5;
/// Nats above the room's level above which an utterance goes on.
pub const STAY: f64 = 1.5;
/// Frames of quiet that end an utterance (0.3 s).
pub const END_QUIET: usize = 30;
/// The least number of loud frames of an utterance (80 ms).
pub const SHORTEST: usize = 8;
/// The most frames of an utterance (3 s).
pub const LONGEST: usize = 300;
/// The most frames of an utterance's soft start: frames `STAY` above the room before its onset.
pub const PRE: usize = 8;
/// Nats an utterance's loudest 80 ms stand above the median of the quiet that ended it.
pub const STANDS: f64 = 2.0;
/// Frames the room's level is read from (3 s).
pub const ROOM: usize = 300;

/// The level of a frame of digital silence.
fn silence() -> f64 {
    (BANDS as f64 * LOG_FLOOR).ln()
}

/// A frame's level: the log of its summed band powers.
pub fn level(frame: &Frame) -> f64 {
    frame.iter().map(|v| v.exp()).sum::<f64>().ln()
}

/// The code of one utterance's log-mel frames: `WIDTH` values at unit length, frame after frame.
/// No frames, frames of one level, or a value that is not finite give zeros.
pub fn code(frames: &[Frame]) -> [f64; WIDTH] {
    let mut out = [0.0; WIDTH];
    let n = frames.len();
    if n < 1 || frames.iter().flatten().any(|v| !v.is_finite()) {
        return out;
    }
    let step = (n as f64 - 1.0) / (FRAMES as f64 - 1.0);
    for i in 0..FRAMES {
        let at = if i == FRAMES - 1 { n as f64 - 1.0 } else { i as f64 * step };
        let low = at.floor() as usize;
        let high = (low + 1).min(n - 1);
        let w = at - low as f64;
        let row = &mut out[i * BANDS..(i + 1) * BANDS];
        let mut top = f64::NEG_INFINITY;
        for b in 0..BANDS {
            row[b] = frames[low][b] * (1.0 - w) + frames[high][b] * w;
            top = top.max(row[b]);
        }
        for v in row.iter_mut() {
            *v = v.max(top - RANGE);
        }
    }
    let mean = out.iter().sum::<f64>() / WIDTH as f64;
    for v in out.iter_mut() {
        *v -= mean;
    }
    let norm = out.iter().map(|v| v * v).sum::<f64>().sqrt();
    if norm > 1e-9 {
        for v in out.iter_mut() {
            *v /= norm;
        }
    } else {
        out = [0.0; WIDTH];
    }
    out
}

/// The cosine between two codes.
pub fn cosine(a: &[f32], b: &[f32]) -> f64 {
    let (mut ab, mut aa, mut bb) = (0.0f64, 0.0f64, 0.0f64);
    for (&x, &y) in a.iter().zip(b) {
        ab += x as f64 * y as f64;
        aa += x as f64 * x as f64;
        bb += y as f64 * y as f64;
    }
    if aa <= 0.0 || bb <= 0.0 {
        0.0
    } else {
        ab / (aa.sqrt() * bb.sqrt())
    }
}

/// One utterance as the ear gives it.
#[derive(Clone, Debug)]
pub struct Utterance {
    /// The code: 16 frames of 13 values, at unit length.
    pub code: [f32; WIDTH],
    /// Seconds from the start of its first frame to the end of its last.
    pub duration: f32,
    /// The mean level of its frames, in nats (log power).
    pub level: f32,
    /// The 10 ms frames it was cut to.
    pub frames: usize,
    /// The key: `key::WIDTH` values a frame of the key, frame after frame.
    pub key: Vec<f32>,
}

/// An utterance from its frames, with the frames of the stream kept before and after them for
/// its key.
fn utterance(frames: &[Frame], before: &[Frame], after: &[Frame]) -> Utterance {
    let exact = code(frames);
    let mut out = [0.0f32; WIDTH];
    for (o, v) in out.iter_mut().zip(exact) {
        *o = v as f32;
    }
    let mean = frames.iter().map(level).sum::<f64>() / frames.len().max(1) as f64;
    let seconds = (frames.len().max(1) - 1) as f64 * HOP as f64 / RATE + FRAME as f64 / RATE;
    let wide: Vec<Frame> = before.iter().chain(frames).chain(after).copied().collect();
    Utterance { code: out, duration: seconds as f32, level: mean as f32, frames: frames.len(), key: key::key(&wide) }
}

/// True for a frame above the level of digital silence.
fn sounds(frame: &Frame) -> bool {
    level(frame) >= silence() + 0.05
}

/// The frames from the first to the last that stands.
fn standing<'a>(frames: &'a [Frame], stands: &[bool]) -> &'a [Frame] {
    match (stands.iter().position(|&s| s), stands.iter().rposition(|&s| s)) {
        (Some(a), Some(b)) => &frames[a..=b],
        _ => &[],
    }
}

/// One whole clip heard as one utterance in a room of digital silence: resampled to 16 kHz, its
/// log-mel frames from the first to the last frame `STAY` above digital silence, coded. `None`
/// for a clip with no sound.
pub fn hear(pcm: &[f32], sample_rate: f64) -> Option<Utterance> {
    hear_with(pcm, sample_rate, &mut Frontend::new(), &[0.0; BANDS])
}

/// `hear` through a given front end, each band's level raised by `lift` nats before the code is
/// taken. `voice::hear_own` uses it to hear a voice through that voice's own bank.
pub fn hear_with(pcm: &[f32], sample_rate: f64, front: &mut Frontend, lift: &[f64; BANDS]) -> Option<Utterance> {
    let audio = resample(pcm, sample_rate, RATE);
    if audio.is_empty() {
        return None;
    }
    let mut frames = log_mel_with(front, &audio);
    let stands: Vec<bool> = frames
        .iter()
        .enumerate()
        .map(|(f, frame)| {
            level(frame) > silence() + STAY && (audio.len() < FRAME || !reaches_silence(&audio[f * HOP..f * HOP + FRAME]))
        })
        .collect();
    for frame in frames.iter_mut() {
        for (v, l) in frame.iter_mut().zip(lift) {
            *v += l;
        }
    }
    let kept = standing(&frames, &stands);
    if kept.is_empty() {
        None
    } else {
        Some(utterance(kept, &[], &[]))
    }
}

/// The ear on a stream of samples.
pub struct Ear {
    sample_rate: f64,
    resampler: Option<Resampler>,
    stream: Stream,
    scratch: Vec<f64>,
    // the room
    levels: Vec<f64>,
    seen: u64,
    floor: f64,
    // the utterance being heard
    sound: Vec<Frame>,
    sound_levels: Vec<f64>,
    sound_heard: Vec<bool>,
    hearing: bool,
    quiet: usize,
    loud: usize,
    before: usize,
    from_silence: bool,
    pre: VecDeque<Frame>,
    // the frames before the one at hand, each with whether it holds sound, and of them the
    // ones kept ahead of the utterance being heard for its key
    recent: VecDeque<(Frame, bool)>,
    lead: Vec<Frame>,
    capped: bool,
    // its own time, in frames
    clock: u64,
    muted_until: u64,
    done: Vec<Utterance>,
}

impl Ear {
    /// An ear for samples at `sample_rate` a second.
    pub fn new(sample_rate: f64) -> Ear {
        let resampler = if (sample_rate - RATE).abs() < 1e-9 { None } else { Some(Resampler::new(sample_rate, RATE)) };
        Ear {
            sample_rate,
            resampler,
            stream: Stream::new(),
            scratch: Vec::new(),
            levels: vec![silence(); ROOM],
            seen: 0,
            floor: silence(),
            sound: Vec::new(),
            sound_levels: Vec::new(),
            sound_heard: Vec::new(),
            hearing: false,
            quiet: 0,
            loud: 0,
            before: 0,
            from_silence: false,
            pre: VecDeque::with_capacity(PRE + 1),
            recent: VecDeque::with_capacity(PRE + key::MARGIN + 1),
            lead: Vec::new(),
            capped: false,
            clock: 0,
            muted_until: 0,
            done: Vec::new(),
        }
    }

    /// The room's level: the 10th percentile of the last 3 seconds of frames.
    pub fn floor(&self) -> f64 {
        self.floor
    }

    /// True while an utterance is being heard.
    pub fn hearing(&self) -> bool {
        self.hearing
    }

    /// Gates the ear for `seconds` of its own input from here: frames in that time begin and
    /// extend no utterance and leave the room's level as it was. An utterance being heard is
    /// dropped. For Mochi's own speech coming back through the speakers.
    pub fn mute(&mut self, seconds: f64) {
        let frames = (seconds.max(0.0) * RATE / HOP as f64).ceil() as u64;
        self.muted_until = self.muted_until.max(self.clock + frames);
        self.reset();
    }

    /// Takes samples (mono, at the ear's sample rate, any number) and returns the utterances that
    /// ended in them.
    pub fn push(&mut self, pcm: &[f32]) -> Vec<Utterance> {
        let mut audio = std::mem::take(&mut self.scratch);
        audio.clear();
        match self.resampler.as_mut() {
            Some(r) => r.push(pcm, &mut audio),
            None => audio.extend(pcm.iter().map(|&v| v as f64)),
        }
        for &sample in &audio {
            if let Some(frame) = self.stream.push(sample) {
                let sound = sounds(&frame) && !self.stream.reaches_silence();
                self.frame(frame, sound);
            }
        }
        self.scratch = audio;
        std::mem::take(&mut self.done)
    }

    /// Hears 0.4 s of digital silence, which ends an utterance being heard, and returns what is
    /// finished. For a clip pushed whole with nothing after it.
    pub fn flush(&mut self) -> Vec<Utterance> {
        let delay = self.resampler.as_ref().map_or(0, |r| r.delay());
        let quiet = (0.4 * self.sample_rate) as usize + delay + 1;
        let mut out = self.push(&vec![0.0f32; quiet]);
        if self.hearing {
            self.finish(false);
            out.append(&mut self.done);
        }
        out
    }

    fn reset(&mut self) {
        self.sound.clear();
        self.sound_levels.clear();
        self.sound_heard.clear();
        self.hearing = false;
        self.quiet = 0;
        self.loud = 0;
        self.before = 0;
        self.from_silence = false;
        self.lead.clear();
    }

    /// One more frame. `signal` is false for a frame of digital silence and for one that reaches
    /// into it.
    fn frame(&mut self, f: Frame, signal: bool) {
        self.clock += 1;
        let e = level(&f);
        if self.clock <= self.muted_until {
            self.reset();
            self.pre.clear();
            self.recent.clear();
            return;
        }
        self.levels[(self.seen % ROOM as u64) as usize] = if signal { e } else { silence() };
        self.seen += 1;
        self.floor = percentile(&self.levels, 10.0);
        if self.hearing && self.from_silence && self.floor > silence() + STAY {
            // a room has taken the place of digital silence: what was being heard is that room
            self.reset();
            self.capped = true;
        }
        let stands = signal && e > self.floor + STAY;
        let loud = signal && e > self.floor + if self.hearing { STAY } else { ONSET };
        if loud && !self.capped {
            if !self.hearing {
                self.hearing = true;
                self.from_silence = self.floor <= silence() + STAY;
                self.sound.extend(self.pre.iter().copied());
                self.sound_levels.extend(self.pre.iter().map(level));
                self.sound_heard.resize(self.sound.len(), true);
                self.before = self.sound.len();
                // for the key: the frames that hold sound just ahead of the soft start
                let ahead = self.recent.len().saturating_sub(self.pre.len());
                let held = self.recent.iter().take(ahead).rev().take(key::MARGIN).take_while(|(_, sound)| *sound).count();
                self.lead = self.recent.iter().skip(ahead - held).take(held).map(|(frame, _)| *frame).collect();
            }
            self.sound.push(f);
            self.sound_levels.push(e);
            self.sound_heard.push(true);
            self.quiet = 0;
            self.loud += 1;
            if self.sound.len() >= LONGEST {
                self.finish(false);
                self.capped = true; // what follows a capped utterance waits for a quiet frame
            }
        } else if self.hearing {
            self.sound.push(f);
            self.sound_levels.push(e);
            self.sound_heard.push(signal);
            self.quiet += 1;
            if self.quiet >= END_QUIET {
                self.finish(true);
            }
        }
        if !loud {
            self.capped = false;
        }
        // the soft start of an utterance to come: the unbroken run of frames that stand
        if stands {
            self.pre.push_back(f);
            if self.pre.len() > PRE {
                self.pre.pop_front();
            }
        } else {
            self.pre.clear();
        }
        self.recent.push_back((f, signal));
        if self.recent.len() > PRE + key::MARGIN {
            self.recent.pop_front();
        }
    }

    /// Ends the utterance being heard at its last loud frame. `room_after` says that the quiet
    /// frames that followed it are the room it fell back to.
    fn finish(&mut self, room_after: bool) {
        let end = self.sound.len() - self.quiet;
        let mut kept = self.loud >= SHORTEST;
        if kept && room_after {
            // the room it fell back to: the quiet frames that ended it, where they hold sound
            let mut after: Vec<f64> = (end..self.sound.len()).filter(|&i| self.sound_heard[i]).map(|i| self.sound_levels[i]).collect();
            if after.len() >= 10 {
                after.sort_by(|a, b| a.total_cmp(b));
                let room = 0.5 * (after[(after.len() - 1) / 2] + after[after.len() / 2]);
                let mut body = self.sound_levels[self.before.min(end)..end].to_vec();
                body.sort_by(|a, b| a.total_cmp(b));
                let top = &body[body.len().saturating_sub(SHORTEST)..];
                let core = top.iter().sum::<f64>() / top.len().max(1) as f64;
                kept = !top.is_empty() && core - room >= STANDS;
            }
        }
        if kept && end > 0 {
            // for the key: the frames that hold sound just behind the last loud frame
            let behind = (end..self.sound.len()).take(key::MARGIN).take_while(|&i| self.sound_heard[i]).count();
            self.done.push(utterance(&self.sound[..end], &self.lead, &self.sound[end..end + behind]));
        }
        self.reset();
    }
}

/// `np.percentile(values, q)`: the value at rank `q / 100 * (n - 1)` of the sorted values, with
/// a straight line between neighbours.
fn percentile(values: &[f64], q: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let rank = q / 100.0 * (sorted.len() - 1) as f64;
    let low = rank.floor() as usize;
    let high = (low + 1).min(sorted.len() - 1);
    sorted[low] + (rank - low as f64) * (sorted[high] - sorted[low])
}
