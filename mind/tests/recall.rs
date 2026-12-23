//! The memory of heard words, checked on scripted moments.
//!
//! The first check is `nursery/recall_check.py`, line for line: no brain and no room. The
//! answers of each moment are written here, a word is laid on the ear, a treat is given and a
//! fright comes, as with a player. Each line states what the memory must hold after it. The
//! words are takes of the nursery's word table, heard through the repertoire as in a life.
//!
//! `check/record.py` ran the reference's lines and wrote `recall.json.z`: the takes heard, what
//! each line gave, and what the reference's memory held after every hearing, treat, fright,
//! silence and reading of a tape. Here every line must hold on its own, give the words the
//! reference gave, and leave the memory as the reference's was left at each of those steps.
//!
//! The record also holds windows of answers with what `recall.stretches` and `recall.trick`
//! make of them, and three scripts of hearings, moments, treats, frights, silences and laid
//! words with the memory after each step: one drawn by chance, one in which a trace goes while
//! its own word is on the ear and then one below it, and one at the bounds of the rules.
//!
//!     cargo test --test recall -- --nocapture     # prints the lines and the largest differences

mod support;

use mochi_mind::coding::adapted;
use mochi_mind::mind::Event;
use mochi_mind::recall::{layout, stretches, trick, Answers, Recall, Row};
use mochi_mind::repertoire::{Follow, Repertoire};
use mochi_mind::spec::{spec, RepertoireRules, SLOTS};
use serde_json::Value;
use support::{did_number, json_record, kept_of, numbers, of_this_contract, weighted, Fed, Worst};

/// The answers of each slot, as the reference's check names them.
const NAMES: [&[&str]; SLOTS] = [
    &["back", "stay", "ahead"],
    &["right", "none", "left"],
    &["no hop", "hop"],
    &["let go", "hold", "take"],
    &["quiet", "speak"],
    &["up", "down"],
];

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("a number, not {v}"))
}

fn whole(v: &Value) -> i64 {
    v.as_i64().unwrap_or_else(|| panic!("a whole number, not {v}"))
}

fn flag(v: &Value) -> bool {
    v.as_bool().unwrap_or_else(|| whole(v) != 0)
}

fn list(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("a list, not {v}"))
}

/// The answers of one moment as the record holds them.
fn six(v: &Value) -> Answers {
    let given: Vec<i64> = list(v).iter().map(whole).collect();
    given.try_into().expect("one answer a slot")
}

/// The body at rest, with the answers given by slot.
fn answers(given: &[(&str, i64)]) -> Answers {
    let mut out = layout().resting;
    for (slot, answer) in given {
        out[spec().slot(slot)] = *answer;
    }
    out
}

/// What the memory shows and wants, as the record holds it: the acts by slot (-1 for none), the
/// wanted kind with its moments left and its tally, None where a word wants nothing.
fn shown_acts(memory: &Recall) -> Vec<i64> {
    memory.shown().acts.iter().map(|act| act.unwrap_or(-1)).collect()
}

/// A memory with its repertoire, moved a moment at a time, and the reference's record of the
/// same steps.
struct Check {
    takes: Vec<Vec<f64>>,
    events: Vec<Value>,
    at: usize,
    worst: Worst,
    repertoire: Repertoire<Fed>,
    recall: Recall,
}

impl Check {
    fn new(record: &Value) -> Check {
        Check {
            takes: list(&record["takes"]).iter().map(numbers).collect(),
            events: list(&record["events"]).clone(),
            at: 0,
            worst: Worst::default(),
            repertoire: Repertoire::new(spec().ear_width(), spec().repertoire, Fed::default()),
            recall: Recall::new(0),
        }
    }

    /// The reference's next step, which is one of `what`.
    fn next(&mut self, what: &str) -> Value {
        let event = self.events.get(self.at).unwrap_or_else(|| panic!("the reference's lines end before this {what}")).clone();
        assert_eq!(event["at"], what, "step {} of the reference's lines", self.at);
        self.at += 1;
        event
    }

