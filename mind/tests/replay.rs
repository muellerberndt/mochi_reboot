//! Lives of the reference mind, replayed moment by moment.
//!
//! `check/record.py` wrote, for every moment of a life in the flat room, what the reference
//! mind took from outside and what it made of it. Here the Rust mind is given the same room,
//! the same heard codes, the same words a keeper laid into its memory, a brain that answers
//! from the record and the numbers the reference drew, and every value it makes is held against
//! the reference's: the rows of the senses within 1e-9, everything discrete exactly, and the
//! pay, the mood and the trust as the same numbers.
//!
//! Three lives are of a small brain of the library. Two are of a made-up brain, which answers
//! the reference mind by rule so that every rule of the mind is met: two things of one kind
//! on the map, a thing held out of view where the eye reports one, a surprise and a gain past
//! the full one, an arousal above the rouse, a room of the other hand, and a hand that moves by
//! rule through the cases of the heart and shows a toy for a word to name.
//!
//! In the led life the mother's answers moved the body. The Rust mind has the mode in which the
//! brain acts alone, so the replay gives it her answers as the brain's.
//!
//!     cargo test --test replay -- --nocapture     # prints the largest differences

mod support;

use mochi_mind::brain::{Focus, MapThing, Source};
use mochi_mind::coding::made_up_draws;
use mochi_mind::mind::{Event, Genes, Mind, RoomPay, Seen, Sensed, TaughtBy, What};
use mochi_mind::recall::Did;
use mochi_mind::spec::{spec, SLOTS};
use serde_json::Value;
use std::collections::BTreeMap;
use support::{did_number, kept_of, marks_of, of_this_contract, weighted, Fed, Life, RecordedBrain, Worst};

/// The events of a life, as `check/record.py` numbers them.
const MOVE: i64 = 1;
const HEAR: i64 = 2;
const MOMENT: i64 = 3;
const LAY: i64 = 4;

/// Bits of a moment's flags, as `check/record.py` numbers them.
const FRIGHT: u32 = 0;
const FOCUS: u32 = 1;
const REST: u32 = 2;
const VOICE: u32 = 3;
const EAR: u32 = 4;
const ROWS: u32 = 5;
const SAY: u32 = 6;
const BEGAN: u32 = 7;
const SURPRISE: u32 = 8;
const GAINS: u32 = 9;
const LIVED: u32 = 10;
const AROUSAL: u32 = 11;
const REWARD: u32 = 12;
const REACHED: u32 = 13;
const HAND: u32 = 14;

/// The events the mind reads, in the order of the bits of the record's `events`.
const EVENTS: [Event; 8] =
    [Event::Hopped, Event::Took, Event::Dropped, Event::Treat, Event::Stroke, Event::Hit, Event::Slept, Event::Lifted];

type Replayed = Mind<RecordedBrain, Fed>;

/// What a replay counted.
#[derive(Debug, Default)]
struct Counted {
    moments: u64,
    hearings: u64,
    taken: u64,
    moves: u64,
    rests: u64,
    full_rows: u64,
    frights: u64,
    laid: u64,
    bound: u64,
    faded: u64,
    named: u64,
    pointed: u64,
    said: BTreeMap<String, u64>,
    /// The mood and the trust at the end of the life.
    mood: f64,
    trust: f64,
}

fn arr<const N: usize>(values: Vec<f64>) -> [f64; N] {
    values.try_into().expect("as many numbers as the field holds")
}

/// The genes a life was recorded with: the born ones, and those the record names.
fn genes(about: &Value) -> Genes {
    let mut gene = Genes::born();
    for (name, value) in about["genes"].as_object().expect("the life's genes") {
        let number = || value.as_f64().unwrap_or_else(|| panic!("the gene {name} is a number"));
        let whole = || value.as_i64().unwrap_or_else(|| panic!("the gene {name} is a whole number"));
        let flag = || value.as_bool().unwrap_or_else(|| panic!("the gene {name} is yes or no"));
        match name.as_str() {
            "ring" => gene.ring = flag(),
            "curiosity" => gene.curiosity = number(),
            "curiosity_cap" => gene.curiosity_cap = number(),
            "curiosity_relief" => gene.curiosity_relief = number(),
            "ear_hold" => gene.ear_hold = whole(),
            "ear_echo" => gene.ear_echo = whole(),
            "ear_gain" => gene.ear_gain = number(),
            "word_heat" => gene.word_heat = number(),
            "rouse" => gene.rouse = number(),
            "voice_hold" => gene.voice_hold = whole(),
            "voice_gap" => gene.voice_gap = whole(),
            "repertoire" => gene.repertoire = flag(),
            "heart" => gene.heart = flag(),
            "recall" => gene.recall = flag(),
            "recite" => gene.recite = number(),
            "rest_every" => gene.rest_every = whole(),
            "taught_by" => {
                let word = value.as_str().unwrap_or_else(|| panic!("the gene {name} is a word"));
                gene.taught_by = TaughtBy::named(word).unwrap_or_else(|| panic!("the gene {name} is all or player, not {word}"));
            }
            "near" => gene.near = number(),
            "ahead" => gene.ahead = number(),
            other => panic!("the mind has no gene {other}"),
        }
    }
    gene
}

/// One thing as the reference mind read it from the map: its bearing, distance and look where
/// the record holds them at this moment.
struct Read {
    kind: usize,
    seen: bool,
    since: i64,
    full: Option<(f64, f64, Vec<f64>)>,
}

