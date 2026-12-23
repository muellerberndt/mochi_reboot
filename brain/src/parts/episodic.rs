//! `cadence.memories.EpisodicRecords`: the episodic records whose vote joins the choice
//! (`memory_choice=True`). The place records are the brain's associative store (its
//! `hippocampus`, a `Synaptic` the caller passes in); the records hold beside them the context
//! records (`temporal`), keyed on the stream's temporal context, the store of direct payments
//! (`paid`, with an extinction threshold), the trust in each read, every stream's temporal
//! context, the key of its last decision, the reads' eligibility and the scores of a sampled
//! act, and each stream's recent path, along which a reward is replayed. The arithmetic is the
//! Python's, elementwise in its order; a reduction sums as NumPy sums (`np`).
//!
//! The core holds the records of the school's composition: a temporal context (context
//! records), a store of direct payments with its threshold, no hold (`memory_context_hold`
//! None) and the trust learned or None. Another composition is refused where its state is read.

use super::learner::Labels;
use super::memories::record_action;
use super::synaptic::Synaptic;
use super::trace::Rows;
use crate::np;
use crate::state::{refused, Array, Error, Named};

fn fault(text: &str) -> Error {
    Error::Shape(text.to_string())
}

/// One decision on a stream's path: its context key, the action (one per slot), the place key
/// it was taken on, its outcome, whether the outcome was received, and how far it was the
/// brain's best guess.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub key: Option<Vec<f64>>,
    pub action: Vec<i64>,
    pub observation: Vec<f64>,
    pub reward: f64,
    pub received: bool,
    pub guess: f64,
}

/// The store a held read comes from (`held`'s `memory`): the records' expectation over both
/// reads, or one store alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Store {
    Expected,
    Place,
    Temporal,
    Paid,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Episodic {
    /// The share the past keeps per moment (`memory_context`).
    pub share: f64,
    /// The extinction threshold (`memory_extinction`).
    pub extinction: f64,
    /// The decisions a reward replays (`REPLAY`) and the value a demonstration is recorded at.
    pub steps: usize,
    pub demonstrations: f64,
    /// The place key's width; a context key adds the motor neurons.
    pub width: usize,
    /// Each motor slot's first neuron.
    pub offsets: Vec<i64>,
    pub temporal: Synaptic,
    pub paid: Synaptic,
    /// How far the vote counts each read, the place read's first; None is their mean.
    pub trust: Option<Vec<f64>>,
    pub context: Option<Rows>,
    pub decision: Option<Rows>,
    pub trace: Option<Rows>,
    pub pending: Option<Rows>,
    pub paths: Vec<Vec<Entry>>,
}

/// `_chosen`: each row's chosen motor neurons, one per row (`(batch,)`) or one per slot
/// (`(batch, slots)`, the slots' neurons from `offsets`).
fn chosen(action: &Labels, offsets: &[i64], motor: usize) -> Result<Vec<Vec<usize>>, Error> {
    let rows = *action.shape.first().ok_or_else(|| fault("action"))?;
    let each = if action.shape.len() == 2 { action.shape[1] } else { 1 };
    if action.data.len() != rows * each || action.shape.len() > 2
        || (action.shape.len() == 2 && offsets.len() != each)
    {
        return Err(fault("an action of each motor slot"));
    }
    let mut out = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut row = Vec::with_capacity(each);
        for s in 0..each {
            let mut c = action.data[r * each + s]
                + if action.shape.len() == 2 { offsets[s] } else { 0 };
            if c < 0 {
                c += motor as i64;
            }
            if c < 0 || c as usize >= motor {
                return Err(fault("an action outside the motor neurons"));
            }
            row.push(c as usize);
        }
        out.push(row);
    }
    Ok(out)
}

fn read_rows(read: Vec<Vec<f64>>, cols: usize) -> Rows {
    let rows = read.len();
    Rows { rows, cols, data: read.concat() }
}

fn any(mask: &[bool]) -> bool {
    mask.iter().any(|&x| x)
}

fn optional(s: &Named, name: &str) -> Result<Option<Rows>, Error> {
    if s.has(name) { Ok(Some(Rows::read(s, name)?)) } else { Ok(None) }
}

/// The records of a composition the core holds no port of.
fn unheld(what: &str) -> Error {
    Error::Missing(format!("the core holds episodic records {what}"))
}

impl Episodic {
    // -- the state

