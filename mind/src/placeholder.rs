//! A placeholder where the brain goes.
//!
//! `PlaceholderBrain` is no brain. It answers `stay` at every moment, its map holds nothing,
//! it has no focus, no records, no arousal and no recall memory, and it learns nothing. It stands behind the
//! exported module so that every call of the module's interface can be exercised from end to
//! end. A module built on it is not a pet.

use crate::brain::{Answer, BrainPort, Focus, MapThing, Observation, Report, Source};
use crate::spec::spec;

/// The answer of each slot that leaves the body at rest, by the slot's name.
const AT_REST: [(&str, &str); 6] =
    [("drive", "stay"), ("turn", "none"), ("hop", "no"), ("mouth", "hold"), ("voice", "quiet"), ("lie", "up")];

/// The bytes a saved placeholder is: it holds no state.
const SAVED: &[u8] = b"placeholder";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlaceholderBrain;

impl PlaceholderBrain {
    /// The answers that leave the body at rest: one a slot, in the contract's order.
    pub fn at_rest() -> Vec<i64> {
        let s = spec();
        s.slot_names
            .iter()
            .zip(&s.answers)
            .map(|(slot, answers)| {
                AT_REST
                    .iter()
                    .find(|(name, _)| name == slot)
                    .and_then(|(_, rest)| answers.iter().position(|a| a == rest))
                    .unwrap_or(0) as i64
            })
            .collect()
    }
}

impl BrainPort for PlaceholderBrain {
    fn ring_width(&self) -> usize {
        spec().tuned.width("ring").unwrap_or(0)
    }

    fn has_sense(&self, name: &str) -> bool {
        spec().tuned.width(name).is_some()
    }

    fn temperature(&self) -> f64 {
        1.0
    }

    fn pending(&self) -> bool {
        false
    }

    fn has_records(&self) -> bool {
        false
    }

    fn map_centers(&self) -> Vec<[f64; 2]> {
        spec().map_centers()
    }

    fn map_moment(&mut self, _seen: &[Report], _lit: &[bool]) -> Answer<()> {
        Ok(())
    }

    fn map_things(&self) -> Answer<Vec<MapThing>> {
        Ok(Vec::new())
    }

    fn map_reset(&mut self) -> Answer<()> {
        Ok(())
    }

    fn map_surprise(&self) -> Option<&[f64]> {
        None
    }

    fn focus(&self) -> Option<Focus> {
        None
    }

    fn gains(&self, places: &[[f64; 2]]) -> Answer<Vec<f64>> {
        Ok(vec![1.0; places.len()])
    }

    fn arousal(&self) -> Option<f64> {
        None
    }

    fn set_arousal(&mut self, _level: f64) {}

    fn consolidation(&self) -> Option<f64> {
        None
    }

    fn retune_consolidation(&mut self, _consolidation: f64) -> Answer<()> {
        Ok(())
    }

    fn retune(&mut self, _temperature: f64) -> Answer<()> {
        Ok(())
    }

    fn live(&mut self, _observation: &Observation, _reward: Option<f64>, _rest: bool) -> Answer<Vec<i64>> {
        Ok(Self::at_rest())
    }

    fn say(&mut self, _observation: &Observation) -> Answer<(Vec<f64>, Option<Source>)> {
        Ok((vec![0.0; spec().ear_width()], None))
    }

    fn save(&self) -> Answer<Vec<u8>> {
        Ok(SAVED.to_vec())
    }

    fn load(bytes: &[u8]) -> Option<Self> {
        if bytes == SAVED {
            Some(PlaceholderBrain)
        } else {
            None
        }
    }
}
