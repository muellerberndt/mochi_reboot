//! What a saved Mochi keeps of its mind, as bytes.
//!
//! A save is a run of named sections after a short head. A reader takes the sections it knows
//! by name and passes over the others, so a later mind can add a section and read an earlier
//! save. The sections of this mind:
//!
//! * `seed`: the seed its call and its draws came from;
//! * `traits`: what it was born with: its traits of one number in the order of the contract's
//!   table, then its taste, one number a kind of toy;
//! * `call`: its own call;
//! * `chance`: where its two streams of draws stand;
//! * `repertoire`: every trace with its depth, and which traces are words;
//! * `keys`: every trace as it is compared with a heard utterance;
//! * `heart`: its mood and its trust;
//! * `fright`: the moments since its last fright, the moments its body is stopped for after
//!   one, and whether a sharp sound reached it since its last moment;
//! * `recall`: for every trace its tape, the hold and the paid windows of its binding, and its
//!   tally a kind;
//! * `brain`: the brain's own bytes.
//!
//! A save with no `traits` is read as a Mochi with every factor at 1, the one the nursery
//! schools: a loaded mind has the traits its save holds and draws none. A save with no `keys`
//! is read with the key of each trace's code, one with no `heart` at the mood and the trust a
//! mind of its traits is born with, one with no `fright` as a mind that no fright stops and no
//! sharp sound waits for, and one with no `recall` with nothing kept for a trace.
//!
//! The head ends with the save's version. Version 1 names the saves of a mind with no
//! sections `traits` and `fright`, version 2 the saves of this mind; both are read, and a
//! save of another version is none of this layout.
//!
//! What lasts a few moments apart from a fright (an utterance on the ear and the window of its
//! word, the kind a word wants, its own utterance, where the hand was, the count of moments
//! asleep) is no part of a save: a loaded mind begins there as a mind made around its brain
//! does.

use crate::brain::{Answer, BrainPort};
use crate::chance::{Seeded, STREAM_CALL, STREAM_MIND, STREAM_WORDS};
use crate::mind::{Genes, Mind};
use crate::recall::{layout, Recall};
use crate::repertoire::key;
use crate::spec::spec;
use crate::traits::Traits;

/// The first bytes of a save.
pub const MAGIC: &[u8] = b"MOCHI-MIND";
/// The version a save is written with. The head and the sections' frames are those of
/// version 1; version 2 adds the sections `traits` and `fright`.
pub const VERSION: u8 = 2;
/// The earliest version a save is read from.
pub const EARLIEST: u8 = 1;

/// Named sections of bytes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sections {
    parts: Vec<(String, Vec<u8>)>,
}

impl Sections {
    pub fn new() -> Self {
        Sections::default()
    }

    /// Adds a section. A name is at most 255 bytes long.
    pub fn put(&mut self, name: &str, bytes: Vec<u8>) {
        assert!(name.len() <= 255, "a section's name is at most 255 bytes long");
        match self.parts.iter_mut().find(|(n, _)| n == name) {
            Some(part) => part.1 = bytes,
            None => self.parts.push((name.to_string(), bytes)),
        }
    }

    /// The bytes of the section `name`, None where the save holds none.
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.parts.iter().find(|(n, _)| n == name).map(|(_, b)| b.as_slice())
    }

    /// The names of the sections, in their order.
    pub fn names(&self) -> Vec<&str> {
        self.parts.iter().map(|(n, _)| n.as_str()).collect()
    }

    /// The head, then each section as the length of its name (1 byte), its name, the length
    /// of its bytes (8 bytes, least significant first) and its bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(MAGIC);
        out.push(VERSION);
        for (name, bytes) in &self.parts {
            out.push(name.len() as u8);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            out.extend_from_slice(bytes);
        }
        out
    }

    /// The sections of a save, None where the bytes are no save of this layout.
    pub fn from_bytes(bytes: &[u8]) -> Option<Sections> {
        let rest = bytes.strip_prefix(MAGIC)?;
        let (version, mut rest) = rest.split_first()?;
        if !(EARLIEST..=VERSION).contains(version) {
            return None;
        }
        let mut parts = Vec::new();
        while !rest.is_empty() {
            let (name_len, after) = rest.split_first()?;
            let name_len = *name_len as usize;
            if after.len() < name_len + 8 {
                return None;
            }
            let name = core::str::from_utf8(&after[..name_len]).ok()?.to_string();
            let len = u64::from_le_bytes(after[name_len..name_len + 8].try_into().ok()?);
            let after = &after[name_len + 8..];
            if (after.len() as u64) < len {
                return None;
            }
            let len = len as usize;
            parts.push((name, after[..len].to_vec()));
            rest = &after[len..];
        }
        Some(Sections { parts })
    }
}