/// The repertoire after a hearing, against the record.
fn kept(life: &mut Life, mind: &Replayed, at: &str, worst: &mut Worst) {
    let held = &mind.repertoire;
    let traces = life.int("rep_n") as usize;
    assert_eq!(held.codes.len(), traces, "{at}: traces");
    assert_eq!(held.heard as i64, life.int("rep_heard"), "{at}: utterances heard");
    assert_eq!(held.last.map_or(-1, |k| k as i64), life.int("rep_last"), "{at}: the trace heard last");
    worst.all("repertoire depth", &held.depth, &life.take("rep_depth", traces));
    let (word, sums, keys) = (life.take("rep_word", traces), life.take("rep_sum", traces), life.take("rep_key", traces));
    for k in 0..traces {
        assert_eq!(held.word[k], word[k] != 0.0, "{at}: whether trace {k} is a word");
        worst.one("repertoire trace (sum)", weighted(&held.codes[k]), sums[k]);
        worst.one("repertoire key (sum)", weighted(&held.keys[k]), keys[k]);
    }
}

/// The memory of heard words against the record: what it did (`event`), what its sense shows,
/// the word on the ear and what it wants, and what it keeps.
fn remembered(life: &mut Life, mind: &Replayed, event: Option<Did>, at: &str, worst: &mut Worst) {
    let memory = &mind.recall;
    assert_eq!(did_number(event), life.int("rc_event"), "{at}: what the memory of words did");
    let shown = memory.shown();
    let acts: Vec<f64> = shown.acts.iter().map(|act| act.unwrap_or(-1) as f64).collect();
    assert_eq!(acts, life.take("rc_acts", SLOTS), "{at}: the acts the sense shows");
    assert_eq!(shown.word, life.flag("rc_word"), "{at}: whether a word is on");
    let wanted = life.int("rc_wanted");
    assert_eq!(memory.wanted.map_or(-1, |w| w.kind as i64), wanted, "{at}: the kind a word wants");
    assert_eq!(shown.wanted.map_or(-1, |kind| kind as i64), wanted, "{at}: the wanted kind the sense shows");
    if let Some(want) = &memory.wanted {
        assert_eq!(want.left, life.int("rc_left"), "{at}: moments left of the wanting");
        worst.one("wanted tally", want.tally, life.one("rc_tally"));
    }
    let window = life.int("rc_window");
    assert_eq!(memory.window.as_ref().map_or(-1, |w| w.k as i64), window, "{at}: the trace of the word on the ear");
    if let Some(open) = &memory.window {
        assert_eq!(open.rows.len() as i64, life.int("rc_rows"), "{at}: moments since the word");
        assert_eq!(open.before.len() as i64, life.int("rc_before"), "{at}: moments ahead of the word");
        let followed = memory.followed();
        let flags = open.shown as i64 | (open.paid as i64) << 1 | (open.reached as i64) << 2 | (followed.is_some() as i64) << 3;
        assert_eq!(flags, life.int("rc_flags"), "{at}: the window shown, paid, reached, followed");
        worst.one("tape followed", followed.unwrap_or(0.0), life.one("rc_followed"));
        let marks = life.take("rc_marks", 2);
        assert_eq!(
            [marks_of(&open.rows), marks_of(&open.before)],
            [marks[0] as i64, marks[1] as i64],
            "{at}: the answers and marked acts of the window"
        );
    }
    assert_eq!(memory.past.len() as i64, life.int("rc_past"), "{at}: the moments kept ahead of a word");
    assert_eq!(marks_of(&memory.past), life.int("rc_past_marks"), "{at}: their answers and marked acts");
    let traces = life.int("rc_n") as usize;
    assert_eq!(
        (memory.tape.len(), memory.hold.len(), memory.paid.len(), memory.name.len()),
        (traces, traces, traces, traces),
        "{at}: the memory keeps one entry a trace"
    );
    assert_eq!(traces, mind.repertoire.codes.len(), "{at}: the memory follows the repertoire");
    worst.one("memory of words (sum)", weighted(&kept_of(memory)), life.one("rc_all"));
    if life.flag("rc_every") {
        for k in 0..traces {
            worst.one("tape (sum)", weighted(&memory.tape[k]), life.one("rc_tape"));
            worst.one("hold", memory.hold[k], life.one("rc_hold"));
            assert_eq!(memory.paid[k], life.int("rc_paid"), "{at}: paid windows of trace {k}");
            worst.one("name (sum)", weighted(&memory.name[k]), life.one("rc_name"));
        }
    }
}