    /// What the memory holds against the reference's after a step.
    fn held(&mut self, event: &Value, step: &str) {
        assert_eq!(
            self.recall.event.map(|did| did.name()),
            event["event"].as_str(),
            "{step}: what the memory did last"
        );
        self.worst.all("hold", &self.recall.hold, &numbers(&event["hold"]));
        let paid: Vec<i64> = list(&event["paid"]).iter().map(whole).collect();
        assert_eq!(self.recall.paid, paid, "{step}: paid windows");
        self.worst.one("tapes (sum)", weighted(&self.recall.tape.concat()), number(&event["sum"]));
        self.worst.one("names (sum)", weighted(&self.recall.name.concat()), number(&event["names"]));
    }

    /// A new life: a memory with a repertoire of the born rules.
    fn life(&mut self) {
        self.next("life");
        self.repertoire = Repertoire::new(spec().ear_width(), spec().repertoire, Fed::default());
        self.recall = Recall::new(0);
    }

    /// `events` are the room's events of the first of these moments: they tell of the answer
    /// before it.
    fn live(&mut self, moments: usize, given: Answers, events: &[Event], spoke: bool) {
        for moment in 0..moments {
            self.recall.happened(if moment == 0 { events } else { &[] });
            self.recall.moment(&given, false, spoke);
        }
    }

    /// A hop: the answer, and the room's word that it took place a moment later.
    fn hop(&mut self, body: Answers) {
        let mut hop = body;
        hop[layout().hop] = layout().hopped;
        self.live(1, hop, &[], false);
        self.live(1, body, &[Event::Hopped], false);
    }

    fn hear(&mut self, word: i64) -> usize {
        self.hear_shown(word, None)
    }

    /// A word heard while the hand shows a thing of the kind `shown`.
    fn hear_shown(&mut self, word: i64, shown: Option<usize>) -> usize {
        let event = self.next("hear");
        let step = format!("step {}, the word {word}", self.at - 1);
        assert_eq!(whole(&event["word"]), word, "{step}: the word the reference heard here");
        assert_eq!(event["shown"].as_u64(), shown.map(|kind| kind as u64), "{step}: the kind the hand showed");
        let take = self.takes[whole(&event["take"]) as usize].clone();
        self.repertoire.chance.feed(&numbers(&event["draws"]));
        self.repertoire.hear(&adapted(&take), &mut self.recall);
        assert!(self.repertoire.chance.spent(), "{step}: the repertoire drew as often as the reference");
        self.recall.heard(self.repertoire.last, shown, &[]);
        let k = self.repertoire.last.expect("a heard word leaves a trace");
        assert_eq!(k as i64, whole(&event["trace"]), "{step}: the trace of the word");
        self.worst.all("depth", &self.repertoire.depth, &numbers(&event["depth"]));
        let words: Vec<bool> = list(&event["words"]).iter().map(flag).collect();
        assert_eq!(self.repertoire.word, words, "{step}: which traces are words");
        let acts: Vec<i64> = list(&event["acts"]).iter().map(whole).collect();
        assert_eq!(shown_acts(&self.recall), acts, "{step}: the acts the sense shows at once");
        match (&self.recall.wanted, event["wanted"].as_array()) {
            (Some(wanted), Some(want)) => {
                assert_eq!((wanted.kind as i64, wanted.left), (whole(&want[0]), whole(&want[1])), "{step}: what the word wants");
                self.worst.one("wanted tally", wanted.tally, number(&want[2]));
            }
            (None, None) => {}
            (got, want) => panic!("{step}: the word wants {got:?}, the reference's {want:?}"),
        }
        match (&self.recall.window, event["window"].as_array()) {
            (Some(window), Some(want)) => assert_eq!(
                (window.k as i64, window.before.len() as i64, window.shown),
                (whole(&want[0]), whole(&want[1]), flag(&want[2])),
                "{step}: the window the word opens"
            ),
            (None, None) => {}
            (got, want) => panic!("{step}: the window is {got:?}, the reference's {want:?}"),
        }
        self.held(&event, &step);
        k
    }

