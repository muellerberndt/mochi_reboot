//! The brain as the mind meets it.
//!
//! `BrainPort` holds the calls the reference mind makes on the library's brain, and no other:
//! the senses it was composed on, the map of the room, the focus, the gains of the orienting,
//! the arousal, one lived moment, what the bound records say, the choice's temperature, the
//! consolidation of its recall memory, and the bytes of a saved brain. The mind is written
//! against this trait; a brain behind it is an adapter of a few lines a call.
//!
//! A call that the brain refuses gives the refusal as text, and the mind's moment ends with it.

use crate::spec::READINGS;

/// What a call on the brain gives: an answer, or the brain's refusal in words.
pub type Answer<T> = Result<T, String>;

/// One report of the eye for the map: a kind seen at a place, with its look on tuned cells
/// (one row a reading, in the order of the contract's readings).
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub kind: usize,
    /// The place in the map's plane.
    pub place: [f64; 2],
    pub look: Vec<Vec<f64>>,
}

/// One thing the map holds (an entry of the map's `things`).
#[derive(Debug, Clone, PartialEq)]
pub struct MapThing {
    pub kind: usize,
    /// Where the map holds it; None for a kind known with no place.
    pub place: Option<[f64; 2]>,
    /// The map cells that hold it.
    pub cells: Vec<usize>,
    /// Moments since a sense wrote it; None for a thing with no place.
    pub since: Option<i64>,
    /// Whether its state is `seen`: the eye wrote it at this moment.
    pub seen: bool,
    /// In each group of values (a reading of the look) the unit of most activity, None for a
    /// group the map holds nothing of.
    pub values: [Option<usize>; READINGS],
}

/// The one place the brain attends.
#[derive(Debug, Clone, PartialEq)]
pub struct Focus {
    /// The place in the map's plane.
    pub place: [f64; 2],
    /// Moments the focus has been held, 1 at the moment it was taken.
    pub held: i64,
    pub salience: f64,
}

/// Where a sound the bound records say came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A sound the brain was paid for at moments like this one.
    Said,
    /// A sound it heard at moments like this one.
    Heard,
    /// A sound of no record.
    Babble,
}

impl Source {
    /// The name the library gives the source.
    pub fn name(self) -> &'static str {
        match self {
            Source::Said => "said",
            Source::Heard => "heard",
            Source::Babble => "babble",
        }
    }
}

/// The senses of one moment by name, as the brain is given them. A sense left out is silent.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Observation {
    rows: Vec<(&'static str, Vec<f64>)>,
}

impl Observation {
    pub fn new() -> Self {
        Observation { rows: Vec::new() }
    }

    /// Gives a sense its row; a sense given twice keeps the later row.
    pub fn set(&mut self, name: &'static str, row: Vec<f64>) {
        match self.rows.iter_mut().find(|(n, _)| *n == name) {
            Some(held) => held.1 = row,
            None => self.rows.push((name, row)),
        }
    }

    /// The row of the sense `name`, None where the moment leaves it silent.
    pub fn get(&self, name: &str) -> Option<&[f64]> {
        self.rows.iter().find(|(n, _)| *n == name).map(|(_, row)| row.as_slice())
    }

    /// Every sense given, in the order it was given.
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, &[f64])> {
        self.rows.iter().map(|(name, row)| (*name, row.as_slice()))
    }
}

/// The calls the mind makes on the brain.
pub trait BrainPort {
    // -- what the mind reads when it is made

    /// The width of the sense `ring` the brain was composed on (`brain.senses["ring"]`). It
    /// tells how this brain takes its senses: on tuned cells with the ring by kind, or the
    /// room's readings side by side with the ring by bearing.
    fn ring_width(&self) -> usize;

    /// Whether the brain was composed on the sense `name` (`name in brain.senses`). The mind
    /// gives a brain the senses it was composed on and leaves the others out.
    fn has_sense(&self, name: &str) -> bool;

    /// The choice's own temperature (`brain.learner.config.temperature`).
    fn temperature(&self) -> f64;

    /// Whether a sampled action awaits its outcome (`brain.decision_id` is not None): a loaded
    /// brain may hold one.
    fn pending(&self) -> bool;

    /// Whether the brain holds records of bound moments (`brain.bound` is not None).
    fn has_records(&self) -> bool;

    // -- the map of the room (`brain.space`)

    /// The centres of the map's cells in the plane (`space.centers`): the places `lit`
    /// answers for, in this order.
    fn map_centers(&self) -> Vec<[f64; 2]>;

    /// One moment of the map: the eye's reports, and for each cell whether its centre is in
    /// view (`space.moment(seen=, lit=)`).
    fn map_moment(&mut self, seen: &[Report], lit: &[bool]) -> Answer<()>;