    pub fn import(s: &Named) -> Result<Episodic, Error> {
        if s.has("config.hold") {
            return Err(unheld("without a hold (memory_context_hold)"));
        }
        if !s.holds("temporal") {
            return Err(unheld("with a temporal context (memory_context)"));
        }
        if !s.holds("paid") {
            return Err(unheld("with an extinction threshold (memory_extinction)"));
        }
        let temporal = Synaptic::import(&s.under("temporal"))?;
        let paid = Synaptic::import(&s.under("paid"))?;
        let width = usize::try_from(s.i64("width")?).map_err(|_| fault("width"))?;
        let steps = usize::try_from(s.i64("config.steps")?).map_err(|_| fault("config.steps"))?;
        let offsets = s.i64s("offsets")?;
        let motor = temporal.post.len();
        if temporal.pre.len() != width + motor || paid.post.len() != motor
            || paid.pre.len() != width || offsets.is_empty()
            || offsets.iter().any(|&o| o < 0 || o as usize >= motor.max(1))
        {
            return Err(fault("the context records key the place key and the motor neurons"));
        }
        let trust = if s.has("trust") { Some(s.f64s("trust")?) } else { None };
        if trust.as_ref().is_some_and(|t| t.len() != 2) {
            return Err(fault("trust: one number for each read"));
        }
        let mut held = Episodic {
            share: s.f64("config.share")?,
            extinction: s.f64("config.extinction")?,
            steps,
            demonstrations: s.f64("config.demonstrations")?,
            width,
            offsets,
            temporal,
            paid,
            trust,
            context: optional(s, "context")?,
            decision: optional(s, "decision")?,
            trace: optional(s, "trace")?,
            pending: optional(s, "pending")?,
            paths: Vec::new(),
        };
        if held.extinction == 0.0 {
            return Err(unheld("with an extinction threshold (memory_extinction)"));
        }
        let lengths = s.i64s("path.lengths")?;
        let streams = lengths.len();
        let longest = lengths.iter().copied().max().unwrap_or(0).max(0) as usize;
        let key_width = width + motor;
        let slots = held.offsets.len();
        let each = if slots > 1 { slots } else { 1 };
        let keys = s.f64s("path.keys")?;
        let actions = s.i64s("path.actions")?;
        let observations = s.f64s("path.observations")?;
        let rewards = s.f64s("path.rewards")?;
        let received = s.bools("path.received")?;
        let guesses = s.f64s("path.guess")?;
        let cells = streams * longest;
        if keys.len() != cells * key_width || actions.len() != cells * each
            || observations.len() != cells * width || rewards.len() != cells
            || received.len() != cells || guesses.len() != cells
        {
            return Err(fault("the paths hold an entry of each kind for each decision"));
        }
        for (row, &length) in lengths.iter().enumerate() {
            let mut path = Vec::new();
            for index in 0..length.max(0) as usize {
                let at = row * longest + index;
                path.push(Entry {
                    key: Some(keys[at * key_width..(at + 1) * key_width].to_vec()),
                    action: actions[at * each..(at + 1) * each].to_vec(),
                    observation: observations[at * width..(at + 1) * width].to_vec(),
                    reward: rewards[at],
                    received: received[at],
                    guess: guesses[at],
                });
            }
            held.paths.push(path);
        }
        let streamed = [&held.context, &held.decision];
        if streamed.iter().any(|x| x.as_ref().is_some_and(|x| x.cols != key_width))
            || [&held.trace, &held.pending].iter()
                .any(|x| x.as_ref().is_some_and(|x| x.cols != 2))
        {
            return Err(fault("a stream's context and key hold the context records' width"));
        }
        Ok(held)
    }

    pub fn export(&self, out: &mut Named) {
        out.put("config.share", Array::scalar_f64(self.share));
        out.put("config.extinction", Array::scalar_f64(self.extinction));
        out.put("config.steps", Array::scalar_i64(self.steps as i64));
        out.put("config.demonstrations", Array::scalar_f64(self.demonstrations));
        out.put("width", Array::scalar_i64(self.width as i64));
        out.put("offsets", Array::from_i64(&[self.offsets.len()], &self.offsets));
        if let Some(t) = &self.trust {
            out.put("trust", Array::from_f64(&[t.len()], t));
        }
        let mut store = Named::new();
        self.temporal.export(&mut store);
        out.put_under("temporal", &store);
        let mut store = Named::new();
        self.paid.export(&mut store);
        out.put_under("paid", &store);
        for (name, held) in [("context", &self.context), ("decision", &self.decision),
                             ("trace", &self.trace), ("pending", &self.pending)] {
            if let Some(x) = held {
                out.put(name, x.array());
            }
        }
        let motor = self.motor();
        let key_width = self.width + motor;
        let streams = self.paths.len();
        let longest = self.paths.iter().map(|p| p.len()).max().unwrap_or(0);
        let slots = self.offsets.len();
        let each = if slots > 1 { slots } else { 1 };
        let cells = streams * longest;
        let mut keys = vec![0.0; cells * key_width];
        let mut actions = vec![0i64; cells * each];
        let mut observations = vec![0.0; cells * self.width];
        let mut rewards = vec![0.0; cells];
        let mut received = vec![false; cells];
        let mut guesses = vec![0.0; cells];
        for (row, path) in self.paths.iter().enumerate() {
            for (index, entry) in path.iter().enumerate() {
                let at = row * longest + index;
                if let Some(key) = &entry.key {
                    keys[at * key_width..(at + 1) * key_width].copy_from_slice(key);
                }
                actions[at * each..(at + 1) * each].copy_from_slice(&entry.action);
                observations[at * self.width..(at + 1) * self.width]
                    .copy_from_slice(&entry.observation);
                rewards[at] = entry.reward;
                received[at] = entry.received;
                guesses[at] = entry.guess;
            }
        }
        let lengths: Vec<i64> = self.paths.iter().map(|p| p.len() as i64).collect();
        out.put("path.lengths", Array::from_i64(&[streams], &lengths));
        out.put("path.keys", Array::from_f64(&[streams, longest, key_width], &keys));
        let shape: Vec<usize> = if slots > 1 { vec![streams, longest, slots] }
                                else { vec![streams, longest] };
        out.put("path.actions", Array::from_i64(&shape, &actions));
        out.put("path.observations",
                Array::from_f64(&[streams, longest, self.width], &observations));
        out.put("path.rewards", Array::from_f64(&[streams, longest], &rewards));
        out.put("path.received", Array::from_bool(&[streams, longest], &received));
        out.put("path.guess", Array::from_f64(&[streams, longest], &guesses));
    }