fn replay(name: &str) -> (Worst, Counted, Value) {
    of_this_contract(name);
    let s = spec();
    let mut life = Life::open(name);
    let about = life.about.clone();
    let mut worst = Worst::default();
    let mut counted = Counted::default();

    // the senses of the life are the contract's, and the map's cells lie where the library's do
    let tuned = about["coding"] == "tuned";
    let table = if tuned { &s.tuned } else { &s.plain };
    let names = |v: &Value| -> Vec<String> { v.as_array().unwrap().iter().map(|n| n.as_str().unwrap().to_string()).collect() };
    assert_eq!(names(&about["order"]), table.order, "the order of the senses");
    for (sense, width) in table.order.iter().zip(&table.widths) {
        assert_eq!(about["widths"][sense].as_u64(), Some(*width as u64), "the width of {sense}");
    }
    let taken_senses = names(&about["senses"]);
    let made = names(&about["made"]);
    let centers = s.map_centers();
    let number = |v: &Value| v.as_f64().expect("a number");
    let pair = |v: &Value| [number(&v[0]), number(&v[1])];
    assert_eq!(about["centers"]["count"].as_u64(), Some(centers.len() as u64), "the map's cells");
    worst.all("map centres", &centers[0], &pair(&about["centers"]["first"]));
    worst.all("map centres", &centers[centers.len() - 1], &pair(&about["centers"]["last"]));
    worst.one("map centres", weighted(&centers.concat()), number(&about["centers"]["sum"]));

    let (ear_width, cells) = (s.ear_width(), s.map_count());
    let tape_width = s.recall.bins * s.answers_width();
    let brain = RecordedBrain {
        ring: about["ring_width"].as_u64().unwrap() as usize,
        senses: taken_senses.clone(),
        temperature: number(&about["temperature"]),
        pending: about["pending"].as_bool().unwrap(),
        records: about["records"].as_bool().unwrap(),
        has_surprise: about["surprise"].as_bool().unwrap(),
        surprise: vec![0.0; cells],
        arousal: if about["arousal"].as_bool().unwrap() { Some(0.0) } else { None },
        ..Default::default()
    };
    let mut call = Fed::with_normals(&life.take("call_normals", made_up_draws()));
    let mut mind = Mind::with_chance(brain, number(&about["handed"]), genes(&about), Fed::default(), Fed::default(), &mut call)
        .expect("the mind is made around the recorded brain");
    assert!(call.spent(), "the call takes every number it was drawn on");
    if let Some(take) = about["take"].as_f64() {
        mind.repertoire.take = take;
    }
    if let Some(traces) = about["traces"].as_u64() {
        mind.repertoire.traces = traces as usize;
    }
    worst.all("call", &mind.call, &life.take("call", ear_width));
    assert_eq!(mind.tuned, tuned, "how the brain takes its senses");
    assert_eq!(mind.cool, number(&about["temperature"]), "the choice's own temperature");
    // a mind is born with the contract's mood and trust; a life may begin at others
    assert_eq!((mind.mood, mind.trust), (s.mood.start, s.trust.start), "the mood and the trust a mind is born with");
    if let Some(trust) = about["trust"].as_f64() {
        mind.trust = trust;
    }
    if let Some(mood) = about["mood"].as_f64() {
        mind.mood = mood;
    }

    let mut heard: Vec<Vec<f64>> = Vec::new(); // each heard code as the brain takes it
    let mut said: Vec<Vec<f64>> = Vec::new(); // the code of each utterance
    loop {
        let tag = life.int("tag");
        if tag == 0 {
            break;
        }
        if tag == MOVE {
            let at = format!("{name}, room {}", counted.moves);
            let handed = life.one("room_handed");
            let before = mind.brain.resets;
            mind.move_room(handed).expect("the map is emptied");
            assert_eq!(mind.handed, handed, "{at}: the mind takes the hand of the room it comes to");
            assert_eq!(mind.brain.resets, before + 1, "{at}: another room empties the map once");
            assert!(mind.heard.is_none() && mind.things.is_empty(), "{at}: nothing on the ear, no things");
            assert!(mind.hand_at.is_none() && mind.pointed.is_none(), "{at}: no hand seen, nothing shown");
            remembered(&mut life, &mind, mind.recall.event, &at, &mut worst);
            counted.moves += 1;
            continue;
        }
        if tag == HEAR {
            let at = format!("{name}, hearing {}", counted.hearings);
            let code = life.take("hear_code", ear_width);
            let taken = life.flag("hear_taken");
            let draws = life.int("hear_draws_n") as usize;
            let draws = life.take("hear_draws", draws);
            mind.repertoire.chance.feed(&draws);
            assert_eq!(mind.hear(&code), taken, "{at}: taken up as a word");
            assert!(mind.repertoire.chance.spent(), "{at}: the repertoire drew as often as the reference");
            let (on_ear, age) = mind.heard.clone().expect("the utterance is on the ear");
            assert_eq!(age, 0, "{at}: a new utterance is at age 0");
            worst.one("heard code (sum)", weighted(&on_ear), life.one("hear_sum"));
            kept(&mut life, &mind, &at, &mut worst);
            remembered(&mut life, &mind, mind.recall.event, &at, &mut worst);
            heard.push(on_ear);
            counted.hearings += 1;
            counted.taken += taken as u64;
            continue;
        }
        if tag == LAY {
            // what a keeper lays into the memory: a sound for the repertoire, then a tape or a name
            let at = format!("{name}, laid word {}", counted.laid);
            let code = life.take("lay_code", ear_width);
            let taken = life.flag("lay_taken");
            let draws = life.int("lay_draws_n") as usize;
            let draws = life.take("lay_draws", draws);
            let k = life.int("lay_k") as usize;
            mind.repertoire.chance.feed(&draws);
            assert_eq!(mind.repertoire.hear(&code, &mut mind.recall), taken, "{at}: taken up as a word");
            assert!(mind.repertoire.chance.spent(), "{at}: the repertoire drew as often as the reference");
            assert_eq!(mind.repertoire.last, Some(k), "{at}: the trace of the laid sound");
            if life.flag("lay_named") {
                let (kind, tally) = (life.int("lay_kind") as usize, life.one("lay_tally"));
                mind.recall.call(k, kind, tally);
            } else {
                let tape = life.take("lay_tape", tape_width);
                let (hold, paid) = (life.one("lay_hold"), life.int("lay_paid"));
                mind.recall.teach(k, &tape, hold, paid);
            }
            kept(&mut life, &mind, &at, &mut worst);
            remembered(&mut life, &mind, mind.recall.event, &at, &mut worst);
            counted.laid += 1;
            continue;
        }
        assert_eq!(tag, MOMENT, "an event of the life");
        let at = format!("{name}, moment {}", counted.moments);
        let flags = life.int("flags") as u32;
        let has = |bit: u32| flags & (1 << bit) != 0;

        // -- what the mind takes from outside
        let room_pay = life.take("pay", 5);
        let mask = life.int("events") as u32;
        let seen: Vec<Seen> = (0..life.int("seen_n"))
            .map(|_| Seen {
                kind: life.int("seen_kind") as usize,
                place: arr(life.take("seen_place", 2)),
                look: arr(life.take("seen_look", 8)),
            })
            .collect();
        let lit_bytes = life.take("lit", (cells + 7) / 8);
        let sensed = Sensed {
            rays: arr(life.take("rays", 16)),
            touch: arr(life.take("touch", 12)),
            body: arr(life.take("body", 16)),
            needs: arr(life.take("needs", 20)),
            since: arr(life.take("since", 24)),
            seen,
            lit: (0..cells).map(|i| (lit_bytes[i >> 3] as u8 >> (i & 7)) & 1 == 1).collect(),
            pay: RoomPay {
                meal: room_pay[0],
                treat: room_pay[1],
                stroke: room_pay[2],
                sleep: room_pay[3],
                hit: room_pay[4],
            },
            events: EVENTS.iter().enumerate().filter(|(bit, _)| mask & (1 << bit) != 0).map(|(_, event)| *event).collect(),
            head: life.one("head"),
            raw_needs: arr(life.take("raw_needs", 5)),
            passed: life.int("passed"),
        };
        let looks_sum = life.one("sum_seen");
        let things: Vec<MapThing> = (0..life.int("map_n"))
            .map(|_| {
                let kind = life.int("map_kind") as usize;
                let place = if life.flag("map_placed") { Some(arr(life.take("map_place", 2))) } else { None };
                let since = life.int("map_since");
                let seen = life.flag("map_seen");
                let mut values = [None; 8];
                for (value, unit) in values.iter_mut().zip(life.take("map_values", 8)) {
                    if unit >= 0.0 {
                        *value = Some(unit as usize);
                    }
                }
                let count = life.int("map_cells_n") as usize;
                let cells = life.take("map_cells", count).iter().map(|c| *c as usize).collect();
                MapThing { kind, place, cells, since: if since < 0 { None } else { Some(since) }, seen, values }
            })
            .collect();
        let mut surprise = vec![0.0; cells];
        if has(SURPRISE) {
            let count = life.int("sur_n") as usize;
            let at_cells = life.take("sur_cell", count);
            for (cell, value) in at_cells.iter().zip(life.take("sur_value", count)) {
                surprise[*cell as usize] = value;
            }
        }
        let focus_sensing = if has(FOCUS) {
            Some(Focus {
                place: arr(life.take("focus_place", 2)),
                held: life.int("focus_held"),
                salience: life.one("focus_salience"),
            })
        } else {
            None
        };
        let gains = if has(GAINS) {
            let count = life.int("gains_n") as usize;
            Some(life.take("gains", count))
        } else {
            None
        };

        // -- what the reference mind made of the moment
        let read: Vec<Read> = (0..life.int("read_n"))
            .map(|_| {
                let (kind, seen, since) = (life.int("read_kind") as usize, life.flag("read_seen"), life.int("read_since"));
                let full = if has(ROWS) {
                    Some((life.one("read_bearing"), life.one("read_distance"), life.take("read_look", 8)))
                } else {
                    None
                };
                Read { kind, seen, since, full }
            })
            .collect();
        let read_sum = life.one("read_sum");
        let attended = life.int("attended");
        let attended = if attended < 0 { None } else { Some(attended as usize) };
        let focused = life.flag("focused");
        let (head_to, curiosity, total) = (life.one("head_to"), life.one("curiosity"), life.one("total"));
        let taught = life.one("taught");
        let asleep_for = life.int("asleep_for");
        let pointed = match life.int("pointed") {
            kind if kind < 0 => None,
            kind => Some((kind as usize, life.int("pointed_for"))),
        };
        let (mood, trust, since_fright) = (life.one("mood"), life.one("trust"), life.int("since_fright"));
        let hand_at: Option<[f64; 2]> = if has(HAND) { Some(arr(life.take("hand_at", 2))) } else { None };
        let sums: Vec<f64> = made.iter().map(|sense| life.one(&format!("sum_{sense}"))).collect();
        let on_ear = if has(EAR) {
            Some((life.int("ear_hearing") as usize, life.one("ear_left"), life.one("sum_ear")))
        } else {
            None
        };
        let voice = if has(VOICE) { Some(life.int("voice_said") as usize) } else { None };
        let lived = if has(LIVED) {
            let reward = life.one("reward");
            let rest = life.flag("rest_passed");
            let count = life.int("retune_n") as usize;
            let retunes = life.take("retune", count);
            let arousal = if has(AROUSAL) { Some(life.take("arousal", 2)) } else { None };
            Some((reward, rest, retunes, arousal))
        } else {
            None
        };
        let answers: Vec<i64> = life.take("answers", SLOTS).iter().map(|a| *a as i64).collect();
        let say = if has(SAY) {
            let sound = life.take("say_sound", ear_width);
            let source = match life.int("say_source") {
                0 => Some(Source::Said),
                1 => Some(Source::Heard),
                2 => Some(Source::Babble),
                _ => None,
            };
            Some((sound, source))
        } else {
            None
        };
        let own_draws = life.int("mind_draws_n") as usize;
        let own_draws = life.take("mind_draws", own_draws);
        let word_draws = life.int("word_draws_n") as usize;
        let word_draws = life.take("word_draws", word_draws);
        let said_as = life.int("said");
        let began = if has(BEGAN) { Some(life.one("said_sum")) } else { None };
        let (uttering, quiet, heard_age, hot) =
            (life.int("uttering"), life.int("quiet"), life.int("heard_age"), life.flag("hot"));
        let focus_after = if life.flag("view_focus") {
            Some(Focus {
                place: arr(life.take("view_place", 2)),
                held: life.int("view_held"),
                salience: life.one("view_salience"),
            })
        } else {
            None
        };

        // -- the first half of the moment
        let brain = &mut mind.brain;
        brain.begin();
        brain.things = things.clone();
        brain.surprise = surprise;
        brain.focus_sensing = focus_sensing;
        brain.focus_after = focus_after.clone();
        brain.gains = gains;
        brain.answers = answers.clone();
        brain.say = say.clone();
        if let Some((_, _, _, Some(arousal))) = &lived {
            brain.arousal = Some(arousal[0]);
        }
        mind.sense(&sensed).unwrap_or_else(|refusal| panic!("{at}: {refusal}"));

        let (reports, lit_given) = mind.brain.reports.as_ref().expect("the map was given its moment");
        assert_eq!(reports.len(), sensed.seen.len(), "{at}: one report a thing in view");
        for (report, thing) in reports.iter().zip(&sensed.seen) {
            assert_eq!((report.kind, report.place), (thing.kind, thing.place), "{at}: a report's kind and place");
        }
        let looks: Vec<f64> = reports.iter().flat_map(|r| r.look.iter().flatten().copied()).collect();
        worst.one("looks handed to the map (sum)", weighted(&looks), looks_sum);
        assert_eq!(lit_given, &sensed.lit, "{at}: the cells in view handed to the map");

        assert_eq!(mind.things.len(), read.len(), "{at}: things read from the map");
        let placed: Vec<&MapThing> = things.iter().filter(|t| t.place.is_some() && !t.cells.is_empty()).collect();
        let mut read_row = Vec::with_capacity(10 * read.len());
        for ((got, want), held) in mind.things.iter().zip(&read).zip(&placed) {
            assert_eq!((got.kind, got.seen, got.since), (want.kind, want.seen, want.since), "{at}: a thing read");
            assert_eq!((Some(got.place), &got.cells), (held.place, &held.cells), "{at}: a thing's place and cells");
            if let Some((bearing, distance, look)) = &want.full {
                worst.one("thing bearing", got.bearing, *bearing);
                worst.one("thing distance", got.distance, *distance);
                worst.all("thing look", &got.look, look);
            }
            read_row.extend([got.bearing, got.distance]);
            read_row.extend(got.look);
        }
        worst.one("things read (sum)", weighted(&read_row), read_sum);
        assert_eq!(mind.attended, (attended, focused), "{at}: the thing the eyes rest on");
        assert_eq!(mind.pointed, pointed, "{at}: the kind the hand last showed, and the moments since");
        if has(GAINS) {
            let asked = mind.brain.gains_asked.borrow();
            assert_eq!(asked.len(), 1, "{at}: the gains are asked once");
            assert_eq!(asked[0], mind.things.iter().map(|t| t.place).collect::<Vec<_>>(), "{at}: gains at the things");
        } else {
            assert!(mind.brain.gains_asked.borrow().is_empty(), "{at}: no gains asked");
        }

        let now = mind.now.clone().expect("sense made the moment");
        worst.one("head told", now.head_to, head_to);
        worst.one("curiosity pay", now.pay.curiosity, curiosity);
        worst.one("total pay", now.total, total);
        worst.one("taught pay", now.taught, taught);
        assert_eq!(mind.head_to(), now.head_to);
        assert_eq!(mind.curiosity_pay(), now.pay.curiosity);
        assert_eq!(
            vec![now.pay.meal, now.pay.treat, now.pay.stroke, now.pay.sleep, now.pay.hit],
            room_pay,
            "{at}: the room's pay"
        );
        assert_eq!(now.rest, has(REST), "{at}: whether the moment is a rest");
        assert_eq!(mind.asleep_for, asleep_for, "{at}: moments asleep");
        assert_eq!((now.thing, now.focused), (attended, focused));

        // the heart
        assert_eq!(now.pay.fright.is_some(), has(FRIGHT), "{at}: whether the moment held a fright");
        if let Some(paid) = now.pay.fright {
            assert_eq!(paid, s.fright.pay, "{at}: what a fright pays");
        }
        worst.one("mood", mind.mood, mood);
        worst.one("trust", mind.trust, trust);
        assert_eq!(mind.since_fright, since_fright, "{at}: moments since the last fright");
        assert_eq!(mind.hand_at, hand_at, "{at}: where the eyes saw the hand");
        assert_eq!(mind.reached, has(REACHED), "{at}: whether the wanted thing lies within reach");

        let mut senses: Vec<&str> = taken_senses.iter().map(|n| n.as_str()).collect();
        if voice.is_some() {
            senses.push("voice");
        }
        assert_eq!(now.observation.iter().map(|(n, _)| n).collect::<Vec<_>>(), senses, "{at}: the senses given");
        let rows: Option<Vec<Vec<f64>>> = if has(ROWS) {
            counted.full_rows += 1;
            Some(made.iter().map(|sense| life.take(&format!("row_{sense}"), table.width(sense).unwrap())).collect())
        } else {
            None
        };
        for (k, sense) in made.iter().enumerate() {
            let row = now.observation.get(sense).unwrap();
            worst.one(&format!("row {sense} (sum)"), weighted(row), sums[k]);
            if let Some(rows) = &rows {
                worst.all(&format!("row {sense}"), row, &rows[k]);
            }
        }
        assert_eq!(now.observation.get("touch").unwrap(), &sensed.touch[..], "{at}: touch is the room's");
        assert_eq!(now.observation.get("needs").unwrap(), &sensed.needs[..], "{at}: needs are the room's");
        assert_eq!(now.observation.get("since").unwrap(), &sensed.since[..], "{at}: since is the room's");
        let ear = now.observation.get("ear").unwrap();
        match on_ear {
            Some((hearing, left, sum)) => {
                // the last hearing's code as this mind took it, times the gain and what is left of it
                assert_eq!(hearing + 1, heard.len(), "{at}: the ear holds the last utterance heard");
                let gain = mind.gene.ear_gain;
                let want: Vec<f64> = heard[hearing].iter().map(|v| gain * v * left).collect();
                worst.all("row ear against the heard code", ear, &want);
                worst.one("row ear (sum)", weighted(ear), sum);
            }
            None => assert!(ear.iter().all(|v| *v == 0.0), "{at}: nothing on the ear"),
        }
        if let Some(utterance) = voice {
            assert_eq!(utterance + 1, said.len(), "{at}: the voice holds the last utterance begun");
            assert_eq!(now.observation.get("voice").unwrap(), &said[utterance][..], "{at}: the voice's row");
        }

        // -- the second half
        mind.chance.feed(&own_draws);
        mind.repertoire.chance.feed(&word_draws);
        let pending = mind.pending;
        let got = mind.decide().unwrap_or_else(|refusal| panic!("{at}: {refusal}"));
        assert_eq!(got, answers, "{at}: the answers for the body");
        assert_eq!(mind.own, answers);
        assert!(mind.chance.spent() && mind.repertoire.chance.spent(), "{at}: the mind drew as often as the reference");
        let (reward, rest, given) = mind.brain.lived.clone().expect("the brain lived the moment");
        assert_eq!(given, now.observation, "{at}: the brain lives the moment's observation");
        assert_eq!(rest, has(REST), "{at}: the rest given the brain");
        assert_eq!(reward.is_some(), pending, "{at}: an outcome is given where an act awaits one");
        if let Some(reward) = reward {
            worst.one("reward", reward, taught);
        }
        match &lived {
            Some((want_reward, want_rest, retunes, arousal)) => {
                assert_eq!(reward.is_some(), has(REWARD), "{at}: whether the brain was given an outcome");
                if let Some(reward) = reward {
                    worst.one("reward", reward, *want_reward);
                }
                assert_eq!(rest, *want_rest, "{at}: the rest the reference gave the brain");
                assert_eq!(mind.brain.retunes.len(), retunes.len(), "{at}: changes of the temperature");
                worst.all("temperature set", &mind.brain.retunes, retunes);
                if let Some(arousal) = arousal {
                    worst.one("arousal", mind.brain.arousal.unwrap(), arousal[1]);
                }
            }
            None => assert!(mind.brain.retunes.is_empty(), "{at}: the born heat changes no temperature"),
        }
        assert_eq!(mind.brain.say_asked, say.is_some() as usize, "{at}: the records are asked as the reference asked");

        let said_number = match mind.said {
            None => 0,
            Some(What::Paid) => 1,
            Some(What::Word) => 2,
            Some(What::Call) => 3,
            Some(What::Records(Source::Said)) => 4,
            Some(What::Records(Source::Heard)) => 5,
            Some(What::Records(Source::Babble)) => 6,
        };
        assert_eq!(said_number, said_as, "{at}: what the utterance is");
        match (began, &mind.saying) {
            (Some(sum), Some(saying)) => {
                assert_eq!(mind.uttering, mind.gene.voice_hold, "{at}: an utterance begins");
                worst.one("utterance (sum)", weighted(saying), sum);
                said.push(saying.clone());
                let what = mind.said.map_or("None", |what| what.name()).to_string();
                *counted.said.entry(what).or_insert(0) += 1;
            }
            (None, _) => assert!(mind.said.is_none(), "{at}: no utterance begins"),
            (Some(_), None) => panic!("{at}: the reference began an utterance"),
        }
        assert_eq!((mind.uttering, mind.quiet), (uttering, quiet), "{at}: the voice's hold and gap");
        assert_eq!(mind.heard.as_ref().map_or(-1, |(_, age)| *age), heard_age, "{at}: the age of the ear's utterance");
        assert_eq!(mind.hot, hot, "{at}: whether a word heats the choice");
        assert!(mind.pending, "{at}: an act awaits its outcome");

        assert_eq!(mind.view.focus, focus_after, "{at}: the focus of the view");
        assert_eq!(mind.view.resting, has(REST));
        assert_eq!(mind.view.answers, answers);
        assert_eq!(mind.view.attended, attended.map(|k| read[k].kind), "{at}: the kind the eyes rest on");
        assert_eq!(mind.view.said, mind.said);
        assert_eq!((mind.view.mood, mind.view.trust, mind.view.fright), (mind.mood, mind.trust, has(FRIGHT)), "{at}: the view's heart");
        assert_eq!(mind.view.recall, mind.recall.shown(), "{at}: the view's reading of the memory of words");
        assert!(mind.recall.event.is_none(), "{at}: what the memory did is told once");
        remembered(&mut life, &mind, mind.view.event, &at, &mut worst);
        match mind.view.event {
            Some(Did::Bound) => counted.bound += 1,
            Some(Did::Faded) => counted.faded += 1,
            Some(Did::Named) => counted.named += 1,
            None => {}
        }
        let view_shown = life.int("view_shown");
        assert_eq!(mind.view.shown.map_or(-1, |kind| kind as i64), view_shown, "{at}: the kind the hand shows in the view");
        counted.moments += 1;
        counted.rests += has(REST) as u64;
        counted.frights += has(FRIGHT) as u64;
        counted.pointed += pointed.is_some() as u64;
        assert_eq!(mind.moments, counted.moments);
    }
    assert!(life.unread().is_empty(), "{name}: numbers of the record no one read: {:?}", life.unread());
    (counted.mood, counted.trust) = (mind.mood, mind.trust);

    // the replay met what the recorder counted
    let tally = &about["tally"];
    let count = |what: &str| tally[what].as_u64().unwrap_or_else(|| panic!("the tally holds {what}"));
    assert_eq!(counted.moments, count("moments"));
    assert_eq!(counted.hearings, count("hearings"));
    assert_eq!(counted.taken, count("taken"));
    assert_eq!(counted.moves, count("moves"));
    assert_eq!(counted.rests, count("rests"));
    assert_eq!(counted.full_rows, count("full_rows"));
    assert_eq!(counted.frights, count("frights"));
    assert_eq!(counted.laid, count("laid"));
    assert_eq!((counted.bound, counted.faded, counted.named), (count("bound"), count("faded"), count("named")));
    assert_eq!(counted.pointed, count("pointed"));
    let said_tally: BTreeMap<String, u64> =
        tally["said"].as_object().unwrap().iter().map(|(what, n)| (what.clone(), n.as_u64().unwrap())).collect();
    assert_eq!(counted.said, said_tally, "{name}: the utterances by what they are");
    (worst, counted, about)
}

