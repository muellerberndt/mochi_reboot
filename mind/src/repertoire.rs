//! The repertoire: the few heard sounds a Mochi takes up as words of its own.
//!
//! Every utterance that reaches the ear leaves a trace. An utterance like an earlier one
//! deepens that trace by one and moves it toward the new take; every other trace fades by
//! `fade`. At each hearing the trace heard may be taken up as a word, with a chance of `take`
//! times its depth squared. A word taken up stays. The repertoire holds `most` words; a deeper
//! trace taken up after that replaces the shallowest word.
//!
//! The likeness of two utterances is one rule in two functions here, `key` and `likeness`,
//! with the bound `agree` of the contract (`mind.repertoire.agree`): two utterances are alike
//! at a cosine of `agree` between their keys.
//!
//! A spoken take (a hearing that comes with the key of the voice's ear, `voice/KEYS.md`) is
//! compared first with the takes a trace keeps: the last `kept` spoken takes that joined it. It
//! is like the trace whose nearest kept take lies at a warped likeness of `spoken_agree` or more
//! (`mochi_voice::key::likeness`). A spoken take like no trace that keeps takes is compared as a
//! take with no key is. The code of a trace is the mean of the codes that joined it in either
//! case: the brain sees no key.
//!
//! A born rule, with its constants. Learned: every trace, its depth and so which sounds become
//! words. The reference is `nursery/repertoire.py`.

use crate::chance::Chance;
use crate::coding::keyed;
use crate::num::{dot, sqrt, sum};
use crate::spec::RepertoireRules;
use mochi_voice::key::{likeness as warped, WIDTH as KEY_WIDTH};

/// A key the ear gave, as the repertoire takes it: None where it is empty, not a whole number
/// of frames, or holds a value that is no number.
pub fn spoken(key: Option<&[f32]>) -> Option<&[f32]> {
    key.filter(|k| !k.is_empty() && k.len() % KEY_WIDTH == 0 && k.iter().all(|v| v.is_finite()))
}

/// What an utterance is compared by: its key (`contract.keyed`).
pub fn key(code: &[f64]) -> Vec<f64> {
    keyed(code)
}

/// How alike an utterance is to a trace: the cosine between the utterance's key, which has
/// unit length, and the trace's key.
pub fn likeness(trace: &[f64], key: &[f64]) -> f64 {
    let squares: Vec<f64> = trace.iter().map(|v| v * v).collect();
    dot(trace, key) / (sqrt(sum(&squares)) + 1e-12)
}

/// A memory kept trace by trace with the repertoire (the memory of heard words): it is told of
/// every trace that goes and of every new one, at the hearing that makes the change.
pub trait Follow {
    /// A new trace was added after the last one.
    fn new_trace(&mut self);

    /// The trace `k` went; the traces after it moved down by one.
    fn gone(&mut self, k: usize);
}

/// For a repertoire no memory follows.
impl Follow for () {
    fn new_trace(&mut self) {}

    fn gone(&mut self, _: usize) {}
}

#[derive(Debug, Clone)]
pub struct Repertoire<C> {
    /// Width of a code.
    pub width: usize,
    pub agree: f64,
    pub fade: f64,
    pub take: f64,
    pub most: usize,
    pub traces: usize,
    pub kept: usize,
    pub spoken_agree: f64,
    /// Where the chance of a take-up and the draw of a word come from.
    pub chance: C,
    /// Each trace as the brain takes it.
    pub codes: Vec<Vec<f64>>,
    /// Each trace as it is compared (`key`).
    pub keys: Vec<Vec<f64>>,
    /// The depth of each trace.
    pub depth: Vec<f64>,
    /// Whether each trace is a word.
    pub word: Vec<bool>,
    /// Each trace's last spoken takes, each a key of whole frames.
    pub takes: Vec<Vec<Vec<f32>>>,
    /// Utterances heard.
    pub heard: u64,
    /// The trace of the last utterance heard.
    pub last: Option<usize>,
}

impl<C: Chance> Repertoire<C> {
    pub fn new(width: usize, rules: RepertoireRules, chance: C) -> Self {
        Repertoire {
            width,
            agree: rules.agree,
            fade: rules.fade,
            take: rules.take,
            most: rules.most,
            traces: rules.traces,
            kept: rules.kept,
            spoken_agree: rules.spoken_agree,
            chance,
            codes: Vec::new(),
            keys: Vec::new(),
            depth: Vec::new(),
            word: Vec::new(),
            takes: Vec::new(),
            heard: 0,
            last: None,
        }
    }

    /// The trace like a take: a spoken take (`key`) is first compared with the kept takes of
    /// the traces that keep any; then the code. None where none is.
    pub fn like_take(&self, code: &[f64], key: Option<&[f32]>) -> Option<usize> {
        if let (Some(key), false) = (spoken(key), self.codes.is_empty()) {
            let mut best: Option<(usize, f64)> = None;
            for (k, takes) in self.takes.iter().enumerate() {
                let near = takes.iter().map(|take| warped(key, take)).fold(f64::NEG_INFINITY, f64::max);
                if !takes.is_empty() && best.map_or(true, |(_, most)| near > most) {
                    best = Some((k, near));
                }
            }
            if let Some((k, near)) = best {
                if near >= self.spoken_agree {
                    return Some(k);
                }
            }
        }
        self.like(code)
    }