    /// The motor neurons.
    pub fn motor(&self) -> usize {
        self.temporal.post.len()
    }

    // -- the vote

    /// `keyed(code, context)`: the key of a decision on this observation code in a temporal
    /// context, `(batch, width + motor)`: the code at the share `1 - share`, the context
    /// before it the rest.
    pub fn keyed(&self, code: &Rows, context: Option<&Rows>) -> Result<Rows, Error> {
        if code.cols != self.width {
            return Err(fault("a place key of the records' width"));
        }
        let cols = self.width + self.motor();
        let keep = self.share;
        let mut fresh = Rows::zeros(code.rows, cols);
        for r in 0..code.rows {
            fresh.data[r * cols..r * cols + self.width].copy_from_slice(code.row(r));
        }
        match context {
            Some(context) if context.rows == code.rows && keep != 0.0 => {
                if context.cols != cols {
                    return Err(fault("a temporal context of the context records' width"));
                }
                let data = context.data.iter().zip(&fresh.data)
                    .map(|(c, f)| keep * c + (1.0 - keep) * f).collect();
                Ok(Rows { rows: code.rows, cols, data })
            }
            _ if keep != 0.0 => {
                fresh.data.iter_mut().for_each(|f| *f *= 1.0 - keep);
                Ok(fresh)
            }
            _ => Ok(fresh),
        }
    }

    /// `key(code)`: the temporal key of a decision on this observation code, taken before
    /// the decision moves the stream's context on.
    pub fn key(&self, code: &Rows) -> Result<Rows, Error> {
        self.keyed(code, self.context.as_ref())
    }

    /// `decided(batch)`: the context key of each stream's last decision, when it belongs to
    /// this batch.
    pub fn decided(&self, batch: usize) -> Option<&Rows> {
        self.decision.as_ref().filter(|d| d.rows == batch)
    }

    /// `reads(code, key)`: the place read of the place key and, with a key, the context read.
    pub fn reads(&self, place: &Synaptic, code: &Rows, key: Option<&Rows>)
                 -> Result<Vec<Rows>, Error> {
        let motor = self.motor();
        let mut out = vec![read_rows(place.recall(&code.data, &[code.rows, code.cols])?, motor)];
        if let Some(key) = key {
            out.push(read_rows(self.temporal.recall(&key.data, &[key.rows, key.cols])?, motor));
        }
        Ok(out)
    }

    /// Two reads as their mean (`0.5 * (a + b)`), or one read as it is.
    fn mean_of(reads: &[Rows]) -> Rows {
        match reads {
            [one] => one.clone(),
            [a, b, ..] => Rows {
                rows: a.rows, cols: a.cols,
                data: a.data.iter().zip(&b.data).map(|(x, y)| 0.5 * (x + y)).collect(),
            },
            [] => Rows::zeros(0, 0),
        }
    }

    /// `sum(w * read for w, read in zip(weights, reads))`, Python's sum from 0.
    fn weighted(weights: &[f64], reads: &[Rows]) -> Rows {
        let first = &reads[0];
        let mut data: Vec<f64> = first.data.iter().map(|x| 0.0 + weights[0] * x).collect();
        for (w, read) in weights.iter().zip(reads).skip(1) {
            for (d, x) in data.iter_mut().zip(&read.data) {
                *d += w * x;
            }
        }
        Rows { rows: first.rows, cols: first.cols, data }
    }

    /// `weigh(reads)`: the vote, each read times its trust; their mean without one.
    pub fn weigh(&self, reads: &[Rows]) -> Rows {
        match &self.trust {
            None => Self::mean_of(reads),
            Some(trust) => {
                let used = reads.len().min(trust.len());
                Self::weighted(&trust[..used], &reads[..used])
            }
        }
    }

    /// `expected(reads)`: what the records expect of every motor neuron, the mean of the
    /// reads under the trust in each, in the units of one read.
    pub fn expected(&self, reads: &[Rows]) -> Rows {
        let Some(trust) = &self.trust else { return Self::mean_of(reads) };
        let used = reads.len().min(trust.len());
        let total = np::sum(&trust[..used]);
        if total <= 0.0 {
            return Self::mean_of(reads);
        }
        let shares: Vec<f64> = trust[..used].iter().map(|t| t / total).collect();
        Self::weighted(&shares, &reads[..used])
    }

