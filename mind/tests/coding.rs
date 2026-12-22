//! The coding functions and the repertoire against the values the reference gave.
//!
//! `check/record.py` wrote `coding.json.z`: for each function of `nursery/contract.py` the mind
//! uses, for the two codes of the library the contract builds on and for the sum Python makes
//! of a moment's pay, a list of arguments with the reference's answer; and for the repertoire
//! three scripts of hearings, questions and draws with the numbers its chance drew and what it
//! told a memory that follows it.
//!
//!     cargo test --test coding -- --nocapture     # prints the largest differences

mod support;

use mochi_mind::coding::{
    adapted, along, around, bells, body_tuned, ear_code, keyed, look_preferred, look_read, look_rows, made_up, near,
    rays_tuned, sounded, wrap, UNIT_CENTRES, UNIT_WIDTH,
};
use mochi_mind::num::{py_sum, round_half_even};
use mochi_mind::repertoire::{Follow, Repertoire};
use mochi_mind::spec::{spec, RepertoireRules, SPEC_JSON};
use serde_json::Value;
use support::{json_record, numbers, of_this_contract, weighted, Fed, Worst};

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("a number, not {v}"))
}

fn whole(v: &Value) -> usize {
    v.as_u64().unwrap_or_else(|| panic!("a whole number, not {v}")) as usize
}

/// A memory that writes down what a repertoire tells it: -1 for a new trace, else the trace
/// that went.
#[derive(Default)]
struct Told(Vec<i64>);

impl Follow for Told {
    fn new_trace(&mut self) {
        self.0.push(-1);
    }

    fn gone(&mut self, k: usize) {
        self.0.push(k as i64);
    }
}

fn fixed<const N: usize>(v: &Value) -> [f64; N] {
    numbers(v).try_into().expect("as many numbers as the function takes")
}

fn cases<'a>(record: &'a Value, name: &str) -> &'a Vec<Value> {
    record[name].as_array().unwrap_or_else(|| panic!("the record holds no cases of {name}"))
}