fn shown(name: &str, worst: &Worst, counted: &Counted) {
    println!(
        "{}",
        worst.table(&format!(
            "{name}: {} moments, {} hearings ({} taken up), {} words laid, {} rooms, {} rests, {} frights, \
             the memory bound {} faded {} named {}, {} moments with every row, said {:?}\n\
             the largest difference from the reference, by quantity",
            counted.moments,
            counted.hearings,
            counted.taken,
            counted.laid,
            counted.moves,
            counted.rests,
            counted.frights,
            counted.bound,
            counted.faded,
            counted.named,
            counted.full_rows,
            counted.said
        ))
    );
}

/// The pay, the mood and the trust are sums, products and comparisons of the same numbers in
/// the same order on both sides, and the sums are Python's: each is the reference's number to
/// the last digit.
const EXACT: [&str; 6] = ["curiosity pay", "total pay", "taught pay", "reward", "mood", "trust"];

/// The bounds of a replay: every compared quantity within 1e-9, and those of `EXACT` the same
/// number.
fn held(worst: &Worst) {
    worst.within(1e-9);
    worst.exact(&EXACT);
}

/// How many moments of a life met a case the recorder counted.
fn met(about: &Value, case: &str) -> u64 {
    about["tally"][case].as_u64().unwrap_or_else(|| panic!("the tally holds {case}"))
}