    /// `vote(code, key)`: the records' vote for every motor neuron.
    pub fn vote(&self, place: &Synaptic, code: &Rows, key: Option<&Rows>) -> Result<Rows, Error> {
        Ok(self.weigh(&self.reads(place, code, key)?))
    }

    /// `chose(reads, action, p, weight)`: a sampled act's scores, per stream and read, how
    /// much more the read held for the chosen action than for the policy's choices on average
    /// (`p` the probabilities it was drawn from, `(batch, slots, largest)` or `(batch,
    /// motor)`), the slots added up, each at its `weight`. A greedy act (`p` None) has none.
    pub fn chose(&mut self, reads: &[Rows], action: &Labels, p: Option<(&[f64], &[usize])>,
                 weight: Option<&[f64]>) -> Result<(), Error> {
        self.pending = None;
        let (Some(trust), Some((p, shape))) = (&self.trust, p) else { return Ok(()) };
        let rows = *action.shape.first().ok_or_else(|| fault("action"))?;
        let slots = self.offsets.len();
        let each = action.data.len().checked_div(rows).unwrap_or(0);
        let largest = p.len().checked_div(rows * slots).unwrap_or(0);
        if shape.first() != Some(&rows) || each != slots || largest * rows * slots != p.len()
            || weight.is_some_and(|w| w.len() != slots)
        {
            return Err(fault("an act's choices and its probabilities hold a row a stream"));
        }
        let motor = self.motor();
        let mut scores = vec![0.0; rows * trust.len()];
        for slot in 0..slots {
            let start = self.offsets[slot] as usize;
            let stop = if slot + 1 < slots { self.offsets[slot + 1] as usize } else { motor };
            if stop < start || stop - start > largest {
                return Err(fault("a motor slot outside the probabilities"));
            }
            let factor = weight.map_or(1.0, |w| w[slot]);
            for (k, read) in reads.iter().enumerate().take(trust.len()) {
                for r in 0..rows {
                    let held = &read.row(r)[start..stop];
                    let at = (r * slots + slot) * largest;
                    let products: Vec<f64> = (0..stop - start).map(|j| p[at + j] * held[j])
                        .collect();
                    let usual = np::sum(&products);
                    let act = usize::try_from(action.data[r * slots + slot]).ok()
                        .filter(|&a| a < stop - start)
                        .ok_or_else(|| fault("an act's choice outside its motor slot"))?;
                    scores[r * trust.len() + k] += factor * (held[act] - usual);
                }
            }
        }
        self.pending = Some(Rows { rows, cols: trust.len(), data: scores });
        Ok(())
    }

    /// `learn_trust(delta, done, rate=, decay=)`: the act's scores join the eligibility, and
    /// the dopamine steps the trust by `rate * delta * z / (1 + |z|^2)`, the mean over the
    /// streams; no trust below zero, a step past one in all ends at the nearest trust that adds
    /// up to one. A stream whose episode ended forgets its eligibility.
    pub fn learn_trust(&mut self, delta: &[f64], done: &[bool], rate: f64, decay: f64)
                       -> Result<(), Error> {
        let scores = self.pending.take();
        let (Some(trust), Some(scores)) = (self.trust.clone(), scores) else {
            self.trace = None;
            return Ok(());
        };
        let (rows, cols) = (scores.rows, scores.cols);
        if delta.len() != rows || done.len() != rows {
            return Err(fault("an outcome's dopamine and ends hold a row a stream"));
        }
        let trace = match &self.trace {
            Some(kept) if kept.rows == rows && kept.cols == cols => Rows {
                rows, cols,
                data: kept.data.iter().zip(&scores.data).map(|(k, s)| decay * k + s).collect(),
            },
            _ => scores,
        };
        let mut step = vec![0.0; rows * cols];
        for r in 0..rows {
            let row = trace.row(r);
            let squares: Vec<f64> = row.iter().map(|z| z * z).collect();
            let energy = 1.0 + np::sum(&squares);
            for c in 0..cols {
                step[r * cols + c] = delta[r] * row[c] / energy;
            }
        }
        let mean: Vec<f64> = np::sum_rows(&step, cols).iter().map(|s| s / rows as f64).collect();
        let moved: Vec<f64> = trust.iter().zip(&mean).map(|(t, m)| t + rate * m).collect();
        let excess = np::sum(&moved) - 1.0;
        let over = if 0.0 > excess { 0.0 } else { excess };
        let count = moved.len() as f64;
        self.trust = Some(moved.iter().map(|t| np::clip(t - over / count, 0.0, 1.0)).collect());
        let mut kept = trace;
        for (r, &ended) in done.iter().enumerate() {
            if ended {
                kept.data[r * cols..(r + 1) * cols].iter_mut().for_each(|z| *z = 0.0);
            }
        }
        self.trace = Some(kept);
        Ok(())
    }

