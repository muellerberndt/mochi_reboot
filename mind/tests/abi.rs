//! The module's interface from end to end, and what a saved mind keeps.
//!
//! The exported functions stand on `PlaceholderBrain`: it answers `stay` and holds an empty
//! map. These checks exercise every call the page makes on the module; they say nothing of a
//! pet, which needs a brain behind `BrainPort`.

mod support;

use mochi_mind::abi::{
    mind_answer, mind_born, mind_buffer, mind_buffer_len, mind_drop, mind_genes, mind_hear, mind_knock, mind_load, mind_moment,
    mind_move, mind_new, mind_release, mind_save, mind_scold, mind_view, Pet, ANSWER_FLOATS, BORN_EVERY, USUAL,
};
use mochi_mind::chance::{Chance, Seeded, STREAM_CALL};
use mochi_mind::coding::{ear_code, made_up, made_up_draws};
use mochi_mind::mind::{Mind, TaughtBy, LONG_SINCE};
use mochi_mind::num::round_half_even;
use mochi_mind::room::{
    sensed, to_mind, Buffers, AT_BODY, AT_PLACE, EVENT_FLOATS, EVENT_NAMES, HANDED, SEEN_FLOATS, SEEN_KIND, SEEN_X, SEEN_Z,
};
use mochi_mind::spec::spec;
use mochi_mind::state::{is_save, Sections, EARLIEST, MAGIC, VERSION};
use mochi_mind::traits::Traits;
use mochi_mind::PlaceholderBrain;
use serde_json::Value;
use support::{EchoBrain, Lab, Taken};

/// A made-up utterance as the ear codes it.
fn utterance(seed: u64) -> Vec<f64> {
    let mut chance = Seeded::new(seed, STREAM_CALL);
    let normals: Vec<f64> = (0..made_up_draws()).map(|_| chance.normal()).collect();
    ear_code(&made_up(&normals))
}

/// The bytes of a buffer of the module, which is released.
fn taken(ptr: *mut u8) -> Vec<u8> {
    assert!(!ptr.is_null(), "the module gave a buffer");
    // SAFETY: the buffer is the module's own and is released once.
    unsafe {
        let bytes = std::slice::from_raw_parts(ptr, mind_buffer_len(ptr)).to_vec();
        mind_release(ptr);
        bytes
    }
}

/// One moment of the module on the room's buffers.
fn moment(m: *mut Pet<PlaceholderBrain>, t: &Taken) {
    // SAFETY: each pointer points at as many values as its count says.
    unsafe {
        mind_moment(
            m,
            t.senses.as_ptr(),
            t.senses.len(),
            t.seen.as_ptr(),
            t.seen.len() / SEEN_FLOATS,
            t.lit.as_ptr(),
            t.lit.len(),
            t.events.as_ptr(),
            t.events.len() / EVENT_FLOATS,
        )
    }
}

/// One moment of the room and of the module on it, as the page runs them: the six answers,
/// which the room is told, and the view.
///
/// # Safety
/// `m` is a handle of the module that has not been dropped.
unsafe fn lived(m: *mut Pet<PlaceholderBrain>, lab: &Lab) -> (Vec<i64>, Value) {
    let t = lab.moment();
    moment(m, &t);
    let mut answer = [f32::NAN; ANSWER_FLOATS];
    assert_eq!(mind_answer(m, answer.as_mut_ptr(), ANSWER_FLOATS), ANSWER_FLOATS);
    let slots: Vec<i64> = answer[..6].iter().map(|a| *a as i64).collect();
    lab.act(&slots, answer[6] as f64, answer[7] as f64);
    let view = serde_json::from_slice(&taken(mind_view(m))).expect("the view is JSON");
    (slots, view)
}

