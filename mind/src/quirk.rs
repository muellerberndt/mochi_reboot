//! The memory of quirks: what Mochi does at a kind of toy, and at the hand.
//!
//! The memory of heard words (`recall`) keeps what was paid with a word. This one keeps the
//! same for the kinds of toys and for the player's hand: for each a tape of `bins` stretches of
//! `bin` moments, a hold and a count of paid windows. A quirk at the hand is how this Mochi
//! greets its player. It reads the word memory's moments (their answers and marked acts),
//! binds with the word memory's rules and shows through its sense, so a brain that follows the
//! tape of a word follows the tape of a quirk with no lesson of its own.
//!
//! * What binds. A treat with no word on the ear, while the eyes rest on a toy within `range`
//!   or rested on one a few moments before: the trick of the last moments is bound to the kind
//!   of that toy, as a word's paid window is. Its own delight binds as well, with the smaller
//!   gain `own_gain`: a moment whose curiosity pay is `delight` or more. One delight leaves the
//!   tape under what shows; a second one at the same kind with the same trick makes the quirk,
//!   and with another trick it does not: a kind holds a quirk where its tape shows an answer in
//!   every slot of its first stretch. A fright with no word on the ear binds a stop.
//! * What shows. When the eyes come to rest on a toy within `range` whose kind holds a quirk,
//!   with no word on the ear and `again` moments or more after the last quirk began to show:
//!   the tape shows for its stretches, through the sense `recall`. A treat or a delight within
//!   the pay window of its showing pays it for what was done since it showed.
//! * What fades. A quirk that was followed, with no treat and no delight after it, loses of its
//!   hold as a followed word does.
//!
//! Nothing here chooses an action. A born structure with the constants of the contract
//! (`mind.quirk`, and the tape rules of `mind.recall`); learned: every tape and hold. The
//! reference is `nursery/quirk.py`.

use crate::recall::{acts_of, bind, faded, kept_to, layout, trick, Answers, Row};
use crate::spec::{spec, QuirkRules, RecallRules, SLOTS};

/// What the memory of quirks did at a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuirkDid {
    /// A treat bound a trick to a kind.
    Bound,
    /// Its own delight bound a trick to a kind.
    Own,
    /// A fright bound a stop to a kind.
    Stopped,
    /// A quirk was followed and not paid: its hold fell.
    Faded,
}

impl QuirkDid {
    pub fn name(self) -> &'static str {
        match self {
            QuirkDid::Bound => "bound",
            QuirkDid::Own => "own",
            QuirkDid::Stopped => "stopped",
            QuirkDid::Faded => "faded",
        }
    }
}

/// The quirk that shows: its kind, the moments since it showed, and whether a treat or a
/// delight paid it.
#[derive(Debug, Clone, PartialEq)]
pub struct QuirkWindow {
    pub k: usize,
    pub rows: Vec<Row>,
    pub paid: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quirks {
    pub rule: QuirkRules,
    /// For each kind its tape: stretch after stretch, the answers of every slot side by side.
    pub tape: Vec<Vec<f64>>,
    /// For each kind the hold of its binding, and its paid windows.
    pub hold: Vec<f64>,
    pub paid: Vec<i64>,
    /// The quirk that shows.
    pub window: Option<QuirkWindow>,
    /// Moments since a quirk began to show, and since its own delight bound one.
    pub since: i64,
    pub delighted: i64,
    /// What the last call did, and the kind it did it to.
    pub event: Option<QuirkDid>,
    pub at: Option<usize>,
}

impl Default for Quirks {
    fn default() -> Self {
        Quirks::new()
    }
}

/// Whether a quirk is kept for the kind: the kinds of toys of the contract's tastes, and the
/// hand.
pub fn is_toy(kind: usize) -> bool {
    kind == layout().hand || spec().traits.tasted.contains(&kind)
}

impl Quirks {
    /// A memory with nothing kept for any kind.
    pub fn new() -> Self {
        let (lay, rule) = (layout(), spec().quirk);
        Quirks {
            rule,
            tape: vec![vec![0.0; lay.bins * lay.answers]; lay.kinds],
            hold: vec![0.0; lay.kinds],
            paid: vec![0; lay.kinds],
            window: None,
            since: rule.again,
            delighted: rule.again,
            event: None,
            at: None,
        }
    }

