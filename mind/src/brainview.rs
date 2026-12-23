//! What the page's brain view shows of a moment (`mind_view.brain`), as the reference reads it
//! (`nursery/brainview.py`, `BrainReading`): of each region of the brain a fixed sample of its
//! neurons with the magnitude of their settled activation, the region's change (the mean
//! magnitude of the change of all its neurons' activations since the moment before), the motor
//! neurons, and the dopamine of a moment that learned, given once.
//!
//! The regions are the connectome's populations of `REGIONS` that the brain holds (the observer
//! regions among them, in a brain composed with `observers`), keyed
//! `areas:<population>`, and the neurons of the observation population that read each sense,
//! keyed `senses:<sense>`. A brain that gives no settled state (the placeholder) gives no
//! reading.

use serde_json::{json, Map, Value};
use std::ops::Range;

/// The populations the view draws as areas, in the reference's order.
pub const REGIONS: [&str; 13] = [
    "sensory", "module_0", "module_1", "association", "prefrontal", "motor", "history", "recall", "next",
    "recall_1", "next_1", "observer_0", "observer_1",
];

/// The neurons of a region given at most.
pub const CELLS: usize = 24;

/// What the brain gives the view after a moment.
pub struct Neural {
    /// The settled activation of every neuron, by its place in the connectome.
    pub activation: Vec<f64>,
    /// The mean dopamine of the latest lesson, and whether a lesson set it since the view before.
    pub dopamine: Option<f64>,
    pub dopamine_new: bool,
}

/// Reads one brain, moment by moment.
pub struct BrainReading {
    regions: Vec<(String, Vec<usize>)>,
    sampled: Vec<(String, Vec<usize>)>,
    motor: Option<Vec<usize>>,
    before: Option<Vec<f64>>,
}

/// The places `np.unique(np.linspace(0, n - 1, k).round())` gives, as the reference samples.
fn spread(n: usize, k: usize) -> Vec<usize> {
    let k = k.min(n);
    if k == 0 {
        return Vec::new();
    }
    let last = (n - 1) as f64;
    let mut out: Vec<usize> = (0..k)
        .map(|i| {
            let v = if k == 1 { 0.0 } else if i == k - 1 { last } else { i as f64 * (last / (k - 1) as f64) };
            v.round_ties_even() as usize
        })
        .collect();
    out.dedup();
    out
}

fn rounded(v: f64, places: i32) -> f64 {
    let scale = 10f64.powi(places);
    (v * scale).round() / scale
}

impl BrainReading {
    /// A reading over the brain's populations and the neurons of its senses.
    pub fn new(populations: &[(String, Range<usize>)], senses: &[(String, Vec<usize>)]) -> Self {
        let mut regions: Vec<(String, Vec<usize>)> = Vec::new();
        for name in REGIONS {
            if let Some((_, span)) = populations.iter().find(|(n, s)| n == name && !s.is_empty()) {
                regions.push((format!("areas:{name}"), span.clone().collect()));
            }
        }
        for (name, neurons) in senses {
            if !neurons.is_empty() {
                regions.push((format!("senses:{name}"), neurons.clone()));
            }
        }
        let sampled = regions
            .iter()
            .map(|(key, index)| (key.clone(), spread(index.len(), CELLS).into_iter().map(|i| index[i]).collect()))
            .collect();
        let motor = regions.iter().find(|(key, _)| key == "areas:motor").map(|(_, index)| index.clone());
        BrainReading { regions, sampled, motor, before: None }
    }

    /// Whether the reading has any region to read.
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    /// The reading of a moment, as the page's view takes it.
    pub fn read(&mut self, neural: &Neural) -> Value {
        let a: Vec<f64> = neural.activation.iter().map(|v| v.abs()).collect();
        let at = |i: usize| a.get(i).copied().unwrap_or(0.0);
        let moved = |i: usize| match &self.before {
            Some(before) if i < before.len() => (at(i) - before[i]).abs(),
            _ => 0.0,
        };
        let mut change = Map::new();
        for (key, index) in &self.regions {
            let mean = if index.is_empty() { 0.0 } else { index.iter().map(|&i| moved(i)).sum::<f64>() / index.len() as f64 };
            change.insert(key.clone(), json!(rounded(mean, 5)));
        }
        let mut cells = Map::new();
        for (key, index) in &self.sampled {
            let values: Vec<f64> = index.iter().map(|&i| rounded(at(i), 3)).collect();
            cells.insert(key.clone(), json!(values));
        }
        let motor: Vec<f64> = self.motor.iter().flatten().map(|&i| rounded(at(i), 3)).collect();
        let dopamine = match (neural.dopamine, neural.dopamine_new) {
            (Some(d), true) => json!(rounded(d, 4)),
            _ => Value::Null,
        };
        self.before = Some(a);
        json!({ "change": change, "cells": cells, "motor": motor, "dopamine": dopamine })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spread_matches_the_reference_sampling() {
        // np.unique(np.linspace(0, n - 1, min(24, n)).round().astype(int)) for these n
        assert_eq!(spread(15, 24), (0..15).collect::<Vec<_>>());
        assert_eq!(spread(1, 24), vec![0]);
        assert_eq!(spread(64, 24)[..6], [0, 3, 5, 8, 11, 14]);
        assert_eq!(*spread(64, 24).last().unwrap(), 63);
        assert_eq!(spread(64, 24).len(), 24);
    }

    #[test]
    fn change_is_zero_at_the_first_reading_and_dopamine_is_given_once() {
        let populations = vec![("motor".to_string(), 0..3), ("association".to_string(), 3..5)];
        let mut reading = BrainReading::new(&populations, &[("touch".to_string(), vec![4])]);
        let first = reading.read(&Neural { activation: vec![0.5, -0.5, 0.0, 1.0, 2.0], dopamine: Some(2.0), dopamine_new: true });
        assert_eq!(first["change"]["areas:motor"], json!(0.0));
        assert_eq!(first["dopamine"], json!(2.0));
        assert_eq!(first["motor"], json!([0.5, 0.5, 0.0]));
        assert_eq!(first["cells"]["senses:touch"], json!([2.0]));
        let second = reading.read(&Neural { activation: vec![0.5, -0.5, 0.0, 0.0, 2.0], dopamine: Some(2.0), dopamine_new: false });
        assert_eq!(second["change"]["areas:association"], json!(0.5));
        assert_eq!(second["dopamine"], Value::Null);
    }
}
