//! The memory of heard words: what was done after a word and paid, and what a word names.
//!
//! It is kept trace by trace with the repertoire: a word here is any heard sound the repertoire
//! holds a trace of, whether or not Mochi says it. Three things are kept for a trace, and the
//! sense `recall` shows them while the word is on the ear.
//!
//! * How well it is known: the trace's depth, as depth / (depth + `familiar`).
//! * What was paid with it: a tape of `bins` stretches of `bin` moments. For each stretch and
//!   slot it holds the share of the word's paid windows each answer was given in. A treat within
//!   `pay_window` moments of the word binds the trick of the window. The first paid window is
//!   taken as it was, a later one moves the tape toward it. The binding's hold grows with every
//!   paid window and falls when the tape was followed and nothing came. A fright within those
//!   moments binds a stop in the same way: the tape of a body at rest. A shouted word is a
//!   word and a fright in one, so shouting a word makes it a stop, which a word said calmly
//!   then shows for as long as its hold lasts.
//! * What it names: a tally a kind, moved at a hearing where the hand showed a thing of it,
//!   then or a little before (the mind keeps what was shown for `name_before` moments; the
//!   eyes rest on the thing or on the hand at it). A word with a tally of `name_show` wants
//!   that kind: the sense shows the kind until a thing of it is reached. A word that holds
//!   neither acts nor a name wants the hand. A word wants nothing that lies within reach as it
//!   is heard, and a treat after the wanted thing was reached binds no tape.
//!
//! The trick of a window. A treat marks acts: a hop, a take and a let go that took place (the
//! room's events tell), an utterance of its own that began, and lying down. Where the window
//! holds marked acts, the trick is those acts on a resting body, from the first of them to the
//! last (its last stretches where it is longer than the tape). Where it holds none, the trick
//! is the way the body moved over the last stretches before the treat: its drive and its turn,
//! the other slots at rest. A stretch of the tape past the end of a later paid trick loses
//! `rate` of its shares.
//!
//! The word comes first and the act follows it: the window since the word holds the act. Or the
//! act comes first and the player names it: the word reaches the mind when the act is over. So
//! where a word that shows no acts was followed by no marked act, its window begins `before`
//! moments ahead of the word. A word that shows its tape is paid for what was done since it was
//! heard.
//!
//! The memory of quirks (`quirk`) keeps the same for the kinds of toys and for the hand, and
//! shows through this sense where no word is on the ear. The rules of a tape (how a window
//! binds, which acts a stretch shows, whether a window followed a tape, how a hold fades) are
//! the functions `bind`, `acts_of`, `kept_to` and `faded`, which both memories call.
//!
//! Nothing here chooses an action. The sense is a fixed read of the memory, and what a Mochi
//! does with it is learned. A born structure with the constants of the contract
//! (`mind.recall`); learned: every tape, hold and name. The reference is `nursery/recall.py`.

use crate::coding::along;
use crate::mind::Event;
use crate::quirk::Quirks;
use crate::repertoire::Follow;
use crate::spec::{spec, RecallRules, SLOTS};
use std::sync::OnceLock;

/// The answers of one moment, one a slot.
pub type Answers = [i64; SLOTS];

/// A slot with no act marked, and a stretch with no moment in it.
pub const NONE: i64 = -1;
/// Fields the sense shows how well a word is known on.
pub const FAMILIAR_FIELDS: usize = 3;
/// Where the sense holds the acts: after "nothing recalled" and the fields of the familiar.
pub const AT_ACTS: usize = 1 + FAMILIAR_FIELDS;
/// The most moments a word wants its thing for once a thing of the kind was reached.
pub const REACHED_LEFT: i64 = 10;

