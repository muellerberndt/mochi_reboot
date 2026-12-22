//! What a Mochi is born with: numbers drawn once at its birth and kept with it for its life.
//!
//! The reference is `nursery/contract.py` (`standard`, `Seeded`, `born`) and the contract's
//! table `mind.traits`. Each trait moves one rule of the mind for this Mochi:
//!
//! * `bold`: times the trust a life begins at;
//! * `warm`: times what a stroke, a treat and a calm hand near it add to its trust;
//! * `touchy`: times what a fright and a hit take from its trust;
//! * `jumpy`: the speed of a hand that frightens it is the contract's over this, and its
//!   start lasts the gene `startle` times this;
//! * `sunny`: added to the ease its mood follows;
//! * `keen`: times the chance that a heard sound becomes a word of its own;
//! * `taste`: one number for each kind of toy, times the curiosity a thing of that kind
//!   gives.
//!
//! A mind given no traits has every factor at 1 and `sunny` at 0: the Mochi the nursery
//! schools. Traits are no sense of the brain.
//!
//! The draw is one rule for every implementation (the contract's `mind.traits.draw`): the
//! generator `Seeded` on the contract's stream of the seed, one number a trait in the order
//! of the table, then one a kind of toy. A factor is exp(ln low + u (ln high - ln low)), and
//! `sunny` is low + u (high - low).

use crate::brain::Answer;
use crate::chance::{Chance, Seeded};
use crate::num::{exp, ln};
use crate::spec::{spec, Bounds, TRAITS};
use serde_json::{json, Value};

/// The traits of one Mochi.
#[derive(Debug, Clone, PartialEq)]
pub struct Traits {
    pub bold: f64,
    pub warm: f64,
    pub touchy: f64,
    pub jumpy: f64,
    pub sunny: f64,
    pub keen: f64,
    /// One number for each kind of toy, in the order of the contract's `taste.kinds`.
    pub taste: Vec<f64>,
}

impl Traits {
    /// The traits of the Mochi the nursery schools: every factor at 1, `sunny` at 0.
    pub fn standard() -> Traits {
        Traits {
            bold: 1.0,
            warm: 1.0,
            touchy: 1.0,
            jumpy: 1.0,
            sunny: 0.0,
            keen: 1.0,
            taste: vec![1.0; spec().traits.tasted.len()],
        }
    }

    /// The traits a Mochi of this seed is born with.
    pub fn born(seed: u64) -> Traits {
        let rules = &spec().traits;
        let mut chance = Seeded::new(seed, rules.stream);
        let mut out = Traits::standard();
        for (name, bounds) in TRAITS.iter().zip(&rules.bounds) {
            let u = chance.uniform();
            *out.factor(name).expect("a trait of the table") = if *name == "sunny" { even(bounds, u) } else { factor(bounds, u) };
        }
        for taste in &mut out.taste {
            *taste = factor(&rules.taste, chance.uniform());
        }
        out
    }

    /// The trait of one number named `name`, None for a name the table holds none of.
    fn factor(&mut self, name: &str) -> Option<&mut f64> {
        match name {
            "bold" => Some(&mut self.bold),
            "warm" => Some(&mut self.warm),
            "touchy" => Some(&mut self.touchy),
            "jumpy" => Some(&mut self.jumpy),
            "sunny" => Some(&mut self.sunny),
            "keen" => Some(&mut self.keen),
            _ => None,
        }
    }

    /// These traits with those `given` names: an object of trait names and values, a number
    /// for a trait and a list of one number a kind of toy for `taste`. A name that is no
    /// trait, a value of another kind, a number that is none and a taste of another length
    /// are refused.
    pub fn given(&self, given: &Value) -> Answer<Traits> {
        let mut traits = self.clone();
        let Some(given) = given.as_object() else {
            return Err("traits are given as an object of names and values".to_string());
        };
        let number = |name: &str, value: &Value| -> Answer<f64> {
            value.as_f64().filter(|v| v.is_finite()).ok_or_else(|| format!("the trait {name} takes a number, not {value}"))
        };
        for (name, value) in given {
            if name == "taste" {
                let Some(values) = value.as_array() else {
                    return Err(format!("the trait taste takes a list of numbers, not {value}"));
                };
                if values.len() != traits.taste.len() {
                    return Err(format!("a taste holds {} numbers, one for each kind of toy", traits.taste.len()));
                }
                for (taste, value) in traits.taste.iter_mut().zip(values) {
                    *taste = number(name, value)?;
                }
                continue;
            }
            let value = number(name, value)?;
            match traits.factor(name) {
                Some(held) => *held = value,
                None => return Err(format!("the mind has no trait {name}")),
            }
        }
        Ok(traits)
    }

    /// Times the curiosity a thing of each kind gives: the taste at the kinds of toys, 1 at
    /// every other kind.
    pub fn by_kind(&self) -> Vec<f64> {
        let s = spec();
        let mut out = vec![1.0; s.kinds.len()];
        for (kind, taste) in s.traits.tasted.iter().zip(&self.taste) {
            out[*kind] = *taste;
        }
        out
    }

    /// The traits as the page's view tells them (`born`): each trait by its name, the taste
    /// as a number by the name of the kind of toy.
    pub fn told(&self) -> Value {
        let mut taste = serde_json::Map::new();
        for (name, value) in spec().traits.tasted_names.iter().zip(&self.taste) {
            taste.insert(name.clone(), json!(value));
        }
        json!({
            "bold": self.bold,
            "warm": self.warm,
            "touchy": self.touchy,
            "jumpy": self.jumpy,
            "sunny": self.sunny,
            "keen": self.keen,
            "taste": taste,
        })
    }

    /// The traits of one number in the order of the table, then the taste.
    pub fn numbers(&self) -> Vec<f64> {
        let mut out = vec![self.bold, self.warm, self.touchy, self.jumpy, self.sunny, self.keen];
        out.extend_from_slice(&self.taste);
        out
    }

    /// The traits from the numbers `numbers` gave, None for another count of them or a
    /// number that is none.
    pub fn of_numbers(numbers: &[f64]) -> Option<Traits> {
        let tasted = spec().traits.tasted.len();
        if numbers.len() != TRAITS.len() + tasted || numbers.iter().any(|v| !v.is_finite()) {
            return None;
        }
        Some(Traits {
            bold: numbers[0],
            warm: numbers[1],
            touchy: numbers[2],
            jumpy: numbers[3],
            sunny: numbers[4],
            keen: numbers[5],
            taste: numbers[TRAITS.len()..].to_vec(),
        })
    }
}

/// A factor drawn evenly on the logarithm between its bounds.
fn factor(bounds: &Bounds, u: f64) -> f64 {
    exp(ln(bounds.low) + u * (ln(bounds.high) - ln(bounds.low)))
}

/// A number drawn evenly between its bounds.
fn even(bounds: &Bounds, u: f64) -> f64 {
    bounds.low + u * (bounds.high - bounds.low)
}