/// How many moments held an event of the room.
fn event(about: &Value, name: &str) -> u64 {
    about["tally"]["events"][name].as_u64().unwrap_or_else(|| panic!("the tally holds the event {name}"))
}

#[test]
fn the_led_life_in_the_flat_room() {
    let (worst, counted, about) = replay("led");
    shown("led", &worst, &counted);
    held(&worst);
    assert_eq!(about["coding"], "tuned");
    assert!(counted.moments >= 300, "300 moments");
    assert!(counted.moves >= 3, "two changes of room");
    assert!(counted.hearings >= 3, "several heard words");
    assert!(counted.said.values().sum::<u64>() >= 3, "several utterances");
    assert!(counted.rests >= 2, "rests of the sleep");
    assert!(counted.laid >= 5, "words a keeper laid");
    assert!(counted.frights >= 1 && event(&about, "hit") >= 1, "a fright and a hit");
    assert!(met(&about, "taught_apart") >= 10, "the brain learns from the whole pay where the player's parts are less");
    assert!(met(&about, "lift_calm") >= 1 && met(&about, "lift_fright") == 0, "lifted at a trust that takes no fright of it");
    assert!(event(&about, "stroke") >= 1 && event(&about, "slept") >= 1, "a stroke and a sleep");
    assert!(met(&about, "wanted_hand") >= 10 && met(&about, "reached") >= 1, "a word wants the hand and reaches it");
    assert!(met(&about, "shown") >= 10, "the sense shows a word's acts");
}