    /// Every thing the map holds (`space.things()`).
    fn map_things(&self) -> Answer<Vec<MapThing>>;

    /// The map is emptied and keeps what it learned (`space.reset()`).
    fn map_reset(&mut self) -> Answer<()>;

    /// The map's surprise at each cell at this moment, for the first stream
    /// (`space.surprise.last[0]`); None for a map with no surprise.
    fn map_surprise(&self) -> Option<&[f64]>;

    // -- the focus and the orienting

    /// The one place attended (`brain.focus`), None with no focus.
    fn focus(&self) -> Option<Focus>;

    /// Whether the focus turned at this moment to a thing of the map (`brain.focus.turned`
    /// with `brain.focus.sense == "map"`): the library's own orienting to what is new. A brain
    /// that tells none gives false.
    fn focus_turned(&self) -> bool {
        false
    }

    /// The top-down gain at each of `places` (`brain.orienting.gains(places)`): above one at
    /// the focus, one far from it.
    fn gains(&self, places: &[[f64; 2]]) -> Answer<Vec<f64>>;

    // -- the arousal

    /// The arousal's level (`brain.arousal.level`), None for a brain with no arousal.
    fn arousal(&self) -> Option<f64>;

    /// Sets the arousal's level. A brain with no arousal takes no notice.
    fn set_arousal(&mut self, level: f64);

    /// The arousal's threshold (`brain.arousal.config.threshold`), None for a brain with no
    /// arousal or none to read.
    fn threshold(&self) -> Option<f64> {
        None
    }

    /// Sets the arousal's threshold (`brain.retune(arousal_threshold=)`). A brain with no
    /// arousal takes no notice.
    fn set_threshold(&mut self, _threshold: f64) -> Answer<()> {
        Ok(())
    }

    // -- the recall memory

    /// The consolidation of the brain's recall memory (`brain.recall.consolidation`): what
    /// the memory teaches the cortex of paid acts, at paid moments and in a rest. None for a
    /// brain with no recall memory.
    fn consolidation(&self) -> Option<f64>;

    /// Sets the consolidation of the recall memory (`brain.retune(recall_consolidation=)`).
    /// The mind asks only a brain that holds a recall memory.
    fn retune_consolidation(&mut self, consolidation: f64) -> Answer<()>;

    // -- the moment

    /// Sets the choice's temperature (`brain.retune(temperature=)`).
    fn retune(&mut self, temperature: f64) -> Answer<()>;
    /// The factor on each motor slot's temperature where `live` draws its answers, None for
    /// the brain's own (`mind.posture`). A brain that draws nothing takes no notice.
    fn set_slot_heat(&mut self, _factors: Option<Vec<f64>>) -> Answer<()> {
        Ok(())
    }

    /// One lived moment (`brain.live(observation, reward=, rest=)`): the outcome of the last
    /// act where one is pending, a rest of the brain where `rest` says so, and the answer of
    /// each action slot.
    fn live(&mut self, observation: &Observation, reward: Option<f64>, rest: bool) -> Answer<Vec<i64>>;

    /// What the bound records say at a moment like this one, in the ear's format
    /// (`brain.say(observation)`), and where the sound came from (`brain.bound.said_from`).
    /// The mind asks only a brain that holds records.
    fn say(&mut self, observation: &Observation) -> Answer<(Vec<f64>, Option<Source>)>;

    // -- what a saved Mochi keeps of its brain

    /// The brain's state as bytes.
    fn save(&self) -> Answer<Vec<u8>>;

    /// A brain from the bytes `save` gave, None where they cannot be read.
    fn load(bytes: &[u8]) -> Option<Self>
    where
        Self: Sized;

    // -- for the page's view alone. No rule of the mind reads it: the adapter of the reference
    // -- mind for the page's room (`nursery/bridge.py`) reads it for the view's `surprise`.

    /// The brain's own surprise at the moment: the most of `brain.surprise.moment`. None for
    /// a brain with no surprise.
    fn view_surprise(&self) -> Option<f64> {
        None
    }

    /// The settled activation and the dopamine after the moment, for the brain view
    /// (`crate::brainview`). None for a brain that holds no settled state.
    fn view_neural(&self) -> Option<crate::brainview::Neural> {
        None
    }

    /// The brain's populations by name and the neurons that read each sense, for the brain
    /// view. Empty for a brain that holds none.
    fn view_regions(&self) -> (Vec<(String, std::ops::Range<usize>)>, Vec<(String, Vec<usize>)>) {
        (Vec::new(), Vec::new())
    }
}