    // -- what a kind holds

    /// Whether the kind holds a quirk: its tape shows an answer in every slot of its first
    /// stretch (`show` is the word memory's). Two tricks bound in turn leave the slots they
    /// differ in under what shows, and no quirk until one of them is bound again.
    pub fn bound(&self, k: usize, show: f64) -> bool {
        let lay = layout();
        let first = &self.tape[k][..lay.answers];
        let mut least = f64::INFINITY;
        for s in 0..SLOTS {
            let most = first[lay.starts[s]..lay.starts[s] + lay.widths[s]].iter().fold(f64::NEG_INFINITY, |most, v| most.max(*v));
            least = least.min(most);
        }
        self.hold[k] * least >= show
    }

    /// Whether a quirk shows at this moment.
    pub fn on(&self) -> bool {
        self.window.as_ref().is_some_and(|window| window.rows.len() < layout().span)
    }

    /// How well the quirk that shows is known: its paid windows, as the depth of a word.
    pub fn known(&self, familiar: f64) -> f64 {
        let paid = self.window.as_ref().map_or(0.0, |window| self.paid[window.k] as f64);
        paid / (paid + familiar)
    }

    /// The stretch of the tape that shows at this moment, times its hold.
    pub fn row(&self) -> Vec<f64> {
        let lay = layout();
        let Some(window) = &self.window else {
            return vec![0.0; lay.answers];
        };
        let (k, b) = (window.k, window.rows.len() / lay.bin);
        self.tape[k][b * lay.answers..(b + 1) * lay.answers].iter().map(|v| v * self.hold[k]).collect()
    }

    fn at_toy(&self, kind: Option<usize>, distance: f64) -> bool {
        kind.is_some_and(is_toy) && distance <= self.rule.range
    }

    // -- the life

    /// Once a moment: the kind of the thing the eyes rest on (None for none), how far it lies,
    /// and whether a word is on the ear.
    pub fn see(&mut self, kind: Option<usize>, distance: f64, word: bool, rules: &RecallRules) {
        self.since += 1;
        self.delighted += 1;
        if let Some(k) = kind {
            if self.window.is_none()
                && !word
                && self.at_toy(kind, distance)
                && self.since >= self.rule.again
                && self.bound(k, rules.show)
            {
                self.window = Some(QuirkWindow { k, rows: Vec::new(), paid: false });
                self.since = 0;
            }
        }
    }

    /// A window is bound with `gain`: the window of the quirk that shows, paid for what was done
    /// since it showed, else the last moments (`past`, the word memory's) at the toy the eyes
    /// rest on. A stop binds the tape of a body at rest.
    fn take(&mut self, toy: (Option<usize>, f64), gain: f64, stop: bool, past: &[Row], rules: &RecallRules) -> bool {
        let lay = layout();
        let (k, lived) = match &mut self.window {
            Some(window) => {
                if window.paid || window.rows.is_empty() || window.rows.len() > rules.pay_window {
                    return false;
                }
                window.paid = true;
                (window.k, window.rows.clone())
            }
            None => match toy.0 {
                Some(k) if self.at_toy(toy.0, toy.1) && !past.is_empty() => (k, past.to_vec()),
                _ => return false,
            },
        };
        let done: Vec<Answers> = if stop { vec![lay.resting; lay.bins] } else { trick(&lived) };
        if !self.bound(k, rules.show) && (stop || gain >= rules.show) {
            // what it held has faded: the window is taken as it was
            self.tape[k].iter_mut().for_each(|v| *v = 0.0);
        }
        bind(&mut self.tape[k], &done, rules.rate);
        self.hold[k] += gain * (1.0 - self.hold[k]);
        self.paid[k] += 1;
        self.at = Some(k);
        true
    }

    /// A treat with no word on the ear, the eyes on a toy of the kind `kind` at `distance`.
    pub fn treat(&mut self, kind: Option<usize>, distance: f64, past: &[Row], rules: &RecallRules) {
        if self.take((kind, distance), rules.gain, false, past, rules) {
            self.event = Some(QuirkDid::Bound);
        }
    }