/// Whether the bytes begin as a save of the mind does.
pub fn is_save(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

fn put_floats(out: &mut Vec<u8>, values: &[f64]) {
    for v in values {
        out.extend_from_slice(&v.to_le_bytes());
    }
}

/// A reader of the numbers of one section, least significant byte first.
struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        if self.0.len() < n {
            return None;
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Some(head)
    }

    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
    }

    fn u64(&mut self) -> Option<u64> {
        self.take(8).map(|b| u64::from_le_bytes(b.try_into().unwrap()))
    }

    fn i64(&mut self) -> Option<i64> {
        self.take(8).map(|b| i64::from_le_bytes(b.try_into().unwrap()))
    }

    fn f64(&mut self) -> Option<f64> {
        self.take(8).map(|b| f64::from_le_bytes(b.try_into().unwrap()))
    }

    fn floats(&mut self, n: usize) -> Option<Vec<f64>> {
        let all: Vec<f64> = (0..n).map(|_| self.f64()).collect::<Option<_>>()?;
        all.iter().all(|v| v.is_finite()).then_some(all)
    }

    fn done(&self) -> bool {
        self.0.is_empty()
    }
}

impl<B: BrainPort> Mind<B, Seeded> {
    /// The mind and its brain as bytes. The choice is put back at its own temperature first.
    pub fn save(&mut self) -> Answer<Vec<u8>> {
        self.calm()?;
        let mut sections = Sections::new();
        sections.put("seed", self.seed.to_le_bytes().to_vec());
        let mut traits = Vec::new();
        put_floats(&mut traits, &self.traits.numbers());
        sections.put("traits", traits);
        let mut call = Vec::new();
        put_floats(&mut call, &self.call);
        sections.put("call", call);
        let mut chance = Vec::new();
        chance.extend_from_slice(&self.chance.0.to_le_bytes());
        chance.extend_from_slice(&self.repertoire.chance.0.to_le_bytes());
        sections.put("chance", chance);
        let r = &self.repertoire;
        let mut words = Vec::new();
        words.extend_from_slice(&r.heard.to_le_bytes());
        words.extend_from_slice(&(r.codes.len() as u32).to_le_bytes());
        words.extend_from_slice(&(r.width as u32).to_le_bytes());
        for k in 0..r.codes.len() {
            words.extend_from_slice(&r.depth[k].to_le_bytes());
            words.push(r.word[k] as u8);
            put_floats(&mut words, &r.codes[k]);
        }
        sections.put("repertoire", words);
        let mut keys = Vec::new();
        keys.extend_from_slice(&(r.keys.len() as u32).to_le_bytes());
        keys.extend_from_slice(&(r.width as u32).to_le_bytes());
        for held in &r.keys {
            put_floats(&mut keys, held);
        }
        sections.put("keys", keys);
        let mut heart = Vec::new();
        put_floats(&mut heart, &[self.mood, self.trust]);
        sections.put("heart", heart);
        let mut fright = Vec::new();
        fright.extend_from_slice(&self.since_fright.to_le_bytes());
        fright.extend_from_slice(&self.startled.to_le_bytes());
        fright.push(self.scolded as u8);
        sections.put("fright", fright);
        let (lay, m) = (layout(), &self.recall);
        let mut recall = Vec::new();
        for size in [m.hold.len(), lay.bins, lay.answers, lay.kinds] {
            recall.extend_from_slice(&(size as u32).to_le_bytes());
        }
        for k in 0..m.hold.len() {
            recall.extend_from_slice(&m.hold[k].to_le_bytes());
            recall.extend_from_slice(&m.paid[k].to_le_bytes());
            put_floats(&mut recall, &m.tape[k]);
            put_floats(&mut recall, &m.name[k]);
        }
        sections.put("recall", recall);
        sections.put("brain", self.brain.save()?);
        Ok(sections.to_bytes())
    }