    /// The tape as words: by stretch, every answer that is no rest, with its share.
    fn tape(&mut self, k: usize) -> String {
        let lay = layout();
        let mut out = Vec::new();
        for b in 0..lay.bins {
            let row = self.recall.stretch(k, b);
            if !row.iter().any(|share| *share != 0.0) {
                break;
            }
            let mut acts = Vec::new();
            for s in 0..SLOTS {
                let part = &row[lay.starts[s]..lay.starts[s] + lay.widths[s]];
                let (mut most, mut answer) = (f64::NEG_INFINITY, 0);
                for (j, share) in part.iter().enumerate() {
                    if *share > most {
                        (most, answer) = (*share, j);
                    }
                }
                if answer as i64 != lay.resting[s] && most > 0.05 {
                    let share = if most > 0.999 { String::new() } else { format!(" {most:.2}") };
                    acts.push(format!("{}{share}", NAMES[s][answer]));
                }
            }
            out.push(if acts.is_empty() { "rest".to_string() } else { acts.join(" and ") });
        }
        let text = if out.is_empty() { "nothing".to_string() } else { out.join(", ") };

        let event = self.next("tape");
        let step = format!("step {}, the tape of trace {k}", self.at - 1);
        assert_eq!(whole(&event["trace"]), k as i64, "{step}");
        assert_eq!(event["text"].as_str(), Some(text.as_str()), "{step}: the tape as words");
        let tape = self.recall.tape[k].clone();
        self.worst.all("tape", &tape, &numbers(&event["tape"]));
        assert_eq!(self.recall.bound(k), flag(&event["bound"]), "{step}: whether the word shows acts");
        self.held(&event, &step);
        text
    }

    fn treat(&mut self) {
        self.recall.treat();
        let event = self.next("treat");
        let step = format!("step {}, a treat", self.at - 1);
        self.held(&event, &step);
    }

    fn fright(&mut self) {
        self.recall.fright();
        let event = self.next("fright");
        let step = format!("step {}, a fright", self.at - 1);
        self.held(&event, &step);
    }

    fn forget(&mut self) {
        self.recall.forget();
        let event = self.next("forget");
        let step = format!("step {}, a silence", self.at - 1);
        self.held(&event, &step);
    }
}