#[test]
fn the_coding_functions_give_the_references_values() {
    of_this_contract("coding");
    let record = json_record("coding.json.z");
    let mut worst = Worst::default();

    for case in cases(&record, "wrap") {
        worst.one("wrap", wrap(number(&case[0])), number(&case[1]));
    }
    for case in cases(&record, "around") {
        worst.all("around", &around(number(&case["angle"]), whole(&case["cells"])), &numbers(&case["out"]));
    }
    for case in cases(&record, "along") {
        let got = along(number(&case["value"]), whole(&case["cells"]), number(&case["low"]), number(&case["high"]));
        worst.all("along", &got, &numbers(&case["out"]));
    }
    for case in cases(&record, "near") {
        worst.all("near", &near(number(&case["distance"]), whole(&case["cells"])), &numbers(&case["out"]));
    }
    for case in cases(&record, "bells") {
        worst.all("bells", &bells(number(&case["value"]), &UNIT_CENTRES, UNIT_WIDTH), &numbers(&case["out"]));
    }
    for case in cases(&record, "body_tuned") {
        worst.all("body_tuned", &body_tuned(&fixed(&case["body"])), &numbers(&case["out"]));
    }
    for case in cases(&record, "rays_tuned") {
        worst.all("rays_tuned", &rays_tuned(&fixed(&case["rays"])), &numbers(&case["out"]));
    }
    for case in cases(&record, "look_rows") {
        let rows = look_rows(&fixed(&case["readings"]));
        let want = case["out"].as_array().unwrap();
        assert_eq!(rows.len(), want.len(), "one row a reading");
        for (row, want) in rows.iter().zip(want) {
            let want = numbers(want);
            worst.all("look_rows", row, &want);
            // a cell under the library's floor reads zero on both sides
            for (g, w) in row.iter().zip(&want) {
                assert_eq!(*g == 0.0, *w == 0.0, "a tuned cell of a look reads zero where the reference's does");
            }
        }
    }
    for case in cases(&record, "look_read") {
        let mut units = [None; 8];
        for (unit, given) in units.iter_mut().zip(case["values"].as_array().unwrap()) {
            *unit = given.as_u64().map(|u| u as usize);
        }
        let got = look_read(&units);
        assert_eq!(got.to_vec(), numbers(&case["out"]), "a look read from the map");
        worst.all("look_read", &got, &numbers(&case["out"]));
    }
    assert_eq!(look_preferred(), numbers(&record["look_preferred"]), "the preferred values of a look's cells");
    worst.all("look_preferred", &look_preferred(), &numbers(&record["look_preferred"]));
    for case in cases(&record, "round") {
        assert_eq!(round_half_even(number(&case[0])), number(&case[1]), "round({})", case[0]);
        worst.one("round", round_half_even(number(&case[0])), number(&case[1]));
    }
    for case in cases(&record, "py_sum") {
        // the sum Python makes of plain numbers, to the last bit
        let (got, want) = (py_sum(&numbers(&case["values"])), number(&case["out"]));
        assert_eq!(got.to_bits(), want.to_bits(), "the sum of {}: {got:e} against {want:e}", case["values"]);
        worst.one("py_sum", got, want);
    }
    for case in cases(&record, "adapted") {
        worst.all("adapted", &adapted(&numbers(&case["code"])), &numbers(&case["out"]));
    }
    for case in cases(&record, "keyed") {
        worst.all("keyed", &keyed(&numbers(&case["code"])), &numbers(&case["out"]));
    }
    for case in cases(&record, "sounded") {
        worst.all("sounded", &sounded(&numbers(&case["code"])), &numbers(&case["out"]));
    }
    for case in cases(&record, "ear_code") {
        worst.all("ear_code", &ear_code(&numbers(&case["frames"])), &numbers(&case["out"]));
    }
    for case in cases(&record, "made_up") {
        worst.all("made_up", &made_up(&numbers(&case["normals"])), &numbers(&case["out"]));
    }
    let call = &record["call"];
    worst.all("call", &adapted(&ear_code(&made_up(&numbers(&call["normals"])))), &numbers(&call["out"]));

    println!("{}", worst.table("coding: the largest difference from the reference, by function"));
    worst.within(1e-9);
    // every function was met
    for name in [
        "wrap", "around", "along", "near", "bells", "body_tuned", "rays_tuned", "look_rows", "look_read", "round",
        "py_sum", "adapted", "keyed", "sounded", "ear_code", "made_up",
    ] {
        assert!(!cases(&record, name).is_empty(), "the record holds cases of {name}");
    }
}

