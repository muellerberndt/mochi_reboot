//! Recorded clips of single words, heard as a page hears a microphone.
//!
//!     cargo run --release --example clips -- <clips_dir> <out_dir>
//!
//! `<clips_dir>` holds one folder a word and in it one WAV file a take (16-bit PCM, one channel,
//! 16 kHz) named `<speaker>_<rest>.wav`: the layout of the Speech Commands dataset (Warden 2018).
//! A folder whose name begins with `_` or `.` is passed over. No sound is written.
//!
//! A page's ear gets no clip. It gets a stream and cuts utterances from it against the level of
//! the room, which it reads from the last 3 seconds. A clip of one second holds little of its
//! room, so each clip is heard in a stream of its own with its own room around it: `LEAD`
//! samples before the clip and `TAIL` samples after it, made of the clip's quietest frames (one
//! frame of every `QUIET`), laid over one another in a drawn order under half-overlapping sine
//! windows. The stream goes to `Ear::push` 10 ms at a time. What the ear gives for a clip:
//!
//! - `one`: exactly one utterance, which begins and ends inside the clip
//! - `edge`: exactly one utterance, which begins in the clip's first `GUARD` frames or before,
//!   or ends in its last `GUARD` frames or after: the clip does not hold all of it
//! - `none`, `several`: no utterance, more than one
//! - `silent`: one of the clip's quietest frames is digital silence, which no microphone gives;
//!   the clip is not heard
//! - `unread`: the file is no WAV of the kind above
//!
//! Writes `<out_dir>/clips.tsv`, one line a clip (speaker, word, file, place in an order of the
//! speaker's clips drawn from the speaker's name, what the ear gave, the utterance's frames, its
//! level, the room's level at its first frame in nats above digital silence, the seconds from
//! the clip's start to the utterance's), and `<out_dir>/codes.bin`, the codes of the clips heard
//! as `one` or `edge` in the order of those lines (208 little-endian `f32` each). Each code is
//! checked against the code of its span of the stream taken as one clip (`log_mel`, `code`).
//!
//! Each key of the ear is checked against the key of its span's frames with the `key::MARGIN`
//! frames of the stream before and after it (`log_mel`, `key::key`).
//!
//! Writes as well, for `examples/keys.rs`, `<out_dir>/frames.bin`: the log-mel frames of each
//! of those utterances with the `MARGIN` frames of the stream before it and after it (13
//! little-endian `f32` a frame), `<out_dir>/keys.bin`: the key the ear handed over with each
//! of them (`key::WIDTH` little-endian `f32` a frame of a key), and `<out_dir>/frames.tsv`, one
//! line an utterance: its frames, the frames kept before and after, and the frames of its key.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use mochi_voice::ear::{code, level, Ear, Utterance, END_QUIET, LONGEST, STAY, WIDTH};
use mochi_voice::key;
use mochi_voice::mel::{log_mel, Frame, BANDS, FRAME, HOP, LOG_FLOOR, RATE};
use mochi_voice::rng::Rng;

/// Of this many frames of a clip the quietest one stands for its room.
const QUIET: usize = 10;
/// Samples of room before the clip: the ear reads the room's level from 3 seconds.
const LEAD: usize = 56000;
/// Samples of room after the clip: an utterance ends after 0.3 s of it.
const TAIL: usize = 9600;
/// Frames at each end of a clip: an utterance that reaches into them is cut by the clip.
const GUARD: usize = 3;
/// Frames of the stream kept before and after an utterance in `frames.bin`.
const MARGIN: usize = 10;

struct Clip {
    word: String,
    take: String,
    path: PathBuf,
}

/// The samples of a WAV file of 16-bit PCM, one channel, 16 kHz. `None` for any other file.
fn read_wav(path: &Path) -> Option<Vec<f32>> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let u16_at = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
    let u32_at = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let (mut at, mut right) = (12, false);
    while at + 8 <= bytes.len() {
        let size = u32_at(at + 4) as usize;
        let body = at + 8;
        let end = (body + size).min(bytes.len());
        match &bytes[at..at + 4] {
            b"fmt " if end - body >= 16 => {
                right = u16_at(body) == 1 && u16_at(body + 2) == 1 && u32_at(body + 4) == RATE as u32 && u16_at(body + 14) == 16;
            }
            b"data" => {
                if !right {
                    return None;
                }
                let samples = bytes[body..end].chunks_exact(2).map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0);
                return Some(samples.collect());
            }
            _ => {}
        }
        at = body + size + (size & 1);
    }
    None
}

/// The names in a folder, in order.
fn names(folder: &Path) -> std::io::Result<Vec<String>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(folder)? {
        if let Some(name) = entry?.file_name().to_str() {
            out.push(name.to_string());
        }
    }
    out.sort();
    Ok(out)
}