#[test]
fn the_nineteen_lines_of_the_word_memory() {
    of_this_contract("recall");
    let record = json_record("recall.json.z");
    let mut check = Check::new(&record);
    let lay = layout();
    let (resting, walk, spin) = (lay.resting, answers(&[("drive", 2)]), answers(&[("turn", 2)]));
    let mut rows: Vec<(String, String, String, bool)> = Vec::new();
    let mut row = |what: &str, wanted: &str, got: String, ok: bool| rows.push((what.to_string(), wanted.to_string(), got, ok));

    // a trick named as it happens: the hop is over when the word reaches the mind
    check.life();
    check.live(10, walk, &[], false);
    check.hop(walk);
    check.live(10, walk, &[], false); // 1.2 s from the hop to the word on the ear
    let mut k = check.hear(17);
    check.live(8, walk, &[], false);
    check.treat();
    let got = check.tape(k);
    let ok = check.recall.bound(k) && check.tape(k) == "hop";
    row("a hop, the word 1.2 s after it, a treat 0.8 s after the word", "hop", got, ok);
    check.hear(17);
    let shown = check.recall.shown().acts;
    let got: Vec<&str> = shown.iter().enumerate().filter_map(|(s, act)| act.map(|a| NAMES[s][a as usize])).collect();
    let ok = shown == [Some(1), Some(1), Some(1), Some(1), Some(0), Some(0)];
    row("the word again: what the sense shows at once", "a hop on a resting body", got.join(", "), ok);
    check.live(5, resting, &[], false);
    check.hop(resting);
    check.live(3, resting, &[], false);
    let late = check.recall.followed();
    check.treat();
    let hold = check.recall.hold[k];
    let got = format!("{}; hold {hold:.2}", check.tape(k));
    let ok = check.tape(k) == "hop" && (hold - 0.84).abs() < 1e-9 && late == Some(0.0);
    row("answered in the second stretch and paid", "hop, in the first stretch; hold 0.84", got, ok);

    // followed with no treat: the hold falls
    check.forget();
    check.hear(17);
    check.hop(resting);
    check.live(40, resting, &[], false);
    let faded = check.recall.hold[k];
    row("answered at once, no treat", "hold 0.84 times 0.85", format!("hold {faded:.3}"), (faded - 0.84 * 0.85).abs() < 1e-9);

    // the way it moved, where the window holds no marked act
    check.life();
    check.live(20, spin, &[], false);
    k = check.hear(18);
    check.live(6, spin, &[], false);
    check.treat();
    let got = check.tape(k);
    let ok = check.tape(k) == ["left"; 6].join(", ");
    row("turning left, the word, a treat", "left in six stretches", got, ok);
    check.forget();
    check.hear(18);
    check.live(12, spin, &[], false); // 1.2 s of the turn, and the treat comes early
    check.treat();
    let got = check.tape(k);
    let ok = check.tape(k) == "left, left, left, left 0.70, left 0.70, left 0.70";
    row("the word again, a treat after 1.2 s of the turn", "the later stretches at 0.70", got, ok);

    // a take that took nothing is no act
    check.life();
    check.live(10, walk, &[], false);
    check.live(1, answers(&[("drive", 2), ("mouth", 2)]), &[], false);
    check.live(5, walk, &[], false);
    k = check.hear(19);
    check.live(6, walk, &[], false);
    check.treat();
    let got = check.tape(k);
    let ok = check.tape(k) == ["ahead"; 6].join(", ");
    row("walking, a take that took nothing, the word, a treat", "ahead in six stretches", got, ok);

    // two acts: from the first to the last
    check.life();
    check.live(6, walk, &[], false);
    check.hop(walk);
    check.live(3, walk, &[], false);
    check.live(1, walk, &[], true);
    check.live(4, walk, &[], false);
    k = check.hear(20);
    check.live(5, walk, &[], false);
    check.treat();
    let got = check.tape(k);
    let ok = check.tape(k) == "hop, speak";
    row("a hop, a sound of its own 0.5 s later, the word, a treat", "hop, speak", got, ok);

    // the word first: an act since the word is the trick, and an earlier one is left out
    check.life();
    check.live(6, resting, &[], false);
    check.live(1, resting, &[], true);
    check.live(9, resting, &[], false);
    k = check.hear(13);
    check.live(4, resting, &[], false);
    check.hop(resting);
    check.live(4, resting, &[], false);
    check.treat();
    let got = check.tape(k);
    let ok = check.tape(k) == "hop";
    row("a sound of its own, the word 1 s later, a hop, a treat", "hop", got, ok);

    // lying down
    check.life();
    check.live(12, walk, &[], false);
    check.live(6, answers(&[("lie", 1)]), &[], false);
    k = check.hear(21);
    check.live(6, answers(&[("lie", 1)]), &[], false);
    check.treat();
    let got = check.tape(k);
    let ok = check.tape(k) == "down, down";
    row("lying down, the word 0.6 s later, a treat 0.6 s after the word", "down in two stretches: it lay since the word", got, ok);

    // an act older than the reach of a first word
    check.life();
    check.hop(resting);
    check.live(20, resting, &[], false);
    k = check.hear(22);
    check.live(6, resting, &[], false);
    check.treat();
    let got = check.tape(k);
    let ok = check.tape(k) == ["rest"; 6].join(", ");
    row("a hop 2.1 s before the word", "rest: the hop is out of reach", got, ok);

    // a late treat
    check.life();
    check.hop(resting);
    k = check.hear(23);
    check.live(37, resting, &[], false);
    check.treat();
    let got = check.tape(k);
    let ok = !check.recall.bound(k);
    row("a treat 3.7 s after the word", "nothing", got, ok);

    // a shouted word: the fright comes with the word and binds a stop
    check.life();
    check.live(10, walk, &[], false);
    k = check.hear(5);
    check.fright();
    let hold = check.recall.hold[k];
    let got = format!("{}; hold {hold:.2}", check.tape(k));
    let ok = check.recall.bound(k) && check.tape(k) == ["rest"; 6].join(", ") && (hold - 0.6).abs() < 1e-9;
    row("walking, a word shouted", "rest in six stretches; hold 0.60", got, ok);
    check.live(40, resting, &[], false);
    check.hear(5);
    let shown = check.recall.shown().acts;
    let got: Vec<&str> = shown.iter().enumerate().filter_map(|(s, act)| act.map(|a| NAMES[s][a as usize])).collect();
    let ok = shown.iter().zip(resting.iter()).all(|(act, rest)| *act == Some(*rest));
    row("the word again, said calmly: what the sense shows at once", "a body at rest", got.join(", "), ok);
    check.live(40, resting, &[], false);
    let faded = check.recall.hold[k];
    row(
        "it stayed, and neither a fright nor a treat came",
        "hold 0.60 times 0.85",
        format!("hold {faded:.3}"),
        (faded - 0.6 * 0.85).abs() < 1e-9,
    );
    check.hear(5);
    check.live(8, walk, &[], false);
    check.fright();
    let again = check.recall.hold[k];
    let ok = (again - (0.51 + 0.6 * 0.49)).abs() < 1e-9 && check.recall.paid[k] == 2;
    row("the word again, and a fright 0.8 s after it", "hold 0.804", format!("hold {again:.3}"), ok);

    // a trick's word shouted: the tape moves toward the stop
    check.life();
    check.live(10, resting, &[], false);
    k = check.hear(6);
    check.live(3, resting, &[], false);
    check.hop(resting);
    check.live(3, resting, &[], false);
    check.treat();
    check.live(40, resting, &[], false);
    check.hear(6);
    check.fright();
    let once = check.tape(k);
    check.live(40, resting, &[], false);
    check.hear(6);
    check.fright();
    let first = |tape: &str| tape.split(", ").next().unwrap_or("").to_string();
    let got = format!("{}; {}", first(&once), first(&check.tape(k)));
    let ok = once == format!("hop 0.70, {}", ["rest"; 5].join(", ")) && check.tape(k) == ["rest"; 6].join(", ");
    row("a word that holds a hop, shouted twice", "the hop at 0.70 after one shout, rest after two", got, ok);

    // a late fright, and the word of a thing
    check.life();
    k = check.hear(7);
    check.live(37, resting, &[], false);
    check.fright();
    let got = check.tape(k);
    let ok = !check.recall.bound(k);
    row("a fright 3.7 s after the word", "nothing", got, ok);
    check.life();
    let ball = spec().kinds.iter().position(|kind| kind == "ball").expect("the contract names the ball");
    for _ in 0..3 {
        k = check.hear_shown(8, Some(ball));
        check.live(40, resting, &[], false);
    }
    check.hear(8);
    check.fright();
    let named = check.recall.named(k).map_or("None".to_string(), |kind| kind.to_string());
    let got = format!("{}; names kind {named}", check.tape(k));
    let ok = !check.recall.bound(k) && check.recall.named(k) == Some(ball);
    row("the word of a ball, shouted", "no stop; it names the ball", got, ok);

    let wide: Vec<usize> = (0..3)
        .map(|column| rows.iter().map(|r| [&r.0, &r.1, &r.2][column].chars().count()).max().unwrap_or(0))
        .collect();
    for (what, wanted, got, ok) in &rows {
        println!("{what:<w0$}  {wanted:<w1$}  {got:<w2$}  {}", if *ok { "ok" } else { "FAILS" }, w0 = wide[0], w1 = wide[1], w2 = wide[2]);
    }
    let failed: Vec<&str> = rows.iter().filter(|r| !r.3).map(|r| r.0.as_str()).collect();
    let last = format!("{} of {} lines hold", rows.len() - failed.len(), rows.len());
    println!("\n{last}{}", if failed.is_empty() { String::new() } else { format!(": {} FAILS", failed.join("; ")) });
    println!("{}", check.worst.table("the memory after each step of the lines: the largest difference from the reference"));

    assert!(failed.is_empty(), "lines of the word memory fail: {failed:?}");
    assert_eq!(rows.len(), 19, "the nineteen lines");
    // each line reads as the reference's own did, and every step of the reference was met
    let lines = list(&record["lines"]);
    assert_eq!(lines.len(), rows.len(), "as many lines as the reference's check has");
    for ((what, wanted, got, _), line) in rows.iter().zip(lines) {
        assert_eq!(
            (Some(what.as_str()), Some(wanted.as_str()), Some(got.as_str())),
            (line["what"].as_str(), line["wanted"].as_str(), line["got"].as_str()),
            "a line of the reference's check"
        );
    }
    assert_eq!(record["last"].as_str(), Some(last.as_str()), "what the reference's check said at its end");
    assert_eq!(check.at, check.events.len(), "every step of the reference's lines was met");
    check.worst.within(1e-9);
}

