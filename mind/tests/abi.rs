//! The module's interface from end to end, and what a saved mind keeps.
//!
//! The exported functions stand on `PlaceholderBrain`: it answers `stay` and holds an empty
//! map. These checks exercise every call the page makes on the module; they say nothing of a
//! pet, which needs a brain behind `BrainPort`.

mod support;

use mochi_mind::abi::{
    mind_answer, mind_buffer, mind_buffer_len, mind_drop, mind_hear, mind_load, mind_moment, mind_new, mind_release,
    mind_save, mind_view, Pet, ANSWER_FLOATS, USUAL,
};
use mochi_mind::chance::{Chance, Seeded, STREAM_CALL};
use mochi_mind::coding::{ear_code, made_up, made_up_draws};
use mochi_mind::mind::Mind;
use mochi_mind::room::{Buffers, EVENT_FLOATS, HANDED, SEEN_FLOATS};
use mochi_mind::spec::spec;
use mochi_mind::state::{is_save, Sections, MAGIC};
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
        assert_eq!(trust, s.trust.start, "a trust no hand moved");
        assert_eq!(view["fright"], false);
        assert_eq!(view["recall"]["event"], Value::Null);
        assert_eq!(view["recall"]["acts"], serde_json::json!({}));
        assert!(view["recall"]["word"].is_boolean() && view["shown"].is_null());
        let at = [view["at"][0].as_f64().unwrap(), view["at"][1].as_f64().unwrap()];
        assert!((at[0] - 1.5).abs() < 1e-3 && (at[1] - 1.2).abs() < 1e-3, "the body's place on the room's floor: {at:?}");
        assert!((view["heading"].as_f64().unwrap() - 0.6).abs() < 1e-3, "the room's heading");

        // a save, and the mind it gives back
        let saved = taken(mind_save(m));
        assert!(is_save(&saved) && saved.starts_with(MAGIC));
        let sections = Sections::from_bytes(&saved).expect("a save is sections");
        assert_eq!(sections.names(), ["seed", "call", "chance", "repertoire", "keys", "heart", "recall", "brain"]);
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
        assert_eq!(mind_answer(again, answer.as_mut_ptr(), ANSWER_FLOATS), 0, "a loaded mind begins before its first moment");
        moment(again, &t);
        assert_eq!(mind_answer(again, answer.as_mut_ptr(), ANSWER_FLOATS), ANSWER_FLOATS);
        mind_drop(again);

        // the bytes of a brain alone: a newborn the page ships beside the module
        let newborn = mind_load(b"placeholder".as_ptr(), 11);
        assert!(!newborn.is_null());
        assert_eq!((*newborn).mind.seed, 0, "the bytes of a brain carry no seed");
        mind_drop(newborn);

        // bytes that are neither are refused
        assert!(mind_load(b"no brain".as_ptr(), 8).is_null());
        assert!(mind_load(saved.as_ptr(), saved.len() - 3).is_null(), "a save cut short");
        assert!(mind_load(core::ptr::null(), 0).is_null());

        // a call with no mind does nothing
        let none: *mut Pet<PlaceholderBrain> = core::ptr::null_mut();
        mind_hear(none, code.as_ptr(), code.len());
        moment(none, &t);
        assert_eq!(mind_answer(none, answer.as_mut_ptr(), ANSWER_FLOATS), 0);
        assert_eq!(mind_answer(m, core::ptr::null_mut(), ANSWER_FLOATS), 0);
        assert!(mind_view(none).is_null() && mind_save(none).is_null());
        mind_drop(none);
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
    assert_eq!((&again.recall.tape, &again.recall.hold, &again.recall.paid), (&mind.recall.tape, &mind.recall.hold, &mind.recall.paid));
    assert_eq!(again.recall.name, mind.recall.name);
    assert_eq!((again.recall.tape[1].clone(), again.recall.hold[1], again.recall.paid[1]), (tape, 0.75, 4));
    assert!(again.recall.bound(1) && again.recall.named(2) == Some(spec().kind("ball")) && again.recall.named(1).is_none());
    // what lasts a few moments is no part of a save: the ear, a word's window, the fright's wait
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

    // a heart out of its range, and a memory of another count of traces, are no save
    for (name, bytes) in [("heart", [2.0f64.to_le_bytes(), 0.5f64.to_le_bytes()].concat()), ("heart", vec![0; 15]), ("recall", vec![0; 16])] {
        let mut wrong = sections.clone();
        wrong.put(name, bytes);
        assert!(Mind::<PlaceholderBrain, Seeded>::load(&wrong.to_bytes(), HANDED).is_none(), "a section {name} that cannot be read");
    }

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
