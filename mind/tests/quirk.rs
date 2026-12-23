//! The memory of quirks, checked on scripted moments.
//!
//! The check is `nursery/quirk_check.py`, line for line: no brain and no room. The answers of
//! each moment are written here, the eyes are laid on a toy, and a treat, a delight or a fright
//! is given. Each line states what the memory must hold after it.
//!
//! `check/record.py` ran the reference's lines and wrote `quirk.json.z`: the take heard, what
//! each line gave, and what the reference's memories held after every stretch of moments,
//! treat, delight, fright, showing and reading of a tape. Here every line must hold on its own,
//! give the words the reference gave, and leave the memories as the reference's were left at
//! each of those steps.
//!
//!     cargo test --test quirk -- --nocapture     # prints the lines and the largest differences

mod support;

use mochi_mind::coding::adapted;
use mochi_mind::mind::Event;
use mochi_mind::recall::{layout, Answers, Recall};
use mochi_mind::repertoire::Repertoire;
use mochi_mind::spec::{spec, SLOTS};
use serde_json::Value;
use support::{json_record, numbers, of_this_contract, quirks_of, weighted, Fed, Worst};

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

fn list(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("a list, not {v}"))
}

/// The body at rest, with the answers given by slot.
fn answers(given: &[(&str, i64)]) -> Answers {
    let mut out = layout().resting;
    for (slot, answer) in given {
        out[spec().slot(slot)] = *answer;
    }
    out
}