/// How the contract lays the answers of the slots side by side, and the answers the memory
/// knows by name.
#[derive(Debug, Clone)]
pub struct Layout {
    /// Stretches of a tape, moments of a stretch, and the moments the tape covers.
    pub bins: usize,
    pub bin: usize,
    pub span: usize,
    /// Where each slot's answers begin, and how many it has.
    pub starts: [usize; SLOTS],
    pub widths: [usize; SLOTS],
    /// The answers of every slot together.
    pub answers: usize,
    pub drive: usize,
    pub turn: usize,
    pub hop: usize,
    pub mouth: usize,
    pub voice: usize,
    pub lie: usize,
    /// The body at rest: stay, none, no hop, hold, quiet, up.
    pub resting: Answers,
    pub hopped: i64,
    pub take: i64,
    pub let_go: i64,
    pub hold: i64,
    pub speak: i64,
    pub down: i64,
    pub kinds: usize,
    pub hand: usize,
    /// The kinds a word names nothing of: the hand and the light.
    pub nameless: [usize; 2],
    /// Width of the sense `recall`.
    pub width: usize,
}

/// The layout of the contract, made on first use.
pub fn layout() -> &'static Layout {
    static LAYOUT: OnceLock<Layout> = OnceLock::new();
    LAYOUT.get_or_init(|| {
        let s = spec();
        let rules = s.recall;
        let mut starts = [0; SLOTS];
        let mut widths = [0; SLOTS];
        let mut at = 0;
        for (k, width) in s.slots.iter().enumerate() {
            starts[k] = at;
            widths[k] = *width;
            at += width;
        }
        let mut resting = [0; SLOTS];
        for (slot, answer) in [("drive", "stay"), ("turn", "none"), ("hop", "no"), ("mouth", "hold"), ("voice", "quiet"), ("lie", "up")] {
            resting[s.slot(slot)] = s.answer(slot, answer);
        }
        let width = AT_ACTS + at + s.kinds.len();
        for table in [&s.plain, &s.tuned] {
            assert_eq!(table.width("recall"), Some(width), "width of the sense recall");
        }
        Layout {
            bins: rules.bins,
            bin: rules.bin,
            span: rules.bins * rules.bin,
            starts,
            widths,
            answers: at,
            drive: s.slot("drive"),
            turn: s.slot("turn"),
            hop: s.slot("hop"),
            mouth: s.slot("mouth"),
            voice: s.slot("voice"),
            lie: s.slot("lie"),
            resting,
            hopped: s.answer("hop", "hop"),
            take: s.answer("mouth", "take"),
            let_go: s.answer("mouth", "let go"),
            hold: s.answer("mouth", "hold"),
            speak: s.answer("voice", "speak"),
            down: s.answer("lie", "down"),
            kinds: s.kinds.len(),
            hand: s.kind("hand"),
            nameless: [s.kind("hand"), s.kind("light")],
            width,
        }
    })
}

/// One moment: its answers and the acts that took place at it (`NONE` for a slot with none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub answers: Answers,
    pub marks: Answers,
    /// The number of the moment, by which a row held in two places is one row.
    pub(crate) stamp: u64,
}

impl Row {
    /// A moment with its answers and marks, held in no memory.
    pub fn of(answers: Answers, marks: Answers) -> Row {
        Row { answers, marks, stamp: 0 }
    }

    pub(crate) fn marked(&self) -> bool {
        self.marks.iter().any(|mark| *mark >= 0)
    }
}

/// The word on the ear: its trace and what was done since.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    /// The trace of the word.
    pub k: usize,
    /// The moments since the word.
    pub rows: Vec<Row>,
    /// The moments ahead of the word, as the memory held them when it was heard.
    pub before: Vec<Row>,
    /// Whether the word showed its tape as it was heard.
    pub shown: bool,
    pub paid: bool,
    /// Whether the wanted thing was reached.
    pub reached: bool,
}

/// What a word wants: a kind, for some moments, as strongly as the word names it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wanted {
    pub kind: usize,
    /// Moments left.
    pub left: i64,
    pub tally: f64,
}

/// What the memory did at a call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Did {
    /// A treat bound the trick of a window to a word.
    Bound,
    /// A fright bound a stop to a word.
    Stopped,
    /// A tape was followed and not paid: its hold fell.
    Faded,
    /// A word's tally of a kind moved.
    Named,
}

impl Did {
    pub fn name(self) -> &'static str {
        match self {
            Did::Bound => "bound",
            Did::Stopped => "stopped",
            Did::Faded => "faded",
            Did::Named => "named",
        }
    }
}