#[test]
fn windows_by_stretch_and_the_trick_a_treat_binds() {
    of_this_contract("recall");
    let record = json_record("recall.json.z");
    let lay = layout();
    let (mut empty, mut longer, mut marked) = (0, 0, 0);
    for case in list(&record["stretches"]) {
        let given: Vec<Answers> = list(&case["answers"]).iter().map(six).collect();
        let want: Vec<Answers> = list(&case["out"]).iter().map(six).collect();
        assert_eq!(stretches(&given), want, "the stretches of a window of {} moments", given.len());
        empty += given.is_empty() as usize;
        longer += (given.len() > lay.span) as usize;
    }
    for case in list(&record["tricks"]) {
        let lived: Vec<Row> =
            list(&case["answers"]).iter().zip(list(&case["marks"])).map(|(given, marks)| Row::of(six(given), six(marks))).collect();
        let want: Vec<Answers> = list(&case["out"]).iter().map(six).collect();
        assert_eq!(trick(&lived), want, "the trick of a window of {} moments", lived.len());
        marked += lived.iter().any(|row| row.marks.iter().any(|mark| *mark >= 0)) as usize;
        longer += (lived.len() > lay.span) as usize;
    }
    // the cases hold an empty window, windows longer than a tape, and windows with and with no marked act
    assert!(empty >= 1 && longer >= 4, "empty windows and windows longer than a tape");
    assert!(marked >= 5 && marked + 5 <= list(&record["tricks"]).len(), "windows with marked acts and with none");
}