#[test]
fn the_module_lives_moments_on_the_room_from_end_to_end() {
    let at_rest = PlaceholderBrain::at_rest();
    assert_eq!(at_rest, [1, 1, 0, 1, 0, 0], "stay, no turn, no hop, hold, quiet, up");
    let m = mind_new(7);
    assert!(!m.is_null());
    let mut answer = [f32::NAN; ANSWER_FLOATS];
    // SAFETY: `m` is a handle of the module, and each buffer holds what its count says.
    unsafe {
        assert_eq!(mind_answer(m, answer.as_mut_ptr(), ANSWER_FLOATS), 0, "no answer before the first moment");

        let lab = Lab::new(3);
        lab.place(1.5, 1.2, 0.6);
        lab.add("ball", 1.5 + 0.8 * 0.6f64.sin(), 1.2 + 0.8 * 0.6f64.cos());
        let first = lab.moment();
        assert_eq!(first.things(), 1);

        // an utterance reaches the ear; one of another length is passed over
        let code: Vec<f32> = utterance(21).iter().map(|v| *v as f32).collect();
        mind_hear(m, code.as_ptr(), code.len() - 1);
        assert!((*m).mind.heard.is_none());
        mind_hear(m, code.as_ptr(), code.len());
        assert_eq!((*m).mind.heard.as_ref().map(|(_, age)| *age), Some(0));
        assert_eq!((*m).mind.repertoire.heard, 1);

        let (mut place, mut t) = ([first.senses[mochi_mind::room::AT_PLACE], first.senses[mochi_mind::room::AT_PLACE + 2]], first);
        for n in 0..5 {
            moment(m, &t);
            assert_eq!(mind_answer(m, answer.as_mut_ptr(), ANSWER_FLOATS), ANSWER_FLOATS);
            assert_eq!(answer[..6], [1.0, 1.0, 0.0, 1.0, 0.0, 0.0], "the placeholder leaves the body at rest");
            assert_eq!((answer[6], answer[7]), (0.0, 0.0), "no focus turns the head, and an empty map pays no curiosity");
            assert_eq!((*m).mind.moments, n + 1);
            // the page tells its room what the mind answered
            let slots: Vec<i64> = answer[..6].iter().map(|a| *a as i64).collect();
            lab.act(&slots, answer[6] as f64, answer[7] as f64);
            t = lab.moment();
            let at = [t.senses[mochi_mind::room::AT_PLACE], t.senses[mochi_mind::room::AT_PLACE + 2]];
            assert!((at[0] - place[0]).abs() < 1e-3 && (at[1] - place[1]).abs() < 1e-3, "the body stays where it is");
            place = at;
        }
        assert_eq!(mind_answer(m, answer.as_mut_ptr(), 3), 3, "an answer cut to the room the caller gives");

        // the page's view of the last moment
        let view: Value = serde_json::from_slice(&taken(mind_view(m))).expect("the view is JSON");
        assert!(view["focus"].is_null(), "the placeholder has no focus");
        assert_eq!(view["believed"], serde_json::json!([]), "its map holds nothing");
        assert_eq!(view["surprise"], serde_json::json!([0.0, 0.0]));
        let mut parts: Vec<&str> = view["pay"].as_object().unwrap().keys().map(|k| k.as_str()).collect();
        parts.sort();
        assert_eq!(parts, ["curiosity", "hit", "meal", "sleep", "stroke", "total", "treat"]);
        assert_eq!(view["answers"], serde_json::json!(at_rest));
        assert_eq!(view["resting"], false);
        assert!(view["attended"].is_null());
        assert_eq!(view["mode"], "alone");
        assert!(view.get("said").is_none(), "a quiet voice says nothing");
        // the heart and the memory of words: born values, moved by five quiet moments
        let s = spec();
        let (mood, trust) = (view["mood"].as_f64().unwrap(), view["trust"].as_f64().unwrap());
        assert!((mood - (*m).mind.mood).abs() < 5.1e-6 && (trust - (*m).mind.trust).abs() < 5.1e-6);
        assert!(mood > 0.0 && mood < 1.0 && mood != s.mood.start, "a mood that follows the needs");
        // a newborn of the module has the traits of its seed, and its trust begins at the
        // contract's times its `bold`
        assert_eq!((*m).mind.traits, Traits::born(7), "the traits of the seed");
        let began = (s.trust.start * (*m).mind.traits.bold).min(1.0);
        assert!((*m).mind.trust == began && (trust - began).abs() < 5.1e-6 && began != s.trust.start, "a trust no hand moved");
        assert!(view.get("born").is_none(), "the traits are told at the first moment and every {BORN_EVERY}th");
        assert_eq!(view["fright"], false);
        assert_eq!(view["recall"]["event"], Value::Null);
        assert_eq!(view["recall"]["acts"], serde_json::json!({}));
        assert!(view["recall"]["word"].is_boolean() && view["shown"].is_null());
        // the memory of quirks: no quirk shows, and it did nothing at this moment
        assert_eq!(view["quirk"], serde_json::json!({"kind": null, "event": null, "at": null}));
        assert!(view.get("fancied").is_some_and(|kind| kind.is_null() || kind.is_u64()), "the kind fancied, or none");
        assert!(view.get("likes").is_none(), "the likes are told with the traits");
        assert!(view.get("orient").is_some_and(|why| why.is_null() || why.is_string()), "what took the head, or nothing");
        let at = [view["at"][0].as_f64().unwrap(), view["at"][1].as_f64().unwrap()];
        assert!((at[0] - 1.5).abs() < 1e-3 && (at[1] - 1.2).abs() < 1e-3, "the body's place on the room's floor: {at:?}");
        assert!((view["heading"].as_f64().unwrap() - 0.6).abs() < 1e-3, "the room's heading");

        // a save, and the mind it gives back
        let saved = taken(mind_save(m));
        assert!(is_save(&saved) && saved.starts_with(MAGIC));
        let sections = Sections::from_bytes(&saved).expect("a save is sections");
        assert_eq!(saved[MAGIC.len()], VERSION, "the head ends with the save's version");
        assert_eq!(
            sections.names(),
            ["seed", "traits", "call", "chance", "repertoire", "keys", "takes", "heart", "fright", "recall", "quirks", "likes", "fancy", "brain"]
        );
        assert_eq!(sections.get("seed"), Some(&7u64.to_le_bytes()[..]));
        assert_eq!(sections.get("brain"), Some(&b"placeholder"[..]));
        let again = mind_load(saved.as_ptr(), saved.len());
        assert!(!again.is_null());
        assert_eq!((*again).mind.seed, 7);
        assert_eq!((*again).mind.call, (*m).mind.call);
        assert_eq!((*again).mind.chance, (*m).mind.chance);
        assert_eq!((*again).mind.repertoire.chance, (*m).mind.repertoire.chance);
        assert_eq!((*again).mind.repertoire.codes, (*m).mind.repertoire.codes);
        assert_eq!((*again).mind.repertoire.depth, (*m).mind.repertoire.depth);
        assert_eq!((*again).mind.repertoire.word, (*m).mind.repertoire.word);
        assert_eq!((*again).mind.repertoire.heard, 1);
        assert_eq!(((*again).mind.mood, (*again).mind.trust), ((*m).mind.mood, (*m).mind.trust), "the heart is kept");
        assert_eq!((*again).mind.traits, (*m).mind.traits, "the traits are kept");
        assert_eq!(mind_answer(again, answer.as_mut_ptr(), ANSWER_FLOATS), 0, "a loaded mind begins before its first moment");
        moment(again, &t);
        assert_eq!(mind_answer(again, answer.as_mut_ptr(), ANSWER_FLOATS), ANSWER_FLOATS);
        mind_drop(again);

        // the bytes of a brain alone: a newborn the page ships beside the module, born from
        // the seed the caller gives
        let newborn = mind_born(b"placeholder".as_ptr(), 11, 21);
        assert!(!newborn.is_null());
        assert_eq!(((*newborn).mind.seed, &(*newborn).mind.traits), (21, &Traits::born(21)), "a newborn of the seed 21");
        assert_eq!((*newborn).mind.call, Mind::new(PlaceholderBrain, HANDED, 21).unwrap().call, "the call of the seed");
        assert_eq!(mind_answer(newborn, answer.as_mut_ptr(), ANSWER_FLOATS), 0, "a newborn begins before its first moment");
        mind_drop(newborn);
        assert!(mind_born(saved.as_ptr(), saved.len(), 21).is_null(), "a save is no newborn: it has its own seed and traits");
        assert!(mind_born(b"no brain".as_ptr(), 8, 21).is_null());
        assert!(mind_born(core::ptr::null(), 0, 21).is_null());
        // loaded with no seed they are born from the seed 0
        let newborn = mind_load(b"placeholder".as_ptr(), 11);
        assert!(!newborn.is_null());
        assert_eq!(((*newborn).mind.seed, &(*newborn).mind.traits), (0, &Traits::born(0)), "the bytes of a brain carry no seed");
        mind_drop(newborn);

        // bytes that are neither are refused
        assert!(mind_load(b"no brain".as_ptr(), 8).is_null());
        assert!(mind_load(saved.as_ptr(), saved.len() - 3).is_null(), "a save cut short");
        assert!(mind_load(core::ptr::null(), 0).is_null());

        // a call with no mind does nothing
        let none: *mut Pet<PlaceholderBrain> = core::ptr::null_mut();
        mind_hear(none, code.as_ptr(), code.len());
        mind_scold(none);
        mind_move(none);
        assert_eq!(mind_genes(none, b"{}".as_ptr(), 2), 0);
        moment(none, &t);
        assert_eq!(mind_answer(none, answer.as_mut_ptr(), ANSWER_FLOATS), 0);
        assert_eq!(mind_answer(m, core::ptr::null_mut(), ANSWER_FLOATS), 0);
        assert!(mind_view(none).is_null() && mind_save(none).is_null());
        mind_drop(none);
        mind_drop(m);
    }
}