/// What the sense shows at a moment: the answer of each slot the tape shows, the wanted kind,
/// and whether a word is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shown {
    pub acts: [Option<i64>; SLOTS],
    pub wanted: Option<usize>,
    pub word: bool,
}

/// The answers of a window by stretch: for each begun stretch and slot the answer given, `NONE`
/// for a stretch with no moment in it. A hop and a spoken answer count for their stretch where
/// given at one moment of it; the mouth gives a take, else a let go, else hold; the other slots
/// give their most frequent answer, the later one of two alike.
pub fn stretches(answers: &[Answers]) -> Vec<Answers> {
    let lay = layout();
    let mut out = vec![[NONE; SLOTS]; lay.bins];
    for (b, stretch) in out.iter_mut().enumerate() {
        let from = b * lay.bin;
        if from >= answers.len() {
            break;
        }
        let part = &answers[from..answers.len().min(from + lay.bin)];
        for s in 0..SLOTS {
            stretch[s] = if s == lay.hop || s == lay.voice {
                part.iter().map(|row| row[s]).max().unwrap_or(NONE)
            } else if s == lay.mouth {
                if part.iter().any(|row| row[s] == lay.take) {
                    lay.take
                } else if part.iter().any(|row| row[s] == lay.let_go) {
                    lay.let_go
                } else {
                    lay.hold
                }
            } else {
                // the most frequent answer, the later one of two alike
                let mut best = (0usize, 0usize, NONE);
                for (at, row) in part.iter().enumerate() {
                    let count = part.iter().filter(|other| other[s] == row[s]).count();
                    let last = part.iter().rposition(|other| other[s] == row[s]).unwrap_or(at);
                    if (count, last) > (best.0, best.1) || best.2 == NONE {
                        best = (count, last, row[s]);
                    }
                }
                best.2
            };
        }
    }
    out
}

/// What a treat binds of a window, by stretch as `stretches` gives it. With marked acts: those
/// acts on a resting body, from the first marked moment to the last. With none: the drive and
/// the turn of the window, the other slots at rest. The last stretches before the treat where
/// the window is longer than the tape.
pub fn trick(lived: &[Row]) -> Vec<Answers> {
    let lay = layout();
    let first = lived.iter().position(Row::marked);
    let last = lived.iter().rposition(Row::marked);
    let done: Vec<Answers> = match (first, last) {
        (Some(first), Some(last)) => lived[first..=last]
            .iter()
            .map(|row| {
                let mut done = lay.resting;
                for s in 0..SLOTS {
                    if row.marks[s] >= 0 {
                        done[s] = row.marks[s];
                    }
                }
                done
            })
            .collect(),
        _ => lived
            .iter()
            .map(|row| {
                let mut done = lay.resting;
                done[lay.drive] = row.answers[lay.drive];
                done[lay.turn] = row.answers[lay.turn];
                done
            })
            .collect(),
    };
    stretches(&done[done.len().saturating_sub(lay.span)..])
}

/// A paid window moves a tape (stretches of the answers of every slot side by side, changed in
/// place) by the window's answers by stretch (`done`). A stretch the tape holds nothing of
/// takes the window's answers as they were, another moves toward them by `rate`, and a stretch
/// past the end of the window's trick loses `rate` of what it holds.
pub fn bind(tape: &mut [f64], done: &[Answers], rate: f64) {
    let lay = layout();
    for (b, done) in done.iter().enumerate().take(lay.bins) {
        let held = &mut tape[b * lay.answers..(b + 1) * lay.answers];
        if done[0] < 0 {
            // past the end of this trick: the tape holds less of it
            for v in held.iter_mut() {
                *v -= rate * *v;
            }
            continue;
        }
        let mut row = vec![0.0; lay.answers];
        for s in 0..SLOTS {
            row[lay.starts[s] + done[s] as usize] = 1.0;
        }
        if held.iter().any(|v| *v != 0.0) {
            for (v, given) in held.iter_mut().zip(&row) {
                *v += rate * (given - *v);
            }
        } else {
            held.copy_from_slice(&row);
        }
    }
}