    /// `fade(decay, done)`: a moment passed with nothing learned: the eligibility fades; a
    /// stream whose episode ended forgets it.
    pub fn fade(&mut self, decay: f64, done: &[bool]) -> Result<(), Error> {
        if let Some(trace) = self.trace.as_mut() {
            if done.len() != trace.rows {
                return Err(fault("done holds a row a stream"));
            }
            let cols = trace.cols.max(1);
            for (k, z) in trace.data.iter_mut().enumerate() {
                *z = if done[k / cols] { 0.0 } else { decay * *z };
            }
        }
        Ok(())
    }

    // -- a decision and its path

    /// `move(key, action)`: what the stream did joins its temporal context after what it saw,
    /// the issued command at the share `1 - share`.
    fn moved(&mut self, key: &Rows, action: &Labels) -> Result<(), Error> {
        let motor = self.motor();
        let picked = chosen(action, &self.offsets, motor)?;
        if key.cols != self.width + motor || picked.len() != key.rows {
            return Err(fault("a decision's key and its action hold a row a stream"));
        }
        self.decision = Some(key.clone());
        let mut context = key.clone();
        let share = 1.0 - self.share;
        for (r, row) in picked.iter().enumerate() {
            let mut command = vec![0.0; motor];
            for &c in row {
                command[c] = 1.0;
            }
            let at = r * key.cols + self.width;
            for (x, c) in context.data[at..at + motor].iter_mut().zip(&command) {
                *x += share * c;
            }
        }
        self.context = Some(context);
        Ok(())
    }

    /// `decide(place, key, action, guess)`: the temporal context moves on, and with replay the
    /// decision joins the stream's path with how far it was the best guess.
    pub fn decide(&mut self, place: &Rows, key: Option<&Rows>, action: &Labels,
                  guess: Option<&[f64]>) -> Result<(), Error> {
        if let Some(key) = key {
            self.moved(key, action)?;
        }
        if self.steps != 0 {
            let guess = guess.ok_or_else(|| fault("a decision on a path needs its guess"))?;
            self.extend(place, key, action, guess)?;
        }
        Ok(())
    }

    /// `extend(x, key, action, guess)`: each stream's decision joins its recent path; one
    /// taken on the code of the stream's previous decision replaces it, unless that one's
    /// own outcome was received and was not nothing.
    fn extend(&mut self, x: &Rows, key: Option<&Rows>, action: &Labels, guess: &[f64])
              -> Result<(), Error> {
        let each = action.data.len().checked_div(x.rows).unwrap_or(0);
        if action.shape.first() != Some(&x.rows) || guess.len() != x.rows
            || key.is_some_and(|k| k.rows != x.rows)
        {
            return Err(fault("a decision holds a row a stream"));
        }
        if self.paths.len() != x.rows {
            self.paths = vec![Vec::new(); x.rows];
        }
        let keep = self.steps + 1;
        for (row, path) in self.paths.iter_mut().enumerate() {
            let entry = Entry {
                key: key.map(|k| k.row(row).to_vec()),
                action: action.data[row * each..(row + 1) * each].to_vec(),
                observation: x.row(row).to_vec(),
                reward: 0.0,
                received: false,
                guess: guess[row],
            };
            let bound = path.last().is_some_and(|last| last.received && last.reward != 0.0);
            let same = path.last().is_some_and(|last| last.observation == entry.observation);
            if !bound && same {
                *path.last_mut().unwrap() = entry;
            } else {
                path.push(entry);
                if path.len() > keep {
                    path.drain(..path.len() - keep);
                }
            }
        }
        Ok(())
    }

    /// `received(reward)`: the outcome of each stream's last decision joins its path.
    pub fn received(&mut self, reward: &[f64]) {
        if self.paths.len() != reward.len() {
            return;
        }
        for (path, &r) in self.paths.iter_mut().zip(reward) {
            if let Some(last) = path.last_mut() {
                last.reward = r;
                last.received = true;
            }
        }
    }

    /// `reset(batch, rows)`: the streams in `rows` begin their next attempt with no temporal
    /// context and no path; all streams afresh without `rows`. The records and the trust stay.
    pub fn reset(&mut self, batch: usize, rows: Option<&[usize]>) {
        let Some(rows) = rows else {
            self.context = None;
            self.decision = None;
            self.trace = None;
            self.pending = None;
            self.paths = Vec::new();
            return;
        };
        if let Some(context) = self.context.as_mut().filter(|c| c.rows == batch) {
            let cols = context.cols;
            for &r in rows {
                context.data[r * cols..(r + 1) * cols].iter_mut().for_each(|x| *x = 0.0);
            }
        }
        if self.paths.len() == batch {
            for &r in rows {
                self.paths[r].clear();
            }
        }
    }

    // -- an outcome's write and its replay