#[test]
fn a_sharp_sound_frightens_at_the_next_moment_and_stops_the_body() {
    let s = spec();
    // the placeholder holds; a stopped body stays, does not hop and lets go
    let (rest, stop) = (vec![1i64, 1, 0, 1, 0, 0], vec![1i64, 1, 0, 0, 0, 0]);
    assert_eq!((s.stay, s.let_go, s.fright.startle, s.fright.every), (1, 0, 6, 10), "the contract's start");
    let m = mind_new(9);
    let lab = Lab::new(2);
    lab.place(1.5, 1.2, 0.0);
    // SAFETY: `m` is a handle of the module, and each buffer holds what its count says.
    unsafe {
        // the start of this Mochi lasts the contract's moments times its `jumpy`, and a fright
        // takes the contract's share of its trust times its `touchy`
        let traits = (*m).mind.traits.clone();
        let start = round_half_even(s.fright.startle as f64 * traits.jumpy) as i64;
        assert!(start == 8 && traits.jumpy > 1.0, "the Mochi of the seed 9 is stopped for eight moments");
        let (answers, view) = lived(m, &lab);
        assert_eq!((answers, &view["fright"]), (rest.clone(), &Value::from(false)), "a quiet moment");

        // a sharp sound waits for the next moment and frightens there, with no hand in the room
        mind_scold(m);
        assert!((*m).mind.scolded && (*m).mind.startled == 0);
        let trust = (*m).mind.trust;
        let (answers, view) = lived(m, &lab);
        assert_eq!(view["fright"], true);
        assert_eq!(answers, stop, "the fright's own moment is the first the body is stopped for");
        assert_eq!(view["answers"], serde_json::json!(stop), "the view tells what the body was given");
        assert_eq!((*m).mind.own, rest, "the brain's own answers stay its own");
        assert!(!(*m).mind.scolded && (*m).mind.since_fright == 0 && (*m).mind.startled == start - 1);
        assert_eq!((*m).mind.trust, trust - (s.trust.fright * traits.touchy).min(1.0) * trust, "a fright lowers the trust");
        assert!(traits.touchy > 1.0 && (*m).mind.trust < trust - s.trust.fright * trust, "more than it lowers the standard Mochi's");
        assert!((view["pay"]["total"].as_f64().unwrap() - s.fright.pay).abs() < 1e-4, "the fright's pay is in the total");

        // a second sharp sound, sooner after it than a fright may come again, frightens no one
        mind_scold(m);
        for n in 1..start {
            let (answers, view) = lived(m, &lab);
            assert_eq!((answers, &view["fright"]), (stop.clone(), &Value::from(false)), "stopped, moment {n} after the fright");
            assert!(!(*m).mind.scolded, "a sharp sound is let go at the next moment whether it frightens or not");
        }
        let (answers, _) = lived(m, &lab);
        assert_eq!((answers, (*m).mind.startled), (rest.clone(), 0), "the stop is over after the moments of its start");

        // an utterance that is a sharp sound is heard and then told as one: at the first moment
        // a fright may come again it frightens, a moment sooner it does not
        let code: Vec<f32> = utterance(21).iter().map(|v| *v as f32).collect();
        while (*m).mind.since_fright < s.fright.every - 2 {
            lived(m, &lab);
        }
        mind_hear(m, code.as_ptr(), code.len());
        mind_scold(m);
        assert!((*m).mind.heard.is_some() && (*m).mind.scolded);
        let (answers, view) = lived(m, &lab);
        assert_eq!((answers, &view["fright"], (*m).mind.since_fright), (rest.clone(), &Value::from(false), s.fright.every - 1));
        mind_hear(m, code.as_ptr(), code.len());
        mind_scold(m);
        let (answers, view) = lived(m, &lab);
        assert_eq!((answers, &view["fright"], (*m).mind.since_fright), (stop.clone(), &Value::from(true), 0));

        // a save keeps the fright: the moments since it, the moments left of the stop and a
        // sharp sound that waits
        lived(m, &lab);
        mind_scold(m);
        let saved = taken(mind_save(m));
        let sections = Sections::from_bytes(&saved).expect("a save is sections");
        assert_eq!(sections.get("fright").map(|bytes| bytes.len()), Some(17));
        let again = mind_load(saved.as_ptr(), saved.len());
        assert!(!again.is_null());
        assert_eq!(
            ((*again).mind.since_fright, (*again).mind.startled, (*again).mind.scolded),
            (1, start - 2, true),
            "the fright as it was saved"
        );
        assert_eq!(((*m).mind.since_fright, (*m).mind.startled, (*m).mind.scolded), (1, start - 2, true));
        // the loaded mind goes on as the saved one does: stopped for as long, and no fright of
        // the sharp sound that waited
        let other = Lab::new(2);
        other.place(1.5, 1.2, 0.0);
        for n in 2..start + 2 {
            let ((answers, view), (answers_again, view_again)) = (lived(m, &lab), lived(again, &other));
            let want = if n < start { &stop } else { &rest };
            assert_eq!((&answers, &answers_again), (want, want), "moment {n} after the fright");
            assert_eq!((&view["fright"], &view_again["fright"]), (&Value::from(false), &Value::from(false)));
            assert_eq!((*again).mind.since_fright, (*m).mind.since_fright);
        }
        mind_drop(again);
        mind_drop(m);
    }
}