/// The answer of each slot a stretch of a tape shows: the stretch times `hold`, a slot shown
/// where its most is `show` or more.
pub fn acts_of(stretch: &[f64], hold: f64, show: f64) -> [Option<i64>; SLOTS] {
    let lay = layout();
    let mut acts = [None; SLOTS];
    for (s, act) in acts.iter_mut().enumerate() {
        let (most, shown) = most_of(&stretch[lay.starts[s]..lay.starts[s] + lay.widths[s]], hold);
        if most >= show {
            *act = Some(shown as i64);
        }
    }
    acts
}

/// The share of a shown tape's acts (the tape times `hold`) that the answers of a window gave,
/// None where the tape showed none in the stretches lived. The acts of a tape are its answers
/// that are no rest (a hop, a take, a turn); a tape of rest alone counts every answer.
pub fn kept_to(answers: &[Answers], tape: &[f64], hold: f64, show: f64) -> Option<f64> {
    let lay = layout();
    let done = stretches(answers);
    let (mut acts, mut every) = (Vec::new(), Vec::new());
    for (b, done) in done.iter().enumerate() {
        if done[0] < 0 {
            break;
        }
        let stretch = &tape[b * lay.answers..(b + 1) * lay.answers];
        for (s, act) in acts_of(stretch, hold, show).iter().enumerate() {
            if let Some(shown) = act {
                let same = *shown == done[s];
                every.push(same);
                if *shown != lay.resting[s] {
                    acts.push(same);
                }
            }
        }
    }
    let counted = if acts.is_empty() { every } else { acts };
    if counted.is_empty() {
        return None;
    }
    Some(counted.iter().filter(|same| **same).count() as f64 / counted.len() as f64)
}