#[test]
fn the_repertoire_follows_the_reference_hearing_by_hearing() {
    of_this_contract("coding");
    let record = json_record("coding.json.z");
    let pool: Vec<Vec<f64>> = cases(&record, "pool").iter().map(numbers).collect();
    let mut worst = Worst::default();
    for script in cases(&record, "repertoire") {
        let name = script["name"].as_str().unwrap();
        let rules = RepertoireRules {
            agree: number(&script["rules"]["agree"]),
            fade: number(&script["rules"]["fade"]),
            take: number(&script["rules"]["take"]),
            most: whole(&script["rules"]["most"]),
            traces: whole(&script["rules"]["traces"]),
        };
        if name == "born" {
            let born = spec().repertoire;
            assert_eq!(
                (rules.agree, rules.fade, rules.take, rules.most, rules.traces),
                (born.agree, born.fade, born.take, born.most, born.traces),
                "the rules a repertoire is born with are the contract's"
            );
        }
        let mut repertoire = Repertoire::new(spec().ear_width(), rules, Fed::default());
        let (mut hearings, mut taken, mut asked, mut found, mut drawn, mut gone) = (0, 0, 0, 0, 0, 0);
        for (k, step) in script["steps"].as_array().unwrap().iter().enumerate() {
            let at = format!("{name}, step {k}");
            match step["op"].as_str().unwrap() {
                "hear" => {
                    repertoire.chance.feed(&numbers(&step["draws"]));
                    let mut told = Told::default();
                    let took = repertoire.hear(&pool[whole(&step["code"])], &mut told);
                    assert_eq!(took, step["taken"].as_bool().unwrap(), "{at}: taken up as a word");
                    assert_eq!(repertoire.last.map(|k| k as u64), step["last"].as_u64(), "{at}: the trace heard");
                    let follow: Vec<i64> = step["follow"].as_array().unwrap().iter().map(|k| k.as_i64().unwrap()).collect();
                    assert_eq!(told.0, follow, "{at}: what a memory that follows the repertoire is told");
                    hearings += 1;
                    taken += took as usize;
                    gone += told.0.iter().filter(|k| **k >= 0).count();
                }
                "of" => {
                    let word = repertoire.of(&pool[whole(&step["code"])]);
                    assert_eq!(word.is_some(), !step["out"].is_null(), "{at}: whether the sound is a word");
                    if let Some(word) = word {
                        worst.one(&format!("{name}: word of a sound (sum)"), weighted(&word), number(&step["out"]));
                        found += 1;
                    }
                    asked += 1;
                }
                "draw" => {
                    repertoire.chance.feed(&numbers(&step["draws"]));
                    let word = repertoire.draw();
                    assert_eq!(word.is_some(), !step["out"].is_null(), "{at}: whether a word is drawn");
                    if let Some(word) = word {
                        worst.one(&format!("{name}: word drawn (sum)"), weighted(&word), number(&step["out"]));
                        drawn += 1;
                    }
                }
                other => panic!("{at}: no step {other}"),
            }
            assert!(repertoire.chance.spent(), "{at}: the repertoire drew as often as the reference");
            if !step["depth"].is_null() {
                worst.all(&format!("{name}: depth"), &repertoire.depth, &numbers(&step["depth"]));
                let words: Vec<bool> = step["word"].as_array().unwrap().iter().map(|w| w.as_bool().unwrap()).collect();
                assert_eq!(repertoire.word, words, "{at}: which traces are words");
                let sums: Vec<f64> = repertoire.codes.iter().map(|code| weighted(code)).collect();
                worst.all(&format!("{name}: trace (sum)"), &sums, &numbers(&step["sums"]));
                let keys: Vec<f64> = repertoire.keys.iter().map(|key| weighted(key)).collect();
                worst.all(&format!("{name}: key (sum)"), &keys, &numbers(&step["keys"]));
            }
        }
        assert_eq!(repertoire.heard, script["heard"].as_u64().unwrap(), "{name}: utterances heard");
        assert_eq!(repertoire.words().len(), whole(&script["words"]), "{name}: words at the end");
        println!(
            "repertoire {name}: {hearings} hearings ({taken} taken up, {gone} traces gone), {asked} sounds asked \
             ({found} words), {drawn} words drawn, {} words at the end",
            repertoire.words().len()
        );
        if name != "born" {
            assert!(gone >= 1, "{name}: a trace goes for a new sound");
        }
    }
    println!("{}", worst.table("repertoire: the largest difference from the reference, by quantity"));
    worst.within(1e-9);
}

/// The longest run of digits a number of the contract is written with, the point and the
/// leading zeros left out.
fn digits(v: &Value, most: &mut usize) {
    match v {
        Value::Number(n) => {
            let text = format!("{:e}", n.as_f64().unwrap());
            let mantissa = text.split('e').next().unwrap();
            let count = mantissa.chars().filter(|c| c.is_ascii_digit()).count();
            *most = (*most).max(count);
        }
        Value::Array(list) => list.iter().for_each(|x| digits(x, most)),
        Value::Object(map) => map.values().for_each(|x| digits(x, most)),
        _ => {}
    }
}

#[test]
fn the_contracts_numbers_are_short_decimals() {
    // A decimal of 15 digits or fewer is one f64 however it is read, so the module and these
    // checks take the same numbers from the contract.
    let contract: Value = serde_json::from_str(SPEC_JSON).unwrap();
    let mut most = 0;
    digits(&contract, &mut most);
    assert!(most <= 15, "a number of the contract is written with {most} digits");
}