    /// `held(observations, keys, action, memory)`: each stream's record of its chosen action
    /// in reward units, the mean over the slots of a slotted readout.
    pub fn held(&self, place: &Synaptic, observations: &Rows, keys: Option<&Rows>,
                action: &Labels, store: Store) -> Result<Vec<f64>, Error> {
        let batch = *action.shape.first().ok_or_else(|| fault("action"))?;
        let scale = match store {
            Store::Expected | Store::Place => place.amplitude,
            Store::Temporal => self.temporal.amplitude,
            Store::Paid => self.paid.amplitude,
        };
        if scale == 0.0 {
            return Ok(vec![0.0; batch]);
        }
        let motor = self.motor();
        let read = match store {
            Store::Expected => self.expected(&self.reads(place, observations, keys)?),
            other => {
                let keys = keys.ok_or_else(|| fault("one store is read under its keys"))?;
                let memory = match other {
                    Store::Place => place,
                    Store::Temporal => &self.temporal,
                    _ => &self.paid,
                };
                read_rows(memory.recall(&keys.data, &[keys.rows, keys.cols])?, motor)
            }
        };
        let picked = chosen(action, &self.offsets, motor)?;
        if read.rows != batch {
            return Err(fault("a read holds a row a stream"));
        }
        Ok(picked.iter().enumerate().map(|(r, row)| {
            let votes: Vec<f64> = row.iter().map(|&c| read.at(r, c) / scale).collect();
            if action.shape.len() == 2 { np::mean(&votes) } else { votes[0] }
        }).collect())
    }

    /// `remember(observations, keys, action, value, streams, salience)`: the write for the
    /// streams in `streams`: the place records under the place keys and the context records
    /// under the decision's keys.
    #[allow(clippy::too_many_arguments)]
    pub fn remember(&mut self, place: &mut Synaptic, observations: &Rows, keys: Option<&Rows>,
                    action: &Labels, value: &[f64], streams: &[bool], salience: Option<&[f64]>)
                    -> Result<(), Error> {
        let batch = *action.shape.first().ok_or_else(|| fault("action"))?;
        let sized = salience.map_or_else(|| vec![0.0; batch], |s| s.to_vec());
        record_action(place, &observations.data, &[observations.rows, observations.cols],
                      &action.data, &action.shape, value, &sized, Some(streams), &self.offsets)?;
        if let Some(keys) = keys {
            record_action(&mut self.temporal, &keys.data, &[keys.rows, keys.cols], &action.data,
                          &action.shape, value, &sized, Some(streams), &self.offsets)?;
        }
        Ok(())
    }

    /// `outcome(observations, action, reward, done, learned, gamma=, woken=, salience=)`: the
    /// outcome of the last decision recorded for the streams in `learned` where it is known (a
    /// reward or a punishment, the end of an attempt, a surprise that woke a calm brain, a
    /// positive salience); a zero outcome extinguishes a record the action earned by its own
    /// payments here; a reward joins the direct payments and is replayed along the path.
    #[allow(clippy::too_many_arguments)]
    pub fn outcome(&mut self, place: &mut Synaptic, observations: &Rows, action: &Labels,
                   reward: &[f64], done: &[bool], learned: &[bool], gamma: f64, woken: bool,
                   salience: Option<&[f64]>) -> Result<(), Error> {
        let batch = reward.len();
        if done.len() != batch || learned.len() != batch
            || action.shape.first() != Some(&batch) || observations.rows != batch
            || salience.is_some_and(|s| s.len() != batch)
        {
            return Err(fault("an outcome holds a row a stream"));
        }
        let mut known: Vec<bool> = (0..batch).map(|b| {
            let marked = salience.is_some_and(|s| s[b] > 0.0);
            learned[b] && (reward[b] != 0.0 || done[b] || woken || marked)
        }).collect();
        let keys = self.decided(batch).cloned();
        let held = self.held(place, observations, keys.as_ref(), action, Store::Expected)?;
        let surprise: Vec<f64> = (0..batch)
            .map(|b| if done[b] { reward[b] } else { reward[b] - held[b] }).collect();
        let zero: Vec<bool> = (0..batch)
            .map(|b| learned[b] && !known[b] && reward[b] == 0.0).collect();
        if any(&zero) {
            let direct = self.held(place, observations, Some(observations), action, Store::Paid)?;
            for b in 0..batch {
                known[b] |= zero[b] && held[b] >= self.extinction && direct[b] >= self.extinction;
            }
        }
        if any(&known) {
            self.remember(place, observations, keys.as_ref(), action, reward, &known, salience)?;
        }
        let paid: Vec<bool> = (0..batch).map(|b| learned[b] && reward[b] > 0.0).collect();
        if any(&paid) {
            record_action(&mut self.paid, &observations.data, &[batch, observations.cols],
                          &action.data, &action.shape, &vec![1.0; batch], &vec![0.0; batch],
                          Some(&paid), &self.offsets)?;
        }
        self.replay(place, reward, &surprise, done, learned, gamma)
    }