#[test]
fn the_life_alone_on_the_plain_coding() {
    let (worst, counted, about) = replay("alone");
    shown("alone", &worst, &counted);
    held(&worst);
    assert_eq!(about["coding"], "plain");
    assert!(counted.taken >= 1, "a sound taken up as a word");
    assert!(counted.said.contains_key("word") && counted.said.contains_key("paid") && counted.said.contains_key("call"));
    assert!(met(&about, "retunes") >= 2, "a word heats the choice and lets it cool");
    assert!(met(&about, "roused") >= 1, "a word rouses the brain");
    assert!(met(&about, "passed_over") >= 5, "moments after which the room ran more than one of its own");
    assert!(counted.bound >= 1, "a treat binds a trick to a word");
    assert!(counted.faded >= 1, "a tape followed and not paid loses of its hold");
    assert!(met(&about, "lift_tie") >= 1, "lifted at the trust the contract names: no fright");
    assert!(met(&about, "taught_apart") >= 10, "the brain learns from the whole pay where the player's parts are less");
}

#[test]
fn the_made_up_brain_on_the_tuned_coding() {
    // what a small brain's short life leaves unmet, met by a brain that answers by rule and a
    // hand that moves by rule
    let (worst, counted, about) = replay("made");
    shown("made", &worst, &counted);
    held(&worst);
    assert_eq!((&about["coding"], &about["brain"]), (&Value::from("tuned"), &Value::from("made")));
    assert_eq!(about["tally"]["hands"], serde_json::json!([-1.0, 1.0]), "a room of each hand");
    assert!(met(&about, "twins") >= 10, "two things of one kind at unlike distances");
    assert!(met(&about, "later_nearer") >= 5, "the later of two things of a kind is the nearer");
    assert!(met(&about, "at_body") >= 1, "a thing where the body stands");
    assert!(met(&about, "unplaced") >= 2, "entries of the map with no place or no cell");
    assert!(met(&about, "past_surprise") >= 5, "a surprise past the full one");
    assert!(met(&about, "above_rouse") >= 1, "an arousal above the rouse with a word on the ear");
    assert!(met(&about, "roused") >= 1, "an arousal lifted to the rouse");
    assert!(met(&about, "equal") >= 3, "the eyes on one of two things equally far");
    assert!(counted.rests >= 1, "a rest");
    for what in ["paid", "word", "call"] {
        assert!(counted.said.contains_key(what), "an utterance that is {what}");
    }
    // the heart: each side of each bound of a fright, of a calm hand and of a hit
    assert!(counted.frights >= 2, "frights");
    for (case, what) in [
        ("fright_early", "a hand fast at the body too soon after a fright"),
        ("fright_far", "a hand fast toward the body that stops out of range"),
        ("beside", "a fast hand that passes beside the body"),
        ("slowed", "a hand fast over one moment and not over those the room ran"),
        ("fright_tie", "a fright at the first moment one may come again"),
        ("company", "a calm hand near the body"),
        ("company_early", "a calm hand too soon after a fright"),
        ("company_far", "a calm hand out of range"),
        ("company_fast", "a hand near the body that is not calm"),
        ("company_tie", "a calm hand at the first moment it counts again"),
        ("hurt", "a hit with the hand close"),
        ("mood_end", "a mood at an end of its range"),
        ("passed_over", "a moment after which the room ran more than one of its own"),
        ("company_leaving", "a hand near the body that leaves fast"),
        ("hit_between", "a hit with the hand in view and not close"),
        ("lift_fright", "lifted by a hand it trusts little"),
        ("lift_early", "lifted sooner after a fright than a fast hand frightens"),
        ("taught_apart", "the player's parts of the pay are another number than the total"),
        ("taught_parts", "more than one of the player's parts paid"),
        ("taught_carried", "the player's parts summed as the reference sums, and not one after another"),
        ("total_carried", "the pay's parts summed as the reference sums, and not one after another"),
    ] {
        assert!(met(&about, case) >= 1, "{what}");
    }
    assert_eq!(about["genes"]["taught_by"], "player", "a brain taught by its player alone");
    assert!(event(&about, "treat") >= 1 && event(&about, "stroke") >= 1 && event(&about, "hopped") >= 1);
    // the memory of words
    assert!(counted.laid >= 5 && counted.bound >= 1 && counted.faded >= 1 && counted.named >= 3);
    assert!(met(&about, "gone") >= 1, "a trace goes for a new sound");
    assert!(met(&about, "wanted") >= 5 && met(&about, "wanted_hand") >= 5, "a word wants a thing, and one the hand");
    assert!(met(&about, "over_a_word") >= 1, "a word heard with another on the ear");
    // a word names what the hand showed: at once, a few moments after and at the last moment
    // the mind keeps it; a moment later and after a change of room it names nothing
    let of = |tally: &str, when: &str| about["tally"][tally][when].as_u64().unwrap_or(0);
    for when in ["once", "after", "last"] {
        assert!(of("named_of", when) >= 1, "a word said {when} names the thing shown");
    }
    for when in ["late", "moved"] {
        assert!(of("said_of", when) >= 1 && of("named_of", when) == 0, "a word said {when} names nothing");
    }
    // the eyes on the hand itself: the hand shows the thing nearest it
    for (case, what) in [
        ("hand_shows", "the hand the eyes rest on shows a thing"),
        ("hand_unseen", "the eyes on a hand held out of view"),
        ("hand_alone", "the eyes on a hand with no thing within range"),
        ("hand_choice", "more than one thing within range of the hand"),
        ("hand_tie", "two things of unlike kinds as near the hand as each other"),
    ] {
        assert!(met(&about, case) >= 1, "{what}");
    }
}