    /// A moment of its own delight with no word on the ear. A delight lasts some moments and
    /// binds once: the next binds `again` moments later or more, or pays the quirk that shows.
    pub fn delight(&mut self, kind: Option<usize>, distance: f64, past: &[Row], rules: &RecallRules) {
        if self.window.is_none() && self.delighted < self.rule.again {
            return;
        }
        if self.take((kind, distance), self.rule.own_gain, false, past, rules) {
            self.delighted = 0;
            self.event = Some(QuirkDid::Own);
        }
    }

    /// A fright with no word on the ear: the toy the eyes rest on holds a stop.
    pub fn fright(&mut self, kind: Option<usize>, distance: f64, past: &[Row], rules: &RecallRules) {
        if self.take((kind, distance), rules.gain, true, past, rules) {
            self.event = Some(QuirkDid::Stopped);
        }
    }

    /// The moment the word memory kept last, with its answers and marked acts.
    pub fn moment(&mut self, row: Row, rules: &RecallRules) {
        let full = match &mut self.window {
            Some(window) => {
                window.rows.push(row);
                window.rows.len() > rules.pay_window.max(layout().span)
            }
            None => return,
        };
        if full {
            self.close(rules);
        }
    }

    /// The room's events marked an act of the moment `row`: where the window holds that same
    /// moment as its last, its marks are those of `row`.
    pub fn marked(&mut self, row: &Row) {
        if let Some(held) = self.window.as_mut().and_then(|window| window.rows.last_mut()) {
            if held.stamp == row.stamp {
                held.marks = row.marks;
            }
        }
    }

    /// The share of the shown quirk's acts the moments since it showed gave, None where it
    /// showed none in the stretches lived.
    pub fn followed(&self, show: f64) -> Option<f64> {
        let window = self.window.as_ref()?;
        if window.rows.is_empty() {
            return None;
        }
        let answers: Vec<Answers> = window.rows.iter().map(|row| row.answers).collect();
        kept_to(&answers, &self.tape[window.k], self.hold[window.k], show)
    }

    /// The window ends. A quirk that was followed and not paid loses of its hold.
    fn close(&mut self, rules: &RecallRules) {
        if let Some(window) = &self.window {
            if !window.paid && self.followed(rules.show).unwrap_or(0.0) >= 0.5 {
                let k = window.k;
                self.hold[k] = faded(self.hold[k], self.paid[k], rules);
                self.event = Some(QuirkDid::Faded);
                self.at = Some(k);
            }
        }
        self.window = None;
    }

    /// Another room: no quirk shows.
    pub fn forget(&mut self, rules: &RecallRules) {
        self.close(rules);
    }

    /// What shows at this moment: the kind whose quirk is on, and the answers it shows.
    pub fn shown(&self, show: f64) -> (Option<usize>, [Option<i64>; SLOTS]) {
        let lay = layout();
        match &self.window {
            Some(window) if self.on() => {
                let (k, b) = (window.k, window.rows.len() / lay.bin);
                (Some(k), acts_of(&self.tape[k][b * lay.answers..(b + 1) * lay.answers], self.hold[k], show))
            }
            _ => (None, [None; SLOTS]),
        }
    }

    // -- what a keeper of the nursery lays into it, as an earlier life would have

    /// A kind's tape, hold and paid windows as given.
    pub fn teach(&mut self, k: usize, tape: &[f64], hold: f64, paid: i64) {
        assert_eq!(tape.len(), self.tape[k].len(), "a tape holds stretches of the answers of every slot");
        self.tape[k].copy_from_slice(tape);
        self.hold[k] = hold;
        self.paid[k] = paid;
    }

    // -- what a saved Mochi keeps

    /// The tapes, holds, paid windows and the two counts of moments as given: what a save kept.
    /// No quirk shows after it.
    pub fn restore(&mut self, tape: Vec<Vec<f64>>, hold: Vec<f64>, paid: Vec<i64>, since: i64, delighted: i64) {
        self.tape = tape;
        self.hold = hold;
        self.paid = paid;
        self.since = since;
        self.delighted = delighted;
        self.window = None;
    }
}