    /// `replay(reward, surprise, done, learned, gamma=)`: reverse replay of a reward along
    /// each paid stream's path, back to the last decision whose outcome was known, discounted
    /// by `gamma` per step: a closed episode into both kinds of record, a continuing life by
    /// its surprise into the context records and into the place records as far as the
    /// decision was an exploration.
    fn replay(&mut self, place: &mut Synaptic, reward: &[f64], surprise: &[f64], done: &[bool],
              learned: &[bool], gamma: f64) -> Result<(), Error> {
        let width = reward.len();
        if self.steps == 0 || self.paths.len() != width {
            return Ok(());
        }
        let mut rows: Vec<usize> = (0..width)
            .filter(|&b| reward[b] > 0.0 && surprise[b] > 0.0 && learned[b])
            .filter(|&b| !self.paths[b].is_empty()).collect();
        let slots = self.offsets.len();
        let each = if slots > 1 { slots } else { 1 };
        let action_shape = if slots > 1 { vec![width, slots] } else { vec![width] };
        for k in 1..=self.steps {
            let discount = np::pow(gamma, k as f64);
            if discount == 0.0 {
                break;
            }
            rows.retain(|&row| {
                let path = &self.paths[row];
                path.len() > k && path[path.len() - 1 - k].received
                    && path[path.len() - 1 - k].reward == 0.0
            });
            if rows.is_empty() {
                break;
            }
            let earlier: Vec<Entry> = rows.iter()
                .map(|&row| self.paths[row][self.paths[row].len() - 1 - k].clone()).collect();
            let mut observations = Rows::zeros(width, self.width);
            let mut keys = earlier[0].key.as_ref().map(|key| Rows::zeros(width, key.len()));
            let mut action = Labels { data: vec![0; width * each], shape: action_shape.clone() };
            let mut ended = vec![false; width];
            let mut guess = vec![1.0; width];
            for (&row, entry) in rows.iter().zip(&earlier) {
                let cols = self.width;
                observations.data[row * cols..(row + 1) * cols]
                    .copy_from_slice(&entry.observation);
                if let Some(keys) = keys.as_mut() {
                    let key = entry.key.as_ref().ok_or_else(|| fault("a path's keys"))?;
                    let kc = keys.cols;
                    keys.data[row * kc..(row + 1) * kc].copy_from_slice(key);
                }
                action.data[row * each..(row + 1) * each].copy_from_slice(&entry.action);
                ended[row] = done[row];
                guess[row] = entry.guess;
            }
            let mut held = self.held(place, &observations, keys.as_ref(), &action,
                                     Store::Expected)?;
            if let Some(keys) = keys.as_ref() {
                if !rows.iter().all(|&r| ended[r]) {
                    let context = self.held(place, keys, Some(keys), &action, Store::Temporal)?;
                    for b in 0..width {
                        if !ended[b] {
                            held[b] = context[b];
                        }
                    }
                }
            }
            let mut credit = vec![0.0; width];
            for &r in &rows {
                credit[r] = np::minimum(discount * surprise[r], discount * reward[r] - held[r]);
            }
            let write: Vec<bool> = credit.iter().map(|&c| c > 0.0).collect();
            let value: Vec<f64> = held.iter().zip(&credit).map(|(h, c)| h + c).collect();
            let closed: Vec<bool> = (0..width).map(|b| write[b] && ended[b]).collect();
            if any(&closed) {
                self.remember(place, &observations, keys.as_ref(), &action, &value, &closed,
                              None)?;
            }
            let open: Vec<bool> = (0..width).map(|b| write[b] && !ended[b]).collect();
            if any(&open) {
                let keys = keys.as_ref().ok_or_else(|| fault("a continuing replay's keys"))?;
                let steady = vec![0.0; width];
                record_action(&mut self.temporal, &keys.data, &[keys.rows, keys.cols],
                              &action.data, &action.shape, &value, &steady, Some(&open),
                              &self.offsets)?;
                let before = self.held(place, &observations, Some(&observations), &action,
                                       Store::Place)?;
                let surprising: Vec<f64> = (0..width).map(|b| credit[b] * (1.0 - guess[b]))
                    .collect();
                let mut gain: Vec<bool> = (0..width).map(|b| open[b] && surprising[b] > 0.0)
                    .collect();
                if any(&gain) {
                    let target: Vec<f64> = (0..width).map(|b| {
                        before[b] + np::minimum(surprising[b], discount * reward[b] - before[b])
                    }).collect();
                    for b in 0..width {
                        gain[b] &= target[b] > before[b];
                    }
                    if any(&gain) {
                        record_action(place, &observations.data,
                                      &[observations.rows, observations.cols], &action.data,
                                      &action.shape, &target, &steady, Some(&gain),
                                      &self.offsets)?;
                    }
                }
            }
        }
        Ok(())
    }
}

// -- one call of the records, by name, for the replay check

/// The records with the place records they vote with (the brain's `hippocampus`), as a
/// call of the part crosses them: the place records under `place.*`.
pub struct Part {
    pub place: Synaptic,
    pub records: Episodic,
}

fn optional_rows(args: &Named, name: &str) -> Result<Option<Rows>, Error> {
    if args.has(name) { Ok(Some(Rows::read(args, name)?)) } else { Ok(None) }
}