/// The hold of a tape that was followed with nothing after it: `fade` times itself, and never
/// under `floor_per_paid` times its paid windows, at most `floor_most`.
pub fn faded(hold: f64, paid: i64, rule: &RecallRules) -> f64 {
    let floor = rule.floor_most.min(rule.floor_per_paid * paid as f64);
    floor.min(hold).max(hold * rule.fade)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Recall {
    pub rule: RecallRules,
    /// For each trace its tape: stretch after stretch, the answers of every slot side by side.
    pub tape: Vec<Vec<f64>>,
    /// For each trace the hold of its binding.
    pub hold: Vec<f64>,
    /// For each trace its paid windows.
    pub paid: Vec<i64>,
    /// For each trace a tally a kind.
    pub name: Vec<Vec<f64>>,
    /// The word on the ear: its trace and the answers since.
    pub window: Option<Window>,
    /// The last `before` moments: answers and marked acts.
    pub past: Vec<Row>,
    /// The kind a word wants.
    pub wanted: Option<Wanted>,
    /// What the last call did.
    pub event: Option<Did>,
    /// The memory of quirks, which shows through this sense where no word is on the ear, and
    /// whether it is on (the genes `quirks` and `recall`).
    pub quirk: Quirks,
    pub quirk_on: bool,
    stamp: u64,
}

impl Follow for Recall {
    fn new_trace(&mut self) {
        let lay = layout();
        self.tape.push(vec![0.0; lay.bins * lay.answers]);
        self.hold.push(0.0);
        self.paid.push(0);
        self.name.push(vec![0.0; lay.kinds]);
    }

    fn gone(&mut self, k: usize) {
        self.tape.remove(k);
        self.hold.remove(k);
        self.paid.remove(k);
        self.name.remove(k);
        match &mut self.window {
            Some(window) if window.k == k => self.window = None,
            Some(window) if window.k > k => window.k -= 1,
            _ => {}
        }
    }
}

impl Recall {
    /// A memory for a repertoire of `traces` traces, each with nothing kept.
    pub fn new(traces: usize) -> Self {
        let mut recall = Recall {
            rule: spec().recall,
            tape: Vec::new(),
            hold: Vec::new(),
            paid: Vec::new(),
            name: Vec::new(),
            window: None,
            past: Vec::new(),
            wanted: None,
            event: None,
            quirk: Quirks::new(),
            quirk_on: false,
            stamp: 0,
        };
        for _ in 0..traces {
            recall.new_trace();
        }
        recall
    }

    // -- what a trace holds

    /// One stretch of a trace's tape: the share of each answer of every slot.
    pub fn stretch(&self, k: usize, b: usize) -> &[f64] {
        let answers = layout().answers;
        &self.tape[k][b * answers..(b + 1) * answers]
    }

    /// Whether the word shows acts.
    pub fn bound(&self, k: usize) -> bool {
        let most = self.tape[k].iter().fold(f64::NEG_INFINITY, |most, v| most.max(*v));
        self.hold[k] * most >= self.rule.show
    }

    /// The kind the word names, None where it names none.
    pub fn named(&self, k: usize) -> Option<usize> {
        let tally = &self.name[k];
        let mut kind = 0;
        for j in 1..tally.len() {
            if tally[j] > tally[kind] {
                kind = j;
            }
        }
        if tally[kind] >= self.rule.name_show {
            Some(kind)
        } else {
            None
        }
    }

    /// How well a word is known, by the depth of its trace.
    pub fn known(&self, depth: f64) -> f64 {
        depth / (depth + self.rule.familiar)
    }

    // -- the life

    /// A word reached the ear, and the repertoire holds its trace as `last`. `shown` is the
    /// kind of the thing the hand showed, at this moment or within `name_before` moments
    /// before it, None otherwise; `near` are the kinds of the things within reach.
    pub fn heard(&mut self, last: Option<usize>, shown: Option<usize>, near: &[usize]) {
        let lay = layout();
        self.close();
        self.wanted = None;
        let Some(k) = last else {
            return;
        };
        if let Some(kind) = shown {
            if !lay.nameless.contains(&kind) && !self.bound(k) {
                let rate = self.rule.name_rate;
                for (j, tally) in self.name[k].iter_mut().enumerate() {
                    let target = if j == kind { 1.0 } else { 0.0 };
                    *tally += rate * (target - *tally);
                }
                self.event = Some(Did::Named);
            }
        }
        let bound = self.bound(k);
        self.window = Some(Window { k, rows: Vec::new(), before: self.past.clone(), shown: bound, paid: false, reached: false });
        if !bound {
            let wanted = match self.named(k) {
                None => Wanted { kind: lay.hand, left: self.rule.want, tally: 1.0 },
                Some(kind) => Wanted { kind, left: self.rule.want, tally: self.name[k][kind] },
            };
            self.wanted = if near.contains(&wanted.kind) { None } else { Some(wanted) };
        }
    }

    /// The room's events of the moment after an answer: a hop, a take or a let go that took
    /// place is a marked act of that answer's moment. Where a moment holds a take and a let go,
    /// the later one in `events` is the mark.
    pub fn happened(&mut self, events: &[Event]) {
        let lay = layout();
        let Some(last) = self.past.last_mut() else {
            return;
        };
        for event in events {
            let (slot, answer) = match event {
                Event::Hopped => (lay.hop, lay.hopped),
                Event::Took => (lay.mouth, lay.take),
                Event::Dropped => (lay.mouth, lay.let_go),
                _ => continue,
            };
            last.marks[slot] = answer;
            // the window holds this same moment: among its own, or among those ahead of the word
            if let Some(window) = &mut self.window {
                for held in [window.rows.last_mut(), window.before.last_mut()].into_iter().flatten() {
                    if held.stamp == last.stamp {
                        held.marks[slot] = answer;
                    }
                }
            }
            // and the window of the quirk that shows
            self.quirk.marked(last);
        }
    }

    /// A treat. Within the pay window of the word on the ear it binds the trick of the window:
    /// of what was done since the word, and from `before` moments ahead of the word where the
    /// word showed no tape and no marked act followed it. A word that names a kind takes no
    /// acts.
    pub fn treat(&mut self) {
        let Some(window) = &self.window else {
            return;
        };
        if window.paid || window.rows.is_empty() || window.rows.len() > self.rule.pay_window {
            return;
        }
        let k = window.k;
        if self.named(k).is_some() || window.reached {
            return;
        }
        let mut lived = window.rows.clone();
        if !window.shown && !lived.iter().any(Row::marked) {
            lived = window.before.iter().copied().chain(lived).collect();
        }
        let done = trick(&lived);
        if !self.bound(k) {
            // what it held has faded: the window is taken as it was
            self.tape[k].iter_mut().for_each(|v| *v = 0.0);
        }
        bind(&mut self.tape[k], &done, self.rule.rate);
        self.hold[k] += self.rule.gain * (1.0 - self.hold[k]);
        self.paid[k] += 1;
        self.name[k].iter_mut().for_each(|v| *v = 0.0);
        self.wanted = None;
        if let Some(window) = &mut self.window {
            window.paid = true;
            window.shown = true;
        }
        self.event = Some(Did::Bound);
    }

    /// A fright. Within the pay window of the word on the ear it binds a stop to the word: the
    /// tape of a body at rest in every stretch, bound as a paid window binds its trick. A
    /// shouted word is a word and a fright in one, and its fright comes with no moment in the
    /// word's window, so it holds a stop from its first shout on. A word that names a kind
    /// takes no stop.
    pub fn fright(&mut self) {
        let lay = layout();
        let Some(window) = &self.window else {
            return;
        };
        if window.paid || window.rows.len() > self.rule.pay_window {
            return;
        }
        let k = window.k;
        if self.named(k).is_some() {
            return;
        }
        if !self.bound(k) {
            // what it held has faded: the stop is taken as it is
            self.tape[k].iter_mut().for_each(|v| *v = 0.0);
        }
        bind(&mut self.tape[k], &vec![lay.resting; lay.bins], self.rule.rate);
        self.hold[k] += self.rule.gain * (1.0 - self.hold[k]);
        self.paid[k] += 1;
        self.name[k].iter_mut().for_each(|v| *v = 0.0);
        self.wanted = None;
        if let Some(window) = &mut self.window {
            window.paid = true;
            window.shown = true;
        }
        self.event = Some(Did::Stopped);
    }

    /// The answers of a moment, whether a thing of the wanted kind was reached at it, and
    /// whether an utterance of its own began at it.
    pub fn moment(&mut self, answers: &Answers, reached: bool, spoke: bool) {
        let lay = layout();
        let mut marks = [NONE; SLOTS];
        if spoke {
            marks[lay.voice] = lay.speak;
        }
        if answers[lay.lie] == lay.down {
            marks[lay.lie] = lay.down;
        }
        self.stamp += 1;
        let row = Row { answers: *answers, marks, stamp: self.stamp };
        self.past.push(row);
        // the reference cuts with `del past[:-before]`, which drops nothing where `before` is 0
        let before = self.rule.before;
        if before > 0 && self.past.len() > before {
            let over = self.past.len() - before;
            self.past.drain(..over);
        }
        let mut full = false;
        if let Some(window) = &mut self.window {
            window.rows.push(row);
            full = window.rows.len() > self.rule.pay_window.max(lay.span);
        }
        if full {
            self.close();
        }
        if let Some(wanted) = &mut self.wanted {
            if reached {
                wanted.left = wanted.left.min(REACHED_LEFT);
                if let Some(window) = &mut self.window {
                    window.reached = true;
                }
            }
            wanted.left -= 1;
            if wanted.left <= 0 {
                self.wanted = None;
            }
        }
    }

    /// The share of the tape's shown acts the window gave so far, None where the tape showed
    /// none in the stretches lived. The acts of a tape are its answers that are no rest (a
    /// hop, a take, a turn); a tape of rest alone counts every answer.
    pub fn followed(&self) -> Option<f64> {
        let window = self.window.as_ref()?;
        if window.rows.is_empty() {
            return None;
        }
        let k = window.k;
        let answers: Vec<Answers> = window.rows.iter().map(|row| row.answers).collect();
        kept_to(&answers, &self.tape[k], self.hold[k], self.rule.show)
    }

    /// The window ends. A tape that was followed and not paid loses of its hold.
    fn close(&mut self) {
        if let Some(window) = &self.window {
            if window.shown && !window.paid && self.followed().unwrap_or(0.0) >= 0.5 {
                let k = window.k;
                self.hold[k] = faded(self.hold[k], self.paid[k], &self.rule);
                self.event = Some(Did::Faded);
            }
        }
        self.window = None;
    }

    /// Another room, or a silence: no word is on the ear.
    pub fn forget(&mut self) {
        self.close();
        self.wanted = None;
        self.past.clear();
    }

    // -- the sense

    /// The window of a word whose tape the sense shows a stretch of.
    fn on(&self) -> Option<&Window> {
        self.window.as_ref().filter(|window| window.rows.len() < layout().span)
    }

    /// Whether the sense shows the quirk of the toy the eyes rest on: no word is on the ear and
    /// a quirk shows.
    fn quirk_shows(&self) -> bool {
        self.on().is_none() && self.quirk_on && self.quirk.on()
    }

    /// The sense `recall`. `depth` holds the depth of each trace of the repertoire.
    pub fn read(&self, depth: &[f64]) -> Vec<f64> {
        let lay = layout();
        let mut out = vec![0.0; lay.width];
        let quirk = self.quirk_shows();
        if let Some(window) = self.on() {
            let (k, age) = (window.k, window.rows.len());
            out[1..AT_ACTS].copy_from_slice(&along(self.known(depth[k]), FAMILIAR_FIELDS, 0.0, 1.0));
            for (shown, held) in out[AT_ACTS..AT_ACTS + lay.answers].iter_mut().zip(self.stretch(k, age / lay.bin)) {
                *shown = held * self.hold[k];
            }
        } else if quirk {
            // no word on the ear: the quirk of the toy the eyes rest on
            out[1..AT_ACTS].copy_from_slice(&along(self.quirk.known(self.rule.familiar), FAMILIAR_FIELDS, 0.0, 1.0));
            out[AT_ACTS..AT_ACTS + lay.answers].copy_from_slice(&self.quirk.row());
        }
        if let Some(wanted) = &self.wanted {
            out[AT_ACTS + lay.answers + wanted.kind] = wanted.tally;
        }
        out[0] = if self.on().is_none() && !quirk && self.wanted.is_none() { 1.0 } else { 0.0 };
        out
    }

    /// What the sense shows at this moment.
    pub fn shown(&self) -> Shown {
        let lay = layout();
        let mut acts = [None; SLOTS];
        if let Some(window) = self.on() {
            let (k, age) = (window.k, window.rows.len());
            acts = acts_of(self.stretch(k, age / lay.bin), self.hold[k], self.rule.show);
        } else if self.quirk_shows() {
            acts = self.quirk.shown(self.rule.show).1;
        }
        Shown { acts, wanted: self.wanted.map(|wanted| wanted.kind), word: self.on().is_some() }
    }

    // -- what a keeper of the nursery lays into it, as an earlier life would have

    /// A trace's tape, hold and paid windows as given.
    pub fn teach(&mut self, k: usize, tape: &[f64], hold: f64, paid: i64) {
        assert_eq!(tape.len(), self.tape[k].len(), "a tape holds stretches of the answers of every slot");
        self.tape[k].copy_from_slice(tape);
        self.hold[k] = hold;
        self.paid[k] = paid;
        self.name[k].iter_mut().for_each(|v| *v = 0.0);
    }

    /// A trace names `kind` with the tally `tally`.
    pub fn call(&mut self, k: usize, kind: usize, tally: f64) {
        self.name[k].iter_mut().for_each(|v| *v = 0.0);
        self.name[k][kind] = tally;
    }

    // -- what a saved Mochi keeps

    /// The tapes, holds, paid windows and names as given: what a save kept. No word is on the
    /// ear after it.
    pub fn restore(&mut self, tape: Vec<Vec<f64>>, hold: Vec<f64>, paid: Vec<i64>, name: Vec<Vec<f64>>) {
        self.tape = tape;
        self.hold = hold;
        self.paid = paid;
        self.name = name;
        self.window = None;
        self.wanted = None;
        self.past.clear();
    }
}

/// The most of `part`, each value times `hold`, and the place of the first value that is the
/// most.
fn most_of(part: &[f64], hold: f64) -> (f64, usize) {
    let mut most = f64::NEG_INFINITY;
    let mut at = 0;
    for (j, v) in part.iter().enumerate() {
        let shown = v * hold;
        if shown > most {
            most = shown;
            at = j;
        }
    }
    (most, at)
}