    /// The trace like `code`, None where none is.
    pub fn like(&self, code: &[f64]) -> Option<usize> {
        if self.codes.is_empty() {
            return None;
        }
        let key = key(code);
        if !key.iter().any(|v| *v != 0.0) {
            return None;
        }
        let mut best = 0;
        let mut most = f64::NEG_INFINITY;
        for (k, trace) in self.keys.iter().enumerate() {
            let cosine = likeness(trace, &key);
            if cosine > most {
                best = k;
                most = cosine;
            }
        }
        if most >= self.agree {
            Some(best)
        } else {
            None
        }
    }

    /// One utterance heard. Gives whether it was taken up as a word at this hearing. `follow`
    /// is the memory kept trace by trace with this repertoire.
    pub fn hear(&mut self, code: &[f64], follow: &mut dyn Follow) -> bool {
        self.hear_take(code, None, follow)
    }

    /// One utterance heard, with the key of the spoken take where the ear gives one.
    pub fn hear_take(&mut self, code: &[f64], said: Option<&[f32]>, follow: &mut dyn Follow) -> bool {
        let said = spoken(said);
        assert_eq!(code.len(), self.width, "a heard code has the repertoire's width");
        self.last = None;
        if !code.iter().any(|v| *v != 0.0) {
            return false;
        }
        self.heard += 1;
        for d in self.depth.iter_mut() {
            *d *= self.fade;
        }
        let k = match self.like_take(code, said) {
            None => {
                if self.codes.len() >= self.traces {
                    // the shallowest trace that is no word goes
                    let mut gone: Option<usize> = None;
                    for k in 0..self.codes.len() {
                        if !self.word[k] && gone.map_or(true, |g| self.depth[k] < self.depth[g]) {
                            gone = Some(k);
                        }
                    }
                    let Some(gone) = gone else {
                        return false;
                    };
                    self.codes.remove(gone);
                    self.keys.remove(gone);
                    self.depth.remove(gone);
                    self.word.remove(gone);
                    self.takes.remove(gone);
                    follow.gone(gone);
                }
                self.codes.push(code.to_vec());
                self.keys.push(key(code));
                self.depth.push(1.0);
                self.word.push(false);
                self.takes.push(Vec::new());
                follow.new_trace();
                self.codes.len() - 1
            }
            Some(k) => {
                self.depth[k] += 1.0;
                let depth = self.depth[k];
                for (held, new) in self.codes[k].iter_mut().zip(code) {
                    *held += (new - *held) / depth;
                }
                for (held, new) in self.keys[k].iter_mut().zip(key(code)) {
                    *held += (new - *held) / depth;
                }
                k
            }
        };
        if let Some(said) = said {
            let takes = &mut self.takes[k];
            takes.push(said.to_vec());
            let over = takes.len().saturating_sub(self.kept);
            takes.drain(..over);
        }
        self.last = Some(k);
        if self.word[k] || self.chance.uniform() >= (self.take * (self.depth[k] * self.depth[k])).min(1.0) {
            return false;
        }
        let words: Vec<usize> = (0..self.word.len()).filter(|i| self.word[*i]).collect();
        if words.len() >= self.most {
            let mut least = words[0];
            for i in &words {
                if self.depth[*i] < self.depth[least] {
                    least = *i;
                }
            }
            if self.depth[least] >= self.depth[k] {
                return false;
            }
            self.word[least] = false;
        }
        self.word[k] = true;
        true
    }

    /// The word of the repertoire like `sound`, None where it is no word.
    pub fn of(&self, sound: &[f64]) -> Option<Vec<f64>> {
        match self.like(sound) {
            Some(k) if self.word[k] => Some(self.codes[k].clone()),
            _ => None,
        }
    }

    /// A word of the repertoire, each with a chance by its depth; None where it holds none.
    pub fn draw(&mut self) -> Option<Vec<f64>> {
        let words: Vec<usize> = (0..self.word.len()).filter(|i| self.word[*i]).collect();
        if words.is_empty() {
            return None;
        }
        let depth: Vec<f64> = words.iter().map(|i| self.depth[*i].max(1e-9)).collect();
        let total = sum(&depth);
        // one even draw, read against the running sum of the chances
        let mut running = Vec::with_capacity(depth.len());
        let mut so_far = 0.0;
        for d in &depth {
            so_far += d / total;
            running.push(so_far);
        }
        let last = running[running.len() - 1];
        let u = self.chance.uniform();
        let mut pick = running.iter().filter(|c| **c / last <= u).count();
        if pick >= words.len() {
            pick = words.len() - 1;
        }
        Some(self.codes[words[pick]].clone())
    }

    /// The codes of the words.
    pub fn words(&self) -> Vec<Vec<f64>> {
        (0..self.word.len()).filter(|i| self.word[*i]).map(|i| self.codes[i].clone()).collect()
    }
}