/// What a call did, as the reference's check prints it.
fn said(did: Option<&'static str>) -> &'static str {
    did.unwrap_or("None")
}

/// The two memories with their repertoire, moved a moment at a time, the kind the eyes rest
/// on and how far it lies, and the reference's record of the same steps.
struct Life {
    takes: Vec<Vec<f64>>,
    steps: Vec<Value>,
    at: usize,
    worst: Worst,
    repertoire: Repertoire<Fed>,
    recall: Recall,
    eyes: (Option<usize>, f64),
    /// What the memory of quirks did in the moments lived, in turn.
    events: Vec<&'static str>,
}

impl Life {
    fn open(record: &Value) -> Life {
        Life {
            takes: list(&record["takes"]).iter().map(numbers).collect(),
            steps: list(&record["steps"]).clone(),
            at: 0,
            worst: Worst::default(),
            repertoire: Repertoire::new(spec().ear_width(), spec().repertoire, Fed::default()),
            recall: Recall::new(0),
            eyes: (None, 0.0),
            events: Vec::new(),
        }
    }

    /// The reference's next step, which is one of `what`.
    fn next(&mut self, what: &str) -> Value {
        let step = self.steps.get(self.at).unwrap_or_else(|| panic!("the reference's lines end before this {what}")).clone();
        assert_eq!(step["at"], what, "step {} of the reference's lines", self.at);
        self.at += 1;
        step
    }

    /// The eyes as a step of the record holds them.
    fn eyes_of(step: &Value) -> (Option<usize>, f64) {
        (step["eyes"][0].as_u64().map(|kind| kind as usize), number(&step["eyes"][1]))
    }

    /// What the memories hold against the reference's after a step.
    fn held(&mut self, step: &Value, at: &str) {
        let show = self.recall.rule.show;
        let q = &self.recall.quirk;
        assert_eq!(q.event.map(|did| did.name()), step["event"].as_str(), "{at}: what the memory of quirks did last");
        self.worst.all("hold", &q.hold, &numbers(&step["hold"]));
        let paid: Vec<i64> = list(&step["paid"]).iter().map(whole).collect();
        assert_eq!(q.paid, paid, "{at}: paid windows");
        self.worst.one("tapes (sum)", weighted(&q.tape.concat()), number(&step["sum"]));
        assert_eq!(
            (q.since, q.delighted),
            (whole(&step["since"]), whole(&step["delighted"])),
            "{at}: moments since a quirk showed and since a delight bound one"
        );
        match (&q.window, step["window"].as_array()) {
            (Some(window), Some(want)) => assert_eq!(
                (window.k as i64, window.rows.len() as i64, window.paid as i64),
                (whole(&want[0]), whole(&want[1]), whole(&want[2])),
                "{at}: the quirk that shows"
            ),
            (None, None) => {}
            (got, want) => panic!("{at}: the quirk that shows is {got:?}, the reference's {want:?}"),
        }
        match (q.followed(show), step["followed"].as_f64()) {
            (Some(got), Some(want)) => self.worst.one("followed", got, want),
            (None, None) => {}
            (got, want) => panic!("{at}: the share followed is {got:?}, the reference's {want:?}"),
        }
        let acts: Vec<i64> = self.recall.shown().acts.iter().map(|act| act.unwrap_or(-1)).collect();
        assert_eq!(acts, list(&step["acts"]).iter().map(whole).collect::<Vec<_>>(), "{at}: the acts the sense shows");
        let sense = self.recall.read(&self.repertoire.depth);
        self.worst.one("sense recall (sum)", weighted(&sense), number(&step["sense"]));
        let events: Vec<&str> = list(&step["events"]).iter().map(|event| event.as_str().expect("an event")).collect();
        assert_eq!(self.events, events, "{at}: what the memory of quirks did in the moments lived");
    }

    /// A new life: the two memories, nothing kept, the eyes on nothing.
    fn life(&mut self) {
        self.next("life");
        self.repertoire = Repertoire::new(spec().ear_width(), spec().repertoire, Fed::default());
        self.recall = Recall::new(0);
        self.recall.quirk_on = true;
        self.eyes = (None, 0.0);
        self.events.clear();
    }

    /// `events` are the room's events of the first of these moments: they tell of the answer
    /// before it.
    fn live(&mut self, moments: usize, given: Answers, events: &[Event], spoke: bool) {
        for moment in 0..moments {
            self.recall.happened(if moment == 0 { events } else { &[] });
            let word = self.recall.window.is_some();
            self.recall.quirk.see(self.eyes.0, self.eyes.1, word, &self.recall.rule);
            self.recall.moment(&given, false, spoke);
            let row = *self.recall.past.last().expect("the moment is kept");
            self.recall.quirk.moment(row, &self.recall.rule);
            if let Some(did) = self.recall.quirk.event.take() {
                self.events.push(did.name());
            }
        }
        let step = self.next("live");
        let at = format!("step {}, {moments} moments", self.at - 1);
        assert_eq!(whole(&step["moments"]) as usize, moments, "{at}: moments lived");
        let want: Vec<i64> = list(&step["answers"]).iter().map(whole).collect();
        assert_eq!(given.to_vec(), want, "{at}: the answers of the moments");
        let told: Vec<Event> = list(&step["told"]).iter().map(|e| Event::named(e.as_str().unwrap()).expect("an event")).collect();
        assert_eq!(events.to_vec(), told, "{at}: the room's events");
        assert_eq!(step["spoke"].as_bool(), Some(spoke), "{at}: an utterance of its own");
        assert_eq!(Life::eyes_of(&step), self.eyes, "{at}: the eyes");
        self.held(&step, &at);
    }

    fn rest(&mut self, moments: usize) {
        self.live(moments, layout().resting, &[], false);
    }

    /// A hop: the answer, and the room's word that it took place a moment later.
    fn hop(&mut self, body: Answers) {
        let mut hop = body;
        hop[layout().hop] = layout().hopped;
        self.live(1, hop, &[], false);
        self.live(1, body, &[Event::Hopped], false);
    }

    /// What the memory of quirks did at a treat, a delight or a fright, which it tells once.
    fn took(&mut self, what: &str) -> Option<&'static str> {
        let did = self.recall.quirk.event.take().map(|did| did.name());
        let step = self.next(what);
        let at = format!("step {}, a {what}", self.at - 1);
        assert_eq!(step["took"].as_str(), did, "{at}: what the memory of quirks did");
        assert_eq!(Life::eyes_of(&step), self.eyes, "{at}: the eyes");
        self.held(&step, &at);
        did
    }

    /// A treat: the word on the ear takes it, else the toy the eyes rest on.
    fn treat(&mut self) -> Option<&'static str> {
        let worded = self.recall.window.is_some();
        self.recall.treat();
        if !worded {
            self.recall.quirk.treat(self.eyes.0, self.eyes.1, &self.recall.past, &self.recall.rule);
        }
        self.took("treat")
    }

    fn delight(&mut self) -> Option<&'static str> {
        if self.recall.window.is_none() {
            self.recall.quirk.delight(self.eyes.0, self.eyes.1, &self.recall.past, &self.recall.rule);
        }
        self.took("delight")
    }

    fn fright(&mut self) -> Option<&'static str> {
        let worded = self.recall.window.is_some();
        self.recall.fright();
        if !worded {
            self.recall.quirk.fright(self.eyes.0, self.eyes.1, &self.recall.past, &self.recall.rule);
        }
        self.took("fright")
    }

    /// The tape of a kind as words: by stretch, every answer that is no rest, with its share.
    fn tape(&mut self, k: usize) -> String {
        let lay = layout();
        let tape = self.recall.quirk.tape[k].clone();
        let mut out = Vec::new();
        for b in 0..lay.bins {
            let row = &tape[b * lay.answers..(b + 1) * lay.answers];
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

        let step = self.next("tape");
        let at = format!("step {}, the tape of the kind {k}", self.at - 1);
        assert_eq!(whole(&step["kind"]), k as i64, "{at}");
        assert_eq!(step["text"].as_str(), Some(text.as_str()), "{at}: the tape as words");
        self.worst.all("tape", &tape, &numbers(&step["tape"]));
        let bound = self.recall.quirk.bound(k, self.recall.rule.show);
        assert_eq!(step["bound"].as_bool(), Some(bound), "{at}: whether the kind holds a quirk");
        self.held(&step, &at);
        text
    }

    /// What the sense shows from the next moment on, by stretch.
    fn shows(&mut self) -> String {
        let lay = layout();
        let mut out = Vec::new();
        self.rest(1);
        for _ in 0..lay.bins {
            let acts = self.recall.shown().acts;
            let named: Vec<&str> = (0..SLOTS)
                .filter_map(|s| acts[s].filter(|answer| *answer != lay.resting[s]).map(|answer| NAMES[s][answer as usize]))
                .collect();
            out.push(if !named.is_empty() {
                named.join(" and ")
            } else if acts.iter().any(|act| act.is_some()) {
                "rest".to_string()
            } else {
                "nothing".to_string()
            });
            self.rest(lay.bin);
        }
        let text = out.join(", ");
        let step = self.next("shows");
        let at = format!("step {}, what shows", self.at - 1);
        assert_eq!(step["text"].as_str(), Some(text.as_str()), "{at}: what the sense shows");
        self.held(&step, &at);
        text
    }

    /// The word of a take of the reference's: heard through the repertoire, then on the ear.
    fn hear(&mut self) -> usize {
        let step = self.next("hear");
        let at = format!("step {}, a word", self.at - 1);
        let take = self.takes[whole(&step["take"]) as usize].clone();
        self.repertoire.chance.feed(&numbers(&step["draws"]));
        self.repertoire.hear(&adapted(&take), &mut self.recall);
        assert!(self.repertoire.chance.spent(), "{at}: the repertoire drew as often as the reference");
        self.recall.heard(self.repertoire.last, None, &[]);
        let k = self.repertoire.last.expect("a heard word leaves a trace");
        assert_eq!(k as i64, whole(&step["trace"]), "{at}: the trace of the word");
        self.worst.all("depth", &self.repertoire.depth, &numbers(&step["depth"]));
        let words: Vec<bool> = list(&step["words"]).iter().map(|w| w.as_bool().unwrap()).collect();
        assert_eq!(self.repertoire.word, words, "{at}: which traces are words");
        k
    }

    fn hold(&self, k: usize) -> f64 {
        self.recall.quirk.hold[k]
    }

    fn bound(&self, k: usize) -> bool {
        self.recall.quirk.bound(k, self.recall.rule.show)
    }

    fn on(&self) -> bool {
        self.recall.quirk.on()
    }
}