#[test]
fn the_made_up_brain_on_the_plain_coding() {
    let (worst, counted, about) = replay("made_plain");
    shown("made_plain", &worst, &counted);
    held(&worst);
    assert_eq!((&about["coding"], &about["brain"]), (&Value::from("plain"), &Value::from("made")));
    assert_eq!(about["pending"], true, "an act awaits its outcome at the start");
    assert_eq!((&about["arousal"], &about["surprise"]), (&Value::from(false), &Value::from(false)));
    assert_eq!(worst.of("curiosity pay"), 0.0);
    assert!(met(&about, "past_gain") >= 5, "a gain past the full one");
    assert!(met(&about, "lift_both") >= 1, "lifted at the moment of a fast hand's fright: one fright");
    assert!(met(&about, "twins") >= 5 && met(&about, "later_nearer") >= 3 && met(&about, "equal") >= 3);
    for what in ["said", "heard", "babble", "None"] {
        assert!(counted.said.contains_key(what), "an utterance of the records from the source {what}");
    }
    // a brain composed with no sense of the heart and none of the memory of words is given neither
    let senses: Vec<&str> = about["senses"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
    assert!(!senses.contains(&"heart") && !senses.contains(&"recall"));
    assert!(counted.frights >= 1, "the heart moves whatever the brain takes");
    // with the gene `repertoire` off no sound leaves a trace, and the memory of words keeps none
    assert!(counted.hearings >= 2 && counted.laid == 0 && counted.named == 0);
}

#[test]
fn the_bare_life_with_no_ring_no_heart_and_no_memory_of_words() {
    let (worst, counted, about) = replay("bare");
    shown("bare", &worst, &counted);
    held(&worst);
    assert_eq!(about["genes"], serde_json::json!({"ring": false, "heart": false, "recall": false}));
    assert_eq!(worst.of("row ring"), 0.0);
    // with the gene `heart` off the mood and the trust stay where a mind is born with them
    let s = spec();
    assert_eq!((counted.mood, counted.trust), (s.mood.start, s.trust.start));
    assert_eq!((worst.of("mood"), worst.of("trust")), (0.0, 0.0));
    assert!(counted.frights >= 1 && met(&about, "lift_fright") >= 1, "a fright is paid whatever the gene");
    assert!(counted.hearings >= 2, "words are heard, and with the gene off no window opens");
    assert!(met(&about, "hand_shows") >= 1, "the hand the eyes rest on shows a thing");
    assert!(counted.laid == 0 && counted.bound == 0 && counted.named == 0, "the memory of words is laid nothing and binds nothing");
    assert!(!counted.said.is_empty(), "utterances");
}