#[test]
fn genes_are_set_by_name_through_the_module() {
    let m = mind_new(4);
    let none: *mut Pet<PlaceholderBrain> = core::ptr::null_mut();
    // SAFETY: `m` is a handle of the module, and each text is as long as its length says.
    unsafe {
        let born = (*m).mind.gene.clone();
        let set = |text: &str| mind_genes(m, text.as_ptr(), text.len());
        let given = r#"{"startle": 0, "rest_every": 3, "taught_by": "player", "heart": false, "near": 0.4, "ear_gain": 1}"#;
        assert_eq!(set(given), 1);
        let gene = (*m).mind.gene.clone();
        assert_eq!(
            (gene.startle, gene.rest_every, gene.taught_by, gene.heart, gene.near, gene.ear_gain),
            (0, 3, TaughtBy::Player, false, 0.4, 1.0)
        );
        let mut others = gene.clone();
        (others.startle, others.rest_every, others.taught_by) = (born.startle, born.rest_every, born.taught_by);
        (others.heart, others.near, others.ear_gain) = (born.heart, born.near, born.ear_gain);
        assert_eq!(others, born, "a gene the text does not name stays as it was");

        // a text that cannot be read, a name that is no gene and a value of another kind change
        // no gene, also where the text names a gene before them
        for text in [
            r#"{"startle": 0.5}"#,
            r#"{"startle": 2, "tail": 1}"#,
            r#"{"taught_by": "keeper"}"#,
            r#"{"taught_by": 1}"#,
            r#"{"heart": 1}"#,
            r#"{"near": "far"}"#,
            r#"{"near": null}"#,
            r#"{"consolidation": "much"}"#,
            r#"{"consolidation": true}"#,
            r#"{"startle": 2"#,
            "[1]",
            "startle",
            "",
        ] {
            assert_eq!(set(text), 0, "{text}");
            assert_eq!((*m).mind.gene, gene, "{text} changes no gene");
        }
        // the genes of quirks, liking, the fancy, the search of the eyes and the orienting reflex
        // are switches
        for name in ["quirks", "liking", "fancy", "search", "orient"] {
            assert_eq!(set(&format!(r#"{{"{name}": 1}}"#)), 0, "{name} takes true or false");
            assert_eq!(set(&format!(r#"{{"{name}": false}}"#)), 1, "{name}");
            let off = (*m).mind.gene.clone();
            assert!(!match name {
                "quirks" => off.quirks,
                "liking" => off.liking,
                "fancy" => off.fancy,
                "search" => off.search,
                _ => off.orient,
            });
            assert_eq!(set(&format!(r#"{{"{name}": true}}"#)), 1);
            assert_eq!((*m).mind.gene, gene, "{name} back on");
        }
        assert_eq!(set("{}"), 1, "a text that names no gene changes none");
        assert_eq!((*m).mind.gene, gene);
        // the gene `consolidation` takes a number, or null to leave the brain's own
        assert_eq!(born.consolidation, Some(spec().consolidation), "the consolidation a mind is born with is the contract's");
        assert_eq!(set(r#"{"consolidation": null}"#), 1);
        assert_eq!((*m).mind.gene.consolidation, None);
        assert_eq!(set(r#"{"consolidation": 1.5}"#), 1);
        assert_eq!((*m).mind.gene.consolidation, Some(1.5));
        assert_eq!(set(r#"{"consolidation": 0}"#), 1);
        assert_eq!((*m).mind.gene, gene, "the genes as they were");
        assert_eq!(mind_genes(m, [0xffu8, 0xfe].as_ptr(), 2), 0, "bytes that are no text");
        assert_eq!(mind_genes(none, given.as_ptr(), given.len()), 0, "no mind, no genes");

        // with the gene `startle` at 0 a fright stops no body, and with `heart` off it moves no trust
        let lab = Lab::new(6);
        lab.place(1.5, 1.2, 0.0);
        lived(m, &lab);
        mind_scold(m);
        let trust = (*m).mind.trust;
        let (answers, view) = lived(m, &lab);
        assert_eq!(view["fright"], true);
        assert_eq!((answers, (*m).mind.startled), (vec![1, 1, 0, 1, 0, 0], 0), "a fright that stops no body");
        assert_eq!((*m).mind.trust, trust);

        // genes are no part of a save: a loaded mind has those it is born with
        let saved = taken(mind_save(m));
        let again = mind_load(saved.as_ptr(), saved.len());
        assert_eq!((*again).mind.gene, born);
        mind_drop(again);
        mind_drop(m);
    }
}

#[test]
fn another_room_empties_the_map_and_begins_its_clock() {
    let mut pet = Pet::born(EchoBrain::new(true), 5).unwrap();
    let lab = Lab::new(1);
    lab.place(1.5, 1.2, 0.6);
    lab.add("ball", 1.5 + 0.8 * 0.6f64.sin(), 1.2 + 0.8 * 0.6f64.cos());
    assert!(pet.clock().is_none(), "no clock before the first moment");
    for _ in 0..3 {
        let t = lab.moment();
        pet.moment(&t.buffers()).unwrap();
    }
    let code: Vec<f32> = utterance(21).iter().map(|v| *v as f32).collect();
    pet.hear(&code).unwrap();
    pet.scold();
    let clock = pet.clock().expect("the room's clock at the last moment");
    assert!(clock > 0.0 && !pet.mind.things.is_empty() && !pet.mind.brain.held.is_empty() && pet.mind.heard.is_some());

    pet.moved().unwrap();
    assert!(pet.clock().is_none(), "the other room's clock begins with its first moment");
    assert!(pet.mind.brain.held.is_empty() && pet.mind.things.is_empty(), "the map is emptied");
    assert!(pet.mind.heard.is_none() && pet.mind.hand_at.is_none() && pet.mind.pointed.is_none());
    assert!(pet.mind.scolded, "a sharp sound told ahead of the move waits for the first moment of the other room");
    assert_eq!(pet.mind.repertoire.heard, 1, "what it heard stays in its repertoire");

    // a moment of a room whose clock stands elsewhere is one moment after a move, and many
    // moments of the room where the mind was told of no move
    let other = Lab::new(2);
    other.place(1.0, 1.0, 0.0);
    for _ in 0..40 {
        other.moment();
    }
    let t = other.moment();
    assert_eq!(sensed(&t.buffers(), pet.clock()).unwrap().passed, 1);
    assert!(sensed(&t.buffers(), Some(clock)).unwrap().passed > 30);
    pet.moment(&t.buffers()).unwrap();
    assert!(pet.mind.now.as_ref().unwrap().pay.fright.is_some(), "the sharp sound frightens in the other room");
    assert!(pet.clock().unwrap() > clock);

    // through the module
    let m = mind_new(1);
    // SAFETY: `m` is a handle of the module, and each buffer holds what its count says.
    unsafe {
        let t = lab.moment();
        moment(m, &t);
        mind_hear(m, code.as_ptr(), code.len());
        assert!((*m).mind.heard.is_some() && (*m).clock().is_some());
        mind_move(m);
        assert!((*m).mind.heard.is_none() && (*m).clock().is_none());
        moment(m, &t);
        assert_eq!((*m).mind.moments, 2, "it lives on in the other room");
        mind_drop(m);
    }
}

#[test]
fn the_buffers_of_the_module() {
    // SAFETY: each buffer is the module's own, written within its length and released once.
    unsafe {
        let buffer = mind_buffer(100);
        assert!(!buffer.is_null() && buffer as usize % 8 == 0, "a buffer is aligned to 8");
        assert_eq!(mind_buffer_len(buffer), 100);
        for k in 0..100 {
            buffer.add(k).write(k as u8);
        }
        assert_eq!(*buffer.add(99), 99);
        mind_release(buffer);
        let empty = mind_buffer(0);
        assert!(!empty.is_null());
        assert_eq!(mind_buffer_len(empty), 0);
        mind_release(empty);
        assert_eq!(mind_buffer_len(core::ptr::null()), 0);
        mind_release(core::ptr::null_mut());
        assert!(mind_buffer(usize::MAX).is_null(), "a length no buffer can have");
    }
}

#[test]
fn a_moment_the_adapter_cannot_read_is_refused() {
    let mut pet = Pet::born(PlaceholderBrain, 1).unwrap();
    let lab = Lab::new(1);
    let t = lab.moment();
    assert!(pet.moment(&t.buffers()).is_ok());
    assert!(pet.answer.is_some());
    let short = Buffers { senses: &t.senses[..40], seen: &[], lit: &t.lit, events: &[] };
    let refusal = pet.moment(&short).unwrap_err();
    assert!(refusal.contains("floats"), "the refusal names what is missing: {refusal}");
    assert!(pet.hear(&[0.0; 5]).is_err(), "a code of another length");
    let mut code = vec![0.1f32; spec().ear_width()];
    code[3] = f32::INFINITY;
    assert!(pet.hear(&code).is_err(), "a code that holds no number");
}

#[test]
fn the_usual_surprise_follows_the_brains_own() {
    // the view's `surprise` is the brain's own surprise at the moment and its running mean
    let mut brain = EchoBrain::new(true);
    brain.surprise = Some(2.0);
    let mut pet = Pet::born(brain, 5).unwrap();
    let lab = Lab::new(1);
    let t = lab.moment();
    let mut usual = 0.0;
    for told in [2.0, 2.0, 0.5] {
        pet.mind.brain.surprise = Some(told);
        pet.moment(&t.buffers()).unwrap();
        usual += USUAL * (told - usual);
        let view: Value = serde_json::from_str(&pet.view()).unwrap();
        let round = |v: f64| (v * 1e4).round() / 1e4;
        assert_eq!(view["surprise"], serde_json::json!([round(told), round(usual)]));
    }
}

#[test]
fn a_save_keeps_the_mind_and_its_draws() {
    let mut mind = Mind::new(PlaceholderBrain, HANDED, 11).unwrap();
    mind.repertoire.take = 0.5; // a sound heard twice is a word at once
    let sounds: Vec<Vec<f64>> = (0..4).map(|k| utterance(100 + k)).collect();
    for k in [0, 1, 0, 2, 1, 0, 3, 3] {
        mind.hear(&sounds[k]);
    }
    assert!(!mind.repertoire.words().is_empty(), "a sound was taken up as a word");
    // a heart that moved, and a memory of words that holds a tape and a name
    (mind.mood, mind.trust) = (0.4375, 0.8125);
    let traces = mind.repertoire.codes.len();
    assert!(traces >= 3 && mind.recall.hold.len() == traces, "the memory keeps a row for each trace");
    let tape: Vec<f64> = (0..mind.recall.tape[0].len()).map(|k| if k % 7 == 0 { 1.0 } else { 0.0 }).collect();
    mind.recall.teach(1, &tape, 0.75, 4);
    mind.recall.call(2, spec().kind("ball"), 0.625);
    // a fright four moments ago that stops the body for two more, and a sharp sound that waits
    (mind.since_fright, mind.startled, mind.scolded) = (4, 2, true);
    let saved = mind.save().unwrap();
    let mut again = Mind::<PlaceholderBrain, Seeded>::load(&saved, HANDED).expect("the save loads");
    assert_eq!(again.seed, 11);
    assert_eq!(again.call, mind.call);
    assert_eq!((again.chance.clone(), again.repertoire.chance.clone()), (mind.chance.clone(), mind.repertoire.chance.clone()));
    assert_eq!(again.repertoire.codes, mind.repertoire.codes);
    assert_eq!(again.repertoire.keys, mind.repertoire.keys);
    assert_eq!(again.repertoire.depth, mind.repertoire.depth);
    assert_eq!(again.repertoire.word, mind.repertoire.word);
    assert_eq!(again.repertoire.heard, mind.repertoire.heard);
    assert_eq!((again.mood, again.trust), (0.4375, 0.8125));
    assert_eq!((again.since_fright, again.startled, again.scolded), (4, 2, true), "the fright is kept");
    assert_eq!((&again.recall.tape, &again.recall.hold, &again.recall.paid), (&mind.recall.tape, &mind.recall.hold, &mind.recall.paid));
    assert_eq!(again.recall.name, mind.recall.name);
    assert_eq!((again.recall.tape[1].clone(), again.recall.hold[1], again.recall.paid[1]), (tape, 0.75, 4));
    assert!(again.recall.bound(1) && again.recall.named(2) == Some(spec().kind("ball")) && again.recall.named(1).is_none());
    // what lasts a few moments apart from a fright is no part of a save: the ear, a word's
    // window, what the hand showed
    assert!(mind.heard.is_some() && again.heard.is_none());
    assert!(mind.recall.window.is_some() && again.recall.window.is_none() && again.recall.wanted.is_none());
    assert!(again.pointed.is_none() && again.hand_at.is_none());
    // the two draw on as one: the same hearings are taken up alike
    again.repertoire.take = 0.5;
    for k in [2, 2, 1, 3, 0, 2] {
        assert_eq!(mind.hear(&sounds[k]), again.hear(&sounds[k]));
        assert_eq!(mind.chance.uniform(), again.chance.uniform());
    }
    assert_eq!(again.repertoire.word, mind.repertoire.word);
    assert_eq!(again.repertoire.chance, mind.repertoire.chance);

    // a mind born from the same seed has the same call, another seed another call
    let twin = Mind::new(PlaceholderBrain, HANDED, 11).unwrap();
    let other = Mind::new(PlaceholderBrain, HANDED, 12).unwrap();
    assert_eq!(twin.call, again.call);
    assert_ne!(other.call, again.call);
    let length: f64 = twin.call.iter().map(|v| v * v).sum::<f64>().sqrt();
    assert!((length - 1.0).abs() < 1e-12, "the call has unit length");
}

#[test]
fn a_save_is_named_sections_a_later_mind_can_add_to() {
    let mut mind = Mind::new(PlaceholderBrain, HANDED, 3).unwrap();
    mind.hear(&utterance(1));
    let saved = mind.save().unwrap();
    let sections = Sections::from_bytes(&saved).unwrap();
    assert_eq!(Sections::from_bytes(&sections.to_bytes()), Some(sections.clone()));

    // a section this mind does not know is passed over
    let mut later = sections.clone();
    later.put("dreams", vec![1, 2, 3]);
    let loaded = Mind::<PlaceholderBrain, Seeded>::load(&later.to_bytes(), HANDED).expect("a save with one more section loads");
    assert_eq!(loaded.repertoire.codes, mind.repertoire.codes);

    // a section the save lacks is made as for a mind born from the save's seed
    let mut fewer = Sections::new();
    for name in ["seed", "brain"] {
        fewer.put(name, sections.get(name).unwrap().to_vec());
    }
    let loaded = Mind::<PlaceholderBrain, Seeded>::load(&fewer.to_bytes(), HANDED).expect("a save of seed and brain loads");
    assert_eq!(loaded.call, mind.call);
    assert!(loaded.repertoire.codes.is_empty());
    assert_eq!((loaded.mood, loaded.trust), (spec().mood.start, spec().trust.start), "the heart a mind is born with");

    // a save of the repertoire alone, as a mind with no heart and no memory of words wrote it:
    // the keys are made from the codes, the heart is the born one, the memory holds no word
    let mut older = Sections::new();
    for name in ["seed", "call", "chance", "repertoire", "brain"] {
        older.put(name, sections.get(name).unwrap().to_vec());
    }
    let loaded = Mind::<PlaceholderBrain, Seeded>::load(&older.to_bytes(), HANDED).expect("a save with no heart loads");
    assert_eq!(loaded.repertoire.codes, mind.repertoire.codes);
    assert_eq!(loaded.repertoire.keys, mind.repertoire.keys);
    assert_eq!(loaded.recall.hold, vec![0.0; mind.repertoire.codes.len()]);

    assert_eq!((loaded.since_fright, loaded.startled, loaded.scolded), (LONG_SINCE, 0, false), "no fright behind it");

    // a save of the earlier version, which holds no section of the fright, is read; a save of
    // a version this mind does not know is none
    assert_eq!((EARLIEST, VERSION), (1, 3));
    let mut early = older.to_bytes();
    assert_eq!(early[MAGIC.len()], VERSION);
    early[MAGIC.len()] = EARLIEST;
    let loaded = Mind::<PlaceholderBrain, Seeded>::load(&early, HANDED).expect("a save of the earlier version loads");
    assert_eq!(loaded.repertoire.codes, mind.repertoire.codes);
    assert_eq!((loaded.since_fright, loaded.startled, loaded.scolded), (LONG_SINCE, 0, false));
    for version in [0, VERSION + 1] {
        let mut other = saved.clone();
        other[MAGIC.len()] = version;
        assert!(Sections::from_bytes(&other).is_none(), "a save of the version {version}");
    }

    // a heart out of its range, a memory of another count of traces and a fright that cannot
    // be one are no save
    let fright = |since: i64, startled: i64, scolded: u8| [&since.to_le_bytes()[..], &startled.to_le_bytes()[..], &[scolded]].concat();
    for (name, bytes) in [
        ("heart", [2.0f64.to_le_bytes(), 0.5f64.to_le_bytes()].concat()),
        ("heart", vec![0; 15]),
        ("recall", vec![0; 16]),
        ("fright", vec![0; 16]),
        ("fright", vec![0; 18]),
        ("fright", fright(-1, 0, 0)),
        ("fright", fright(3, -1, 0)),
        ("fright", fright(3, 2, 2)),
    ] {
        let mut wrong = sections.clone();
        wrong.put(name, bytes);
        assert!(Mind::<PlaceholderBrain, Seeded>::load(&wrong.to_bytes(), HANDED).is_none(), "a section {name} that cannot be read");
    }
    let mut right = sections.clone();
    right.put("fright", fright(3, 2, 1));
    let loaded = Mind::<PlaceholderBrain, Seeded>::load(&right.to_bytes(), HANDED).expect("a fright that can be one");
    assert_eq!((loaded.since_fright, loaded.startled, loaded.scolded), (3, 2, true));

    // no brain, no mind; and a section cut short is no section
    let mut none = Sections::new();
    none.put("seed", sections.get("seed").unwrap().to_vec());
    assert!(Mind::<PlaceholderBrain, Seeded>::load(&none.to_bytes(), HANDED).is_none());
    let mut torn = sections.clone();
    torn.put("repertoire", sections.get("repertoire").unwrap()[..20].to_vec());
    assert!(Mind::<PlaceholderBrain, Seeded>::load(&torn.to_bytes(), HANDED).is_none());
    assert!(Sections::from_bytes(&saved[..saved.len() - 1]).is_none());
    assert!(Sections::from_bytes(b"MOCHI-MIND\x09").is_none(), "another layout of the head");
}

#[test]
fn a_knock_on_the_floor_turns_the_head_to_it() {
    let s = spec();
    let m = mind_new(5);
    let lab = Lab::new(5);
    lab.place(1.5, 1.2, 0.0);
    // SAFETY: `m` is a handle of the module.
    unsafe {
        assert!((*m).mind.gene.orient, "a Mochi is born with the orienting reflex");
        let (_, view) = lived(m, &lab);
        assert!(view["orient"].is_null(), "nothing sudden");
        // a knock 0.8 m along the room's x from the body: the next moment turns the head to it
        mind_knock(m, 2.3, 1.2);
        let (_, view) = lived(m, &lab);
        assert_eq!(view["orient"], "knock");
        // the module takes the place as f32
        let held = (*m).mind.orient.clone().expect("the knock holds the head");
        assert_eq!((held.place, held.left, held.why.as_str()), (to_mind([2.3f32 as f64, 1.2f32 as f64]), s.orient.hold, "knock"));
        let head = (*m).mind.head_to();
        assert!(head.is_finite() && head.abs() > 0.1, "the head turns to the knock: {head}");
        // it holds the head for `hold` moments, the first among them
        for _ in 1..s.orient.hold {
            let (_, view) = lived(m, &lab);
            assert!(view["orient"].is_null() && (*m).mind.orient.is_some());
        }
        lived(m, &lab);
        assert!((*m).mind.orient.is_none() && (*m).mind.head_to() == 0.0, "and lets it go");
        // a place that is no number is passed over, and a call with no mind does nothing
        mind_knock(m, f32::NAN, 1.0);
        mind_knock(core::ptr::null_mut(), 2.3, 1.2);
        let (_, view) = lived(m, &lab);
        assert!(view["orient"].is_null());
        // with the gene off a knock turns nothing
        let off = r#"{"orient": false}"#;
        assert_eq!(mind_genes(m, off.as_ptr(), off.len()), 1);
        mind_knock(m, 2.3, 1.2);
        let (_, view) = lived(m, &lab);
        assert!(view["orient"].is_null() && (*m).mind.orient.is_none());
        mind_drop(m);
    }
}

#[test]
fn a_save_keeps_the_quirks_the_likes_and_the_fancy() {
    let s = spec();
    let mut mind = Mind::new(PlaceholderBrain, HANDED, 3).unwrap();
    assert!(mind.recall.quirk_on, "a mind with the genes `quirks` and `recall` keeps a memory of quirks");
    assert_eq!(mind.since_fancy, s.fancy.every, "a newborn's fancy is due");
    let born = mind.taste.clone();
    // a memory of quirks with something in it, tastes moved, a fancy some moments ago
    let ball = s.kind("ball");
    let (bins, width) = (s.recall.bins, s.answers_width());
    let kinds = mind.recall.quirk.hold.len();
    let mut tape = vec![vec![0.0; bins * width]; kinds];
    tape[ball][3] = 0.75;
    tape[ball][width + 1] = 0.5;
    let mut hold = vec![0.0; kinds];
    hold[ball] = 0.6;
    let mut paid = vec![0; kinds];
    paid[ball] = 2;
    mind.recall.quirk.restore(tape.clone(), hold.clone(), paid.clone(), 7, 40);
    for kind in &s.traits.tasted {
        mind.taste[*kind] += 0.125 * (*kind as f64);
    }
    mind.since_fancy = 12;
    mind.fancied = Some(ball);
    mind.toy = Some((ball, 0.5, 2));
    mind.sought = true;
    let saved = mind.save().unwrap();
    let sections = Sections::from_bytes(&saved).unwrap();
    let loaded = Mind::<PlaceholderBrain, Seeded>::load(&saved, HANDED).expect("a save loads");
    let q = &loaded.recall.quirk;
    assert_eq!((&q.tape, &q.hold, &q.paid), (&tape, &hold, &paid), "the quirks are kept");
    assert_eq!((q.since, q.delighted), (7, 40), "the counts of moments are kept");
    assert!(q.window.is_none() && q.event.is_none(), "no quirk shows in a loaded mind");
    assert!(loaded.recall.quirk_on);
    assert_eq!(loaded.taste, mind.taste, "the tastes as they stand");
    assert_ne!(loaded.taste, born);
    assert_eq!(loaded.since_fancy, 12);
    assert_eq!((loaded.fancied, loaded.toy, loaded.sought), (None, None, false), "what belongs to the moment is not kept");

    // a save with none of the three, as a mind of version 1 or 2 wrote it: no quirks, the born
    // tastes, a fancy that is due
    let mut older = Sections::new();
    for name in sections.names() {
        if !["quirks", "likes", "fancy"].contains(&name) {
            older.put(name, sections.get(name).unwrap().to_vec());
        }
    }
    for version in [EARLIEST, 2, VERSION] {
        let mut bytes = older.to_bytes();
        bytes[MAGIC.len()] = version;
        let loaded = Mind::<PlaceholderBrain, Seeded>::load(&bytes, HANDED).expect("a save with no quirks loads");
        let q = &loaded.recall.quirk;
        assert!(q.hold.iter().all(|h| *h == 0.0) && q.paid.iter().all(|p| *p == 0), "no quirk, version {version}");
        assert!(q.tape.iter().flatten().all(|v| *v == 0.0));
        assert_eq!(loaded.taste, born, "the tastes it was born with, version {version}");
        assert_eq!(loaded.since_fancy, s.fancy.every, "a fancy that is due, version {version}");
    }

    // sections that cannot be read are no save
    let int = |v: i64| v.to_le_bytes().to_vec();
    let quirks = sections.get("quirks").unwrap().to_vec();
    let likes = sections.get("likes").unwrap().to_vec();
    let mut other_kinds = quirks.clone();
    other_kinds[0] += 1;
    let mut nan_hold = quirks.clone();
    nan_hold[12..20].copy_from_slice(&f64::NAN.to_le_bytes());
    let mut nan_like = likes.clone();
    nan_like[..8].copy_from_slice(&f64::INFINITY.to_le_bytes());
    let mut minus_since = quirks.clone();
    let end = minus_since.len();
    minus_since[end - 16..end - 8].copy_from_slice(&(-1i64).to_le_bytes());
    for (name, bytes, what) in [
        ("quirks", quirks[..quirks.len() - 1].to_vec(), "cut short"),
        ("quirks", [quirks.clone(), vec![0]].concat(), "one byte too many"),
        ("quirks", other_kinds, "another count of kinds"),
        ("quirks", nan_hold, "a hold that is no number"),
        ("quirks", minus_since, "moments since below 0"),
        ("likes", likes[..likes.len() - 8].to_vec(), "one taste too few"),
        ("likes", [likes.clone(), int(0)].concat(), "one taste too many"),
        ("likes", nan_like, "a taste that is no number"),
        ("fancy", int(-1), "moments since below 0"),
        ("fancy", vec![0; 7], "no whole number"),
    ] {
        let mut wrong = sections.clone();
        wrong.put(name, bytes);
        assert!(Mind::<PlaceholderBrain, Seeded>::load(&wrong.to_bytes(), HANDED).is_none(), "{name}: {what}");
    }
}

#[test]
fn what_a_mochi_is_born_with_is_told_and_kept() {
    let s = spec();
    let m = mind_new(4);
    let lab = Lab::new(4);
    lab.place(1.5, 1.2, 0.0);
    // SAFETY: `m` and `again` are handles of the module, and each buffer holds what its count says.
    unsafe {
        let born = Traits::born(4);
        assert_eq!((*m).mind.traits, born, "a newborn has the traits of its seed");
        assert_eq!((*m).mind.taste, born.by_kind());
        assert_eq!((*m).mind.repertoire.take, s.repertoire.take * born.keen, "the chance of a word, times `keen`");

        // the view tells the traits at the first moment and at every fiftieth after it
        for n in 0..2 * BORN_EVERY + 1 {
            let (_, view) = lived(m, &lab);
            match view.get("born") {
                Some(told) => {
                    assert_eq!(n % BORN_EVERY, 0, "the traits are told at moment {n}");
                    assert_eq!(told, &born.told(), "the traits as the view tells them");
                    assert_eq!(told["jumpy"].as_f64(), Some(born.jumpy));
                    assert_eq!(told["taste"]["ball"].as_f64(), Some(born.taste[0]));
                    assert_eq!(told["taste"].as_object().map(|taste| taste.len()), Some(born.taste.len()));
                    // the likes as they stand, beside the tastes it was born with, at 4 decimals
                    let likes = view["likes"].as_object().expect("the likes are told with the traits");
                    assert_eq!(likes.len(), born.taste.len());
                    let taste = &(*m).mind.taste;
                    for (name, kind) in s.traits.tasted_names.iter().zip(&s.traits.tasted) {
                        let held = taste[*kind];
                        assert_eq!(likes[name].as_f64(), Some(round_half_even(held * 1e4) / 1e4), "the like for {name}");
                    }
                }
                None => {
                    assert_ne!(n % BORN_EVERY, 0, "no traits told at moment {n}");
                    assert!(view.get("likes").is_none(), "no likes told at moment {n}");
                }
            }
        }

        // a save keeps the traits, and the loaded mind has the stored ones: no draw is made
        // from its seed
        let other = Traits::born(99);
        assert_ne!(other, born);
        (*m).mind.traits = other.clone();
        let saved = taken(mind_save(m));
        let sections = Sections::from_bytes(&saved).expect("a save is sections");
        let kept: Vec<f64> =
            sections.get("traits").expect("the traits of a save").chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap())).collect();
        assert_eq!(kept, other.numbers(), "six traits in the order of the table, then the taste");
        let again = mind_load(saved.as_ptr(), saved.len());
        assert!(!again.is_null());
        assert_eq!(((*again).mind.seed, &(*again).mind.traits), (4, &other), "the traits of the save, not those of the seed");
        assert_eq!((*again).mind.taste, (*m).mind.taste, "the tastes as the save holds them");
        assert_eq!((*again).mind.repertoire.take, s.repertoire.take * other.keen);
        assert_eq!((*again).mind.trust, (*m).mind.trust, "the trust of the save, not the one a life begins at");
        // a loaded mind tells its traits at its first moment
        let (_, view) = lived(again, &lab);
        assert_eq!(view.get("born"), Some(&other.told()));
        let (_, view) = lived(again, &lab);
        assert!(view.get("born").is_none());
        mind_drop(again);

        // a save with no traits, as a mind wrote it that knew of none: the standard Mochi
        let mut plain = Sections::new();
        for name in sections.names() {
            if name != "traits" {
                plain.put(name, sections.get(name).unwrap().to_vec());
            }
        }
        for version in [EARLIEST, VERSION] {
            let mut bytes = plain.to_bytes();
            bytes[MAGIC.len()] = version;
            let again = mind_load(bytes.as_ptr(), bytes.len());
            assert!(!again.is_null(), "a save of the version {version} with no traits loads");
            assert_eq!(((*again).mind.seed, &(*again).mind.traits), (4, &Traits::standard()), "no traits are drawn for it");
            assert_eq!((*again).mind.repertoire.take, s.repertoire.take);
            mind_drop(again);
        }

        // traits that cannot be read are no save
        let numbers = |values: &[f64]| -> Vec<u8> { values.iter().flat_map(|v| v.to_le_bytes()).collect() };
        let mut not_a_number = other.numbers();
        not_a_number[3] = f64::NAN;
        for (bytes, what) in [
            (numbers(&other.numbers()[1..]), "one number too few"),
            (numbers(&[other.numbers(), vec![1.0]].concat()), "one number too many"),
            (numbers(&other.numbers())[..5].to_vec(), "no whole numbers"),
            (numbers(&not_a_number), "a trait that is no number"),
            (Vec::new(), "no numbers"),
        ] {
            let mut wrong = sections.clone();
            wrong.put("traits", bytes);
            let bytes = wrong.to_bytes();
            assert!(mind_load(bytes.as_ptr(), bytes.len()).is_null(), "traits of {what}");
        }
        mind_drop(m);
    }
}

#[test]
fn a_rest_teaches_through_the_consolidation() {
    // a mind sets the recall consolidation of the brain it takes to its gene, which is the
    // contract's 0 at birth
    let mut brain = EchoBrain::new(true);
    brain.consolidation = Some(2.0);
    let mut pet = Pet::born(brain, 5).unwrap();
    assert_eq!((spec().consolidation, spec().rest_every), (0.0, 0), "the contract's sleep");
    assert_eq!(pet.mind.brain.consolidation, Some(0.0), "the brain's own consolidation, set to the gene");
    // a brain with no recall memory is set nothing
    assert_eq!(Pet::born(EchoBrain::new(true), 5).unwrap().mind.brain.consolidation, None);

    // a body asleep: the room tells that it fell asleep, then its body row tells that it sleeps
    let lab = Lab::new(1);
    let awake = lab.moment();
    let slept = EVENT_NAMES.iter().position(|name| *name == "slept").expect("the room tells of a sleep") as f32;
    let mut falling = Taken { senses: awake.senses.clone(), seen: Vec::new(), lit: awake.lit.clone(), events: vec![slept, 0.0, 0.0] };
    falling.senses[AT_BODY + 5] = 1.0;
    let asleep = Taken { senses: falling.senses.clone(), seen: Vec::new(), lit: awake.lit.clone(), events: Vec::new() };
    // the moments of a sleep of `moments` moments that are rests
    let rests = |pet: &mut Pet<EchoBrain>, moments: i64| -> Vec<i64> {
        pet.moment(&awake.buffers()).unwrap();
        assert_eq!(pet.mind.asleep_for, 0, "awake");
        let mut out = Vec::new();
        for n in 1..=moments {
            pet.moment(&if n == 1 { falling.buffers() } else { asleep.buffers() }).unwrap();
            assert_eq!(pet.mind.asleep_for, n, "moments asleep");
            let rest = pet.mind.now.as_ref().expect("the moment").rest;
            assert_eq!(pet.mind.view.resting, rest);
            if rest {
                out.push(n);
            }
        }
        out
    };

    // at a consolidation of 0 a sleep holds no rest, whatever `rest_every` says
    pet.genes(r#"{"rest_every": 3}"#).unwrap();
    assert_eq!((pet.mind.gene.consolidation, pet.mind.brain.consolidation), (Some(0.0), Some(0.0)));
    assert_eq!(rests(&mut pet, 8), Vec::<i64>::new());
    // at a positive one the brain is set to it, and one moment in `rest_every` is a rest
    pet.genes(r#"{"consolidation": 1.5}"#).unwrap();
    assert_eq!(pet.mind.brain.consolidation, Some(1.5), "genes set through the module set the brain as a mind made with them does");
    assert_eq!(rests(&mut pet, 8), [1, 4, 7]);
    // with the gene at none the brain's own stays, and a sleep rests as `rest_every` says
    pet.genes(r#"{"consolidation": null}"#).unwrap();
    assert_eq!((pet.mind.gene.consolidation, pet.mind.brain.consolidation), (None, Some(1.5)));
    assert_eq!(rests(&mut pet, 5), [1, 4]);
    // with `rest_every` at 0 no moment is a rest, and at 1 none is either: the reference
    // counts the moments asleep from 1 and takes the first of every `rest_every`
    pet.genes(r#"{"rest_every": 0}"#).unwrap();
    assert_eq!(rests(&mut pet, 5), Vec::<i64>::new());
    pet.genes(r#"{"rest_every": 1}"#).unwrap();
    assert_eq!(rests(&mut pet, 5), Vec::<i64>::new());
    pet.genes(r#"{"rest_every": 2}"#).unwrap();
    assert_eq!(rests(&mut pet, 5), [1, 3, 5]);
    // a brain with no recall memory rests where the gene is positive or none
    let mut bare = Pet::born(EchoBrain::new(true), 5).unwrap();
    bare.genes(r#"{"rest_every": 2}"#).unwrap();
    assert_eq!(rests(&mut bare, 4), Vec::<i64>::new());
    bare.genes(r#"{"consolidation": 0.5}"#).unwrap();
    assert_eq!((bare.mind.brain.consolidation, rests(&mut bare, 4)), (None, vec![1, 3]));
}

#[test]
fn a_trait_moves_the_trust_by_the_whole_gap_at_most() {
    // What a stroke, a treat and a calm hand add to the trust is the contract's share of the gap
    // to 1 times `warm`, and what a fright and a hit take is the contract's share of the trust
    // times `touchy`: a whole share at most, however large the trait.
    let s = spec();
    let lab = Lab::new(1);
    let quiet = lab.moment();
    let hand = s.kind("hand");
    let event = |name: &str| EVENT_NAMES.iter().position(|n| *n == name).expect("an event of the room") as f32;
    // a moment with the hand a hand's breadth from the body and the events named
    let moment = |events: &[&str]| -> Taken {
        let mut seen = vec![0.0f32; SEEN_FLOATS];
        seen[SEEN_KIND] = hand as f32;
        seen[SEEN_X] = quiet.senses[AT_PLACE] + 0.1;
        seen[SEEN_Z] = quiet.senses[AT_PLACE + 2];
        Taken {
            senses: quiet.senses.clone(),
            seen,
            lit: quiet.lit.clone(),
            events: events.iter().flat_map(|name| [event(name), 0.0, 0.0]).collect(),
        }
    };
    let pet = |warm: f64, touchy: f64| -> Pet<EchoBrain> {
        let mut pet = Pet::born(EchoBrain::new(true), 5).unwrap();
        pet.mind.traits = Traits::standard();
        (pet.mind.traits.warm, pet.mind.traits.touchy) = (warm, touchy);
        pet.mind.trust = 0.25;
        pet
    };
    for (warm, touchy) in [(1.0, 1.0), (1.5, 0.75), (0.5, 1.25), (1e6, 1e6)] {
        let whole = warm > 1e3;
        let gain = |share: f64, trust: f64| trust + (share * warm).min(1.0) * (1.0 - trust);
        let loss = |share: f64, trust: f64| trust - (share * touchy).min(1.0) * trust;

        let mut stroked = pet(warm, touchy);
        stroked.moment(&moment(&["stroke"]).buffers()).unwrap();
        assert_eq!(stroked.mind.trust, gain(s.trust.stroke, 0.25), "a stroke at a `warm` of {warm}");
        assert_eq!(stroked.mind.trust == 1.0, whole);

        let mut treated = pet(warm, touchy);
        treated.moment(&moment(&["treat"]).buffers()).unwrap();
        assert_eq!(treated.mind.trust, gain(s.trust.treat, 0.25), "a treat at a `warm` of {warm}");
        assert_eq!(treated.mind.trust == 1.0, whole);

        // a hand that stays where it was a moment ago is calm company
        let mut kept = pet(warm, touchy);
        kept.moment(&moment(&[]).buffers()).unwrap();
        assert_eq!(kept.mind.trust, 0.25, "a hand seen for the first time moves no trust");
        kept.moment(&moment(&[]).buffers()).unwrap();
        assert_eq!(kept.mind.trust, gain(s.trust.company, 0.25), "a calm hand at a `warm` of {warm}");
        assert_eq!(kept.mind.trust == 1.0, whole);

        let mut hit = pet(warm, touchy);
        hit.moment(&moment(&["hit"]).buffers()).unwrap();
        assert_eq!(hit.mind.trust, loss(s.trust.hurt, 0.25), "a hit with the hand close at a `touchy` of {touchy}");
        assert_eq!(hit.mind.trust == 0.0, whole);

        let mut frightened = pet(warm, touchy);
        frightened.scold();
        frightened.moment(&moment(&[]).buffers()).unwrap();
        assert!(frightened.mind.now.as_ref().unwrap().pay.fright.is_some());
        assert_eq!(frightened.mind.trust, loss(s.trust.fright, 0.25), "a fright at a `touchy` of {touchy}");
        assert_eq!(frightened.mind.trust == 0.0, whole);
    }
}

/// A spoken take made by a formula (the reference holds the same takes,
/// `nursery/repertoire.py` with `spoken.WIDTH`): `word` gives the frames' shape, `take` a small
/// change of its own; each frame at unit length, as the ear's frames are near.
fn spoken_take(word: usize, take: usize) -> Vec<f32> {
    let width = mochi_voice_width();
    let n = 12 + word * 3 + take % 3;
    let mut out = Vec::with_capacity(n * width);
    for t in 0..n {
        let frame: Vec<f64> = (0..width)
            .map(|c| {
                ((0.37 * (word + 1) as f64 * (t + 1) as f64 * (c + 1) as f64 / 7.0) + word as f64).sin()
                    + 0.3 * (1.3 * (take + 1) as f64 * (t + 2) as f64 + c as f64).sin()
            })
            .collect();
        let size = frame.iter().map(|v| v * v).sum::<f64>().sqrt();
        out.extend(frame.iter().map(|v| (v / size) as f32));
    }
    out
}

fn mochi_voice_width() -> usize {
    26 // `voice/KEYS.md`: 13 terms and their differences a frame
}

/// The code of the `i`-th take: every take its own, so that codes alone join no two of them.
fn own_code(i: usize) -> Vec<f64> {
    (0..spec().ear_width()).map(|c| (0.91 * (i + 3) as f64 * (c + 1) as f64 + i as f64 * 1.7).sin()).collect()
}

#[test]
fn spoken_takes_join_their_word_by_the_key_and_a_save_keeps_them() {
    let mut mind = Mind::new(PlaceholderBrain, HANDED, 5).unwrap();
    mind.repertoire.take = 0.0;
    let heard = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2), (2, 1), (1, 2), (3, 0), (0, 3), (2, 2), (3, 1), (0, 4), (1, 3), (0, 5)];
    let mut traces = Vec::new();
    for (i, (word, take)) in heard.iter().enumerate() {
        // the adapter's form of the code is the reference's code of the same take
        // the recall follows the traces, as a heard word gives it them
        mind.repertoire.hear_take(&own_code(i), Some(&spoken_take(*word, *take)), &mut mind.recall);
        traces.push(mind.repertoire.last.unwrap());
    }
    // as the reference gives them: each take in the trace of its word
    assert_eq!(traces, vec![0, 1, 0, 2, 1, 0, 2, 1, 3, 0, 2, 3, 0, 1, 0]);
    let kept: Vec<usize> = mind.repertoire.takes.iter().map(|t| t.len()).collect();
    assert_eq!(kept, vec![4, 4, 3, 2], "a trace keeps its last `kept` takes");
    // the same codes heard with no key join nothing
    let mut plain = Mind::new(PlaceholderBrain, HANDED, 5).unwrap();
    for i in 0..heard.len() {
        plain.repertoire.hear(&own_code(i), &mut ());
    }
    assert_eq!(plain.repertoire.codes.len(), heard.len());
    // a key of no whole number of frames is heard as no key
    let mut cut = spoken_take(0, 0);
    cut.pop();
    assert!(mochi_mind::repertoire::spoken(Some(&cut)).is_none());
    // a save keeps the takes, and the loaded mind compares by them as the saved one does
    let saved = mind.save().unwrap();
    let again = Mind::<PlaceholderBrain, Seeded>::load(&saved, HANDED).expect("the save loads");
    assert_eq!(again.repertoire.takes, mind.repertoire.takes);
    let next = spoken_take(2, 3);
    assert_eq!(again.repertoire.like_take(&own_code(99), Some(&next)), Some(2));
    assert_eq!(mind.repertoire.like_take(&own_code(99), Some(&next)), Some(2));
    // a save without the section (a Mochi saved before takes were kept) loads with none
    let sections = Sections::from_bytes(&saved).unwrap();
    let mut before = Sections::new();
    for name in sections.names().into_iter().filter(|n| *n != "takes") {
        before.put(name, sections.get(name).unwrap().to_vec());
    }
    let older = Mind::<PlaceholderBrain, Seeded>::load(&before.to_bytes(), HANDED).expect("an older save loads");
    assert!(older.repertoire.takes.iter().all(|t| t.is_empty()) && older.repertoire.takes.len() == mind.repertoire.codes.len());
}