/// The memory behind a count of the traces that went: with the window of their own word open,
/// and with the window of a word above them open.
struct Counting<'a> {
    memory: &'a mut Recall,
    gone: i64,
    close: i64,
    shift: i64,
}

impl Follow for Counting<'_> {
    fn new_trace(&mut self) {
        self.memory.new_trace();
    }

    fn gone(&mut self, k: usize) {
        self.gone += 1;
        if let Some(window) = &self.memory.window {
            self.close += (window.k == k) as i64;
            self.shift += (window.k > k) as i64;
        }
        self.memory.gone(k);
    }
}

#[test]
fn the_memory_follows_the_reference_through_its_scripts() {
    of_this_contract("recall");
    let record = json_record("recall.json.z");
    let takes: Vec<Vec<f64>> = list(&record["takes"]).iter().map(numbers).collect();
    let mut worst = Worst::default();
    for script in list(&record["scripts"]) {
        let name = script["name"].as_str().unwrap();
        let rules = RepertoireRules {
            agree: number(&script["rules"]["agree"]),
            fade: number(&script["rules"]["fade"]),
            take: number(&script["rules"]["take"]),
            most: whole(&script["rules"]["most"]) as usize,
            traces: whole(&script["rules"]["traces"]) as usize,
            // these scripts hear codes alone: the spoken takes' rules are the contract's
            kept: spec().repertoire.kept,
            spoken_agree: spec().repertoire.spoken_agree,
        };
        let mut repertoire = Repertoire::new(spec().ear_width(), rules, Fed::default());
        let mut memory = Recall::new(0);
        let mut met: std::collections::BTreeMap<&str, i64> = std::collections::BTreeMap::new();
        let mut count = |case: &'static str, by: i64| *met.entry(case).or_insert(0) += by;
        for (n, step) in list(&script["steps"]).iter().enumerate() {
            let at = format!("script {name}, step {n}");
            match step["op"].as_str().unwrap() {
                "hear" => {
                    let code = adapted(&takes[whole(&step["take"]) as usize]);
                    repertoire.chance.feed(&numbers(&step["draws"]));
                    let mut counting = Counting { memory: &mut memory, gone: 0, close: 0, shift: 0 };
                    let taken = repertoire.hear(&code, &mut counting);
                    let (gone, close, shift) = (counting.gone, counting.close, counting.shift);
                    assert!(repertoire.chance.spent(), "{at}: the repertoire drew as often as the reference");
                    assert_eq!(taken, flag(&step["taken"]), "{at}: taken up as a word");
                    assert_eq!(repertoire.last.map(|k| k as i64), step["last"].as_i64(), "{at}: the trace heard");
                    let shown = step["shown"].as_i64().map(|kind| kind as usize);
                    let near: Vec<usize> = list(&step["near"]).iter().map(|kind| whole(kind) as usize).collect();
                    memory.heard(repertoire.last, shown, &near);
                    count("gone", gone);
                    count("gone_close", close);
                    count("gone_shift", shift);
                }
                "forget" => memory.forget(),
                "teach" => {
                    memory.teach(whole(&step["k"]) as usize, &numbers(&step["tape"]), number(&step["hold"]), whole(&step["paid"]));
                    count("taught", 1);
                }
                "call" => {
                    memory.call(whole(&step["k"]) as usize, whole(&step["kind"]) as usize, number(&step["tally"]));
                    count("taught", 1);
                }
                "live" => {
                    let events: Vec<Event> =
                        list(&step["events"]).iter().map(|e| Event::named(e.as_str().unwrap()).expect("an event the mind reads")).collect();
                    count("shown", memory.shown().acts.iter().any(|act| act.is_some()) as i64);
                    memory.happened(&events);
                    if flag(&step["treat"]) {
                        memory.treat();
                    }
                    if flag(&step["fright"]) {
                        memory.fright();
                    }
                    worst.one("sense recall before the moment (sum)", weighted(&memory.read(&repertoire.depth)), number(&step["sense"]));
                    let reached = flag(&step["reached"]);
                    count("wanted", memory.wanted.is_some() as i64);
                    count("reached", (reached && memory.wanted.is_some()) as i64);
                    memory.moment(&six(&step["answers"]), reached, flag(&step["spoke"]));
                }
                other => panic!("{at}: no step {other}"),
            }

            // the memory after the step
            let after = list(&step["after"]);
            assert_eq!(did_number(memory.event), whole(&after[0]), "{at}: what the memory did");
            count("bound", (did_number(memory.event) == 1) as i64);
            count("faded", (did_number(memory.event) == 2) as i64);
            count("named", (did_number(memory.event) == 3) as i64);
            count("stopped", (did_number(memory.event) == 4) as i64);
            let acts: Vec<i64> = list(&after[1]).iter().map(whole).collect();
            assert_eq!(shown_acts(&memory), acts, "{at}: the acts the sense shows");
            assert_eq!(memory.shown().word, flag(&after[2]), "{at}: whether a word is on");
            match (&memory.wanted, after[3].as_array()) {
                (Some(wanted), Some(want)) => {
                    assert_eq!((wanted.kind as i64, wanted.left), (whole(&want[0]), whole(&want[1])), "{at}: what a word wants");
                    worst.one("wanted tally", wanted.tally, number(&want[2]));
                }
                (None, None) => {}
                (got, want) => panic!("{at}: a word wants {got:?}, the reference's {want:?}"),
            }
            match (&memory.window, after[4].as_array()) {
                (Some(window), Some(want)) => assert_eq!(
                    (window.k as i64, window.rows.len() as i64, window.before.len() as i64, window.shown, window.paid, window.reached),
                    (whole(&want[0]), whole(&want[1]), whole(&want[2]), flag(&want[3]), flag(&want[4]), flag(&want[5])),
                    "{at}: the window of the word on the ear"
                ),
                (None, None) => {}
                (got, want) => panic!("{at}: the window is {got:?}, the reference's {want:?}"),
            }
            match (memory.followed(), after[5].as_f64()) {
                (Some(got), Some(want)) => worst.one("tape followed", got, want),
                (None, None) => {}
                (got, want) => panic!("{at}: the tape was followed by {got:?}, the reference's by {want:?}"),
            }
            assert_eq!(memory.past.len() as i64, whole(&after[6]), "{at}: the moments kept ahead of a word");
            assert_eq!(memory.hold.len() as i64, whole(&after[7]), "{at}: traces");
            assert_eq!(memory.hold.len(), repertoire.codes.len(), "{at}: the memory follows the repertoire");
            worst.one("memory of words (sum)", weighted(&kept_of(&memory)), number(&after[8]));
            worst.one("sense recall (sum)", weighted(&memory.read(&repertoire.depth)), number(&after[9]));
            memory.event = None;
        }
        // the script came through the cases the recorder counted
        for (case, want) in script["met"].as_object().unwrap() {
            assert_eq!(met.get(case.as_str()).copied().unwrap_or(0), whole(want), "script {name}: {case}");
        }
        println!("script {name}: {} steps, met {met:?}", list(&script["steps"]).len());
    }
    println!("{}", worst.table("the memory through its scripts: the largest difference from the reference, by quantity"));
    worst.within(1e-9);
}