/// A seed from a name (FNV-1a).
fn seed_of(name: &str) -> u32 {
    name.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// The room of a clip: its quietest frames as grains, and the clip's mean.
struct Room {
    grains: Vec<Vec<f32>>,
    mean: f32,
    /// One of the quietest frames is digital silence.
    silent: bool,
    rng: Rng,
}

impl Room {
    fn of(clip: &[f32], seed: u32) -> Room {
        let audio: Vec<f64> = clip.iter().map(|&v| v as f64).collect();
        let levels: Vec<f64> = log_mel(&audio).iter().map(level).collect();
        let mut order: Vec<usize> = (0..levels.len()).collect();
        order.sort_by(|&a, &b| levels[a].total_cmp(&levels[b]));
        order.truncate((levels.len() / QUIET).max(1));
        let silence = (BANDS as f64 * LOG_FLOOR).ln();
        let mean = clip.iter().sum::<f32>() / clip.len().max(1) as f32;
        let window = |i: usize| (std::f32::consts::PI * (i as f32 + 0.5) / FRAME as f32).sin();
        let grain = |f: usize| (0..FRAME).map(|i| (clip.get(f * HOP + i).copied().unwrap_or(mean) - mean) * window(i)).collect();
        Room {
            grains: order.iter().map(|&f| grain(f)).collect(),
            mean,
            silent: order.iter().any(|&f| levels[f] < silence + 0.05),
            rng: Rng::new(seed),
        }
    }

    /// `count` more samples of the room: grains in a drawn order, each half a grain after the
    /// one before. Under sine windows the powers of two grains add to the power of one.
    fn lay(&mut self, count: usize, out: &mut Vec<f32>) {
        let from = out.len();
        out.resize(from + count, self.mean);
        let mut at = from as isize - (FRAME / 2) as isize;
        while at < (from + count) as isize {
            let grain = &self.grains[self.rng.below(self.grains.len())];
            for (i, &g) in grain.iter().enumerate() {
                let k = at + i as isize;
                if k >= from as isize && k < (from + count) as isize {
                    out[k as usize] += g;
                }
            }
            at += (FRAME / 2) as isize;
        }
    }
}

/// One clip heard as one utterance.
struct Heard {
    utterance: Utterance,
    /// The room's level at the utterance's first frame, in nats above digital silence.
    room: f64,
    /// Seconds from the clip's start to the utterance's.
    starts: f64,
    /// The log-mel frames of the stream from `before` frames ahead of the utterance to `after`
    /// frames behind it.
    frames: Vec<Frame>,
    before: usize,
    after: usize,
    /// The largest difference between the utterance's key and the key of those frames with
    /// `key::MARGIN` of them before and after the utterance; infinite for two lengths.
    key_apart: f64,
}

/// What the ear gives for one clip in its own room: the state (an index into `STATES`) and, for
/// a clip heard as one utterance, that utterance. `check` takes the largest difference between
/// each utterance's code and the code of its span of the stream.
fn hear_clip(clip: &[f32], seed: u32, check: &mut dyn FnMut(f64)) -> (usize, Option<Heard>) {
    let mut room = Room::of(clip, seed);
    if room.silent {
        return (4, None);
    }
    let mut stream = Vec::with_capacity(LEAD + clip.len() + TAIL);
    room.lay(LEAD, &mut stream);
    stream.extend_from_slice(clip);
    room.lay(TAIL, &mut stream);

    let silence = (BANDS as f64 * LOG_FLOOR).ln();
    let mut ear = Ear::new(RATE);
    let mut rooms: Vec<f64> = Vec::new();
    let mut heard: Vec<(usize, usize, Utterance)> = Vec::new();
    let mut pushed = 0;
    for block in stream.chunks(HOP) {
        let ended = ear.push(block);
        pushed += block.len();
        let frames = if pushed >= FRAME { (pushed - FRAME) / HOP + 1 } else { 0 };
        while rooms.len() < frames {
            rooms.push(ear.floor());
        }
        for u in ended {
            // an utterance ends `END_QUIET` frames before the ear gives it; one at the longest
            // length ends at the frame that gives it
            let last = if u.frames >= LONGEST { frames - 1 } else { frames - 1 - END_QUIET };
            let first = last + 1 - u.frames;
            let span: Vec<f64> = stream[first * HOP..last * HOP + FRAME].iter().map(|&v| v as f64).collect();
            let again = code(&log_mel(&span));
            check((0..WIDTH).map(|i| (again[i] - u.code[i] as f64).abs()).fold(0.0, f64::max));
            heard.push((first, last, u));
        }
    }
    let count = heard.len() + usize::from(ear.hearing());
    if count != 1 {
        return (if count == 0 { 2 } else { 3 }, None);
    }
    let Some((first, last, u)) = heard.pop() else { return (2, None) };
    let cut = first * HOP < LEAD + GUARD * HOP || last * HOP + FRAME + GUARD * HOP > LEAD + clip.len();
    let starts = (first * HOP) as f64 / RATE - LEAD as f64 / RATE;
    let before = MARGIN.min(first);
    let after = MARGIN.min((stream.len() - FRAME) / HOP - last);
    let wide: Vec<f64> = stream[(first - before) * HOP..(last + after) * HOP + FRAME].iter().map(|&v| v as f64).collect();
    let frames = log_mel(&wide);
    let again = key::key(&frames[before - key::MARGIN.min(before)..frames.len() - after + key::MARGIN.min(after)]);
    let key_apart = if again.len() == u.key.len() { again.iter().zip(&u.key).map(|(a, b)| (a - b).abs() as f64).fold(0.0, f64::max) } else { f64::INFINITY };
    let heard = Heard { room: rooms[first] - silence, starts, frames, before, after, key_apart, utterance: u };
    (usize::from(cut), Some(heard))
}

const STATES: [&str; 6] = ["one", "edge", "none", "several", "silent", "unread"];

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: clips <clips_dir> <out_dir>");
        std::process::exit(2);
    }
    let (from, to) = (Path::new(&args[0]), Path::new(&args[1]));
    fs::create_dir_all(to)?;

    let mut speakers: BTreeMap<String, Vec<Clip>> = BTreeMap::new();
    let mut words = 0;
    for word in names(from)? {
        let folder = from.join(&word);
        if word.starts_with('_') || word.starts_with('.') || !folder.is_dir() {
            continue;
        }
        words += 1;
        for file in names(&folder)? {
            let Some(take) = file.strip_suffix(".wav") else { continue };
            let speaker = take.split('_').next().unwrap_or(take).to_string();
            speakers.entry(speaker).or_default().push(Clip { word: word.clone(), take: take.to_string(), path: folder.join(&file) });
        }
    }

    let mut table = BufWriter::new(fs::File::create(to.join("clips.tsv"))?);
    let mut codes = BufWriter::new(fs::File::create(to.join("codes.bin"))?);
    let mut frames_out = BufWriter::new(fs::File::create(to.join("frames.bin"))?);
    let mut frames_table = BufWriter::new(fs::File::create(to.join("frames.tsv"))?);
    let mut keys_out = BufWriter::new(fs::File::create(to.join("keys.bin"))?);
    writeln!(table, "speaker\tword\ttake\torder\theard\tframes\tlevel\troom\tstarts")?;
    writeln!(frames_table, "frames\tbefore\tafter\tkey")?;
    let mut counts = [0usize; 6];
    let (mut checked, mut differ, mut worst, mut silent_room) = (0usize, 0usize, 0.0f64, 0usize);
    let (mut keys, mut keys_differ, mut keys_differ_in_silence) = (0usize, 0usize, 0usize);
    let mut seconds = 0.0;

    for (speaker, clips) in speakers.iter_mut() {
        // an order of this speaker's clips
        let mut rng = Rng::new(seed_of(speaker));
        for i in (1..clips.len()).rev() {
            clips.swap(i, rng.below(i + 1));
        }
        for (place, clip) in clips.iter().enumerate() {
            let mut check = |apart: f64| {
                checked += 1;
                worst = worst.max(apart);
                differ += usize::from(apart > 1e-6);
            };
            let (state, given) = match read_wav(&clip.path).filter(|s| !s.is_empty()) {
                Some(sound) => {
                    seconds += sound.len() as f64 / RATE;
                    hear_clip(&sound, seed_of(&clip.take) ^ seed_of(&clip.word).rotate_left(16), &mut check)
                }
                None => (5, None),
            };
            counts[state] += 1;
            let (frames, level, room, starts) = match &given {
                Some(h) => {
                    let u = &h.utterance;
                    codes.write_all(&u.code.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>())?;
                    assert_eq!(h.frames.len(), h.before + u.frames + h.after);
                    frames_out.write_all(&h.frames.iter().flatten().flat_map(|&v| (v as f32).to_le_bytes()).collect::<Vec<u8>>())?;
                    keys_out.write_all(&u.key.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>())?;
                    writeln!(frames_table, "{}\t{}\t{}\t{}", u.frames, h.before, h.after, u.key.len() / key::WIDTH)?;
                    silent_room += usize::from(h.room <= STAY);
                    keys += 1;
                    keys_differ += usize::from(h.key_apart > 1e-6);
                    keys_differ_in_silence += usize::from(h.key_apart > 1e-6 && h.room <= STAY);
                    (u.frames, u.level as f64, h.room, h.starts)
                }
                None => (0, 0.0, 0.0, 0.0),
            };
            writeln!(table, "{}\t{}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}", speaker, clip.word, clip.take, place, STATES[state], frames, level, room, starts)?;
        }
    }
    table.flush()?;
    codes.flush()?;
    frames_out.flush()?;
    frames_table.flush()?;
    keys_out.flush()?;

    let all: usize = counts.iter().sum();
    println!("{} words, {} speakers, {} clips, {:.1} hours of sound in the clips", words, speakers.len(), all, seconds / 3600.0);
    for (name, &count) in STATES.iter().zip(&counts) {
        println!("  {:8} {:7}  {:.4}", name, count, count as f64 / all.max(1) as f64);
    }
    println!("of the clips heard as one or edge, {} were heard in a room of digital silence", silent_room);
    println!("{} utterances checked against the code of their span: {} differ by more than 1e-6, the most {:.2e}", checked, differ, worst);
    println!(
        "{} keys of the ear checked against the key of the frames of their span with {} frames around it: {} differ by more than 1e-6, {} of them in a room of digital silence",
        keys,
        key::MARGIN,
        keys_differ,
        keys_differ_in_silence
    );
    Ok(())
}