    /// A mind from the bytes `save` gave, None where they cannot be read. A section the save
    /// lacks is made as for a mind born from the save's seed.
    pub fn load(bytes: &[u8], handed: f64) -> Option<Self> {
        let sections = Sections::from_bytes(bytes)?;
        let brain = B::load(sections.get("brain")?)?;
        let seed = match sections.get("seed") {
            Some(bytes) => u64::from_le_bytes(bytes.try_into().ok()?),
            None => 0,
        };
        let (mut own, mut words) = (Seeded::new(seed, STREAM_MIND), Seeded::new(seed, STREAM_WORDS));
        if let Some(bytes) = sections.get("chance") {
            let mut r = Reader(bytes);
            own = Seeded(r.u64()?);
            words = Seeded(r.u64()?);
        }
        let traits = match sections.get("traits") {
            Some(bytes) if bytes.len() % 8 == 0 => {
                let mut r = Reader(bytes);
                Traits::of_numbers(&r.floats(bytes.len() / 8)?)?
            }
            Some(_) => return None,
            None => Traits::standard(),
        };
        let mut mind =
            Mind::with_chance(brain, handed, Genes::born(), traits, own, words, &mut Seeded::new(seed, STREAM_CALL)).ok()?;
        mind.seed = seed;
        let width = spec().ear_width();
        if let Some(bytes) = sections.get("call") {
            let mut r = Reader(bytes);
            mind.call = r.floats(width)?;
            if !r.done() {
                return None;
            }
        }
        if let Some(bytes) = sections.get("repertoire") {
            let mut r = Reader(bytes);
            let heard = r.u64()?;
            let count = r.u32()? as usize;
            if r.u32()? as usize != width || count > mind.repertoire.traces {
                return None;
            }
            let (mut codes, mut depth, mut word) = (Vec::new(), Vec::new(), Vec::new());
            for _ in 0..count {
                depth.push(r.f64()?);
                word.push(r.u8()? != 0);
                codes.push(r.floats(width)?);
            }
            if !r.done() || depth.iter().any(|d| !d.is_finite()) {
                return None;
            }
            mind.repertoire.heard = heard;
            mind.repertoire.keys = codes.iter().map(|code| key(code)).collect();
            mind.repertoire.codes = codes;
            mind.repertoire.depth = depth;
            mind.repertoire.word = word;
        }
        let count = mind.repertoire.codes.len();
        if let Some(bytes) = sections.get("keys") {
            let mut r = Reader(bytes);
            if r.u32()? as usize != count || r.u32()? as usize != width {
                return None;
            }
            mind.repertoire.keys = (0..count).map(|_| r.floats(width)).collect::<Option<_>>()?;
            if !r.done() {
                return None;
            }
        }
        if let Some(bytes) = sections.get("heart") {
            let mut r = Reader(bytes);
            let heart = r.floats(2)?;
            if !r.done() || heart.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return None;
            }
            (mind.mood, mind.trust) = (heart[0], heart[1]);
        }
        if let Some(bytes) = sections.get("fright") {
            let mut r = Reader(bytes);
            let (since, startled, scolded) = (r.i64()?, r.i64()?, r.u8()?);
            if !r.done() || since < 0 || startled < 0 || scolded > 1 {
                return None;
            }
            (mind.since_fright, mind.startled, mind.scolded) = (since, startled, scolded == 1);
        }
        mind.recall = Recall::new(count);
        if let Some(bytes) = sections.get("recall") {
            let lay = layout();
            let mut r = Reader(bytes);
            for size in [count, lay.bins, lay.answers, lay.kinds] {
                if r.u32()? as usize != size {
                    return None;
                }
            }
            let (mut tape, mut hold, mut paid, mut name) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for _ in 0..count {
                hold.push(r.f64().filter(|v| v.is_finite())?);
                paid.push(r.i64()?);
                tape.push(r.floats(lay.bins * lay.answers)?);
                name.push(r.floats(lay.kinds)?);
            }
            if !r.done() {
                return None;
            }
            mind.recall.restore(tape, hold, paid, name);
        }
        Some(mind)
    }
}
