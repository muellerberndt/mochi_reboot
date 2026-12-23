//! The brain of the shipped pet: the Cadence core's `Animal` behind the trait `BrainPort`
//! (built with the feature `core`, which takes the crate `cadence-core` of `../brain`).
//!
//! The eyes are given by field. The mind gives the sense `eyes` as one row; the port gives the
//! brain each reading of the look under its own name (`senses.eyes/<reading>`), as the brain
//! was composed on them. Every other sense crosses as its row.
//!
//! A brain loaded from bytes begins every stream afresh (`brain.reset()`), as a session of the
//! pet begins in the library: a newborn, and the brain of a saved mind alike.
//!
//! What the mind reads of the brain between moments (the temperature, a pending act, the
//! records, the arousal, the recall memory's consolidation) is read with the brain's `status`.
//! A getter of the trait has no way to tell a failure: it gives NaN, false or None then.

use crate::brain::{Answer, BrainPort, Focus, MapThing, Observation, Report, Source};
use cadence_core::api::{self, Animal, ThingState};

/// The core's animal as the mind meets it.
pub struct CoreBrain(pub Animal);

impl CoreBrain {
    /// Every stream starts afresh (`brain.reset()`), before a mind is made on a loaded brain.
    pub fn reset(&mut self) -> Answer<()> {
        Ok(self.0.reset()?)
    }

    /// The mind's senses as the brain takes them: a sense composed on fields by its fields.
    fn given(&self, observation: &Observation) -> api::Observation {
        let mut given = api::Observation::new();
        for (name, row) in observation.iter() {
            match self.0.sense(name) {
                Some(sense) if !sense.fields.is_empty() && row.len() == sense.width() => {
                    for field in &sense.fields {
                        let (a, b) = (field.start - sense.start, field.stop - sense.start);
                        given.field(name, &field.name, &row[a..b]);
                    }
                }
                // a row of another width crosses whole, and the brain refuses it in its words
                _ => {
                    given.sense(name, row);
                }
            }
        }
        given
    }
}

impl BrainPort for CoreBrain {
    fn ring_width(&self) -> usize {
        self.0.sense("ring").map_or(0, |sense| sense.width())
    }

    fn has_sense(&self, name: &str) -> bool {
        self.0.sense(name).is_some()
    }

    fn temperature(&self) -> f64 {
        self.0.status().map_or(f64::NAN, |status| status.temperature)
    }

    fn pending(&self) -> bool {
        self.0.status().is_ok_and(|status| status.pending)
    }

    fn has_records(&self) -> bool {
        self.0.status().is_ok_and(|status| status.records)
    }

    fn map_centers(&self) -> Vec<[f64; 2]> {
        self.0.map_centers().to_vec()
    }

    fn map_moment(&mut self, seen: &[Report], lit: &[bool]) -> Answer<()> {
        let seen: Vec<api::Report> = seen.iter()
            .map(|report| api::Report {
                kind: report.kind,
                place: report.place,
                values: report.look.clone(),
            })
            .collect();
        Ok(self.0.map_moment(&seen, &[], Some(lit))?)
    }

    fn map_things(&self) -> Answer<Vec<MapThing>> {
        let things = self.0.things()?;
        things.into_iter().map(|thing| Ok(MapThing {
            kind: thing.kind,
            place: thing.place,
            cells: thing.cells,
            since: thing.since,
            seen: thing.state == ThingState::Seen,
            values: thing.values.try_into()
                .map_err(|_| "the map's groups of values are the look's readings".to_string())?,
        })).collect()
    }

    fn map_reset(&mut self) -> Answer<()> {
        Ok(self.0.map_reset()?)
    }

    fn map_surprise(&self) -> Option<&[f64]> {
        self.0.map_surprise().ok().flatten()
    }

    fn focus(&self) -> Option<Focus> {
        let focus = self.0.focus().ok().flatten()?;
        Some(Focus { place: focus.place.try_into().ok()?, held: focus.held, salience: focus.salience })
    }

    fn gains(&self, places: &[[f64; 2]]) -> Answer<Vec<f64>> {
        Ok(self.0.gains(places)?)
    }

    fn arousal(&self) -> Option<f64> {
        self.0.status().ok()?.arousal
    }

    fn set_arousal(&mut self, level: f64) {
        // a brain with no arousal takes no notice; the trait gives a failure no way back
        let _ = self.0.set_arousal(level);
    }

    fn threshold(&self) -> Option<f64> {
        self.0.status().ok()?.threshold
    }

    fn set_threshold(&mut self, threshold: f64) -> Answer<()> {
        Ok(self.0.retune_settings(&[("arousal_threshold", threshold)])?)
    }

    fn consolidation(&self) -> Option<f64> {
        self.0.status().ok()?.consolidation
    }

    fn retune_consolidation(&mut self, consolidation: f64) -> Answer<()> {
        Ok(self.0.retune_settings(&[("recall_consolidation", consolidation)])?)
    }

    fn retune(&mut self, temperature: f64) -> Answer<()> {
        Ok(self.0.retune(temperature)?)
    }

    fn set_slot_heat(&mut self, factors: Option<Vec<f64>>) -> Answer<()> {
        Ok(self.0.set_slot_heat(factors)?)
    }

    fn live(&mut self, observation: &Observation, reward: Option<f64>, rest: bool) -> Answer<Vec<i64>> {
        let given = self.given(observation);
        Ok(self.0.live(&given, reward, rest)?)
    }

    fn say(&mut self, observation: &Observation) -> Answer<(Vec<f64>, Option<Source>)> {
        let given = self.given(observation);
        let said = self.0.say(&given)?;
        let source = said.source.map(|source| match source {
            api::Source::Said => Source::Said,
            api::Source::Heard => Source::Heard,
            api::Source::Babble => Source::Babble,
        });
        Ok((said.sound, source))
    }

    fn save(&self) -> Answer<Vec<u8>> {
        Ok(self.0.save())
    }

    fn load(bytes: &[u8]) -> Option<Self> {
        let mut brain = CoreBrain(Animal::load(bytes).ok()?);
        brain.reset().ok()?;
        Some(brain)
    }

    fn view_surprise(&self) -> Option<f64> {
        self.0.surprise().ok()?.into_iter().reduce(f64::max)
    }

    fn view_neural(&self) -> Option<crate::brainview::Neural> {
        let view = self.0.view().ok()??;
        Some(crate::brainview::Neural {
            activation: view.activation,
            dopamine: view.dopamine,
            dopamine_new: view.dopamine_new,
        })
    }

    fn view_regions(&self) -> (Vec<(String, std::ops::Range<usize>)>, Vec<(String, Vec<usize>)>) {
        (self.0.populations(), self.0.sense_neurons())
    }
}