#[test]
fn the_twelve_lines_of_the_memory_of_quirks() {
    of_this_contract("quirk");
    let record = json_record("quirk.json.z");
    let s = spec();
    let (again, bins, bin) = (s.quirk.again as usize, layout().bins, layout().bin);
    let span = bins * bin;
    let kind = |name: &str| s.kind(name);
    let (ball, bell, block, radio, bowl) = (kind("ball"), kind("bell"), kind("block"), kind("radio"), kind("bowl"));
    let (resting, walk, spin) = (layout().resting, answers(&[("drive", 2)]), answers(&[("turn", 2)]));
    let mut life = Life::open(&record);
    let mut rows: Vec<(String, String, String, bool)> = Vec::new();
    let mut row = |what: &str, wanted: &str, got: String, ok: bool| rows.push((what.to_string(), wanted.to_string(), got, ok));

    // a treat with no word binds the trick of the last moments to the toy the eyes rest on
    life.life();
    life.eyes = (Some(ball), 0.5);
    life.live(20, walk, &[], false);
    life.hop(resting);
    let took = life.treat();
    let got = format!("{}, {}, hold {:.2}", said(took), life.tape(ball), life.hold(ball));
    let ok = took == Some("bound") && life.tape(ball) == "hop" && (life.hold(ball) - 0.6).abs() < 1e-12;
    row("a hop, the eyes on a ball 0.5 m away, then a treat with no word", "bound to the ball: a hop, at a hold of 0.6", got, ok);
    let shown = life.shows();
    let ok = shown.starts_with("hop") && !shown[3..].contains("hop");
    row("the eyes rest on the ball in the moments after", "the tape shows: a hop in its first stretch", shown, ok);
    life.rest(40);
    let ok = (life.hold(ball) - 0.6).abs() < 1e-12;
    row(
        "the quirk was shown and nothing was done",
        "the hold stays: a tape that was not followed keeps it",
        format!("hold {:.2}", life.hold(ball)),
        ok,
    );
    life.rest(again - 1 - span - 40);
    let early = life.recall.shown().acts.iter().any(|act| act.is_some());
    life.rest(1);
    let later = life.recall.shown().acts.iter().any(|act| act.is_some());
    row(
        &format!("the eyes stay on the ball: {} moments after the quirk began to show, and {again}", again - 1),
        "nothing shows, then the tape shows again",
        format!("{}, {}", if early { "shown" } else { "nothing" }, if later { "shown" } else { "nothing" }),
        !early && later,
    );

    // followed with nothing after it: it fades; treated: it grows
    life.life();
    life.eyes = (Some(ball), 0.5);
    life.rest(20);
    life.hop(resting);
    life.treat();
    let mut holds = Vec::new();
    for _ in 0..3 {
        // the eyes rest on the ball until the quirk shows
        for _ in 0..2 * again {
            if life.on() {
                break;
            }
            life.rest(1);
        }
        if life.on() {
            life.hop(resting); // it is followed
        }
        life.rest(40); // and the window closes with nothing after it
        holds.push(life.hold(ball));
    }
    let got = holds.iter().map(|h| format!("{h:.2}")).collect::<Vec<_>>().join(", ");
    let ok = (holds[0] - 0.51).abs() < 1e-9 && (holds[1] - 0.4335).abs() < 1e-9 && holds[2] == holds[1];
    row("the quirk is followed three times and nothing comes after it", "hold 0.51, 0.43 and then no showing: 0.43", got, ok);
    life.life();
    life.eyes = (Some(ball), 0.5);
    life.rest(20);
    life.hop(resting);
    life.treat();
    life.rest(1);
    life.hop(resting);
    let took = life.treat();
    let got = format!("{}, {}, hold {:.2}, paid {}", said(took), life.tape(ball), life.hold(ball), life.recall.quirk.paid[ball]);
    let ok = took == Some("bound") && life.tape(ball) == "hop" && (life.hold(ball) - 0.84).abs() < 1e-12;
    row("the quirk shows, is followed, and a treat follows", "paid for what was done since it showed: hold 0.84", got, ok);

    // where no quirk is bound
    life.life();
    life.eyes = (Some(ball), 1.5);
    life.rest(20);
    life.hop(resting);
    let far = life.treat();
    life.eyes = (Some(bowl), 0.3);
    life.hop(resting);
    let at_bowl = life.treat();
    life.eyes = (None, 0.0);
    life.hop(resting);
    let none = life.treat();
    let most = life.recall.quirk.hold.iter().fold(f64::NEG_INFINITY, |most, hold| most.max(*hold));
    let got = format!("{}, {}, {}; holds {most:.2}", said(far), said(at_bowl), said(none));
    let ok = far.is_none() && at_bowl.is_none() && none.is_none() && most == 0.0;
    row("a treat with the eyes on a ball 1.5 m away, on the bowl, on nothing", "nothing is bound", got, ok);
    life.life();
    life.eyes = (Some(ball), 0.5);
    life.rest(20);
    life.hop(resting);
    life.treat();
    life.eyes = (Some(block), 0.5);
    life.rest(again);
    let shown = life.recall.shown().acts.iter().any(|act| act.is_some());
    row(
        "a quirk at the ball, and the eyes rest on a block",
        "nothing shows",
        if shown { "shown" } else { "nothing" }.to_string(),
        !shown,
    );

    // a word on the ear takes the treat, and no quirk shows under a word
    life.life();
    life.eyes = (Some(ball), 0.5);
    life.rest(20);
    life.hop(resting);
    life.treat();
    life.rest(span + 40 + again);
    let word = life.hear();
    life.rest(1);
    let under = life.recall.shown().acts.iter().any(|act| act.is_some());
    life.live(1, answers(&[("lie", 1)]), &[], false);
    life.live(6, answers(&[("lie", 1)]), &[], false);
    let took = life.treat();
    let word_bound = life.recall.bound(word);
    let got = format!(
        "{}, quirk {}, word {}, ball hold {:.2}",
        if under { "shown" } else { "nothing" },
        said(took),
        if word_bound { "bound" } else { "not bound" },
        life.hold(ball)
    );
    let ok = !under && took.is_none() && word_bound && (life.hold(ball) - 0.6).abs() < 1e-12;
    row(
        "a word reaches the ear with the eyes on the ball, it lies down, a treat follows",
        "no quirk shows under the word, and the word takes the treat",
        got,
        ok,
    );

    // its own delight
    life.life();
    life.eyes = (Some(bell), 0.4);
    life.live(20, walk, &[], false);
    let first = life.delight();
    let one = life.hold(bell);
    let at_once = life.delight();
    life.live(again, walk, &[], false);
    let bound_after_one = life.bound(bell);
    let second = life.delight();
    let two = life.hold(bell);
    let got = format!("{} at {one:.2}, {}, {} at {two:.2}, {}", said(first), said(at_once), said(second), life.tape(bell));
    let ok = first == Some("own")
        && (one - 0.35).abs() < 1e-12
        && at_once.is_none()
        && !bound_after_one
        && second == Some("own")
        && (two - 0.5775).abs() < 1e-12
        && life.bound(bell);
    row(
        "walking at a bell 0.4 m away: a delight, one a moment later, one 150 moments later",
        "own at 0.35, nothing, own at 0.58: the quirk is made",
        got,
        ok,
    );
    life.life();
    life.eyes = (Some(bell), 0.4);
    life.live(20, walk, &[], false);
    life.delight();
    let mut made = Vec::new();
    for _ in 0..3 {
        life.live(again, spin, &[], false);
        life.delight();
        made.push(life.bound(bell));
    }
    let tape = life.tape(bell);
    let first_stretch = tape.split(", ").next().unwrap_or("").to_string();
    let got = made.iter().map(|m| if *m { "a quirk" } else { "no quirk" }).collect::<Vec<_>>().join(", ") + &format!(": {first_stretch}");
    row(
        "a delight while walking at a bell, then three while turning on the spot",
        "two tricks: no quirk after one turn and after two, a quirk of turning after three",
        got,
        made == [false, false, true],
    );

    // a fright with no word binds a stop
    life.life();
    life.eyes = (Some(radio), 0.6);
    life.live(20, walk, &[], false);
    let took = life.fright();
    let shown = life.shows();
    let ok = took == Some("stopped") && shown == vec!["rest"; bins].join(", ");
    row(
        "walking at a radio 0.6 m away, a fright with no word",
        "a stop at the radio: rest in every stretch",
        format!("{}, shows {shown}", said(took)),
        ok,
    );

    let wide: Vec<usize> = (0..3)
        .map(|column| rows.iter().map(|r| [&r.0, &r.1, &r.2][column].chars().count()).max().unwrap_or(0))
        .collect();
    for (what, wanted, got, ok) in &rows {
        println!("{what:<w0$}  {wanted:<w1$}  {got:<w2$}  {}", if *ok { "ok" } else { "FAILS" }, w0 = wide[0], w1 = wide[1], w2 = wide[2]);
    }
    let failed: Vec<&str> = rows.iter().filter(|r| !r.3).map(|r| r.0.as_str()).collect();
    let last = format!("{} of {} lines hold", rows.len() - failed.len(), rows.len());
    println!("\n{last}{}", if failed.is_empty() { String::new() } else { format!(": {} FAILS", failed.join("; ")) });
    println!("{}", life.worst.table("the memories after each step of the lines: the largest difference from the reference"));

    assert!(failed.is_empty(), "lines of the memory of quirks fail: {failed:?}");
    assert_eq!(rows.len(), 12, "the twelve lines");
    // each line reads as the reference's own did, and every step of the reference was met
    let lines = list(&record["lines"]);
    assert_eq!(lines.len(), rows.len(), "as many lines as the reference's check has");
    for ((what, wanted, got, _), line) in rows.iter().zip(lines) {
        assert_eq!(
            (what.as_str(), wanted.as_str(), got.as_str()),
            (line["what"].as_str().unwrap(), line["wanted"].as_str().unwrap(), line["got"].as_str().unwrap()),
            "a line reads as the reference's"
        );
    }
    assert_eq!(record["last"].as_str(), Some(last.as_str()), "the reference's last line");
    assert_eq!(life.at, life.steps.len(), "every step of the reference's lines was met");
    assert_eq!(whole(&record["kinds"]) as usize, s.kinds.len(), "a tape for every kind");
    // the rules the lines ran on are the contract's
    let (rules, q) = (&record["rules"], s.quirk);
    assert_eq!(
        (number(&rules["range"]), whole(&rules["again"]), number(&rules["own_gain"]), number(&rules["delight"])),
        (q.range, q.again, q.own_gain, q.delight),
        "the rules of the memory of quirks"
    );
    life.worst.within(1e-12);
    // what the replays of lives sum of the memory: a tape, a hold and paid windows a kind
    assert_eq!(quirks_of(&life.recall.quirk).len(), s.kinds.len() * (layout().bins * layout().answers + 2));
}