fn labels(args: &Named, name: &str) -> Result<Labels, Error> {
    Ok(Labels { data: args.i64s(name)?, shape: args.shape(name)? })
}

fn reads_of(args: &Named, prefix: &str) -> Result<Vec<Rows>, Error> {
    let mut out = Vec::new();
    while args.has(&format!("{prefix}.{}", out.len())) {
        out.push(Rows::read(args, &format!("{prefix}.{}", out.len()))?);
    }
    Ok(out)
}

fn floats(args: &Named, name: &str) -> Result<Option<Vec<f64>>, Error> {
    if args.has(name) { Ok(Some(args.f64s(name)?)) } else { Ok(None) }
}

impl Part {
    pub fn import(s: &Named) -> Result<Part, Error> {
        Ok(Part { place: Synaptic::import(&s.under("place"))?, records: Episodic::import(s)? })
    }

    pub fn export(&self, out: &mut Named) {
        self.records.export(out);
        let mut place = Named::new();
        self.place.export(&mut place);
        out.put_under("place", &place);
    }

    pub fn call(&mut self, method: &str, args: &Named, out: &mut Named) -> Result<(), Error> {
        let Part { place, records } = self;
        match method {
            "key" => out.put("key", records.key(&Rows::read(args, "code")?)?.array()),
            "keyed" => {
                let context = optional_rows(args, "context")?;
                out.put("key", records.keyed(&Rows::read(args, "code")?, context.as_ref())?
                    .array());
            }
            "reads" => {
                let key = optional_rows(args, "key")?;
                let reads = records.reads(place, &Rows::read(args, "code")?, key.as_ref())?;
                for (k, read) in reads.iter().enumerate() {
                    out.put(&format!("read.{k}"), read.array());
                }
            }
            "vote" => {
                let key = optional_rows(args, "key")?;
                out.put("vote", records.vote(place, &Rows::read(args, "code")?, key.as_ref())?
                    .array());
            }
            "weigh" => out.put("vote", records.weigh(&reads_of(args, "reads")?).array()),
            "expected" => out.put("expected", records.expected(&reads_of(args, "reads")?).array()),
            "chose" => {
                let p = match args.has("p") {
                    true => Some((args.f64s("p")?, args.shape("p")?)),
                    false => None,
                };
                let weight = floats(args, "weight")?;
                records.chose(&reads_of(args, "reads")?, &labels(args, "action")?,
                              p.as_ref().map(|(v, s)| (&v[..], &s[..])), weight.as_deref())?;
            }
            "learn_trust" => records.learn_trust(&args.f64s("delta")?, &args.bools("done")?,
                                                 args.f64("rate")?, args.f64("decay")?)?,
            "fade" => records.fade(args.f64("decay")?, &args.bools("done")?)?,
            "decide" => {
                let key = optional_rows(args, "key")?;
                let guess = floats(args, "guess")?;
                records.decide(&Rows::read(args, "place")?, key.as_ref(),
                               &labels(args, "action")?, guess.as_deref())?;
            }
            "received" => records.received(&args.f64s("reward")?),
            "outcome" => {
                let salience = floats(args, "salience")?;
                let woken = args.has("woken") && args.bools("woken")?.first() == Some(&true);
                records.outcome(place, &Rows::read(args, "observations")?,
                                &labels(args, "action")?, &args.f64s("reward")?,
                                &args.bools("done")?, &args.bools("learned")?,
                                args.f64("gamma")?, woken, salience.as_deref())?;
            }
            "held" => {
                let keys = optional_rows(args, "keys")?;
                let store = match args.has("store").then(|| args.i64("store")).transpose()? {
                    None => Store::Expected,
                    Some(0) => Store::Place,
                    Some(1) => Store::Temporal,
                    Some(2) => Store::Paid,
                    Some(_) => return Err(fault("store")),
                };
                let held = records.held(place, &Rows::read(args, "observations")?, keys.as_ref(),
                                        &labels(args, "action")?, store)?;
                out.put("held", Array::from_f64(&[held.len()], &held));
            }
            "remember" => {
                let keys = optional_rows(args, "keys")?;
                let salience = floats(args, "salience")?;
                records.remember(place, &Rows::read(args, "observations")?, keys.as_ref(),
                                 &labels(args, "action")?, &args.f64s("value")?,
                                 &args.bools("streams")?, salience.as_deref())?;
            }
            "reset" => {
                let batch = args.i64("batch")?;
                if args.has("rows") {
                    let len = usize::try_from(batch).map_err(|_| refused("batch"))?;
                    let rows: Vec<usize> = args.i64s("rows")?.iter()
                        .map(|&r| usize::try_from(r).ok().filter(|&r| r < len)
                            .ok_or_else(|| refused("rows within the batch")))
                        .collect::<Result<_, _>>()?;
                    records.reset(len, Some(&rows));
                } else {
                    records.reset(0, None);
                }
            }
            "state" => {}
            _ => return Err(Error::Missing(method.to_string())),
        }
        Ok(())
    }
}
