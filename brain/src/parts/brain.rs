//! A composed brain (`cadence.generic.Brain`): its parts, each under its attribute's name, the
//! senses it declares, and the moments that run them in the Python's order: `live`, `learn`,
//! `lesson`, `rest`, `say` and `reset`, with `generic.py`'s glue (`_observations`,
//! `_sensed_rows`, `_code`, `_equal_senses`, `_bound_keyed`, `_bound_complete`, `_stimulus`
//! through the memories in `Memories.ORDER`, `_qualified`, `_equilibrate`, `_read_surprise`,
//! `_residual_read`, `_surprised`, `_bound_named`, `_choose`, `_given`, `_hear_episode`,
//! `_teach`, `_rehearse`, `_replayed`, `_streams`, `_resume`, `_judged_alone`,
//! `_learn_outcome`, `_consolidate`, `_consolidation_lesson`, `_noted`, `_paid_matches`).
//!
//! A moment's observations are rows of the brain's whole width (`inputs`), a silent sense all
//! zeros. `live` follows one stream; a lesson, a rest and a replay take a row per stream. The
//! parts are the core's own (`parts::*`); the state crosses as `cadence_core.parts.brain`
//! writes it.
//!
//! What the core holds no port of is a fault (`Error::Missing`) where the Python goes on: the
//! end of an attempt (`done`), a lesson of targets or of weights, `live`'s `lesson=` and a
//! `bootstrap`.

use super::actor::{self, ActorCritic, Heat};
use super::arousal::Arousal;
use super::bound::Bound;
use super::code::Code;
use super::episodic::Episodic;
use super::graph::{self, Equilibrium, Graph, State};
use super::hearing::{Graph as HeardGraph, Hearing, Learned};
use super::history::History;
use super::learner::{labels_of, Labels, Learner, OPEN};
use super::map::Map;
use super::memories::{self, ORDER};
use super::recall::{Reading, Recall, Snapshot, F, USED};
use super::surprise::{Competition, Focus, Orienting, Surprise};
use super::synaptic::Synaptic;
use super::trace::{Rows, Trace};
use crate::np;
use crate::state::{refused, Array, Error, Named};

/// `arousal.MODES`: the mode a moment was answered in.
pub const MODES: [&str; 2] = ["routine", "aroused"];
/// The operations a settle's report names (`last_settlement["operation"]`).
const OPERATIONS: [&str; 4] = ["act", "wait", "predict", "answer"];
/// `Brain.equilibrate`'s chunk of sweeps between checks, as the moment's solves take it.
const CHUNK: i64 = 32;
/// The attributes a brain's parts cross under, in their order.
pub const PARTS: [&str; 15] = [
    "arousal", "sparse_code", "working_memory", "history", "recall", "hippocampus", "episodic",
    "bound", "surprise", "orienting", "space", "brain", "hearing", "learner", "basal_ganglia",
];
/// The sense a brain reads from its map (`_SPACE`).
const SPACE: &str = "space";
/// `Orienting`'s senses (`surprise::SENSES`) as `_surprised` names its sources.
const FROM_SENSES: i64 = 1;
const FROM_MAP: i64 = 2;
const FROM_NAMED: i64 = 3;
/// `_EPISODE_REACH`: the moments a replayed episode reaches without a recall memory.
const EPISODE_REACH: usize = 64;
/// How the refusal of a settle that did not qualify begins (the Python's `RuntimeError`).
const UNSETTLED: &str = "brain did not settle";
/// The names a replay's report sums from each lesson's.
const PRESENTATIONS: [&str; 3] =
    ["attempted_presentations", "accepted_presentations", "agreed_presentations"];

fn fault(text: &str) -> Error {
    Error::Shape(text.to_string())
}

/// The place of the position maps among the recall memory's kinds of maps (`recall::KINDS`).
const POSITION_MAPS: usize = 1;

/// A path of the Python the core holds no port of.
fn unported(text: &str) -> Error {
    Error::Missing(format!("the core holds no {text}"))
}

/// The settings `retune` takes, by the library's public names.
const RETUNED: [&str; 10] = [
    "temperature", "actor_eta", "actor_eta_bias", "actor_eta_critic", "actor_entropy",
    "arousal_threshold", "arousal_heat", "memory_rate", "memory_amplitude",
    "recall_consolidation",
];

/// `_configuration.real(name, value, low=, high=)` of the setting that crossed under `key`: a
/// float64 of one entry is a real scalar, finite and within its bounds; every other array
/// stands for what the library takes for none (a flag, an array, a text). Refused by the
/// library's words.
fn real(args: &Named, key: &str, name: &str, bounds: (f64, f64)) -> Result<f64, Error> {
    let (low, high) = bounds;
    let number = match args.get(key)?.f64s() {
        Some(one) if one.len() == 1 => one[0],
        _ => return Err(refused(&format!("{name} must be a finite real scalar"))),
    };
    if !number.is_finite() || number < low || number > high {
        return Err(refused(&format!("{name} must be finite and lie in [{low}, {high}]")));
    }
    Ok(number)
}

/// Whether an error is a settle's refusal (`_qualified`'s `RuntimeError`).
fn unsettled(e: &Error) -> bool {
    matches!(e, Error::Refused(text) if text.starts_with(UNSETTLED))
}

/// Readings by name in the order they were made: a Python dict of numbers.
pub type Readings = Vec<(String, f64)>;

/// `report[name] = value`.
fn put(report: &mut Readings, name: &str, value: f64) {
    match report.iter_mut().find(|(k, _)| k == name) {
        Some(held) => held.1 = value,
        None => report.push((name.to_string(), value)),
    }
}

/// `report.get(name, 0.0)`.
fn reading(report: &Readings, name: &str) -> f64 {
    report.iter().find(|(k, _)| k == name).map_or(0.0, |(_, v)| *v)
}

/// A sense by name: its columns of the whole row, and its fields' columns where it has fields.
#[derive(Clone, Debug, PartialEq)]
pub struct Sense {
    pub name: String,
    pub start: usize,
    pub stop: usize,
    pub fields: Vec<(String, usize, usize)>,
}

impl Sense {
    /// Its columns as the moment reads them: each field's, or the sense's own.
    fn spans(&self) -> Vec<(usize, usize)> {
        if self.fields.is_empty() {
            vec![(self.start, self.stop)]
        } else {
            self.fields.iter().map(|(_, a, b)| (*a, *b)).collect()
        }
    }
}

/// The learner's settings a moment's settle reads.
struct Settle {
    free_steps: i64,
    tolerance: f64,
    damping: i64,
    qualified: bool,
    fast: bool,
}

/// The action `live` issued that awaits its outcome (`Brain._lived`, while its free state is
/// the actor's).
#[derive(Clone, Debug, PartialEq)]
pub struct Lived {
    pub x: Rows,
    pub action: Labels,
    /// The critic's value of the state it was chosen in: the forecast its outcome meets.
    pub value: f64,
    pub aroused: bool,
    /// Whether it was the brain's own best guess.
    pub own: bool,
}

/// `Brain.last_arousal`: the readings of the latest `live` moment.
#[derive(Clone, Debug, PartialEq)]
pub struct LastArousal {
    pub mode: &'static str,
    pub level: f64,
    pub error: f64,
    pub surprise: f64,
    pub want: f64,
    pub temperature: Option<f64>,
    pub temperatures: Option<Vec<f64>>,
    pub heated_slot: Option<i64>,
    pub learned: bool,
    pub recorded: bool,
    pub sweeps: i64,
    pub learning_sweeps: i64,
}

/// `Brain.last_settlement`: the latest free answer's report, a row per stream.
#[derive(Clone, Debug, PartialEq)]
pub struct Settlement {
    pub operation: i64,
    pub qualified: Vec<bool>,
    pub residual: Vec<f64>,
    pub steps: i64,
    pub budget: i64,
    pub residual_checks: i64,
    pub damping_halvings: i64,
    pub stagnation_checks: i64,
    pub tolerance: f64,
    pub rescue_steps: Option<i64>,
    pub row_sweeps: Option<i64>,
}

/// `Brain._surprise_read`: the observations a settle read its residual at, each unit's size
/// per stream and whether each stream carried a state into the moment.
#[derive(Clone, Debug, PartialEq)]
pub struct SurpriseRead {
    pub x: Rows,
    pub sizes: Rows,
    pub rows: Vec<bool>,
}

/// The journal of paid acts (`paid_moments`, `paid_keys`, `paid_actions`, `paid_counts`,
/// `paid_drives`, `paid_heats`, `paid_shares`), a row per observation, the latest paid last.
#[derive(Clone, Debug, PartialEq)]
pub struct Journal {
    pub moments: Rows,
    /// The recall memory's key of each row's moment; no column before the first row joins.
    pub keys: Rows,
    /// `(rows,)` with one motor slot, `(rows, slots)` with several.
    pub actions: Labels,
    pub counts: Vec<i64>,
    pub drives: Rows,
    pub heats: Rows,
    /// Shaped as the actions.
    pub shares: F,
}

/// What `_judged_alone` gives of a paid sampled act: the observations it was chosen on, the
/// act, each stream's need of the read, the drive without the read, the motor slots the read
/// decided (a row of the slots per stream) and the recall memory's key of the moment.
struct Judged {
    x: Rows,
    action: Labels,
    need: Vec<f64>,
    quiet: Rows,
    decided: Vec<bool>,
    keys: Rows,
}

/// Every stream's state as `_streams` holds it for `_resume` after a replay: the actor's
/// stream attributes, the traces, the recall memory's streams with its latest read and count
/// of writes, the brain's records of its streams' moments and the surprise's streams.
struct Streams {
    actor: actor::Streams,
    working: Option<(Rows, Rows, Vec<bool>)>,
    history: Option<Rows>,
    recall: Option<(Snapshot, Reading, i64)>,
    moment: Option<(Rows, Labels)>,
    quiet: Option<Rows>,
    heat: Option<Vec<f64>>,
    gave: Option<F>,
    quiet_vote: Option<Rows>,
    /// The episodic records' streams and paths (the records and the trust stay as they are).
    episodic: Option<Episodic>,
    coded: Option<(Rows, Rows)>,
    prepared: Option<Rows>,
    last_learning: Readings,
    last_settlement: Option<Settlement>,
    lived: Option<Lived>,
    last_arousal: Option<LastArousal>,
    episode_moments: Vec<Rows>,
    episode_told: Vec<i64>,
    surprise: Option<(Vec<f64>, usize, Option<SurpriseRead>, Option<Rows>, Competition)>,
}

#[derive(Clone, Debug)]
pub struct Brain {
    pub senses: Vec<Sense>,
    /// The columns the brain reads from its map (those of the sense `space`), 0 for none.
    pub tail: usize,
    pub inputs: usize,
    /// The neurons the code drives, those the observations themselves drive, and the motor
    /// neurons.
    pub sensory: Vec<i64>,
    pub observation: Vec<i64>,
    pub motor: Vec<i64>,
    /// The populations of the connectome by name, each its neurons `start..stop`, in the
    /// connectome's order (`spine.population.<name>`).
    pub populations: Vec<(String, usize, usize)>,
    pub coded_cortex: bool,
    pub coded_keys: bool,
    pub surprise_private: bool,
    /// Whether the place records read the maturity's factor.
    pub hippocampus_maturity: bool,
    /// The map's value groups by name, in their order.
    pub map_values: Vec<String>,
    /// The brain's own generator (`spine.rng.*`), which no moment draws from.
    rng: (Vec<u64>, Vec<u64>, i64, i64),

    pub arousal: Option<Arousal>,
    pub sparse_code: Option<Code>,
    pub working_memory: Option<Trace>,
    pub history: Option<History>,
    pub recall: Option<Recall>,
    pub hippocampus: Option<Synaptic>,
    /// The episodic records whose vote joins the choice (`memory_choice`), beside the place
    /// records (`hippocampus`) they vote with.
    pub episodic: Option<Episodic>,
    pub bound: Option<Bound>,
    pub surprise: Option<Surprise>,
    pub orienting: Option<Orienting>,
    pub space: Option<Map>,
    /// The neural graph (`Brain.brain`, the learner's).
    pub brain: Option<Graph>,
    pub hearing: Option<Hearing>,
    /// Each of the hearing's memories by its place in `Memories.ORDER`.
    pub hearing_memories: Vec<usize>,
    pub learner: Option<Learner>,
    /// The actor and critic, with the maturity (`basal_ganglia.maturity`).
    pub basal_ganglia: Option<ActorCritic>,

    pub lived: Option<Lived>,
    /// A sampled moment's observations and action, for the outcome's record.
    pub moment: Option<(Rows, Labels)>,
    /// The drive of that moment without the recall memory's read, how the act was drawn (a
    /// temperature per motor slot, zero for a best guess) and the share of such acts that give
    /// each slot its choice (`_quiet`, `_heat`, `_gave`).
    pub quiet: Option<Rows>,
    pub heat: Option<Vec<f64>>,
    pub gave: Option<F>,
    /// The episodic vote that moment's act was drawn under (`_quiet_vote`), and the vote of
    /// each paid act of the journal (`_paid_votes`).
    pub quiet_vote: Option<Rows>,
    pub paid_votes: Option<Rows>,
    pub prepared: Option<Rows>,
    pub surprise_seen: Option<Rows>,
    /// A place for each sensory neuron, where the focus reads them (`places`).
    pub places: Option<Rows>,
    pub surprise_read: Option<SurpriseRead>,
    /// The row the bound records completed last and the row they were given (`_bound_given`).
    given: Option<(Rows, Rows)>,
    pub episode_told: Vec<i64>,
    /// The moments told since the streams began, a row per stream each.
    pub episode_moments: Vec<Rows>,
    /// The rehearsal's reservoir: each kept row's episode (a row per moment), its labels (a
    /// row per episode), the rows offered and the draws taken.
    pub rehearsal_moments: Vec<Rows>,
    pub rehearsal_labels: Labels,
    pub rehearsal_seen: i64,
    pub rehearsal_draws: i64,
    pub paid: Journal,
    pub last_arousal: Option<LastArousal>,
    pub last_settlement: Option<Settlement>,
    pub last_rest: Readings,
    pub last_learning: Readings,

    /// The observations a settle was prepared for and their code (`_coded_moment`): a
    /// function of the state, which crosses nowhere.
    coded: Option<(Rows, Rows)>,
}

fn flag(s: &Named, name: &str) -> Result<bool, Error> {
    match s.bools(name)?.as_slice() {
        [x] => Ok(*x),
        _ => Err(fault(name)),
    }
}

/// The two columns `[start, stop]` of a span.
fn span(s: &Named, name: &str) -> Result<(usize, usize), Error> {
    match s.i64s(name)?.as_slice() {
        [a, b] if 0 <= *a && a <= b => Ok((*a as usize, *b as usize)),
        _ => Err(fault(name)),
    }
}

fn rows_at(s: &Named, name: &str) -> Result<Option<Rows>, Error> {
    if s.has(name) { Ok(Some(Rows::read(s, name)?)) } else { Ok(None) }
}

fn labels_at(s: &Named, name: &str) -> Result<Labels, Error> {
    Ok(Labels { data: s.i64s(name)?, shape: s.shape(name)? })
}

fn sheet_at(s: &Named, name: &str) -> Result<F, Error> {
    Ok(F { shape: s.shape(name)?, v: s.f64s(name)? })
}

/// The readings under `prefix`, in the state's order.
fn readings_at(s: &Named, prefix: &str) -> Result<Readings, Error> {
    let lead = format!("{prefix}.");
    let mut out = Vec::new();
    for name in &s.order {
        if let Some(key) = name.strip_prefix(&lead) {
            out.push((key.to_string(), s.f64(name)?));
        }
    }
    Ok(out)
}

fn labels_array(labels: &Labels) -> Array {
    Array::from_i64(&labels.shape, &labels.data)
}

/// `_unit_rows`: each row over its norm (`np.linalg.norm(axis=1)`, the root of its squares'
/// sum), where that is above zero.
fn unit_rows(x: &Rows) -> Rows {
    let mut out = x.clone();
    for r in 0..x.rows {
        unit(&mut out.data[r * x.cols..(r + 1) * x.cols]);
    }
    out
}

fn unit(x: &mut [f64]) {
    let norm = np::sqrt(np::sum_squares(x));
    let by = if norm > 0.0 { norm } else { 1.0 };
    x.iter_mut().for_each(|v| *v /= by);
}

/// `Brain._same(held, x)`: the same shape and the same values.
fn same(held: &Rows, x: &Rows) -> bool {
    held.rows == x.rows && held.cols == x.cols && held.data == x.data
}

fn held_same(held: &Option<Rows>, x: &Rows) -> bool {
    held.as_ref().is_some_and(|h| same(h, x))
}

fn graph_rows(x: &Rows) -> graph::Rows {
    graph::Rows { data: x.data.clone(), rows: x.rows, cols: x.cols, ndim: 2 }
}

fn sheet(x: &Rows) -> F {
    F { shape: vec![x.rows, x.cols], v: x.data.clone() }
}

fn all_finite(x: &[f64]) -> bool {
    x.iter().all(|v| v.is_finite())
}

fn state_finite(s: &State) -> bool {
    all_finite(&s.v) && all_finite(&s.activation) && all_finite(&s.adaptation)
}

/// A state's activation, a row per stream.
fn activation(state: &State) -> Rows {
    let cols = state.activation.len().checked_div(state.batch).unwrap_or(0);
    Rows { rows: state.batch, cols, data: state.activation.clone() }
}

/// `x[rows]`.
fn take(x: &Rows, rows: &[usize]) -> Rows {
    let mut data = Vec::with_capacity(rows.len() * x.cols);
    for &r in rows {
        data.extend_from_slice(x.row(r));
    }
    Rows { rows: rows.len(), cols: x.cols, data }
}

/// The values a row of an array holds beside its first dimension.
fn width(shape: &[usize]) -> usize {
    shape.iter().skip(1).product()
}

/// `labels[rows]`.
fn take_labels(labels: &Labels, rows: &[usize]) -> Labels {
    let w = width(&labels.shape);
    let mut data = Vec::with_capacity(rows.len() * w);
    for &r in rows {
        data.extend_from_slice(&labels.data[r * w..(r + 1) * w]);
    }
    let mut shape = labels.shape.clone();
    if let Some(first) = shape.first_mut() {
        *first = rows.len();
    }
    Labels { data, shape }
}

/// `sheet[rows]`.
fn take_sheet(held: &F, rows: &[usize]) -> F {
    let w = width(&held.shape);
    let mut v = Vec::with_capacity(rows.len() * w);
    for &r in rows {
        v.extend_from_slice(&held.v[r * w..(r + 1) * w]);
    }
    let mut shape = held.shape.clone();
    if let Some(first) = shape.first_mut() {
        *first = rows.len();
    }
    F { shape, v }
}

/// `np.concatenate([a, b])` of rows; rows of no column take the other's width.
fn joined(a: &Rows, b: &Rows) -> Result<Rows, Error> {
    if a.rows != 0 && b.rows != 0 && a.cols != b.cols {
        return Err(fault("rows of two widths do not join"));
    }
    let cols = if b.rows != 0 || a.rows == 0 { b.cols } else { a.cols };
    let mut data = a.data.clone();
    data.extend_from_slice(&b.data);
    Ok(Rows { rows: a.rows + b.rows, cols, data })
}

/// The places where a mask holds (`np.flatnonzero`).
fn flatnonzero(mask: &[bool]) -> Vec<usize> {
    (0..mask.len()).filter(|&i| mask[i]).collect()
}

/// `learning._mixed(count)`: a fixed 64-bit number for each count (splitmix64).
fn mixed(count: u64) -> u64 {
    let mut z = count.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// `_reservoir_slot(seen, kept, capacity)`: where a reservoir of `kept` items puts the item
/// offered as its `seen`-th; None where the item is not kept.
fn reservoir_slot(seen: i64, kept: usize, capacity: i64) -> Option<usize> {
    if (kept as i64) < capacity {
        return Some(kept);
    }
    let slot = mixed(seen as u64) % (seen as u64 + 1);
    (capacity > 0 && slot < capacity as u64).then_some(slot as usize)
}

/// `_reservoir_draws(draws, count, kept)`: the items `count` draws take, counted on from
/// `draws`.
fn reservoir_draws(draws: i64, count: i64, kept: usize) -> Vec<usize> {
    (0..count).map(|i| (mixed((draws + i) as u64) % kept as u64) as usize).collect()
}

/// `_reservoir_cut(seen, kept, capacity)`: the items a reservoir keeps within `capacity`, in
/// their order.
fn reservoir_cut(seen: i64, kept: usize, capacity: i64) -> Vec<usize> {
    if kept as i64 <= capacity {
        return (0..kept).collect();
    }
    let keys: Vec<u64> = (0..kept as u64)
        .map(|row| mixed((seen as u64).wrapping_add(1 << 40).wrapping_add(row)))
        .collect();
    let mut order: Vec<usize> = (0..kept).collect();
    order.sort_by_key(|&row| keys[row]);  // a stable sort, as `argsort(kind="stable")`
    order.truncate(capacity.max(0) as usize);
    order.sort_unstable();
    order
}

/// `_rise(gave, without)`: how much more often each motor slot gives the act's choice with the
/// recall memory's read than without it, never below zero, a row of the slots per stream.
fn rise(gave: &F, without: &F) -> Result<Vec<f64>, Error> {
    if gave.v.len() != without.v.len() {
        return Err(fault("the shares with the read and without it differ in shape"));
    }
    Ok(gave.v.iter().zip(&without.v).map(|(g, w)| np::maximum(g - w, 0.0)).collect())
}

/// `_same_act(held, act, decided)`: whether a journal row's act is `act` in the motor slots
/// the read decided.
fn same_act(held: &[i64], act: &[i64], decided: &[bool]) -> bool {
    held.len() == act.len() && decided.len() == act.len()
        && (0..act.len()).all(|s| !decided[s] || held[s] == act[s])
}

impl Brain {
    // -- the state

    pub fn import(s: &Named) -> Result<Brain, Error> {
        let mut senses: Vec<Sense> = Vec::new();
        for name in &s.order {
            let Some(rest) = name.strip_prefix("senses.") else { continue };
            let (a, b) = span(s, name)?;
            match rest.split_once('/') {
                Some((sense, field)) => {
                    let last = senses.last_mut().filter(|x| x.name == sense)
                        .ok_or_else(|| fault(name))?;
                    last.fields.push((field.to_string(), a, b));
                }
                None => senses.push(Sense { name: rest.to_string(), start: a, stop: b,
                                            fields: Vec::new() }),
            }
        }
        for name in &s.order {
            let head = name.split('.').next().unwrap_or("");
            if !(head == "senses" || head == "spine" || PARTS.contains(&head)) {
                return Err(Error::Missing(format!("the core holds no part {head}")));
            }
        }
        let part = |attribute: &str| -> Option<Named> {
            s.holds(attribute).then(|| s.under(attribute))
        };
        let mut map_values: Vec<(i64, String)> = Vec::new();
        for name in &s.order {
            if let Some(group) = name.strip_prefix("spine.map_value.") {
                map_values.push((s.i64(name)?, group.to_string()));
            }
        }
        map_values.sort();
        let mut populations = Vec::new();
        for name in &s.order {
            if let Some(population) = name.strip_prefix("spine.population.") {
                let span = s.i64s(name)?;
                if span.len() != 2 || span[0] < 0 || span[1] < span[0] {
                    return Err(fault("a population is its neurons' start and stop"));
                }
                populations.push((population.to_string(), span[0] as usize, span[1] as usize));
            }
        }
        let inputs = s.i64("spine.inputs")? as usize;
        let tail = s.i64("spine.space")? as usize;
        if tail > inputs {
            return Err(fault("spine.space"));
        }
        for sense in &senses {
            let within = sense.stop <= inputs && sense.fields.iter()
                .all(|&(_, a, b)| sense.start <= a && b <= sense.stop);
            if !within {
                return Err(fault("a sense's columns lie within the observation, a field's \
                                  within its sense"));
            }
        }
        let mut brain = Brain {
            senses,
            tail,
            inputs,
            sensory: s.i64s("spine.sensory")?,
            observation: s.i64s("spine.observation")?,
            motor: s.i64s("spine.motor")?,
            populations,
            coded_cortex: flag(s, "spine.coded_cortex")?,
            coded_keys: flag(s, "spine.coded_keys")?,
            surprise_private: flag(s, "spine.surprise_private")?,
            hippocampus_maturity: flag(s, "spine.hippocampus_maturity")?,
            map_values: map_values.into_iter().map(|(_, n)| n).collect(),
            rng: (s.u64s("spine.rng.state")?, s.u64s("spine.rng.inc")?,
                  s.i64("spine.rng.has_uint32")?, s.i64("spine.rng.uinteger")?),
            arousal: part("arousal").map(|p| Arousal::import(&p)).transpose()?,
            sparse_code: part("sparse_code").map(|p| Code::import(&p)).transpose()?,
            working_memory: part("working_memory").map(|p| Trace::import(&p, false)).transpose()?,
            history: part("history").map(|p| History::import(&p)).transpose()?,
            recall: part("recall").map(|p| Recall::import(&p)).transpose()?,
            hippocampus: part("hippocampus").map(|p| Synaptic::import(&p)).transpose()?,
            episodic: part("episodic").map(|p| Episodic::import(&p)).transpose()?,
            bound: part("bound").map(|p| Bound::import(&p)).transpose()?,
            surprise: part("surprise").map(|p| Surprise::import(&p)).transpose()?,
            orienting: part("orienting").map(|p| Orienting::import(&p)).transpose()?,
            space: part("space").map(|p| Map::import(&p)).transpose()?,
            brain: part("brain").map(|p| Graph::import(&p)).transpose()?,
            hearing: None,
            hearing_memories: Vec::new(),
            learner: None,
            basal_ganglia: None,
            lived: None,
            moment: None,
            quiet: rows_at(s, "spine.quiet")?,
            heat: if s.has("spine.heat") { Some(s.f64s("spine.heat")?) } else { None },
            gave: if s.has("spine.gave") { Some(sheet_at(s, "spine.gave")?) } else { None },
            quiet_vote: rows_at(s, "spine.quiet_vote")?,
            paid_votes: rows_at(s, "spine.paid.votes")?,
            prepared: rows_at(s, "spine.prepared")?,
            surprise_seen: rows_at(s, "spine.surprise_seen")?,
            places: rows_at(s, "spine.places")?,
            surprise_read: None,
            given: None,
            episode_told: s.i64s("spine.episode_told")?,
            episode_moments: Vec::new(),
            rehearsal_moments: Vec::new(),
            rehearsal_labels: labels_at(s, "spine.rehearsal.labels")?,
            rehearsal_seen: s.i64("spine.rehearsal.seen")?,
            rehearsal_draws: s.i64("spine.rehearsal.draws")?,
            paid: Journal {
                moments: Rows::read(s, "spine.paid.moments")?,
                keys: Rows::read(s, "spine.paid.keys")?,
                actions: labels_at(s, "spine.paid.actions")?,
                counts: s.i64s("spine.paid.counts")?,
                drives: Rows::read(s, "spine.paid.drives")?,
                heats: Rows::read(s, "spine.paid.heats")?,
                shares: sheet_at(s, "spine.paid.shares")?,
            },
            last_arousal: None,
            last_settlement: None,
            last_rest: readings_at(s, "spine.last_rest")?,
            last_learning: readings_at(s, "spine.last_learning")?,
            coded: None,
        };
        if brain.sparse_code.is_none() || brain.brain.is_none() || brain.arousal.is_none() {
            return Err(fault("the core holds a brain with a sparse code, a graph and arousal"));
        }
        if let Some(records) = &brain.episodic {
            let place = brain.hippocampus.as_ref()
                .ok_or_else(|| fault("the episodic records vote with the place records"))?;
            if place.pre.len() != records.width || place.post.len() != records.motor() {
                return Err(fault("the episodic records key the place records' coordinates"));
            }
        }
        if let Some(h) = part("hearing") {
            brain.import_hearing(&h)?;
        }
        let graph = brain.brain.as_ref().unwrap();
        let learner = Learner::import(&part("learner").ok_or_else(|| fault("no learner"))?, graph)?;
        brain.basal_ganglia = Some(ActorCritic::import(
            &part("basal_ganglia").ok_or_else(|| fault("no actor"))?, &learner, graph)?);
        brain.learner = Some(learner);
        if s.has("spine.lived.x") {
            brain.lived = Some(Lived {
                x: Rows::read(s, "spine.lived.x")?,
                action: labels_at(s, "spine.lived.action")?,
                value: s.f64("spine.lived.value")?,
                aroused: flag(s, "spine.lived.aroused")?,
                own: flag(s, "spine.lived.own")?,
            });
        }
        if s.has("spine.moment.x") {
            brain.moment = Some((Rows::read(s, "spine.moment.x")?,
                                 labels_at(s, "spine.moment.action")?));
        }
        if s.has("spine.surprise_read.x") {
            brain.surprise_read = Some(SurpriseRead {
                x: Rows::read(s, "spine.surprise_read.x")?,
                sizes: Rows::read(s, "spine.surprise_read.sizes")?,
                rows: s.bools("spine.surprise_read.rows")?,
            });
        }
        if s.has("spine.given.filled") {
            brain.given = Some((Rows::read(s, "spine.given.filled")?,
                                Rows::read(s, "spine.given.row")?));
        }
        if s.has("spine.episode_moments") {
            let shape = s.shape("spine.episode_moments")?;
            let data = s.f64s("spine.episode_moments")?;
            let [moments, streams, cols] = shape[..] else {
                return Err(fault("spine.episode_moments"));
            };
            let each = streams * cols;
            brain.episode_moments = (0..moments)
                .map(|m| Rows { rows: streams, cols, data: data[m * each..(m + 1) * each].to_vec() })
                .collect();
        }
        let kept = Rows::read(s, "spine.rehearsal.moments")?;
        let mut at = 0usize;
        for length in s.i64s("spine.rehearsal.lengths")? {
            let length = usize::try_from(length).map_err(|_| fault("spine.rehearsal.lengths"))?;
            if at + length > kept.rows {
                return Err(fault("spine.rehearsal.lengths"));
            }
            brain.rehearsal_moments.push(Rows {
                rows: length, cols: kept.cols,
                data: kept.data[at * kept.cols..(at + length) * kept.cols].to_vec(),
            });
            at += length;
        }
        if at != kept.rows
            || brain.rehearsal_labels.shape.first() != Some(&brain.rehearsal_moments.len())
        {
            return Err(fault("the rehearsal's reservoir holds a label for each episode"));
        }
        let paid = &brain.paid;
        let rows = paid.counts.len();
        if brain.paid_votes.as_ref().is_some_and(|v| v.rows != rows) {
            return Err(fault("the journal of paid acts holds a vote for each act"));
        }
        if paid.moments.rows != rows || paid.drives.rows != rows || paid.heats.rows != rows
            || paid.actions.shape.first() != Some(&rows) || paid.shares.shape.first() != Some(&rows)
            || (rows != 0 && paid.keys.rows != rows)
        {
            return Err(fault("the journal of paid acts holds a row for each act"));
        }
        if s.has("spine.last_arousal.mode") {
            let a = s.under("spine.last_arousal");
            let mode = a.i64("mode")?;
            brain.last_arousal = Some(LastArousal {
                mode: *MODES.get(mode as usize).ok_or_else(|| fault("mode"))?,
                level: a.f64("level")?,
                error: a.f64("error")?,
                surprise: a.f64("surprise")?,
                want: a.f64("want")?,
                temperature: if a.has("temperature") { Some(a.f64("temperature")?) } else { None },
                temperatures: if a.has("temperatures") { Some(a.f64s("temperatures")?) } else { None },
                heated_slot: if a.has("heated_slot") { Some(a.i64("heated_slot")?) } else { None },
                learned: flag(&a, "learned")?,
                recorded: flag(&a, "recorded")?,
                sweeps: a.i64("sweeps")?,
                learning_sweeps: a.i64("learning_sweeps")?,
            });
        }
        if s.has("spine.last_settlement.operation") {
            let r = s.under("spine.last_settlement");
            brain.last_settlement = Some(Settlement {
                operation: r.i64("operation")?,
                qualified: r.bools("qualified")?,
                residual: r.f64s("residual")?,
                steps: r.i64("steps")?,
                budget: r.i64("budget")?,
                residual_checks: r.i64("residual_checks")?,
                damping_halvings: r.i64("damping_halvings")?,
                stagnation_checks: r.i64("stagnation_checks")?,
                tolerance: r.f64("tolerance")?,
                rescue_steps: if r.has("rescue_steps") { Some(r.i64("rescue_steps")?) } else { None },
                row_sweeps: if r.has("row_sweeps") { Some(r.i64("row_sweeps")?) } else { None },
            });
        }
        Ok(brain)
    }

    /// The hearing from its state and its memories': the gains and the traces they hold.
    fn import_hearing(&mut self, h: &Named) -> Result<(), Error> {
        let codes = h.i64s("memory_of")?;
        let mut memories = Vec::with_capacity(codes.len());
        for &c in &codes {
            if c < 0 || c as usize >= ORDER.len() {
                return Err(fault("memory_of"));
            }
            memories.push(c as usize);
        }
        let mut whole = Named::new();
        for name in &h.order {
            if name != "memory_of" {
                whole.put(name, h.arrays[name].clone());
            }
        }
        let routes = h.i64("routes")?.max(0) as usize;
        let mut gains = Vec::with_capacity(routes);
        for k in 0..routes {
            let m = h.i64(&format!("route.{k}.memory"))?;
            let at = *memories.get(m.max(0) as usize).ok_or_else(|| fault("route memory"))?;
            gains.push(self.gain_of(at, h.i64(&format!("route.{k}.slot"))?)?);
        }
        whole.put("gains", Array::from_f64(&[gains.len()], &gains));
        for (m, &at) in memories.iter().enumerate() {
            let (trace, amplitude) = self.trace_of(at)?;
            whole.put(&format!("memory.{m}.trace"), trace.array());
            whole.put(&format!("memory.{m}.amplitude"), Array::scalar_f64(amplitude));
        }
        self.hearing = Some(Hearing::import(&whole)?);
        self.hearing_memories = memories;
        Ok(())
    }

    /// The gain a memory carries for a route (its `hearing`, or its `slot`'s).
    fn gain_of(&self, memory: usize, slot: i64) -> Result<f64, Error> {
        let missing = || fault("a route's memory is not the brain's");
        match ORDER[memory] {
            "working_memory" => Ok(self.working_memory.as_ref().ok_or_else(missing)?.hearing),
            "recall" => Ok(self.recall.as_ref().ok_or_else(missing)?.hearing),
            "history" => {
                let held = self.history.as_ref().ok_or_else(missing)?;
                let (shape, gains) = held.hearing.as_ref().ok_or_else(missing)?;
                if shape.len() != 1 || slot < 0 || slot as usize >= gains.len() {
                    return Err(fault("the core carries a history's gain per block"));
                }
                Ok(gains[slot as usize])
            }
            _ => Err(missing()),
        }
    }

    fn set_gain(&mut self, memory: usize, slot: i64, value: f64) -> Result<(), Error> {
        let missing = || fault("a route's memory is not the brain's");
        match ORDER[memory] {
            "working_memory" => self.working_memory.as_mut().ok_or_else(missing)?.hearing = value,
            "recall" => self.recall.as_mut().ok_or_else(missing)?.hearing = value,
            "history" => {
                let held = self.history.as_mut().ok_or_else(missing)?;
                let (_, gains) = held.hearing.as_mut().ok_or_else(missing)?;
                *gains.get_mut(slot.max(0) as usize).ok_or_else(missing)? = value;
            }
            _ => return Err(missing()),
        }
        Ok(())
    }

    /// A memory's trace as the hearing reads it, and its amplitude.
    fn trace_of(&self, memory: usize) -> Result<(Rows, f64), Error> {
        let missing = || fault("a route's memory is not the brain's");
        match ORDER[memory] {
            "working_memory" => {
                let t = self.working_memory.as_ref().ok_or_else(missing)?;
                Ok((t.trace.clone(), t.amplitude))
            }
            "history" => {
                let h = self.history.as_ref().ok_or_else(missing)?;
                Ok((h.trace.clone(), h.amplitude))
            }
            "recall" => {
                let r = self.recall.as_ref().ok_or_else(missing)?;
                let (rows, cols) = match r.trace.shape.as_slice() {
                    [a, b] => (*a, *b),
                    _ => return Err(fault("the recall memory's trace")),
                };
                Ok((Rows { rows, cols, data: r.trace.v.clone() }, r.config.amplitude))
            }
            _ => Err(missing()),
        }
    }

    /// The hearing reads its memories as they stand: their gains and traces.
    pub fn hearing_in(&mut self) -> Result<(), Error> {
        self.hearing_read(true)
    }

    /// The hearing reads its memories' gains, and with `traces` their traces and amplitudes,
    /// each into the room the hearing holds it in. The traces it holds are its copies, which a
    /// contrast reads (an act's, a lesson's) and the state leaves out: an outcome's step reads
    /// the gains alone.
    fn hearing_read(&mut self, traces: bool) -> Result<(), Error> {
        let Some(hearing) = &self.hearing else { return Ok(()) };
        let routes: Vec<(usize, i64)> = hearing.routes.iter()
            .map(|r| (self.hearing_memories[r.memory], r.slot)).collect();
        let mut gains = Vec::with_capacity(routes.len());
        for (memory, slot) in routes {
            gains.push(self.gain_of(memory, slot)?);
        }
        let Brain { hearing, hearing_memories, working_memory, history, recall, .. } = self;
        let hearing = hearing.as_mut().expect("a hearing");
        hearing.gains = gains;
        if !traces {
            return Ok(());
        }
        let missing = || fault("a route's memory is not the brain's");
        for (held, &memory) in hearing.memories.iter_mut().zip(hearing_memories.iter()) {
            let (rows, cols, data, amplitude) = match ORDER[memory] {
                "working_memory" => {
                    let t = working_memory.as_ref().ok_or_else(missing)?;
                    (t.trace.rows, t.trace.cols, &t.trace.data, t.amplitude)
                }
                "history" => {
                    let h = history.as_ref().ok_or_else(missing)?;
                    (h.trace.rows, h.trace.cols, &h.trace.data, h.amplitude)
                }
                "recall" => {
                    let r = recall.as_ref().ok_or_else(missing)?;
                    let (rows, cols) = match r.trace.shape.as_slice() {
                        [a, b] => (*a, *b),
                        _ => return Err(fault("the recall memory's trace")),
                    };
                    (rows, cols, &r.trace.v, r.config.amplitude)
                }
                _ => return Err(missing()),
            };
            held.trace.rows = rows;
            held.trace.cols = cols;
            held.trace.data.clone_from(data);
            held.amplitude = amplitude;
        }
        Ok(())
    }

    /// The hearing's gains onto their memories (`Hearing.step` sets each route's on its memory).
    pub fn hearing_out(&mut self) -> Result<(), Error> {
        let Some(hearing) = &self.hearing else { return Ok(()) };
        let routes: Vec<(usize, i64, f64)> = hearing.routes.iter().zip(&hearing.gains)
            .map(|(r, &g)| (self.hearing_memories[r.memory], r.slot, g)).collect();
        for (memory, slot, gain) in routes {
            self.set_gain(memory, slot, gain)?;
        }
        Ok(())
    }

    /// The senses' columns by name, as the state and the layout hold them.
    fn export_senses(&self, out: &mut Named) {
        for sense in &self.senses {
            let at = |a: usize, b: usize| Array::from_i64(&[2], &[a as i64, b as i64]);
            out.put(&format!("senses.{}", sense.name), at(sense.start, sense.stop));
            for (field, a, b) in &sense.fields {
                out.put(&format!("senses.{}/{field}", sense.name), at(*a, *b));
            }
        }
    }

    pub fn export(&self, out: &mut Named) {
        self.export_senses(out);
        out.put("spine.space", Array::scalar_i64(self.tail as i64));
        out.put("spine.inputs", Array::scalar_i64(self.inputs as i64));
        out.put("spine.sensory", Array::from_i64(&[self.sensory.len()], &self.sensory));
        out.put("spine.observation",
                Array::from_i64(&[self.observation.len()], &self.observation));
        out.put("spine.motor", Array::from_i64(&[self.motor.len()], &self.motor));
        for (name, start, stop) in &self.populations {
            out.put(&format!("spine.population.{name}"),
                    Array::from_i64(&[2], &[*start as i64, *stop as i64]));
        }
        for (name, x) in [("coded_cortex", self.coded_cortex), ("coded_keys", self.coded_keys),
                          ("surprise_private", self.surprise_private),
                          ("hippocampus_maturity", self.hippocampus_maturity)] {
            out.put(&format!("spine.{name}"), Array::from_bool(&[], &[x]));
        }
        for (k, name) in self.map_values.iter().enumerate() {
            out.put(&format!("spine.map_value.{name}"), Array::scalar_i64(k as i64));
        }
        let (state, inc, has_uint32, uinteger) = &self.rng;
        out.put("spine.rng.state", Array::from_u64(&[state.len()], state));
        out.put("spine.rng.inc", Array::from_u64(&[inc.len()], inc));
        out.put("spine.rng.has_uint32", Array::scalar_i64(*has_uint32));
        out.put("spine.rng.uinteger", Array::scalar_i64(*uinteger));
        self.export_parts(out);
        if let Some(l) = &self.lived {
            out.put("spine.lived.x", l.x.array());
            out.put("spine.lived.action", labels_array(&l.action));
            out.put("spine.lived.value", Array::scalar_f64(l.value));
            out.put("spine.lived.aroused", Array::from_bool(&[], &[l.aroused]));
            out.put("spine.lived.own", Array::from_bool(&[], &[l.own]));
        }
        if let Some((x, action)) = &self.moment {
            out.put("spine.moment.x", x.array());
            out.put("spine.moment.action", labels_array(action));
        }
        if let Some(x) = &self.quiet {
            out.put("spine.quiet", x.array());
        }
        if let Some(x) = &self.heat {
            out.put("spine.heat", Array::from_f64(&[x.len()], x));
        }
        if let Some(x) = &self.gave {
            out.put("spine.gave", Array::from_f64(&x.shape, &x.v));
        }
        if let Some(x) = &self.quiet_vote {
            out.put("spine.quiet_vote", x.array());
        }
        for (name, held) in [("prepared", &self.prepared), ("surprise_seen", &self.surprise_seen),
                             ("places", &self.places)] {
            if let Some(x) = held {
                out.put(&format!("spine.{name}"), x.array());
            }
        }
        if let Some(r) = &self.surprise_read {
            out.put("spine.surprise_read.x", r.x.array());
            out.put("spine.surprise_read.sizes", r.sizes.array());
            out.put("spine.surprise_read.rows", Array::from_bool(&[r.rows.len()], &r.rows));
        }
        if let Some((filled, given)) = &self.given {
            out.put("spine.given.filled", filled.array());
            out.put("spine.given.row", given.array());
        }
        out.put("spine.episode_told",
                Array::from_i64(&[self.episode_told.len()], &self.episode_told));
        if let Some(first) = self.episode_moments.first() {
            let data: Vec<f64> = self.episode_moments.iter().flat_map(|m| m.data.iter().copied())
                .collect();
            out.put("spine.episode_moments",
                    Array::from_f64(&[self.episode_moments.len(), first.rows, first.cols], &data));
        }
        let kept: Vec<f64> = self.rehearsal_moments.iter().flat_map(|m| m.data.iter().copied())
            .collect();
        let lengths: Vec<i64> = self.rehearsal_moments.iter().map(|m| m.rows as i64).collect();
        let total: usize = self.rehearsal_moments.iter().map(|m| m.rows).sum();
        out.put("spine.rehearsal.moments", Array::from_f64(&[total, self.inputs], &kept));
        out.put("spine.rehearsal.lengths", Array::from_i64(&[lengths.len()], &lengths));
        out.put("spine.rehearsal.labels", labels_array(&self.rehearsal_labels));
        out.put("spine.rehearsal.seen", Array::scalar_i64(self.rehearsal_seen));
        out.put("spine.rehearsal.draws", Array::scalar_i64(self.rehearsal_draws));
        let paid = &self.paid;
        out.put("spine.paid.moments", paid.moments.array());
        out.put("spine.paid.keys", paid.keys.array());
        out.put("spine.paid.actions", labels_array(&paid.actions));
        out.put("spine.paid.counts", Array::from_i64(&[paid.counts.len()], &paid.counts));
        out.put("spine.paid.drives", paid.drives.array());
        out.put("spine.paid.heats", paid.heats.array());
        out.put("spine.paid.shares", Array::from_f64(&paid.shares.shape, &paid.shares.v));
        if let Some(votes) = &self.paid_votes {
            out.put("spine.paid.votes", votes.array());
        }
        if let Some(a) = &self.last_arousal {
            let p = |k: &str| format!("spine.last_arousal.{k}");
            out.put(&p("mode"), Array::scalar_i64((a.mode == MODES[1]) as i64));
            for (k, x) in [("level", a.level), ("error", a.error), ("surprise", a.surprise),
                           ("want", a.want)] {
                out.put(&p(k), Array::scalar_f64(x));
            }
            out.put(&p("learned"), Array::from_bool(&[], &[a.learned]));
            out.put(&p("recorded"), Array::from_bool(&[], &[a.recorded]));
            out.put(&p("sweeps"), Array::scalar_i64(a.sweeps));
            out.put(&p("learning_sweeps"), Array::scalar_i64(a.learning_sweeps));
            if let Some(t) = a.temperature {
                out.put(&p("temperature"), Array::scalar_f64(t));
            }
            if let Some(t) = &a.temperatures {
                out.put(&p("temperatures"), Array::from_f64(&[t.len()], t));
            }
            if let Some(h) = a.heated_slot {
                out.put(&p("heated_slot"), Array::scalar_i64(h));
            }
        }
        if let Some(r) = &self.last_settlement {
            let p = |k: &str| format!("spine.last_settlement.{k}");
            out.put(&p("operation"), Array::scalar_i64(r.operation));
            out.put(&p("qualified"), Array::from_bool(&[r.qualified.len()], &r.qualified));
            out.put(&p("residual"), Array::from_f64(&[r.residual.len()], &r.residual));
            for (k, x) in [("steps", r.steps), ("budget", r.budget),
                           ("residual_checks", r.residual_checks),
                           ("damping_halvings", r.damping_halvings),
                           ("stagnation_checks", r.stagnation_checks)] {
                out.put(&p(k), Array::scalar_i64(x));
            }
            out.put(&p("tolerance"), Array::scalar_f64(r.tolerance));
            if let Some(x) = r.rescue_steps {
                out.put(&p("rescue_steps"), Array::scalar_i64(x));
            }
            if let Some(x) = r.row_sweeps {
                out.put(&p("row_sweeps"), Array::scalar_i64(x));
            }
        }
        for (name, value) in &self.last_rest {
            out.put(&format!("spine.last_rest.{name}"), Array::scalar_f64(*value));
        }
        for (name, value) in &self.last_learning {
            out.put(&format!("spine.last_learning.{name}"), Array::scalar_f64(*value));
        }
    }

    fn export_parts(&self, out: &mut Named) {
        for attribute in PARTS {
            let mut part = Named::new();
            match attribute {
                "arousal" => if let Some(p) = &self.arousal { p.export(&mut part) },
                "sparse_code" => if let Some(p) = &self.sparse_code { p.export(&mut part) },
                "working_memory" => if let Some(p) = &self.working_memory { p.export(&mut part) },
                "history" => if let Some(p) = &self.history { p.export(&mut part) },
                "recall" => if let Some(p) = &self.recall { p.export(&mut part) },
                "hippocampus" => if let Some(p) = &self.hippocampus {
                    let mut whole = Named::new();
                    p.export(&mut whole);
                    for name in whole.order.iter().filter(|n| *n != "maturity") {
                        part.put(name, whole.arrays[name].clone());
                    }
                },
                "episodic" => if let Some(p) = &self.episodic { p.export(&mut part) },
                "bound" => if let Some(p) = &self.bound { p.export(&mut part) },
                "surprise" => if let Some(p) = &self.surprise { p.export(&mut part) },
                "orienting" => if let Some(p) = &self.orienting { p.export(&mut part) },
                "space" => if let Some(p) = &self.space { p.export(&mut part) },
                "brain" => if let Some(p) = &self.brain { p.export(&mut part) },
                "hearing" => if let Some(p) = &self.hearing {
                    let mut whole = Named::new();
                    p.export(&mut whole);
                    for name in &whole.order {
                        if name != "gains" && !name.starts_with("memory.") {
                            part.put(name, whole.arrays[name].clone());
                        }
                    }
                    let codes: Vec<i64> = self.hearing_memories.iter().map(|&m| m as i64).collect();
                    part.put("memory_of", Array::from_i64(&[codes.len()], &codes));
                },
                "learner" => if let Some(p) = &self.learner { p.export(&mut part) },
                "basal_ganglia" => if let (Some(a), Some(l), Some(g)) =
                    (&self.basal_ganglia, &self.learner, &self.brain) {
                    a.export(l, g, &mut part)
                },
                _ => {}
            }
            out.put_under(attribute, &part);
        }
    }

    // -- the API a world codes against

    /// `Brain.last_arousal`: the readings of the latest `live` moment.
    pub fn last_arousal(&self) -> Option<&LastArousal> {
        self.last_arousal.as_ref()
    }

    /// The columns of each sense, by name.
    pub fn sense(&self, name: &str) -> Option<(usize, usize)> {
        self.senses.iter().find(|s| s.name == name).map(|s| (s.start, s.stop))
    }
}

impl Brain {
    // -- the moment's glue (`generic.py`)

    fn graph(&self) -> Result<&Graph, Error> {
        self.brain.as_ref().ok_or_else(|| fault("the brain holds no graph"))
    }

    fn learner(&self) -> Result<&Learner, Error> {
        self.learner.as_ref().ok_or_else(|| fault("the brain holds no learner"))
    }

    fn actor(&self) -> Result<&ActorCritic, Error> {
        self.basal_ganglia.as_ref().ok_or_else(|| fault("the brain holds no actor"))
    }

    fn actor_mut(&mut self) -> Result<&mut ActorCritic, Error> {
        self.basal_ganglia.as_mut().ok_or_else(|| fault("the brain holds no actor"))
    }

    fn settle(&self) -> Result<Settle, Error> {
        let c = &self.learner()?.config;
        Ok(Settle {
            free_steps: c.free_steps,
            tolerance: c.tolerance
                .ok_or_else(|| refused("Brain answers require a finite residual tolerance"))?,
            damping: c.damping,
            qualified: c.qualified,
            fast: c.fast_settle,
        })
    }

    /// The motor slots.
    fn slots(&self) -> usize {
        self.learner.as_ref().map_or(1, |l| l.slot_count())
    }

    /// `_activity()`: the state the streams carry, the actor's free state.
    fn activity(&self) -> Option<State> {
        self.basal_ganglia.as_ref().and_then(|a| a.free.clone())
    }

    /// The maturity's factor, where the brain holds one.
    fn factor(&self) -> Option<f64> {
        self.basal_ganglia.as_ref()?.maturity.as_ref().map(|m| m.factor())
    }

    fn offsets(&self) -> Vec<i64> {
        self.learner.as_ref().map_or(vec![0], |l| l.slot_offsets.clone())
    }

    /// Where the map's read lies in a row: the first column of the sense `space`.
    fn space_start(&self) -> usize {
        match self.sense(SPACE) {
            Some((start, _)) if self.tail > 0 => start,
            _ => self.inputs - self.tail,
        }
    }

    /// `_map_read(tail)`: what the brain reads of its map this moment, refused where it holds
    /// no map of that read.
    fn map_read(&self) -> Result<Vec<f64>, Error> {
        let read = self.space.as_ref().map(|space| space.observation());
        match read {
            Some(read) if read.len() == self.tail => Ok(read),
            _ => Err(refused("this brain reads its sense of space from a map of that read")),
        }
    }

    /// `_sensed_rows` of senses given by name (`senses.<name>`, a field as
    /// `senses.<name>/<field>`, in the caller's order): each sense's rows in its columns, a
    /// sense left out silent, no sense at all one silent row, and the map's read in the
    /// columns of `space`. An unknown sense or field, a wrong width and senses whose rows
    /// disagree are refused.
    fn named_rows(&self, args: &Named) -> Result<Rows, Error> {
        // the rows a caller gives for `width` columns (`_sense_rows` of an array)
        let given = |name: &str, width: usize| -> Result<Rows, Error> {
            let shape = args.shape(name)?;
            let data = args.f64s(name)
                .map_err(|_| refused(&format!("{name} takes rows of {width} numbers")))?;
            if shape.len() < 2 || shape[0] == 0 || !all_finite(&data) {
                return Err(refused(&format!(
                    "{name} takes a nonempty finite batch of rows; use [row] for one")));
            }
            let cols: usize = shape[1..].iter().product();
            if cols != width {
                return Err(refused(&format!("{name} takes {width} values per row, got {cols}")));
            }
            Ok(Rows { rows: shape[0], cols, data })
        };
        let names: Vec<&String> = args.order.iter().filter(|n| n.starts_with("senses.")).collect();
        let mut parts: Vec<(usize, Rows)> = Vec::new();
        let mut k = 0;
        while k < names.len() {
            let rest = &names[k]["senses.".len()..];
            let (name, fielded) = match rest.split_once('/') {
                Some((name, _)) => (name, true),
                None => (rest, false),
            };
            let at = self.senses.iter().position(|s| s.name == name)
                .ok_or_else(|| refused(&format!("this brain has no sense {name:?}")))?;
            let sense = &self.senses[at];
            if self.tail > 0 && sense.name == SPACE {
                return Err(refused("the brain reads its sense of space from its map itself: \
                                    leave it out of the observation"));
            }
            let width = sense.stop - sense.start;
            if !fielded {
                parts.push((at, given(names[k], width)?));
                k += 1;
                continue;
            }
            if sense.fields.is_empty() {
                return Err(refused(&format!(
                    "sense {name:?} has no fields: it takes rows of {width} values")));
            }
            // the fields given for this sense; a mapping that names none leaves it silent
            let lead = format!("senses.{name}/");
            let mut rows: Option<Rows> = None;
            while k < names.len() && names[k].starts_with(&lead) {
                let field = &names[k][lead.len()..];
                let entry = names[k];
                k += 1;
                if field.is_empty() {
                    continue;
                }
                let &(_, a, b) = sense.fields.iter().find(|(f, _, _)| f == field)
                    .ok_or_else(|| refused(&format!("sense {name:?} has no field {field:?}")))?;
                let part = given(entry, b - a)?;
                let out = rows.get_or_insert_with(|| Rows::zeros(part.rows, width));
                if out.rows != part.rows {
                    return Err(refused(&format!(
                        "the fields of sense {name:?} give different numbers of rows")));
                }
                for r in 0..part.rows {
                    out.data[r * width + a - sense.start..r * width + b - sense.start]
                        .copy_from_slice(part.row(r));
                }
            }
            if let Some(rows) = rows {
                parts.push((at, rows));
            }
        }
        let count = parts.first().map_or(1, |(_, rows)| rows.rows);
        if parts.iter().any(|(_, rows)| rows.rows != count) {
            return Err(refused("the senses give different numbers of rows"));
        }
        let inputs = self.inputs;
        let mut whole = Rows::zeros(count, inputs);
        for (at, rows) in &parts {
            let sense = &self.senses[*at];
            for r in 0..count {
                whole.data[r * inputs + sense.start..r * inputs + sense.stop]
                    .copy_from_slice(rows.row(r));
            }
        }
        if self.tail > 0 {
            let (read, start) = (self.map_read()?, self.space_start());
            for r in 0..count {
                whole.data[r * inputs + start..r * inputs + start + self.tail]
                    .copy_from_slice(&read);
            }
        }
        Ok(whole)
    }

    /// `_observations(observations, memory=complete)`: the observations of a call as a
    /// nonempty finite batch of the brain's width. Senses given by name (no entry
    /// `observations`) are put in their columns with the map's read, and with `complete` the
    /// bound records complete what they leave silent (`_bound_complete`); rows given whole
    /// (`observations`) are taken as they are, the map's read put in where they leave it out.
    fn observations(&mut self, args: &Named, complete: bool) -> Result<Rows, Error> {
        let batch = || refused("observations must be a nonempty finite batch; use [observation] \
                                for one");
        let x = if !args.has("observations") {
            let whole = self.named_rows(args)?;
            if self.bound.is_some() && complete { self.bound_complete(whole)? } else { whole }
        } else {
            let shape = args.shape("observations")?;
            let data = args.f64s("observations").map_err(|_| batch())?;
            if shape.len() < 2 || shape[0] == 0 {
                return Err(batch());
            }
            let (rows, cols) = (shape[0], shape[1..].iter().product::<usize>());
            let given = self.inputs - self.tail;
            if self.tail == 0 || cols == self.inputs {
                Rows { rows, cols, data }
            } else {
                if cols != given {
                    return Err(refused(&format!(
                        "observations need {given} values per row, got {cols}")));
                }
                let (read, start) = (self.map_read()?, self.space_start());
                let mut out = Vec::with_capacity(rows * self.inputs);
                for r in 0..rows {
                    let row = &data[r * cols..(r + 1) * cols];
                    out.extend_from_slice(&row[..start]);
                    out.extend_from_slice(&read);
                    out.extend_from_slice(&row[start..]);
                }
                Rows { rows, cols: self.inputs, data: out }
            }
        };
        if x.rows == 0 || !all_finite(&x.data) {
            return Err(batch());
        }
        if x.cols != self.inputs {
            return Err(refused(&format!("observations need {} values per row, got {}",
                                        self.inputs, x.cols)));
        }
        Ok(x)
    }

    /// `_bound_keyed`: the code the bound records key on, of `rows` with the map's read left
    /// out: each sense at unit length shared among its fields, through the sparse code, at
    /// unit length.
    fn bound_keyed(&mut self, rows: &Rows) -> Result<Rows, Error> {
        let mut out = rows.clone();
        let cols = rows.cols;
        for sense in &self.senses {
            let spans = sense.spans();
            if sense.name == SPACE {
                for (a, b) in spans {
                    for r in 0..rows.rows {
                        out.data[r * cols + a..r * cols + b].fill(0.0);
                    }
                }
                continue;
            }
            let share = 1.0 / np::sqrt(spans.len() as f64);
            for (a, b) in spans {
                for r in 0..rows.rows {
                    let part = &mut out.data[r * cols + a..r * cols + b];
                    unit(part);
                    part.iter_mut().for_each(|v| *v *= share);
                }
            }
        }
        let code = self.sparse_code.as_mut().ok_or_else(|| fault("no sparse code"))?
            .code(&out, false)?;
        Ok(unit_rows(&code))
    }

    /// `_bound_complete(given)`: the rows completed by the bound records, each field they
    /// leave silent holding what the records bring back; the rows given are kept for the
    /// moment's own record.
    fn bound_complete(&mut self, given: Rows) -> Result<Rows, Error> {
        let codes = self.bound_keyed(&given)?;
        let filled = self.bound.as_ref().ok_or_else(|| fault("no bound records"))?
            .complete(&given.data, &codes.data, given.rows)?;
        let filled = Rows { rows: given.rows, cols: given.cols, data: filled };
        self.given = Some((filled.clone(), given));
        Ok(filled)
    }

    /// The rows the bound records were given at this moment, where `x` is their completion.
    fn given_rows(&self, x: &Rows) -> Rows {
        match &self.given {
            Some((filled, given)) if same(filled, x) => given.clone(),
            _ => x.clone(),
        }
    }

    /// `_bound_hear(x, acted)`: the moment joins the bound records, what the senses gave under
    /// its code, with the moment's surprise.
    fn bound_hear(&mut self, x: &Rows, acted: bool) -> Result<(), Error> {
        let rows = self.given_rows(x);
        let keyed = self.bound_keyed(&rows)?;
        let surprise = self.moment_surprise(x.rows, true);
        self.bound.as_mut().ok_or_else(|| fault("no bound records"))?
            .hear(&rows.data, &keyed.data, rows.rows, surprise.as_deref(), acted)?;
        Ok(())
    }

    /// `say(observations)`: what the bound records say for the senses given by name, in the
    /// voice's format, a row per stream.
    pub fn say(&mut self, args: &Named) -> Result<Rows, Error> {
        if self.bound.is_none() {
            return Err(refused("say reads the brain's bound records: compose it with senses=, \
                                code= and bound=records"));
        }
        if args.has("observations") {
            return Err(refused("say takes the senses by name: a mapping of sense to rows"));
        }
        let rows = self.named_rows(args)?;
        if !all_finite(&rows.data) {
            return Err(refused("observations must be finite"));
        }
        if self.bound.as_ref().is_some_and(|b| b.voice.is_none()) {
            return Err(refused("say needs a voice: compose the brain with voice= naming the \
                                sense it hears in"));
        }
        let codes = self.bound_keyed(&rows)?;
        let said = self.bound.as_mut().ok_or_else(|| fault("no bound records"))?
            .say(&rows.data, &codes.data, rows.rows)?;
        let cols = said.len().checked_div(rows.rows).unwrap_or(0);
        Ok(Rows { rows: rows.rows, cols, data: said })
    }

    /// `_equal_senses`: every field of every sense at unit length, a row at a time.
    fn equal_senses(&self, x: &Rows) -> Rows {
        let mut out = x.clone();
        for sense in &self.senses {
            for (a, b) in sense.spans() {
                for r in 0..x.rows {
                    unit(&mut out.data[r * x.cols + a..r * x.cols + b]);
                }
            }
        }
        out
    }

    /// `_code`: the moment's key, the sparse code of the equalized senses at unit length.
    fn code(&mut self, x: &Rows) -> Result<Rows, Error> {
        let equal = self.equal_senses(x);
        let code = self.sparse_code.as_mut().ok_or_else(|| fault("no sparse code"))?
            .code(&equal, false)?;
        Ok(unit_rows(&code))
    }

    /// `_prepare`: the moment's code, computed once (`_coded_moment`).
    fn prepare(&mut self, x: &Rows) -> Result<Rows, Error> {
        let key = self.code(x)?;
        self.coded = Some((x.clone(), key.clone()));
        Ok(key)
    }

    /// `_coded` and `_placed`: the code of the moment's observations.
    fn coded(&mut self, x: &Rows) -> Result<Rows, Error> {
        if let Some((held, key)) = &self.coded {
            if same(held, x) {
                return Ok(key.clone());
            }
        }
        self.code(x)
    }

    /// `_stimulus` with the memories: the code on the sensory neurons (with the observations
    /// themselves on the neurons that read them, `_sensed`), then each memory's read in
    /// `Memories.ORDER`.
    fn stimulus(&mut self, x: &Rows, code: &Rows) -> Result<Rows, Error> {
        let graph = self.graph()?;
        let n = graph.n();
        let amplitude = graph.neuron.stimulus_amplitude;
        let both = !self.observation.is_empty();
        let index: Vec<usize> = self.sensory.iter().chain(&self.observation)
            .map(|&k| k as usize).collect();
        if index.iter().any(|&k| k >= n) || code.rows != x.rows {
            return Err(fault("the neurons the observation drives"));
        }
        let mut drive = Rows::zeros(x.rows, n);
        for r in 0..x.rows {
            let sensed: Vec<f64> = if both {
                code.row(r).iter().chain(x.row(r)).copied().collect()
            } else if self.coded_cortex {
                code.row(r).to_vec()
            } else {
                x.row(r).to_vec()
            };
            if sensed.len() != index.len() {
                return Err(fault("the sensory neurons and what drives them differ in width"));
            }
            for (&k, &v) in index.iter().zip(&sensed) {
                drive.data[r * n + k] = v * amplitude;
            }
        }
        if let Some(h) = self.hippocampus.as_mut() {
            h.compiled_moment = false;
        }
        if let Some(h) = self.hearing.as_mut() {
            h.compiled_moment = false;
        }
        let present: Vec<&str> = ORDER.iter().copied().filter(|m| match *m {
            "working_memory" => self.working_memory.is_some(),
            "history" => self.history.is_some(),
            "recall" => self.recall.is_some(),
            // under an episodic vote the place records read nothing into the drive: their vote
            // joins the readout after the settle
            "hippocampus" => self.hippocampus.is_some() && self.episodic.is_none(),
            _ => false,
        }).collect();
        for member in memories::members(&present)? {
            drive = match member {
                "working_memory" => self.working_memory.as_ref().unwrap().stimulate(drive)?,
                "history" => self.history.as_ref().unwrap().stimulate(drive)?,
                "recall" => {
                    let read = self.recall.as_mut().unwrap().stimulate(sheet(&drive), sheet(code))?;
                    Rows { rows: drive.rows, cols: n, data: read.v }
                }
                "hippocampus" => {
                    // the place records read the moment's key where the brain keys them on
                    // its code
                    let memory = self.hippocampus.as_ref().unwrap();
                    let shape = [drive.rows, n];
                    let read = if self.coded_keys {
                        memory.stimulate(&drive.data, &shape,
                                         Some((&code.data, &[code.rows, code.cols])))?
                    } else {
                        memory.stimulate(&drive.data, &shape, None)?
                    };
                    Rows { rows: drive.rows, cols: n, data: read }
                }
                _ => return Err(fault("a memory the core does not hold")),
            };
        }
        Ok(drive)
    }

    /// `_moment_drive` of the moment prepared.
    fn moment_drive(&mut self, x: &Rows) -> Result<Rows, Error> {
        let code = self.coded(x)?;
        self.stimulus(x, &code)
    }

    /// `_equilibrate`: half the budget fast, the rest at half the step where it did not
    /// qualify; with `qualified`, the damping ladder at once.
    fn equilibrate(&self, drive: &graph::Rows, state: Option<&State>, budget: i64,
                   tolerance: f64) -> Result<Equilibrium, Error> {
        let graph = self.graph()?;
        let c = self.settle()?;
        if c.qualified {
            return graph.equilibrate(drive, budget, CHUNK, tolerance, state, None, None,
                                     c.damping, false);
        }
        let first = if budget < 2 { budget } else { (budget + 1) / 2 };
        let phase = graph.equilibrate(drive, first, CHUNK, tolerance, state, None, None, 0,
                                      c.fast)?;
        if phase.qualified() || phase.steps >= budget || !state_finite(&phase.state) {
            return Ok(phase);
        }
        let damped = graph.with_dt(graph.neuron.dt / 2.0);
        let following = damped.equilibrate(drive, budget - phase.steps, CHUNK, tolerance,
                                           Some(&phase.state), None, None, 0, false)?;
        let mut state = following.state;
        let residual = graph.check(drive, &mut state, None, None)?;
        Ok(Equilibrium {
            state,
            residual,
            steps: phase.steps + following.steps,
            tolerance,
            residual_checks: phase.residual_checks + following.residual_checks + 1,
            damping_halvings: 1,
            stagnation_checks: 0,
            row_sweeps: None,
        })
    }

    /// `_qualified(drive, state, operation=)`: the free answer within the budget, with one
    /// rescue on the damping ladder; its report is kept (`last_settlement`), and it is refused
    /// where a row does not settle.
    fn qualified(&mut self, drive: &Rows, state: Option<&State>, operation: &str)
                 -> Result<State, Error> {
        let rows = graph_rows(drive);
        let c = self.settle()?;
        let (budget, tolerance, damping) = (c.free_steps, c.tolerance, c.damping);
        let mut phase = self.equilibrate(&rows, state, budget, tolerance)?;
        let mut rescue = None;
        if budget > 0 && !phase.qualified() && state_finite(&phase.state) {
            let before = phase;
            let graph = self.graph()?;
            phase = graph.equilibrate(&rows, budget, CHUNK, tolerance, Some(&before.state), None,
                                      None, damping.max(1), false)?;
            rescue = Some(phase.steps);
            phase.steps += before.steps;
            phase.residual_checks += before.residual_checks;
            phase.stagnation_checks += before.stagnation_checks;
        }
        let qualified: Vec<bool> = phase.residual.iter().map(|&e| e <= phase.tolerance).collect();
        self.last_settlement = Some(Settlement {
            operation: OPERATIONS.iter().position(|o| *o == operation).unwrap_or(0) as i64,
            qualified: qualified.clone(),
            residual: phase.residual.clone(),
            steps: phase.steps,
            budget,
            residual_checks: phase.residual_checks,
            damping_halvings: phase.damping_halvings,
            stagnation_checks: phase.stagnation_checks,
            tolerance: phase.tolerance,
            rescue_steps: rescue.filter(|&r| r != 0),
            row_sweeps: phase.row_sweeps,
        });
        if !qualified.iter().all(|&q| q) {
            return Err(refused(&format!("{UNSETTLED} within its budget; no action issued")));
        }
        Ok(phase.state)
    }

    /// `_choices(state)`: the most active motor neuron of each motor slot, `(batch,)` with one
    /// slot and `(batch, slots)` with several.
    fn choices(&self, state: &State) -> Result<Labels, Error> {
        let learner = self.learner()?;
        let n = self.graph()?.n();
        let slots = learner.slot_count();
        if state.activation.len() != state.batch * n || self.motor.iter().any(|&k| k as usize >= n) {
            return Err(fault("a state holds every neuron of each stream"));
        }
        let mut data = Vec::with_capacity(state.batch * slots);
        for b in 0..state.batch {
            let out: Vec<f64> = self.motor.iter()
                .map(|&k| state.activation[b * n + k as usize]).collect();
            if slots > 1 {
                for (&offset, &size) in learner.slot_offsets.iter().zip(&learner.slot_sizes) {
                    let part = out.get(offset as usize..(offset + size) as usize)
                        .ok_or_else(|| fault("a motor slot outside the motor neurons"))?;
                    data.push(np::argmax(part) as i64);
                }
            } else {
                data.push(np::argmax(&out) as i64);
            }
        }
        let shape = if slots > 1 { vec![state.batch, slots] } else { vec![state.batch] };
        Ok(Labels { data, shape })
    }

    /// `_settled(x)`: the moment prepared, its drive read, the free answer from the streams'
    /// activity, and the residual the surprise reads.
    fn settled(&mut self, x: &Rows) -> Result<(Rows, State), Error> {
        self.prepare(x)?;
        let drive = self.moment_drive(x)?;
        let activity = self.activity();
        let free = self.qualified(&drive, activity.as_ref(), "act")?;
        if self.surprise.is_some() {
            self.read_surprise(x, &drive, activity.as_ref())?;
        }
        Ok((drive, free))
    }

    /// `_read_surprise`: the residual the moment's drive leaves on the carried state, read
    /// once a moment.
    fn read_surprise(&mut self, x: &Rows, drive: &Rows, carried: Option<&State>)
                     -> Result<(), Error> {
        if self.surprise.is_none() || self.surprise_private || held_same(&self.surprise_seen, x) {
            return Ok(());
        }
        if self.surprise_read.as_ref().is_some_and(|r| same(&r.x, x)) {
            return Ok(());
        }
        self.surprise_read = Some(self.residual_read(x, drive, carried, None)?);
        Ok(())
    }

    /// `_residual_read`: each unit's size of the equation a settle from `carried` under
    /// `drive` repairs, with the streams that carried a state (`rows`; every stream unless
    /// given); zeros, and no stream carried, where no state of the batch was carried.
    fn residual_read(&self, x: &Rows, drive: &Rows, carried: Option<&State>,
                     rows: Option<Vec<bool>>) -> Result<SurpriseRead, Error> {
        let size = self.surprise.as_ref().map_or(0, |s| s.size());
        let batch = x.rows;
        let carried = match carried {
            Some(c) if c.batch == batch => c,
            _ => return Ok(SurpriseRead { x: x.clone(), sizes: Rows::zeros(batch, size),
                                          rows: vec![false; batch] }),
        };
        let error = self.graph()?.residual_per_unit(&graph_rows(drive), carried, None, None)?;
        let cols = error.len().checked_div(batch).unwrap_or(0);
        let sizes = error.iter().map(|e| {
            let a = e.abs();
            if a.is_nan() { 0.0 } else if a == f64::INFINITY { f64::MAX } else { a }
        }).collect();
        Ok(SurpriseRead { x: x.clone(), sizes: Rows { rows: batch, cols, data: sizes },
                          rows: rows.unwrap_or_else(|| vec![true; batch]) })
    }

    /// `_surprised(x)`: the moment's surprise, once it is certain, and the focus drawn by it
    /// among the sensory neurons that have places, the map's cells and what a heard name
    /// brings back.
    fn surprised(&mut self, x: &Rows) -> Result<(), Error> {
        if self.surprise.is_none() || self.orienting.is_none() || self.surprise_private {
            return Ok(());
        }
        let read = self.surprise_read.take();
        let held = self.surprise.as_mut().unwrap();
        match read {
            Some(r) if same(&r.x, x) => {
                held.observe(&r.sizes.data, r.sizes.rows, true, Some(&r.rows))?;
            }
            _ if held_same(&self.surprise_seen, x) => return Ok(()),
            _ => {
                let size = held.size();
                held.observe(&vec![0.0; x.rows * size], x.rows, true, Some(&vec![false; x.rows]))?;
            }
        }
        self.surprise_seen = Some(x.clone());
        // each source's units, their places in one frame and their sense's code
        let mut sources: Vec<(Vec<f64>, Vec<f64>, i64)> = Vec::new();
        if let Some(at) = &self.places {
            let held = self.surprise.as_ref().unwrap();
            let first = held.last.get(..held.size()).ok_or_else(|| fault("the surprise"))?;
            let mut values = Vec::with_capacity(self.sensory.len());
            for &k in &self.sensory {
                values.push(*first.get(k as usize).ok_or_else(|| fault("the surprise"))?);
            }
            sources.push((values, at.data.clone(), FROM_SENSES));
        }
        if let Some(space) = &self.space {
            if let Some(mapped) = &space.surprise {
                let first = mapped.last.get(..mapped.size())
                    .ok_or_else(|| fault("the map's surprise"))?;
                let places = space.centers().iter().flat_map(|c| c.iter().copied()).collect();
                sources.push((first.to_vec(), places, FROM_MAP));
            }
        }
        if let Some((salience, at)) = self.bound_named(x)? {
            sources.push((salience, at, FROM_NAMED));
        }
        if sources.is_empty() {
            return Ok(());
        }
        let (mut surprise, mut places, mut sense) = (Vec::new(), Vec::new(), Vec::new());
        let mut frame = None;
        for (values, at, code) in sources {
            if values.is_empty() || at.len() % values.len() != 0 {
                return Err(refused("the places of a sense hold one place a unit"));
            }
            let width = at.len() / values.len();
            if *frame.get_or_insert(width) != width {
                return Err(refused("the senses' places share one frame: the same coordinates \
                                    each"));
            }
            sense.extend(std::iter::repeat(code).take(values.len()));
            surprise.extend(values);
            places.extend(at);
        }
        self.orienting.as_mut().unwrap().attend(&surprise, &places, frame.unwrap_or(2), &sense)?;
        Ok(())
    }

    /// `_bound_named(x)`: the salience a heard name gives each thing on the map, and their
    /// places; None where it gives none.
    fn bound_named(&mut self, x: &Rows) -> Result<Option<(Vec<f64>, Vec<f64>)>, Error> {
        let heard = match (&self.bound, &self.space) {
            (Some(b), Some(_)) => match b.heard {
                Some(h) => (b.fields[h].first, b.fields[h].last),
                None => return Ok(None),
            },
            _ => return Ok(None),
        };
        let rows = self.given_rows(x);
        let row = rows.row(0).to_vec();
        let mut code = None;
        if row[heard.0..heard.1].iter().any(|&v| v != 0.0) {
            let mut alone = Rows::zeros(1, row.len());
            alone.data[heard.0..heard.1].copy_from_slice(&row[heard.0..heard.1]);
            code = Some(self.bound_keyed(&alone)?.data);
        }
        let bound = self.bound.as_ref().unwrap();
        let back = bound.named(&row, code.as_deref())?;
        if back.is_empty() {
            return Ok(None);
        }
        let template: Vec<(String, Vec<f64>)> = back.into_iter()
            .map(|(f, part)| (bound.fields[f].name.clone(), part)).collect();
        let space = self.space.as_mut().unwrap();
        let count = space.count();
        let things: Vec<_> = space.things()?.into_iter()
            .filter(|t| t.place.is_some() && t.pieces.iter().any(|p| !p.is_empty()))
            .collect();
        if things.is_empty() {
            return Ok(None);
        }
        let mut read = Vec::with_capacity(things.len());
        for thing in &things {
            let mut cells = vec![false; count];
            for piece in &thing.pieces {
                for &c in piece {
                    *cells.get_mut(c).ok_or_else(|| fault("a thing's cells"))? = true;
                }
            }
            let whole = space.thing_at(None, None, Some(&cells), [0.0, 0.0], 0.0)?;
            let mut codes = Vec::new();
            if let Some(whole) = whole {
                let mut at = 0;
                for (name, &(a, b)) in self.map_values.iter().zip(&space.groups) {
                    codes.push((name.clone(), whole.values[at..at + (b - a)].to_vec()));
                    at += b - a;
                }
            }
            read.push(codes);
        }
        let salience = Bound::salience(&template, &read);
        if !salience.iter().any(|&s| s != 0.0) {
            return Ok(None);
        }
        let places = things.iter().flat_map(|t| t.place.unwrap()).collect();
        Ok(Some((salience, places)))
    }

    /// `_moment_surprise(rows, memory)`: the moment's surprise per stream in tellings, for a
    /// memory whose records take it (`strength`); None where the signal holds other streams
    /// than the moment's.
    fn moment_surprise(&self, rows: usize, strength: bool) -> Option<Vec<f64>> {
        if !strength {
            return None;
        }
        let told = self.surprise.as_ref()?.moment();
        if told.len() != rows || !all_finite(&told) {
            return None;
        }
        Some(told.iter().map(|&t| np::expm1(np::clip(t, 0.0, 50.0))).collect())
    }

    /// `_episode_reach()`: the most moments a replayed episode holds, its taught moment among
    /// them.
    fn episode_reach(&self) -> i64 {
        self.recall.as_ref().map_or(EPISODE_REACH as i64, |r| r.config.capacity)
    }

    /// `_hear_episode(x)`: the moment the streams heard joins the bound records and, with
    /// rehearsal, their episodes, the latest moments a replay reaches kept.
    fn hear_episode(&mut self, x: &Rows, acted: bool) -> Result<(), Error> {
        if self.bound.is_some() && !self.surprise_private {
            self.bound_hear(x, acted)?;
        }
        if self.learner()?.config.rehearsal == 0.0 {
            if !self.episode_moments.is_empty() {
                self.episode_moments.clear();
                self.episode_told = Vec::new();
            }
            return Ok(());
        }
        if self.episode_told.len() != x.rows {
            self.episode_moments.clear();
            self.episode_told = vec![0; x.rows];
        }
        self.episode_moments.push(x.clone());
        let excess = self.episode_moments.len() as i64 - (self.episode_reach() - 1);
        if excess > 0 {
            let excess = (excess as usize).min(self.episode_moments.len());
            self.episode_moments.drain(..excess);
        }
        self.episode_told.iter_mut().for_each(|t| *t += 1);
        Ok(())
    }

    /// `_episodes(x)`: each stream's episode up to the moment `x` it is taught on, the moments
    /// it heard since its episode began and then `x`, a row per moment.
    fn episodes(&self, x: &Rows) -> Vec<Rows> {
        let heard: &[Rows] = if self.episode_told.len() == x.rows {
            &self.episode_moments
        } else {
            &[]
        };
        (0..x.rows).map(|row| {
            let count = if heard.is_empty() { 0 } else {
                (self.episode_told[row].max(0) as usize).min(heard.len())
            };
            let mut data = Vec::with_capacity((count + 1) * x.cols);
            for moment in &heard[heard.len() - count..] {
                data.extend_from_slice(moment.row(row));
            }
            data.extend_from_slice(x.row(row));
            Rows { rows: count + 1, cols: x.cols, data }
        }).collect()
    }
}

/// `_matched_slots(answer, labels)`: the slots, over every row, the answer gives as the labels
/// show; zero for labels of another shape than the answer.
fn matched_slots(answer: &Labels, labels: &Labels) -> f64 {
    if answer.shape != labels.shape {
        return 0.0;
    }
    answer.data.iter().zip(&labels.data).filter(|(a, b)| a == b).count() as f64
}

/// A report's readings by name, as a call gives them back.
fn put_readings(report: &Readings, prefix: &str, out: &mut Named) {
    for (name, value) in report {
        out.put(&format!("{prefix}{name}"), Array::scalar_f64(*value));
    }
}

impl Brain {
    // -- the act of a moment (`_choose`) and what it leaves for its outcome

    /// `_drawn(greedy, temperature)`: how an act is drawn, per motor slot: the temperature of
    /// a sampled act (the learner's unless one is given), zero for a best guess.
    fn drawn(&self, greedy: bool, temperature: Option<&Heat>) -> Result<Vec<f64>, Error> {
        let slots = self.slots();
        if greedy {
            return Ok(vec![0.0; slots]);
        }
        Ok(match self.actor()?.heat(self.learner()?, temperature)? {
            Heat::One(t) => vec![t; slots],
            Heat::Each(each) => each,
        })
    }

    /// `_given(state, action, heat)`: the share of the brain's acts on a settled `state` that
    /// give each motor slot the choice `action` gives it, per row and slot, shaped as the acts
    /// are, for acts drawn as `heat` says (one row of the slots for every row, or a row each):
    /// the probability the policy gives the slot's choice at the slot's temperature; for a
    /// best guess (a heat of zero) one where the greedy choice in the slot is the act's.
    fn given_shares(&self, state: &State, action: &Labels, heat: &Rows, vote: Option<&Rows>)
                    -> Result<F, Error> {
        let (learner, actor) = (self.learner()?, self.actor()?);
        let slots = learner.slot_count();
        let rows = action.shape.first().copied().unwrap_or(0);
        if action.data.len() != rows * slots || heat.cols != slots
            || (heat.rows != rows && heat.rows != 1) || state.batch != rows
        {
            return Err(fault("an act's choices, its heat and its state hold a row a stream"));
        }
        let drawn = |r: usize| heat.row(if heat.rows == 1 { 0 } else { r });
        let sampled: Vec<bool> = (0..rows).map(|r| drawn(r).iter().all(|&h| h > 0.0)).collect();
        let mut given = vec![0.0; rows * slots];
        let bias = vote.map(graph_rows);
        if sampled.iter().any(|&s| !s) {
            let best = self.greedy_with(state, vote)?;
            for (share, (b, a)) in given.iter_mut().zip(best.data.iter().zip(&action.data)) {
                *share = if b == a { 1.0 } else { 0.0 };
            }
        }
        let mut read: Vec<&[f64]> = Vec::new();
        for r in 0..rows {
            if !sampled[r] || read.contains(&drawn(r)) {
                continue;
            }
            read.push(drawn(r));
            let (p, _) = actor.probabilities(learner, state,
                                             Some(&Heat::Each(drawn(r).to_vec())),
                                             bias.as_ref())?;
            let width = p.len().checked_div(rows * slots).unwrap_or(0);
            for at in (0..rows).filter(|&at| sampled[at] && drawn(at) == drawn(r)) {
                for s in 0..slots {
                    let choice = usize::try_from(action.data[at * slots + s]).ok()
                        .filter(|&c| c < width)
                        .ok_or_else(|| fault("an act's choice outside its motor slot"))?;
                    given[at * slots + s] = p[(at * slots + s) * width + choice];
                }
            }
        }
        let shape = if slots == 1 { vec![rows] } else { vec![rows, slots] };
        Ok(F { shape, v: given })
    }

    /// The brain's complete greedy choice on a settled state (`_greedy`): with an episodic
    /// `vote` the most probable action of each slot with the vote joined to the readout,
    /// without one the readout's most active motor neuron of each slot (`_choices`).
    fn greedy_with(&self, state: &State, vote: Option<&Rows>) -> Result<Labels, Error> {
        let Some(vote) = vote else { return self.choices(state) };
        let (p, shape) = self.actor()?.probabilities(self.learner()?, state, None,
                                                     Some(&graph_rows(vote)))?;
        let width = *shape.last().ok_or_else(|| fault("a shape"))?;
        let data: Vec<i64> = p.chunks(width.max(1)).map(|row| np::argmax(row) as i64).collect();
        let out = if shape.len() == 3 { vec![shape[0], shape[1]] } else { vec![shape[0]] };
        Ok(Labels { data, shape: out })
    }

    /// The episodic records' vote for the observation code `code` under the decision's own
    /// key (`_greedy`'s read): None for a brain without the records.
    fn vote_of(&self, code: &Rows) -> Result<Option<Rows>, Error> {
        let (Some(records), Some(place)) = (&self.episodic, &self.hippocampus) else {
            return Ok(None);
        };
        let key = records.key(code)?;
        Ok(Some(records.vote(place, code, Some(&key))?))
    }

    /// `_scored(reads, action, bias, greedy, temperature)`: what the act just issued says of
    /// each read of the episodic records (`EpisodicRecords.chose`), under the policy that drew
    /// it and at the scale of the actor's own eligibility: the learner's temperature, or a
    /// colder one the act was drawn at, over the temperature of each slot.
    fn scored(&mut self, reads: &[Rows], action: &Labels, bias: &Rows, greedy: bool,
              temperature: Option<&Heat>) -> Result<(), Error> {
        let learned = self.episodic.as_ref().is_some_and(|r| r.trust.is_some());
        if greedy || !learned {
            return self.episodic.as_mut().unwrap().chose(reads, action, None, None);
        }
        let heat = self.drawn(false, temperature)?;
        let coldest = heat.iter().copied().fold(f64::INFINITY, |m, h| if h < m { h } else { m });
        let own = self.learner()?.config.temperature;
        let base = if coldest < own { coldest } else { own };
        let weight: Vec<f64> = heat.iter().map(|h| base / h).collect();
        let actor = self.actor()?;
        let state = actor.free.as_ref().ok_or_else(|| fault("the actor holds no state"))?;
        let (p, shape) = actor.probabilities(self.learner()?, state, temperature,
                                             Some(&graph_rows(bias)))?;
        self.episodic.as_mut().unwrap().chose(reads, action, Some((&p, &shape)), Some(&weight))
    }

    /// How far each stream's act was the brain's best guess: the chosen action's probability
    /// under its own policy with the vote `bias`, without the heat of exploration, over the
    /// most probable action's, averaged over the slots, at most one.
    fn guessed(&self, action: &Labels, bias: &Rows) -> Result<Vec<f64>, Error> {
        let actor = self.actor()?;
        let state = actor.free.as_ref().ok_or_else(|| fault("the actor holds no state"))?;
        let (p, shape) = actor.probabilities(self.learner()?, state, None,
                                             Some(&graph_rows(bias)))?;
        let width = *shape.last().ok_or_else(|| fault("a shape"))?;
        let rows = shape[0];
        let slots = if shape.len() == 3 { shape[1] } else { 1 };
        if action.data.len() != rows * slots {
            return Err(fault("an act's choices hold a row a stream"));
        }
        let mut out = Vec::with_capacity(rows);
        for r in 0..rows {
            let shares: Vec<f64> = (0..slots).map(|s| {
                let row = &p[(r * slots + s) * width..(r * slots + s + 1) * width];
                let at = action.data[r * slots + s] as usize;
                row.get(at).copied().unwrap_or(f64::NAN) / np::maximum(np::max(row), 1e-12)
            }).collect();
            let guess = if shape.len() == 3 { np::mean(&shares) } else { shares[0] };
            out.push(np::minimum(guess, 1.0));
        }
        Ok(out)
    }

    /// `_whole(rows)`: the shares of a best guess on its own settle, one in every slot.
    fn whole(&self, rows: usize) -> F {
        let slots = self.slots();
        let shape = if slots == 1 { vec![rows] } else { vec![rows, slots] };
        F { shape, v: vec![1.0; rows * slots] }
    }

    /// `_decided(action, decided)`: the labels of a consolidation lesson: the act's choice in
    /// each motor slot the read decided, and with several slots `OPEN` in the others.
    fn decided(&self, action: &Labels, decided: &[bool]) -> Labels {
        let slots = self.slots();
        if slots == 1 {
            return action.clone();
        }
        let rows = action.shape.first().copied().unwrap_or(0);
        let data = action.data.iter().zip(decided).map(|(&a, &d)| if d { a } else { OPEN })
            .collect();
        Labels { data, shape: vec![rows, slots] }
    }

    /// `_choose(x, drive, free, greedy=, temperature=)`: the action of a qualified free state
    /// is issued and the stream advances to it: the actor reads the state, the moment's
    /// surprise is observed before the memories write, the act is drawn, and the working
    /// trace, the heard history, the recall memory's slots and the episode move on. The
    /// action per stream, `(streams,)` with one motor slot and `(streams, slots)` with several.
    fn choose(&mut self, x: &Rows, drive: &Rows, free: State, greedy: bool,
              temperature: Option<&Heat>) -> Result<Labels, Error> {
        let generation = self.graph()?.generation;
        let settled = free.clone();
        {
            let actor = self.actor_mut()?;
            actor.free = Some(free);
            actor.free_generation = Some(generation);
            actor.drive = Some(graph_rows(drive));
        }
        // the actor's state is this moment's: an action issued before it awaits no outcome
        self.lived = None;
        // with a consolidating recall memory: the moment as the brain has it without the read
        self.quiet = match &self.recall {
            Some(recall) if recall.config.consolidation != 0.0 => {
                let quiet = recall.silenced(sheet(drive))?;
                Some(Rows { rows: drive.rows, cols: drive.cols, data: quiet.v })
            }
            _ => None,
        };
        self.heat = if self.quiet.is_some() { Some(self.drawn(greedy, temperature)?) } else { None };
        self.gave = None;
        self.quiet_vote = None;
        self.prepared = None;
        if self.surprise.is_some() {
            self.surprised(x)?;  // before the memories write: they read the moment's surprise
        }
        let code = self.coded(x)?;
        // the episodic records' vote, read under the decision's own key before the decision
        // moves the stream's temporal context on: it joins the readout before each slot's
        // softmax
        let voted = match (&self.episodic, &self.hippocampus) {
            (Some(records), Some(place)) => {
                let key = records.key(&code)?;
                let reads = records.reads(place, &code, Some(&key))?;
                let bias = records.weigh(&reads);
                Some((key, reads, bias))
            }
            _ => None,
        };
        let bias = voted.as_ref().map(|(_, _, bias)| graph_rows(bias));
        self.hearing_in()?;
        let (data, shape) = {
            let Brain { basal_ganglia, learner, brain, recall, hearing, .. } = self;
            let actor = basal_ganglia.as_mut().ok_or_else(|| fault("the brain holds no actor"))?;
            let learner = learner.as_ref().ok_or_else(|| fault("the brain holds no learner"))?;
            let graph = brain.as_ref().ok_or_else(|| fault("the brain holds no graph"))?;
            actor.act_held(learner, graph, recall.as_mut(), hearing.as_ref(), &graph_rows(drive),
                           greedy, temperature, bias.as_ref())?
        };
        let action = Labels { data, shape };
        if let Some((_, reads, bias)) = &voted {
            self.scored(reads, &action, bias, greedy, temperature)?;
        }
        if let Some(heat) = self.heat.clone() {
            // how often the brain gives this act on this moment, the vote held with it
            self.quiet_vote = voted.as_ref().map(|(_, _, bias)| bias.clone());
            let rows = action.shape.first().copied().unwrap_or(0);
            self.gave = Some(if greedy {
                self.whole(rows)
            } else {
                self.given_shares(&settled, &action, &Rows { rows: 1, cols: heat.len(), data: heat },
                                  self.quiet_vote.as_ref())?
            });
        }
        let state = self.actor()?.free.as_ref().map(activation);
        if let (Some(memory), Some(state)) = (self.working_memory.as_mut(), &state) {
            memory.update(state)?;
        }
        if let Some(history) = self.history.as_mut() {
            history.hear(if self.coded_cortex { &code } else { x })?;
        }
        if let Some(strength) = self.recall.as_ref().map(|r| r.config.strength) {
            let surprise = self.moment_surprise(x.rows, strength);
            self.recall.as_mut().unwrap().witness_surprised(
                sheet(&code), sheet(&activation(&settled)), surprise.as_deref())?;
        }
        self.hear_episode(x, true)?;
        if let Some((key, _, bias)) = voted {
            // what the stream did joins its temporal context after what it saw, and with
            // replay the decision its path, with how far it was the brain's best guess
            let steps = self.episodic.as_ref().map_or(0, |r| r.steps);
            let guess = if steps != 0 { Some(self.guessed(&action, &bias)?) } else { None };
            self.episodic.as_mut().unwrap().decide(&code, Some(&key), &action, guess.as_deref())?;
        }
        self.moment = (!greedy).then(|| (x.clone(), action.clone()));
        if let Some(recall) = self.recall.as_mut() {
            recall.mark(!greedy);  // with importance, the read the outcome will pay
        }
        if !self.surprise_private {
            self.surprise_seen = None;  // the stream has moved on
        }
        Ok(action)
    }

    // -- a lesson (`lesson`, `_teach`) and its rehearsal (`_rehearse`, `_replayed`)

    /// `lesson(observations, labels)`: the labels of the present observations taught without
    /// acting on them, a row per stream; the teaching report. Refused before anything of the
    /// parameters changes: labels that do not fit, another batch than the live streams', a
    /// sampled action that awaits its outcome.
    pub fn lesson(&mut self, args: &Named) -> Result<Readings, Error> {
        let began = self.recall.as_mut().is_some_and(|r| r.enter());
        let found = self.lesson_given(args);
        if began {
            if let Some(recall) = self.recall.as_mut() {
                recall.leave();
            }
        }
        found
    }

    fn lesson_given(&mut self, args: &Named) -> Result<Readings, Error> {
        let x = self.observations(args, true)?;
        // the rows the episodic records keep a demonstration of: all of them, none
        // (`record_demo=False`) or a flag for each row
        let mut record: Option<Vec<bool>> = None;
        if args.has("record_demo.rows") {
            let fits = args.bools("record_demo.rows").is_ok()
                && args.shape("record_demo.rows")? == [x.rows];
            if !fits {
                return Err(refused("record_demo must be a boolean or one boolean per \
                                    observation"));
            }
            record = Some(args.bools("record_demo.rows")?);
        } else if args.has("record_demo") && !flag(args, "record_demo")? {
            record = Some(vec![false; x.rows]);
        }
        let rehearsal = self.learner()?.config.rehearsal;
        if args.has("labels") == args.has("targets") {
            return Err(refused("a lesson takes labels or targets, one of the two"));
        }
        let mut labels = None;
        let mut unheld = None;
        if args.has("labels") {
            let given = self.learner()?.labels(&labels_of(args, "labels")?, true)?;
            if given.shape.first() != Some(&x.rows) {
                return Err(refused("labels must match the observation batch"));
            }
            let recorded = self.episodic.as_ref().is_some_and(|r| r.demonstrations != 0.0);
            if recorded && given.shape.len() == 2 && given.data.iter().any(|&l| l < 0) {
                let each = given.shape[1];
                let open = (0..x.rows).any(|r| {
                    record.as_ref().is_none_or(|k| k[r])
                        && given.data[r * each..(r + 1) * each].iter().any(|&l| l < 0)
                });
                if open {
                    return Err(refused("the episodic records keep a shown action's every slot; \
                                        label every slot of a brain with an episodic memory"));
                }
            }
            labels = Some(given);
        } else {
            let shape = args.shape("targets")?;
            let p = args.f64s("targets")
                .map_err(|_| refused("target probabilities must be finite and nonnegative"))?;
            if shape.len() != 2 {
                return Err(refused("targets must have shape (batch, outputs): one probability \
                                    per output neuron"));
            }
            self.learner()?.soft_targets(&p, shape[0], shape[1])?;
            if shape[0] != x.rows {
                return Err(refused("targets must match the observation batch"));
            }
            if rehearsal != 0.0 {
                return Err(refused("learning_rehearsal replays the labels of lessons; teach \
                                    targets to a brain without it"));
            }
            unheld = Some("lesson of targets");
        }
        if args.has("weights") {
            let why = "weights must be one finite nonnegative number per row";
            let weights = args.f64s("weights").map_err(|_| refused(why))?;
            if args.shape("weights")? != [x.rows] || !weights.iter().all(|w| w.is_finite() && *w >= 0.0) {
                return Err(refused(why));
            }
            if !weights.iter().all(|&w| w == 1.0) {
                if rehearsal != 0.0 {
                    return Err(refused("learning_rehearsal replays its rows at weight one; \
                                        weigh the lessons of a brain without it"));
                }
                unheld = unheld.or(Some("lesson of weights"));
            }
        }
        let actor = self.actor()?;
        if actor.free.as_ref().is_some_and(|f| f.batch != x.rows) {
            return Err(refused("lesson batch must match the live streams; reset for new streams"));
        }
        if actor.pending.is_some() {
            return Err(refused("a sampled action awaits its outcome; report it with step or \
                                learn first"));
        }
        if let Some(what) = unheld {
            return Err(unported(what));
        }
        let labels = labels.ok_or_else(|| fault("a lesson of labels"))?;
        self.last_learning.clear();
        let coded = self.coded.clone();
        let found = self.teach(&x, &labels, false, record.as_deref());
        if found.is_err() {
            self.coded = coded;  // a refused lesson leaves the moment's code as it was
        }
        found
    }

    /// The carried gains' lesson (`Hearing.learn`) at a lesson's taught rows: every route's
    /// gain stepped on the mean over those rows of the contrast of the two nudged phases
    /// (`plus`, `minus`, a row per taught row) over their span, `2 beta`.
    fn hearing_lesson(&mut self, plus: &State, minus: &State, taught: Option<&[bool]>)
                      -> Result<(), Error> {
        if self.hearing.is_none() {
            return Ok(());
        }
        self.hearing_in()?;
        let beta = self.learner()?.config.beta;
        let n = self.graph()?.n();
        let Brain { hearing, brain, .. } = self;
        let (hearing, graph) = (hearing.as_mut().unwrap(), brain.as_ref().unwrap());
        hearing.compiled_moment = false;
        if hearing.routes.is_empty() {
            return Ok(());
        }
        if plus.batch != minus.batch || plus.activation.len() != plus.batch * n
            || minus.activation.len() != minus.batch * n
        {
            return Err(fault("a lesson's two nudged phases hold the same rows"));
        }
        let heard = HeardGraph { weights: std::borrow::Cow::Borrowed(graph.weights()),
                                 efficacy: true, parallel: graph.parallel_synapses(),
                                 device: false };
        let rows = |s: &State| Rows { rows: s.batch, cols: n, data: s.activation.clone() };
        let (plus, minus) = (rows(plus), rows(minus));
        let learned = Learned { plus: &plus, minus: &minus, one_sided: false, taught };
        hearing.learn(Some(&learned), beta, &heard)?;
        self.hearing_out()
    }

    /// `_teach(x, labels, replayed=)`: the moment's drive as an act reads it; under the
    /// learner's surprise rule the brain's own answer on the settle its act reads, warm from
    /// the stream (a row that answer gives as shown is no surprise); the learner's step from
    /// the stream's activity; then the recall memory's address lesson and the carried gains'
    /// on its phases, and, for a lesson that is no replay, the rehearsal of earlier lessons'
    /// rows. The teaching report, which `last_learning` takes with `demonstration_` before
    /// each name.
    fn teach(&mut self, x: &Rows, labels: &Labels, replayed: bool, record: Option<&[bool]>)
             -> Result<Readings, Error> {
        let batch = x.rows;
        self.prepare(x)?;
        let drive = self.moment_drive(x)?;
        let activity = self.activity();
        // the place key and the decision's own key the lesson is shown under
        let shown_under = match self.episodic.is_some() {
            true => {
                let code = self.coded(x)?;
                let key = self.episodic.as_ref().unwrap().key(&code)?;
                Some((code, key))
            }
            false => None,
        };
        let mut answer = None;
        let mut matched = 0.0;
        if self.learner()?.config.surprise {
            let judged = self.qualified(&drive, activity.as_ref(), "act")?;
            // the brain's own answer, with the episodic vote under the decision's own key
            let vote = match (&shown_under, &self.episodic, &self.hippocampus) {
                (Some((code, key)), Some(records), Some(place)) =>
                    Some(records.vote(place, code, Some(key))?),
                _ => None,
            };
            let found = self.greedy_with(&judged, vote.as_ref())?;
            matched = matched_slots(&found, labels);
            answer = Some(found);
        }
        let rows = graph_rows(&drive);
        let stepped = {
            let Brain { learner, brain, .. } = self;
            let learner = learner.as_mut().ok_or_else(|| fault("the brain holds no learner"))?;
            let graph = brain.as_mut().ok_or_else(|| fault("the brain holds no graph"))?;
            learner.step(graph, &rows, Some(labels), activity.as_ref(), None, answer.as_ref(),
                         None)?
        };
        let mut teaching: Readings = stepped.report.clone();
        let n = self.graph()?.n();
        // the two nudged phases, where the lesson ran them
        let phases = match (&stepped.nudged, &stepped.opposite) {
            (Some(nudged), Some(opposite)) => Some((nudged, opposite)),
            _ => None,
        };
        if let Some(recall) = self.recall.as_mut() {
            let weights = self.brain.as_ref().unwrap().weights();
            let moved = |s: &State| F { shape: vec![s.batch, n], v: s.activation.clone() };
            let lesson = recall.lesson(weights, phases.map(|(p, m)| (moved(p), moved(m))),
                                       stepped.taught.as_deref(), None)?;
            put(&mut teaching, "address_rows", lesson.address_rows);
            put(&mut teaching, "address_error", lesson.address_error);
            put(&mut teaching, "address_refused", lesson.address_refused);
            if let Some((rows, refused)) = lesson.position {
                put(&mut teaching, "position_rows", rows);
                put(&mut teaching, "position_refused", refused);
            }
        }
        if let Some((nudged, opposite)) = phases {
            self.hearing_lesson(nudged, opposite, stepped.taught.as_deref())?;
            let Brain { learner, brain, .. } = self;
            let credit = learner.as_mut().unwrap().scheduled_credit(brain.as_mut().unwrap(), &rows)?;
            for (name, value) in credit {
                put(&mut teaching, &name, value);
            }
        } else if let Some(hearing) = self.hearing.as_mut() {
            hearing.compiled_moment = false;
        }
        put(&mut teaching, "agreed_slots", matched);
        for (name, value) in &teaching {
            put(&mut self.last_learning, &format!("demonstration_{name}"), *value);
        }
        // the episodic records keep the shown action for the situation it was shown in, under
        // the observation code: the rows the lesson taught, and of them those it records
        if let Some((code, key)) = shown_under.filter(|_| !replayed) {
            let mut shown = stepped.taught.clone().unwrap_or_else(|| vec![true; batch]);
            if let Some(record) = record {
                for (s, r) in shown.iter_mut().zip(record) {
                    *s &= *r;
                }
            }
            let value = self.episodic.as_ref().unwrap().demonstrations;
            if value != 0.0 && shown.iter().any(|&s| s) {
                let (factor, maturity) = (self.factor(), self.hippocampus_maturity);
                let Brain { episodic, hippocampus, .. } = self;
                let place = hippocampus.as_mut().ok_or_else(|| fault("no place records"))?;
                if maturity {
                    place.maturity = factor;
                }
                episodic.as_mut().unwrap().remember(place, &code, Some(&key), labels,
                                                    &vec![value; batch], &shown, None)?;
            }
        }
        self.prepared = None;
        self.actor_mut()?.drive = None;
        if !replayed {
            if let Some(rehearsed) = self.rehearse(x, labels)? {
                for (name, value) in rehearsed {
                    put(&mut self.last_learning, &format!("rehearsal_{name}"), value);
                }
            }
        }
        put(&mut self.last_learning, "demonstrations", batch as f64);
        Ok(teaching)
    }

    /// `_trim_episodes()`: the rehearsal's reservoir cut to `rehearsal_capacity`.
    fn trim_episodes(&mut self) -> Result<(), Error> {
        let kept = self.rehearsal_moments.len();
        let capacity = self.learner()?.config.rehearsal_capacity;
        let index = reservoir_cut(self.rehearsal_seen, kept, capacity);
        if index.len() != kept {
            self.rehearsal_moments = index.iter().map(|&r| self.rehearsal_moments[r].clone())
                .collect();
            self.rehearsal_labels = take_labels(&self.rehearsal_labels, &index);
        }
        Ok(())
    }

    /// The rows `count` draws take of the reservoir, each with its episode, and their labels;
    /// the draws are counted.
    fn drawn_rows(&mut self, count: i64) -> (Vec<Rows>, Labels) {
        let index = reservoir_draws(self.rehearsal_draws, count, self.rehearsal_moments.len());
        self.rehearsal_draws += count;
        (index.iter().map(|&r| self.rehearsal_moments[r].clone()).collect(),
         take_labels(&self.rehearsal_labels, &index))
    }

    /// `_rehearse(x, labels)`: after a lesson, with `rehearsal` above zero: that many times the
    /// lesson's rows (at least one), drawn from the reservoir of earlier lessons' rows, are
    /// replayed; then this lesson's rows, each with its episode, join the reservoir. The
    /// replay's report, or None at a rate of zero or before any row is kept.
    fn rehearse(&mut self, x: &Rows, labels: &Labels) -> Result<Option<Readings>, Error> {
        let (rate, capacity) = {
            let c = &self.learner()?.config;
            (c.rehearsal, c.rehearsal_capacity)
        };
        if rate == 0.0 {
            return Ok(None);
        }
        let episodes = self.episodes(x);
        self.trim_episodes()?;
        let mut report = None;
        if !self.rehearsal_moments.is_empty() {
            let count = ((rate * x.rows as f64).round_ties_even() as i64).max(1);
            let (moments, taught) = self.drawn_rows(count);
            report = Some(self.replayed(&moments, &taught)?);
        }
        let each = width(&self.rehearsal_labels.shape);
        if width(&labels.shape) != each || labels.data.len() != x.rows * each {
            return Err(fault("a lesson's labels and the reservoir's hold the same slots"));
        }
        for (row, episode) in episodes.into_iter().enumerate() {
            let kept = self.rehearsal_moments.len();
            let slot = reservoir_slot(self.rehearsal_seen, kept, capacity);
            self.rehearsal_seen += 1;
            let shown = &labels.data[row * each..(row + 1) * each];
            match slot {
                Some(slot) if slot == kept => {
                    self.rehearsal_moments.push(episode);
                    self.rehearsal_labels.data.extend_from_slice(shown);
                }
                Some(slot) => {
                    self.rehearsal_moments[slot] = episode;
                    self.rehearsal_labels.data[slot * each..(slot + 1) * each]
                        .copy_from_slice(shown);
                }
                None => {}
            }
        }
        if let Some(first) = self.rehearsal_labels.shape.first_mut() {
            *first = self.rehearsal_moments.len();
        }
        Ok(report)
    }

    /// `_replayed(moments, labels)`: kept lesson rows replayed, `moments` each its episode up to
    /// its taught moment: the rows of equally long episodes together on fresh streams, which
    /// hear each moment before the last as a greedy act hears it and are taught at the last.
    /// Every stream then returns to the state it was in. A refused settle ends the replay; what
    /// it taught before stays, and the report says so (`refused`).
    fn replayed(&mut self, moments: &[Rows], labels: &Labels) -> Result<Readings, Error> {
        let mut report: Readings = Vec::new();
        for name in ["rows", "moments"].iter().chain(&PRESENTATIONS) {
            put(&mut report, name, 0.0);
        }
        let held = self.streams()?;
        let private = std::mem::replace(&mut self.surprise_private, true);
        let found = self.replay(moments, labels, &mut report);
        self.surprise_private = private;
        self.resume(held)?;
        match found {
            Ok(()) => {}
            Err(e) if unsettled(&e) => put(&mut report, "refused", 1.0),
            Err(e) => return Err(e),
        }
        Ok(report)
    }

    fn replay(&mut self, moments: &[Rows], labels: &Labels, report: &mut Readings)
              -> Result<(), Error> {
        let lengths: Vec<usize> = moments.iter().map(|m| m.rows).collect();
        let mut seen: Vec<usize> = Vec::new();
        for &length in &lengths {
            if !seen.contains(&length) {
                seen.push(length);
            }
        }
        // the moment `m` of the rows' episodes, a row per replayed row
        let moment = |rows: &[usize], m: usize| -> Rows {
            let cols = moments[rows[0]].cols;
            let mut data = Vec::with_capacity(rows.len() * cols);
            for &row in rows {
                data.extend_from_slice(moments[row].row(m));
            }
            Rows { rows: rows.len(), cols, data }
        };
        for length in seen {
            if length == 0 {
                return Err(fault("a kept episode holds its taught moment"));
            }
            let rows: Vec<usize> = (0..lengths.len()).filter(|&r| lengths[r] == length).collect();
            self.reset()?;
            for m in 0..length - 1 {
                let x = moment(&rows, m);
                let (drive, free) = self.settled(&x)?;
                self.choose(&x, &drive, free, true, None)?;
            }
            let taught = self.teach(&moment(&rows, length - 1), &take_labels(labels, &rows), true,
                                    None)?;
            put(report, "rows", reading(report, "rows") + rows.len() as f64);
            put(report, "moments", reading(report, "moments") + (rows.len() * length) as f64);
            for name in PRESENTATIONS {
                put(report, name, reading(report, name) + reading(&taught, name));
            }
        }
        Ok(())
    }

    /// `_streams()`: every stream's state, for `resume` after a replay. The actor's stream
    /// attributes are taken, which leaves the actor as `reset` leaves it.
    fn streams(&mut self) -> Result<Streams, Error> {
        let surprise = match (&self.surprise, &self.orienting) {
            (Some(surprise), Some(orienting)) => Some((
                surprise.last.clone(), surprise.streams, self.surprise_read.clone(),
                self.surprise_seen.clone(), orienting.streams())),
            _ => None,
        };
        let working = self.working_memory.as_ref()
            .map(|t| (t.trace.clone(), t.last.clone(), t.cold.clone()));
        let history = self.history.as_ref().map(|h| h.trace.clone());
        let recall = self.recall.as_ref().map(|r| (r.snapshot(), r.reading(), r.writes));
        let actor = self.actor_mut()?.streams();
        Ok(Streams {
            actor,
            working,
            history,
            recall,
            moment: self.moment.clone(),
            quiet: self.quiet.clone(),
            heat: self.heat.clone(),
            gave: self.gave.clone(),
            quiet_vote: self.quiet_vote.clone(),
            episodic: self.episodic.clone(),
            coded: self.coded.clone(),
            prepared: self.prepared.clone(),
            last_learning: self.last_learning.clone(),
            last_settlement: self.last_settlement.clone(),
            lived: self.lived.clone(),
            last_arousal: self.last_arousal.clone(),
            episode_moments: self.episode_moments.clone(),
            episode_told: self.episode_told.clone(),
            surprise,
        })
    }

    /// `_resume(held)`: every stream returns to the state `streams` held.
    fn resume(&mut self, held: Streams) -> Result<(), Error> {
        if let (Some((last, streams, read, seen, competition)), Some(surprise), Some(orienting)) =
            (held.surprise, self.surprise.as_mut(), self.orienting.as_mut())
        {
            surprise.last = last;
            surprise.streams = streams;
            self.surprise_read = read;
            self.surprise_seen = seen;
            orienting.resume(competition);
        }
        self.actor_mut()?.resume(held.actor);
        if let (Some((trace, last, cold)), Some(memory)) = (held.working, self.working_memory.as_mut()) {
            memory.trace = trace;
            memory.last = last;
            memory.cold = cold;
        }
        if let (Some(trace), Some(history)) = (held.history, self.history.as_mut()) {
            history.trace = trace;
        }
        if let (Some((snapshot, reading, writes)), Some(recall)) = (held.recall, self.recall.as_mut()) {
            recall.restore(snapshot)?;
            recall.hold(reading)?;
            recall.writes = writes;
        }
        self.moment = held.moment;
        self.quiet = held.quiet;
        self.heat = held.heat;
        self.gave = held.gave;
        self.quiet_vote = held.quiet_vote;
        if let (Some(kept), Some(records)) = (held.episodic, self.episodic.as_mut()) {
            records.context = kept.context;
            records.decision = kept.decision;
            records.trace = kept.trace;
            records.pending = kept.pending;
            records.paths = kept.paths;
        }
        self.coded = held.coded;
        self.prepared = held.prepared;
        self.last_learning = held.last_learning;
        self.last_settlement = held.last_settlement;
        self.lived = held.lived;
        self.last_arousal = held.last_arousal;
        self.episode_moments = held.episode_moments;
        self.episode_told = held.episode_told;
        Ok(())
    }

    /// `reset()`: every stream starts afresh; the stores' records, the learned parameters and
    /// the arousal's state are kept.
    pub fn reset(&mut self) -> Result<(), Error> {
        self.actor_mut()?.reset();
        if let Some(memory) = self.working_memory.as_mut() {
            memory.reset(0, None)?;
        }
        if let Some(history) = self.history.as_mut() {
            history.reset(0, None)?;
        }
        if let Some(recall) = self.recall.as_mut() {
            recall.reset(0, None)?;
        }
        if let Some(records) = self.episodic.as_mut() {
            records.reset(0, None);  // the records and the trust in them stay
        }
        self.moment = None;
        self.quiet = None;
        self.heat = None;
        self.gave = None;
        self.quiet_vote = None;
        self.coded = None;
        self.prepared = None;
        self.last_learning.clear();
        self.last_settlement = None;
        self.lived = None;
        self.last_arousal = None;
        self.episode_moments.clear();
        self.episode_told = Vec::new();
        if let (Some(surprise), Some(orienting), false) =
            (self.surprise.as_mut(), self.orienting.as_mut(), self.surprise_private)
        {
            // the streams begin afresh: no surprise read and no focus; what each neuron is
            // used to is learned and stays
            surprise.reset(1);
            orienting.reset();
            self.surprise_read = None;
            self.surprise_seen = None;
        }
        Ok(())
    }
}

/// The `count` finite numbers a call gives under `name`, refused with `why` otherwise.
fn numbers(args: &Named, name: &str, count: usize, why: &str) -> Result<Vec<f64>, Error> {
    let fits = args.shape(name)? == [count];
    match args.f64s(name) {
        Ok(data) if fits && all_finite(&data) => Ok(data),
        _ => Err(refused(why)),
    }
}

/// The `count` booleans a call gives under `name`, refused with `why` otherwise.
fn booleans(args: &Named, name: &str, count: usize, why: &str) -> Result<Vec<bool>, Error> {
    let fits = args.shape(name)? == [count];
    match args.bools(name) {
        Ok(data) if fits => Ok(data),
        _ => Err(refused(why)),
    }
}

/// `SynapticMemory.salience_vector(salience, batch)`: a finite nonnegative number per stream.
fn salience_vector(args: &Named, name: &str, batch: usize) -> Result<Vec<f64>, Error> {
    let why = "salience must be a finite nonnegative vector matching the batch";
    let data = numbers(args, name, batch, why)?;
    if data.iter().any(|&s| s < 0.0) {
        return Err(refused(why));
    }
    Ok(data)
}

/// The rows `rows` of a mask that holds `each` flags a row.
fn mask_rows(mask: &[bool], each: usize, rows: &[usize]) -> Vec<bool> {
    rows.iter().flat_map(|&r| mask[r * each..(r + 1) * each].iter().copied()).collect()
}

impl Brain {
    // -- a moment of life (`live`) and the outcome of its act (`learn`)

    /// `pending_feedback`: whether an issued action owns the next outcome.
    pub fn pending_feedback(&self) -> bool {
        self.basal_ganglia.as_ref().is_some_and(|a| a.pending.is_some())
            || self.lived.as_ref().is_some_and(|l| !l.aroused)
    }

    /// `decision_id`: the age of the stream when `live` issued the action that owns the next
    /// outcome, or None.
    pub fn decision_id(&self) -> Option<i64> {
        if self.lived.is_none() || !self.pending_feedback() {
            return None;
        }
        self.arousal.as_ref().map(|a| a.age)
    }

    /// `_owned(decision_id)`: refused for an outcome of an action other than the one awaiting.
    fn owned(&self, args: &Named) -> Result<(), Error> {
        let given = match args.i64s("decision_id") {
            Ok(v) if v.len() == 1 && v[0] >= 1 => v[0],
            _ => return Err(refused("decision_id must be a positive integer read from \
                                     Brain.decision_id")),
        };
        match self.decision_id() {
            None => Err(refused("the decision_id does not own an outcome: no action that live \
                                 issued awaits one")),
            Some(awaited) if awaited != given => {
                Err(refused("the decision_id does not own the next outcome"))
            }
            Some(_) => Ok(()),
        }
    }

    /// `rest.lessons` of a call: at most that many lessons of a rest, None for no bound.
    fn rest_lessons(args: &Named) -> Result<Option<i64>, Error> {
        if !args.has("rest.lessons") {
            return Ok(None);
        }
        match args.i64s("rest.lessons") {
            Ok(v) if v.len() == 1 && v[0] >= 0 => Ok(Some(v[0])),
            _ => Err(refused("lessons must be a nonnegative integer, or None for no bound")),
        }
    }

    /// `_rest_checked()`: a rest is refused for a brain whose recall memory consolidates
    /// nothing.
    fn rest_checked(&self) -> Result<f64, Error> {
        match self.recall.as_ref().map(|r| r.config.consolidation) {
            Some(share) if share != 0.0 => Ok(share),
            _ => Err(refused("a rest teaches the cortex the paid acts of a memory with \
                              recall_consolidation: this brain has none")),
        }
    }

    /// `_rest_arguments(rest)`: `live`'s `rest`, refused before anything changes: None for no
    /// rest, else the bound of its lessons.
    fn rest_arguments(&self, args: &Named) -> Result<Option<Option<i64>>, Error> {
        if !args.has("rest") {
            return Ok(None);
        }
        self.rest_checked()?;
        Ok(Some(Self::rest_lessons(args)?))
    }

    /// `live(observations, reward=, done=, salience=, decision_id=, rest=)`: one moment of a
    /// continuing life of one stream: the outcome of the action before it is taken (learned
    /// from, where that action was sampled; met with the value a calm brain forecast for its
    /// act, where it woke the brain written to the place records), a rest where one is asked
    /// for, then the answer of this moment: sampled while the brain is aroused, its best
    /// guess in routine. The action, a row of the motor slots.
    pub fn live(&mut self, args: &Named) -> Result<Labels, Error> {
        let began = self.recall.as_mut().is_some_and(|r| r.enter());
        let found = self.live_moment(args);
        if began {
            if let Some(recall) = self.recall.as_mut() {
                recall.leave();
            }
        }
        let action = found?;
        self.moment_passed(args)?;
        Ok(action)
    }

    fn live_moment(&mut self, args: &Named) -> Result<Labels, Error> {
        if self.arousal.is_none() {
            return Err(refused("live needs arousal genes; construct the brain with arousal=True"));
        }
        let x = self.observations(args, true)?;
        if x.rows != 1 || self.actor()?.free.as_ref().is_some_and(|f| f.batch != 1) {
            return Err(refused("live follows one continuing stream; reset before changing \
                                streams"));
        }
        let lived = self.lived.clone();
        let sampled = self.actor()?.pending.is_some();
        let routine = lived.as_ref().is_some_and(|l| !l.aroused) && !sampled;
        if args.has("decision_id") {
            self.owned(args)?;
        }
        let fed = args.has("reward") || args.has("done") || args.has("salience");
        if !sampled && !routine && fed {
            return Err(refused("feedback needs a preceding action; start with \
                                live(observations)"));
        }
        let r = match args.has("reward") {
            true => numbers(args, "reward", 1, "reward must be one finite value for the stream")?[0],
            false => 0.0,
        };
        let ended = match args.has("done") {
            true => booleans(args, "done", 1, "done must be one boolean for the stream")?[0],
            false => false,
        };
        let importance = match args.has("salience") {
            true => Some(salience_vector(args, "salience", 1)?),
            false => None,
        };
        if args.has("lesson") {
            if self.learner()?.config.rehearsal != 0.0 {
                return Err(refused("learning_rehearsal replays the labels of lessons; teach \
                                    targets to a brain without it"));
            }
            return Err(unported("lesson within a moment of life (live's lesson=)"));
        }
        let resting = self.rest_arguments(args)?;
        if ended {
            return Err(unported("end of an attempt (done)"));
        }
        let mut error = 0.0;
        let (mut surprise, mut want) = (0.0, 0.0);
        let (mut sweeps, mut learning_sweeps) = (0i64, 0i64);
        let (mut learned, mut recorded) = (false, false);
        // the answer of this moment, where the forecast of a calm brain settled it
        let mut answer: Option<(Rows, State)> = None;
        if let Some(calm) = lived.as_ref().filter(|_| routine) {
            // routine: the outcome of a calm brain's act meets the value it forecast, read
            // from this moment's settle; nothing is learned from it
            let found = self.settled(&x)?;
            sweeps += self.last_settlement.as_ref().map_or(0, |s| s.steps);
            let actor = self.actor()?;
            error = (r + actor.config.gamma * actor.value(&found.1)[0] - calm.value).abs();
            self.last_learning.clear();
            match self.arousal.as_mut().unwrap().outcome(error, r, calm.own, false) {
                Some(taken) => (surprise, want) = taken,
                None => {
                    self.surprise_read = None;  // the forecast's residual goes with the forecast
                    return Err(refused("error and reward must be finite"));
                }
            }
            if r > 0.0 {
                // a calm act that paid: a rest may teach it to the cortex
                let consolidates = self.recall.as_ref()
                    .is_some_and(|recall| recall.config.consolidation != 0.0);
                if let (true, Some(quiet), Some(heat), Some(gave)) =
                    (consolidates, self.quiet.clone(), self.heat.clone(), self.gave.clone())
                {
                    let keys = self.code(&calm.x)?;
                    let vote = self.quiet_vote.clone();
                    self.noted(&calm.x, &calm.action, &quiet, &heat, &gave, vote.as_ref(), None,
                               &keys)?;
                }
            }
            self.lived = None;  // this outcome is taken, exactly once
            if args.has("reward") {
                if let Some(bound) = self.bound.as_mut() {
                    bound.pay(&[r]);  // the record of the moment paid
                }
            }
            if self.surprise.is_some() {
                self.surprised(&x)?;  // the moment is certain: what follows reads its surprise
            }
            // a moment without eligibility has passed: the credit of earlier sampled actions
            // fades as it does between two outcomes that are learned from
            self.actor_mut()?.fade(&[ended])?;
            let decay = self.actor()?.config.decay();
            if let Some(records) = self.episodic.as_mut() {
                records.fade(decay, &[ended])?;
            }
            let woken = self.arousal.as_ref().unwrap().aroused() && self.hippocampus.is_some();
            if woken && self.episodic.is_some() {
                // the outcome that woke the brain surprised it: known at any reward, written
                // into the records for the decision it was taken in; the moment's answer stands
                let keys = self.code(&calm.x)?;
                self.episodic_outcome(&keys, &calm.action, &[r], &[ended], true,
                                      importance.as_deref())?;
                recorded = true;
                answer = Some(found);
            } else if woken {
                // the outcome that woke the brain is written for the situation it was chosen in
                let importance = importance.clone().unwrap_or_else(|| vec![r.abs()]);
                self.record(&calm.x, &calm.action, &[r], &importance)?;
                recorded = true;
                // the record can change this moment's recall: settle again under it, warm
                let generation = self.graph()?.generation;
                let actor = self.actor_mut()?;
                actor.drive = Some(graph_rows(&found.0));
                actor.free = Some(found.1);
                actor.free_generation = Some(generation);
            } else {
                answer = Some(found);
            }
            if let Some(records) = self.episodic.as_mut() {
                records.received(&[r]);  // a calm outcome joins the path; replay may value it later
            }
        }
        if sampled {
            let batch = self.pending_batch()?;
            self.salience_fits(batch)?;
            let supplied = importance.is_some();
            let importance = importance.unwrap_or_else(|| vec![r.abs()]);
            let report = self.learn_valid(&[r], &[ended], &x, &importance, supplied)?;
            self.lived = None;  // accepted feedback never becomes pending again
            error = reading(&report, "td_error");
            learning_sweeps += reading(&report, "free_steps") as i64;
            self.last_learning = report;
            learned = true;
            // only the brain's own best guess can surprise it; an adopted action counts as
            // its own
            let own = lived.as_ref().is_none_or(|l| l.own);
            match self.arousal.as_mut().unwrap().outcome(error, r, own, true) {
                Some(found) => (surprise, want) = found,
                None => return Err(refused(
                    "feedback was accepted but arousal could not update; retry \
                     live(observations) without reward or done or salience")),
            }
            if args.has("reward") {
                if let Some(bound) = self.bound.as_mut() {
                    bound.pay(&[r]);  // the record of the moment paid
                }
            }
        }
        if let Some(lessons) = resting {
            // the moment's rest, its outcome taken and nothing pending: the act below settles
            // afresh under what the rest taught
            self.rest_now(lessons)?;
            answer = None;
        }
        let aroused = self.arousal.as_ref().unwrap().aroused();
        let base = self.learner()?.config.temperature;
        let temperature = aroused.then(|| base * self.arousal.as_ref().unwrap().heat());
        if let Some(t) = temperature {
            self.actor()?.temperature(self.learner()?, t)?;  // before the settle: draws nothing
        }
        let (drive, free) = match answer {
            Some(forecast) => forecast,
            None => {
                let found = self.settled(&x)?;
                sweeps += self.last_settlement.as_ref().map_or(0, |s| s.steps);
                found
            }
        };
        // extra exploration heats one motor slot; the others keep the learner's temperature
        let slots = self.slots();
        let mut heat = temperature.map(Heat::One);
        let mut heated_slot = None;
        if let Some(t) = temperature.filter(|&t| t > base) {
            let slot = match slots > 1 {
                true => self.actor_mut()?.rng.integers(0, slots as i64),
                false => 0,
            };
            heated_slot = Some(slot);
            if slots > 1 {
                let mut each = vec![base; slots];
                each[slot as usize] = t;
                heat = Some(Heat::Each(each));
            }
        }
        // the brain's own best guess, read before the act moves the stream on: with episodic
        // records the act it would issue greedily, the readout with their vote under the
        // decision's own key
        let best = match self.episodic.is_some() {
            true => {
                let code = self.coded(&x)?;
                let vote = self.vote_of(&code)?;
                self.greedy_with(&free, vote.as_ref())?
            }
            false => self.choices(&free)?,
        };
        // a caller's heat per slot (`slot_heat`, one factor a motor slot): an aroused moment
        // draws each slot at that many times the temperature above. The record of the arousal
        // keeps the temperatures above
        let drawn = match (&heat, args.has("slot_heat")) {
            (Some(h), true) => {
                let factors = numbers(args, "slot_heat", slots,
                                      "slot_heat must be one positive factor a motor slot")?;
                if factors.iter().any(|&f| f <= 0.0) {
                    return Err(refused("slot_heat must be one positive factor a motor slot"));
                }
                let mut each = match h {
                    Heat::One(t) => vec![*t; slots],
                    Heat::Each(v) => v.clone(),
                };
                for (t, f) in each.iter_mut().zip(&factors) {
                    *t *= f;
                }
                Some(Heat::Each(each))
            }
            _ => heat.clone(),
        };
        let action = self.choose(&x, &drive, free, !aroused, drawn.as_ref())?;
        let actor = self.actor()?;
        let state = actor.free.as_ref().ok_or_else(|| fault("the actor holds no state"))?;
        if let Some(pending) = &actor.pending {
            learning_sweeps += pending.plus.steps + pending.minus.steps;
        }
        let value = actor.value(state)[0];
        self.lived = Some(Lived { x, action: action.clone(), value, aroused,
                                  own: best.data == action.data });
        let arousal = self.arousal.as_mut().unwrap();
        self.last_arousal = Some(LastArousal {
            mode: MODES[arousal.mode()],
            level: arousal.level,
            error,
            surprise,
            want,
            temperature,
            temperatures: heat.map(|h| match h {
                Heat::One(t) => vec![t; slots],
                Heat::Each(each) => each,
            }),
            heated_slot,
            learned,
            recorded,
            sweeps,
            learning_sweeps,
        });
        arousal.lived(sweeps, learning_sweeps);
        Ok(action)
    }

    /// What `_moment_of_life` does when the outermost moment returns: the maturity's use
    /// relaxes once, and fading place records are cued by the moment's place key
    /// (`_fade_key`: the code of the observations the call gave, completed as the moment
    /// read them).
    fn moment_passed(&mut self, args: &Named) -> Result<(), Error> {
        if let Some(maturity) = self.basal_ganglia.as_mut().and_then(|a| a.maturity.as_mut()) {
            maturity.relax();
        }
        if self.hippocampus.as_ref().is_some_and(|m| m.fade != 0.0) {
            let key = match self.observations(args, true) {
                Ok(x) if self.coded_keys => Some(self.code(&x)?),
                Ok(x) => Some(x),
                Err(e) if e.refused() => None,  // no key of this moment: it cues no record
                Err(e) => return Err(e),
            };
            self.fade(key.as_ref())?;
        }
        Ok(())
    }

    /// The fading place records' moment (`SynapticMemory.fade_moment`), cued by `key`.
    fn fade(&mut self, key: Option<&Rows>) -> Result<(), Error> {
        let memory = self.hippocampus.as_mut().ok_or_else(|| fault("no place records"))?;
        match key {
            Some(key) => memory.fade_moment(Some((&key.data, &[key.rows, key.cols]))),
            None => memory.fade_moment(None),
        }
    }

    /// The streams of the action that awaits its outcome (`_validated_transition`'s batch),
    /// refused where none does.
    fn pending_batch(&self) -> Result<usize, Error> {
        match &self.actor()?.pending {
            Some(pending) => Ok(pending.value.len()),
            None => Err(refused("learn needs a non-greedy act first")),
        }
    }

    /// The actor's salience, where it holds one, fits the outcome's batch.
    fn salience_fits(&self, batch: usize) -> Result<(), Error> {
        let n = self.graph()?.n();
        match &self.actor()?.salience {
            Some(held) if held.shape != [batch, n] || !all_finite(&held.data) => {
                Err(refused("salience must be a finite (batch, neurons) array"))
            }
            _ => Ok(()),
        }
    }

    /// `learn(reward, done, next_observations, salience=)` called on its own: the outcome of
    /// the sampled action, a number per stream; the report of the step. `inside` marks a call
    /// made within a moment of life, whose end is that moment's.
    pub fn learn(&mut self, args: &Named) -> Result<Readings, Error> {
        let report = self.learn_named(args)?;
        if !(args.has("inside") && flag(args, "inside")?) {
            self.moment_passed(args)?;
        }
        Ok(report)
    }

    fn learn_named(&mut self, args: &Named) -> Result<Readings, Error> {
        let following = self.observations(args, true)?;
        let batch = self.pending_batch()?;
        let reward = numbers(args, "reward", batch,
                             "reward must be a finite vector matching the action batch")?;
        let done = booleans(args, "done", batch,
                            "done must be a boolean vector matching the action batch")?;
        if following.rows != batch {
            return Err(refused("next_drive must match the action batch"));
        }
        if args.has("bootstrap") {
            numbers(args, "bootstrap", batch,
                    "bootstrap must be a finite vector matching the action batch")?;
        }
        self.salience_fits(batch)?;
        let importance = match args.has("salience") {
            true => salience_vector(args, "salience", following.rows)?,
            false => reward.iter().map(|r| r.abs()).collect(),
        };
        if args.has("bootstrap") {
            return Err(unported("bootstrap of an outcome"));
        }
        self.learn_valid(&reward, &done, &following, &importance, args.has("salience"))
    }

    /// `learn` from its validated arguments: with a consolidating recall memory the paid act
    /// is judged without the read first (`_judged_alone`); the outcome is learned
    /// (`_learn_outcome`); then the cortex takes its lesson of an act that paid before
    /// (`_consolidate`) and the act joins the journal of paid acts (`_noted`).
    fn learn_valid(&mut self, reward: &[f64], done: &[bool], following: &Rows,
                   importance: &[f64], supplied: bool) -> Result<Readings, Error> {
        if done.iter().any(|&d| d) {
            return Err(unported("end of an attempt (done)"));
        }
        let judged = self.judged_alone(reward)?;
        let (heat, gave, vote) = (self.heat.clone(), self.gave.clone(), self.quiet_vote.clone());
        let needed = judged.as_ref().map(|j| j.need.clone());
        let mut report = self.learn_outcome(reward, done, following, importance, supplied,
                                            needed.as_deref())?;
        if let (Some(judged), Some(heat), Some(gave)) = (judged, heat, gave) {
            for (name, value) in self.consolidate(&judged, reward)? {
                put(&mut report, &name, value);
            }
            for (name, value) in &report {
                if name.starts_with("consolid") {
                    put(&mut self.last_learning, name, *value);
                }
            }
            // the paid acts the brain does not give without its read
            let rows: Vec<usize> = (0..reward.len())
                .filter(|&r| judged.need[r] >= USED && reward[r] > 0.0).collect();
            let slots = self.slots();
            let vote = vote.as_ref().map(|v| take(v, &rows));
            self.noted(&take(&judged.x, &rows), &take_labels(&judged.action, &rows),
                       &take(&judged.quiet, &rows), &heat, &take_sheet(&gave, &rows),
                       vote.as_ref(), Some(&mask_rows(&judged.decided, slots, &rows)),
                       &take(&judged.keys, &rows))?;
        }
        Ok(report)
    }

    /// `_judged_alone(reward)`: with a consolidating recall memory, at an outcome that paid a
    /// sampled act: how far the read was needed, from the settle of the act's drive without
    /// the read. None without the option, without a paid act, or where that settle is refused.
    fn judged_alone(&mut self, reward: &[f64]) -> Result<Option<Judged>, Error> {
        let consolidates = self.recall.as_ref().is_some_and(|r| r.config.consolidation != 0.0);
        if !consolidates || !reward.iter().any(|&r| r > 0.0) {
            return Ok(None);
        }
        let (Some((x, action)), Some(quiet), Some(heat), Some(gave)) =
            (self.moment.clone(), self.quiet.clone(), self.heat.clone(), self.gave.clone())
        else {
            return Ok(None);
        };
        if x.rows != reward.len() || quiet.rows != x.rows || gave.shape.first() != Some(&x.rows) {
            return Ok(None);
        }
        let state = match self.qualified(&quiet, None, "predict") {
            Ok(state) => state,
            Err(e) if unsettled(&e) => return Ok(None),
            Err(e) => return Err(e),
        };
        let keys = self.code(&x)?;
        let drawn = Rows { rows: 1, cols: heat.len(), data: heat };
        let rise = rise(&gave, &self.given_shares(&state, &action, &drawn,
                                                  self.quiet_vote.as_ref())?)?;
        let slots = self.slots();
        Ok(Some(Judged {
            need: rise.chunks(slots).map(np::max).collect(),
            decided: rise.iter().map(|&v| v >= USED).collect(),
            x, action, quiet, keys,
        }))
    }

    /// `_learn_outcome`: a validated outcome applied; a refused step leaves the place records
    /// and the recall memory's worth as the outcome found them, and the action pending.
    fn learn_outcome(&mut self, reward: &[f64], done: &[bool], following: &Rows,
                     importance: &[f64], supplied: bool, needed: Option<&[f64]>)
                     -> Result<Readings, Error> {
        self.prepare(following)?;
        let records = self.hippocampus.as_ref().map(|m| m.held_values());
        // the episodic records' stores, streams and paths, as the outcome found them
        let episode = self.episodic.clone();
        let worth = self.recall.as_ref().filter(|r| r.config.importance).map(|r| {
            (r.worth.clone(), r.worth_stats.clone(), r.acted_credit.clone(),
             r.acted_attention.clone(), r.depth.clone())
        });
        let found = self.outcome(reward, done, following, importance, supplied, needed);
        let (report, read) = match found {
            Ok(found) => found,
            Err(e) => {
                if let (Some(held), Some(memory)) = (records, self.hippocampus.as_mut()) {
                    memory.take_values(held)?;
                }
                if episode.is_some() {
                    self.episodic = episode;
                }
                if let (Some(held), Some(recall)) = (worth, self.recall.as_mut()) {
                    (recall.worth, recall.worth_stats, recall.acted_credit,
                     recall.acted_attention, recall.depth) = held;
                }
                return Err(e);
            }
        };
        self.moment = None;
        self.prepared = Some(following.clone());
        self.lived = None;  // the actor's state is the next moment's
        if let Some(read) = read {
            // the outcome is learned and the stream is at this moment: its surprise is
            // observed here, for the lesson and the act that follow
            self.surprise_read = Some(read);
            self.surprise_seen = None;
            self.surprised(following)?;
        }
        Ok(report)
    }

    /// What `_learn_outcome` tries: the outcome's record in the place records, the paid read
    /// of the recall memory, the next moment's drive and the residual the surprise reads of
    /// it, and the actor's and critic's step.
    #[allow(clippy::too_many_arguments)]
    fn outcome(&mut self, reward: &[f64], done: &[bool], following: &Rows, importance: &[f64],
               supplied: bool, needed: Option<&[f64]>)
               -> Result<(Readings, Option<SurpriseRead>), Error> {
        if self.hippocampus.is_some() {
            if let Some((keys, action)) = self.moment.clone() {
                if self.episodic.is_some() {
                    // the outcome joins the path, then the records where it is known, with a
                    // salience only where the caller gave one
                    let code = self.code(&keys)?;
                    self.episodic.as_mut().unwrap().received(reward);
                    self.episodic_outcome(&code, &action, reward, done, false,
                                          supplied.then_some(importance))?;
                } else {
                    self.record(&keys, &action, reward, importance)?;
                }
            }
        }
        if let Some(recall) = self.recall.as_mut() {
            match needed {
                None => recall.paid(importance, None)?,
                Some(needed) => {
                    // the read's need only qualifies credit from a positive outcome
                    if needed.len() != reward.len() || importance.len() != reward.len() {
                        return Err(fault("an outcome holds a number a stream"));
                    }
                    let paid: Vec<bool> = reward.iter().map(|&r| r > 0.0).collect();
                    let salience: Vec<f64> = (0..paid.len())
                        .map(|b| importance[b] * if paid[b] { needed[b] } else { 1.0 }).collect();
                    let released: Vec<bool> = (0..paid.len())
                        .map(|b| paid[b] && needed[b] < USED).collect();
                    recall.paid(&salience, Some(&released))?;
                }
            }
        }
        let next_drive = self.moment_drive(following)?;
        let carried = self.activity();
        let read = if self.surprise.is_some() && !self.surprise_private {
            // under the synapses that settle starts from, before the outcome moves them
            Some(self.residual_read(following, &next_drive, carried.as_ref(),
                                    Some(done.iter().map(|d| !d).collect()))?)
        } else {
            None
        };
        self.hearing_read(false)?;
        let pace = self.actor()?.pace();  // before the outcome adds to its use
        let report = {
            let Brain { basal_ganglia, learner, brain, recall, hearing, .. } = self;
            let actor = basal_ganglia.as_mut().ok_or_else(|| fault("the brain holds no actor"))?;
            let learner = learner.as_mut().ok_or_else(|| fault("the brain holds no learner"))?;
            let graph = brain.as_mut().ok_or_else(|| fault("the brain holds no graph"))?;
            actor.learn(learner, graph, recall.as_mut(), hearing.as_mut(), reward, done,
                        &graph_rows(&next_drive), None)?
        };
        self.hearing_out()?;
        if self.episodic.is_some() {
            // the dopamine that stepped the actor steps the trust in each read too
            let actor = self.actor()?;
            let delta = actor.dopamine.clone()
                .ok_or_else(|| fault("an outcome learned leaves its dopamine"))?;
            let (rate, decay) = (actor.config.eta * pace, actor.config.decay());
            self.episodic.as_mut().unwrap().learn_trust(&delta, done, rate, decay)?;
        }
        Ok((report.0.iter().map(|(name, value)| (name.to_string(), *value)).collect(), read))
    }

    /// `_record(keys, action, reward, importance)`: the outcome of a chosen action written
    /// into the place records for the situation it was chosen in (the code of the
    /// observations `x`), every stream, at the maturity's factor.
    fn record(&mut self, x: &Rows, action: &Labels, reward: &[f64], importance: &[f64])
              -> Result<(), Error> {
        let keys = self.code(x)?;
        let (factor, offsets) = (self.factor(), self.offsets());
        let memory = self.hippocampus.as_mut().ok_or_else(|| fault("no place records"))?;
        if self.hippocampus_maturity {
            memory.maturity = factor;
        }
        memories::record_action(memory, &keys.data, &[keys.rows, keys.cols], &action.data,
                                &action.shape, reward, importance, None, &offsets)
    }

    /// `EpisodicRecords.outcome` of a decision taken on the place key `keys`, for every
    /// stream, at the maturity's factor of the place records.
    #[allow(clippy::too_many_arguments)]
    fn episodic_outcome(&mut self, keys: &Rows, action: &Labels, reward: &[f64], done: &[bool],
                        woken: bool, salience: Option<&[f64]>) -> Result<(), Error> {
        let gamma = self.actor()?.config.gamma;
        let factor = self.factor();
        let maturity = self.hippocampus_maturity;
        let Brain { episodic, hippocampus, .. } = self;
        let records = episodic.as_mut().ok_or_else(|| fault("no episodic records"))?;
        let place = hippocampus.as_mut().ok_or_else(|| fault("no place records"))?;
        if maturity {
            place.maturity = factor;
        }
        records.outcome(place, keys, action, reward, done, &vec![true; reward.len()], gamma,
                        woken, salience)
    }

    // -- the journal of paid acts and the lessons it gives (`recall_consolidation`)

    /// `_paid_matches(keys, advance=)`: the journal row each moment pays again, or None: the
    /// row whose key lies most alike the moment's at a cosine of the memory's `again` or
    /// above, the latest among equals; keys of no length are one moment. With `advance` a
    /// moment also sees the earlier payments of this batch, each in place of the row it paid
    /// again.
    fn paid_matches(&self, keys: &Rows, advance: bool) -> Result<Vec<Option<usize>>, Error> {
        let again = self.recall.as_ref().ok_or_else(|| fault("no recall memory"))?.config.again;
        let held = if self.paid.counts.is_empty() { 0 } else { self.paid.keys.rows };
        if held != 0 && self.paid.keys.cols != keys.cols {
            return Err(fault("the journal's keys and the moments' differ in width"));
        }
        let mut pool: Vec<&[f64]> = (0..held).map(|r| self.paid.keys.row(r)).collect();
        if advance {
            pool.extend((0..keys.rows).map(|r| keys.row(r)));
        }
        let mut live = vec![false; pool.len()];
        live[..held].fill(true);
        let lengths: Vec<f64> = pool.iter().map(|k| np::sqrt(np::sum_squares(k))).collect();
        let mut matches = Vec::with_capacity(keys.rows);
        for index in 0..keys.rows {
            let key = keys.row(index);
            let norm = np::norm(key);
            let alike: Vec<f64> = if norm > 0.0 {
                pool.iter().zip(&lengths).map(|(held, &length)| {
                    let length = length * norm;
                    if length > 0.0 { np::dot(held, key) / length } else { 0.0 }
                }).collect()
            } else {
                // keys of no length are one moment, and like no other
                lengths.iter().map(|&length| if length > 0.0 { 0.0 } else { 1.0 }).collect()
            };
            let mut previous: Option<usize> = None;
            for row in (0..pool.len()).rev() {
                if live[row] && alike[row] >= again && previous.is_none_or(|p| alike[row] > alike[p]) {
                    previous = Some(row);
                }
            }
            matches.push(previous);
            if advance {
                if let Some(row) = previous {
                    live[row] = false;
                }
                live[held + index] = true;
            }
        }
        Ok(matches)
    }

    /// `_paid_before(x, action, decided, keys=)`: how often each row's act paid before on its
    /// moment, as the journal holds it: zero for a moment it does not hold, or holds with
    /// another act in the motor slots the read decided.
    fn paid_before(&self, action: &Labels, decided: &[bool], keys: &Rows)
                   -> Result<Vec<f64>, Error> {
        let mut before = vec![0.0; keys.rows];
        if keys.rows == 0 || self.paid.counts.is_empty() {
            return Ok(before);
        }
        let each = width(&self.paid.actions.shape);
        if width(&action.shape) != each || decided.len() != keys.rows * each {
            return Err(fault("an act and the journal's hold the same slots"));
        }
        for (row, previous) in self.paid_matches(keys, false)?.into_iter().enumerate() {
            let Some(previous) = previous else { continue };
            if same_act(&self.paid.actions.data[previous * each..(previous + 1) * each],
                        &action.data[row * each..(row + 1) * each],
                        &decided[row * each..(row + 1) * each]) {
                before[row] = self.paid.counts[previous] as f64;
            }
        }
        Ok(before)
    }

    /// `_consolidate`: after an outcome is learned and before its act joins the journal: the
    /// cortex takes one lesson of each paid act the brain does not give without its read
    /// that paid before on its observation with the same choices in the slots the read
    /// decided, on the moment without the read. The rows paid, the need summed over them and
    /// the rows taught.
    fn consolidate(&mut self, judged: &Judged, reward: &[f64]) -> Result<Readings, Error> {
        let share = self.rest_checked()?;
        let slots = self.slots();
        let paid: Vec<bool> = reward.iter().map(|&r| r > 0.0).collect();
        let mut rows: Vec<bool> = (0..paid.len()).map(|b| paid[b] && judged.need[b] >= USED)
            .collect();
        let at = flatnonzero(&rows);
        let before = self.paid_before(&take_labels(&judged.action, &at),
                                      &mask_rows(&judged.decided, slots, &at),
                                      &take(&judged.keys, &at))?;
        for (&row, &count) in at.iter().zip(&before) {
            rows[row] = count > 0.0;
        }
        let needed: Vec<f64> = flatnonzero(&paid).iter().map(|&b| judged.need[b]).collect();
        let mut report: Readings = Vec::new();
        put(&mut report, "consolidation_paid", needed.len() as f64);
        put(&mut report, "consolidation_needed", np::sum(&needed));
        put(&mut report, "consolidation_taught", 0.0);
        let at = flatnonzero(&rows);
        if at.is_empty() {
            return Ok(report);
        }
        let need: Vec<f64> = at.iter().map(|&b| judged.need[b]).collect();
        let rate = share * np::mean(&need);
        let labels = self.decided(&take_labels(&judged.action, &at),
                                  &mask_rows(&judged.decided, slots, &at));
        for (name, value) in self.consolidation_lesson(&take(&judged.quiet, &at), &labels, rate)? {
            put(&mut report, &name, value);
        }
        Ok(report)
    }

    /// `_consolidation_lesson(drive, action, rate)`: the cortex is taught the acts `action` on
    /// `drive`, the moments without the recall memory's read, at `rate` times a lesson's step,
    /// every row, and with several motor slots none of a row's open slots; with rehearsal a
    /// replay of earlier lessons' rows follows. The rows taught and rehearsed.
    fn consolidation_lesson(&mut self, drive: &Rows, action: &Labels, rate: f64)
                            -> Result<Readings, Error> {
        let mut report: Readings = Vec::new();
        {
            let Brain { learner, brain, .. } = self;
            let learner = learner.as_mut().ok_or_else(|| fault("the brain holds no learner"))?;
            let graph = brain.as_mut().ok_or_else(|| fault("the brain holds no graph"))?;
            // every row is taught: no option of a surprise lesson
            let config = learner.config.clone();
            learner.config.eta = config.eta * rate;
            learner.config.eta_bias = config.eta_bias * rate;
            learner.config.surprise = false;
            learner.config.surprise_share = false;
            let found = learner.labels(action, true).and_then(|labels| {
                learner.step(graph, &graph_rows(drive), Some(&labels), None, None, None, None)
            });
            learner.config = config;
            found?;
        }
        put(&mut report, "consolidation_taught", drive.rows as f64);
        self.prepared = None;  // the next act settles under the taught synapses
        self.actor_mut()?.drive = None;
        let rate = self.learner()?.config.rehearsal;
        if rate != 0.0 && !self.rehearsal_moments.is_empty() && drive.rows != 0 {
            let count = ((rate * drive.rows as f64).round_ties_even() as i64).max(1);
            let (moments, labels) = self.drawn_rows(count);
            let replay = self.replayed(&moments, &labels)?;
            put(&mut report, "consolidation_rehearsed", reading(&replay, "rows"));
        }
        Ok(report)
    }

    /// `_noted`: paid acts join the acts a rest replays, one row per observation, with the
    /// drive of each paid moment without the recall memory's read (`quiet`), how the acts
    /// were drawn (`heat`), the share of the brain's acts that gave each motor slot the act's
    /// choice (`gave`) and the recall memory's key of each moment (`keys`). An observation
    /// paid again for the same act in the slots the read decided counts once more and keeps
    /// its latest row; paid for another act it begins anew. The latest paid is last, and
    /// beyond the recall bank's capacity the least recent leaves.
    #[allow(clippy::too_many_arguments)]
    fn noted(&mut self, x: &Rows, action: &Labels, quiet: &Rows, heat: &[f64], gave: &F,
             vote: Option<&Rows>, decided: Option<&[bool]>, keys: &Rows) -> Result<(), Error> {
        let capacity = match &self.recall {
            Some(recall) if recall.config.consolidation != 0.0 => recall.config.capacity,
            _ => return Ok(()),
        };
        if x.rows == 0 || quiet.rows != x.rows || gave.shape.first() != Some(&x.rows) {
            return Ok(());
        }
        let start = self.paid.counts.len();
        let each = width(&self.paid.actions.shape);
        if width(&action.shape) != each || action.data.len() != x.rows * each
            || heat.len() != self.paid.heats.cols || keys.rows != x.rows
            || decided.is_some_and(|d| d.len() != x.rows * each)
        {
            return Err(fault("a paid act and the journal's hold the same slots"));
        }
        let drawn = Rows { rows: x.rows, cols: heat.len(), data: heat.repeat(x.rows) };
        let mut actions = self.paid.actions.data.clone();
        actions.extend_from_slice(&action.data);
        let mut counts = self.paid.counts.clone();
        counts.resize(start + x.rows, 1);
        let mut latest = vec![true; counts.len()];
        for (k, previous) in self.paid_matches(keys, true)?.into_iter().enumerate() {
            let Some(previous) = previous else { continue };
            let row = start + k;
            latest[previous] = false;
            let held = &actions[previous * each..(previous + 1) * each];
            let act = &actions[row * each..(row + 1) * each];
            let same = match decided {
                Some(decided) => same_act(held, act, &decided[k * each..(k + 1) * each]),
                None => held == act,
            };
            if same {
                counts[row] = counts[previous].saturating_add(1);
            }
        }
        let mut keep = flatnonzero(&latest);
        if capacity > 0 && keep.len() > capacity as usize {
            keep.drain(..keep.len() - capacity as usize);
        }
        let old: Vec<usize> = keep.iter().copied().filter(|&k| k < start).collect();
        let new: Vec<usize> = keep.iter().filter(|&&k| k >= start).map(|&k| k - start).collect();
        let join = |held: &Rows, added: &Rows| joined(&take(held, &old), &take(added, &new));
        let held_keys = if start == 0 { Rows::zeros(0, keys.cols) } else { self.paid.keys.clone() };
        // the episodic vote of each paid act, zeros for an act that had none
        let width_of = |v: &Rows| v.cols;
        let (votes, vote) = match (self.paid_votes.as_ref(), vote) {
            (None, None) => (None, None),
            (Some(held), Some(given)) => (Some(held.clone()), Some(given.clone())),
            (None, Some(given)) => (Some(Rows::zeros(start, width_of(given))), Some(given.clone())),
            (Some(held), None) => (Some(held.clone()), Some(Rows::zeros(x.rows, width_of(held)))),
        };
        let paid_votes = match (votes, vote) {
            (Some(votes), Some(vote)) => Some(join(&votes, &vote)?),
            _ => None,
        };
        let shares = {
            let (held, added) = (take_sheet(&self.paid.shares, &old), take_sheet(gave, &new));
            if width(&held.shape) != width(&added.shape) {
                return Err(fault("a paid act's shares and the journal's hold the same slots"));
            }
            let mut shape = self.paid.shares.shape.clone();
            if let Some(first) = shape.first_mut() {
                *first = keep.len();
            }
            F { shape, v: held.v.into_iter().chain(added.v).collect() }
        };
        let mut shape = self.paid.actions.shape.clone();
        if let Some(first) = shape.first_mut() {
            *first = keep.len();
        }
        self.paid = Journal {
            moments: join(&self.paid.moments, x)?,
            keys: join(&held_keys, keys)?,
            actions: Labels {
                data: keep.iter().flat_map(|&k| actions[k * each..(k + 1) * each].iter().copied())
                    .collect(),
                shape,
            },
            counts: keep.iter().map(|&k| counts[k]).collect(),
            drives: join(&self.paid.drives, quiet)?,
            heats: join(&self.paid.heats, &drawn)?,
            shares,
        };
        if paid_votes.is_some() {
            self.paid_votes = paid_votes;
        }
        Ok(())
    }

    /// `rest(lessons=)` called on its own.
    pub fn rest(&mut self, args: &Named) -> Result<Readings, Error> {
        let began = self.recall.as_mut().is_some_and(|r| r.enter());
        let found = self.rest_checked()
            .and_then(|_| Self::rest_lessons(args))
            .and_then(|lessons| self.rest_now(lessons));
        if began {
            if let Some(recall) = self.recall.as_mut() {
                recall.leave();
            }
        }
        found
    }

    /// `rest(lessons=)`: the cortex is taught the paid acts the brain does not give without
    /// its recall memory's read. Every row of the journal is judged on its drive without the
    /// read; an act the brain gives there has moved and its row leaves (where the brain
    /// follows one stream, the slots a read of its observation attends give up their depth by
    /// their share); an act it does not give there and that paid more than once is taught in
    /// the motor slots that rise, one consolidation lesson a row, by how often the act paid
    /// times its need, the most first and the latest paid among equals, at most `lessons` of
    /// them. `last_rest` holds the report.
    fn rest_now(&mut self, lessons: Option<i64>) -> Result<Readings, Error> {
        let share = self.rest_checked()?;
        if self.actor()?.pending.is_some() {
            return Err(refused("a sampled action awaits its outcome: rest with \
                                live(..., rest=True), which takes the outcome first"));
        }
        let count = self.paid.counts.len();
        self.last_rest = ["rest_acts", "rest_needed", "rest_taught", "rest_rehearsed",
                          "rest_moved"].iter().map(|name| (name.to_string(), 0.0)).collect();
        put(&mut self.last_rest, "rest_acts", count as f64);
        if count == 0 {
            return Ok(self.last_rest.clone());
        }
        let held = self.paid.clone();
        let state = match self.qualified(&held.drives, None, "predict") {
            Ok(state) => state,
            Err(e) if unsettled(&e) => {
                put(&mut self.last_rest, "refused", 1.0);
                return Ok(self.last_rest.clone());
            }
            Err(e) => return Err(e),
        };
        let votes = self.paid_votes.clone();
        let rise = rise(&held.shares, &self.given_shares(&state, &held.actions, &held.heats,
                                                         votes.as_ref())?)?;
        let slots = self.slots();
        let need: Vec<f64> = rise.chunks(slots).map(np::max).collect();
        // the acts the brain does not give without the read
        let needed: Vec<bool> = need.iter().map(|&v| v >= USED).collect();
        put(&mut self.last_rest, "rest_needed", needed.iter().filter(|&&x| x).count() as f64);
        let weight: Vec<f64> = (0..count).map(|r| -(held.counts[r] as f64 * need[r])).collect();
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by(|&a, &b| {
            weight[a].partial_cmp(&weight[b]).unwrap_or(std::cmp::Ordering::Equal).then(b.cmp(&a))
        });
        let ranked: Vec<usize> = order.into_iter()
            .filter(|&r| needed[r] && held.counts[r] > 1).collect();
        let most = lessons.map_or(ranked.len(), |l| (l as usize).min(ranked.len()));
        for &row in &ranked[..most] {
            let decided: Vec<bool> = rise[row * slots..(row + 1) * slots].iter()
                .map(|&v| v >= USED).collect();
            let labels = self.decided(&take_labels(&held.actions, &[row]), &decided);
            let taught = self.consolidation_lesson(&take(&held.drives, &[row]), &labels,
                                                   share * need[row])?;
            for (total, name) in [("rest_taught", "consolidation_taught"),
                                  ("rest_rehearsed", "consolidation_rehearsed")] {
                let sum = reading(&self.last_rest, total) + reading(&taught, name);
                put(&mut self.last_rest, total, sum);
            }
        }
        let moved: Vec<usize> = (0..count).filter(|&r| !needed[r]).collect();
        if !moved.is_empty() {
            let one_bank = self.recall.as_ref().is_some_and(|r| r.streams() == 1 && r.slots() != 0);
            if one_bank {
                // release from the one live bank
                let code = self.code(&take(&held.moments, &moved))?;
                let recall = self.recall.as_mut().unwrap();
                for r in 0..code.rows {
                    let key = F { shape: vec![1, code.cols], v: code.row(r).to_vec() };
                    if let Some(attention) = recall.attention_of(key)? {
                        recall.release(&attention, None)?;
                    }
                }
            }
            let kept = flatnonzero(&needed);
            self.paid = Journal {
                moments: take(&held.moments, &kept),
                keys: take(&held.keys, &kept),
                actions: take_labels(&held.actions, &kept),
                counts: kept.iter().map(|&r| held.counts[r]).collect(),
                drives: take(&held.drives, &kept),
                heats: take(&held.heats, &kept),
                shares: take_sheet(&held.shares, &kept),
            };
            if let Some(votes) = &votes {
                self.paid_votes = Some(take(votes, &kept));
            }
            put(&mut self.last_rest, "rest_moved", moved.len() as f64);
        }
        Ok(self.last_rest.clone())
    }

    // -- what a caller sets and reads between moments

    /// `places = value`: the place of each sensory neuron in the frame of the focus; no entry
    /// leaves the senses out of the focus.
    fn set_places(&mut self, args: &Named) -> Result<(), Error> {
        if !args.has("places") {
            self.places = None;
            return Ok(());
        }
        if self.surprise.is_none() {
            return Err(refused("places are read by the focus: compose the brain with \
                                surprise=True"));
        }
        let rows = self.sensory.len();
        let shape = args.shape("places")?;
        let data = args.f64s("places").unwrap_or_default();
        if shape.len() != 2 || shape[0] != rows || shape[1] == 0 || !all_finite(&data)
            || data.len() != rows * shape[1]
        {
            return Err(refused(&format!(
                "places holds one finite place a sensory neuron, {rows} rows")));
        }
        // the frame of a held map whose cells draw the focus too
        let mapped = self.space.as_ref()
            .is_some_and(|space| space.surprise.as_ref().is_some_and(|s| s.size() != 0));
        if mapped && shape[1] != 2 {
            return Err(refused("places share one frame with the map's cells: 2 coordinates a \
                                place"));
        }
        self.places = Some(Rows { rows, cols: shape[1], data });
        Ok(())
    }

    /// What a view of the brain reads after a moment (`nursery/brainview.py`, `BrainReading`):
    /// the settled activation of the actor's state (`activation`, the first stream's, one a
    /// neuron of the connectome; absent before the brain's first moment), the latest
    /// dopamine (`dopamine`, one a stream, and its mean `dopamine.mean`; absent before the
    /// first outcome that learned) and how many times an outcome set it since the brain was
    /// made from its state (`dopamine.set`). The regions a view reads are the populations of
    /// `layout`. The view reads; the brain stays as it is.
    fn view(&self, out: &mut Named) -> Result<(), Error> {
        let actor = self.actor()?;
        let n = self.graph()?.n();
        if let Some(state) = actor.free.as_ref().filter(|s| s.activation.len() >= n) {
            out.put("activation", Array::from_f64(&[n], &state.activation[..n]));
        }
        if let Some(dopamine) = &actor.dopamine {
            out.put("dopamine", Array::from_f64(&[dopamine.len()], dopamine));
            out.put("dopamine.mean", Array::scalar_f64(np::mean(dopamine)));
        }
        out.put("dopamine.set", Array::scalar_i64(actor.dopamine_set as i64));
        Ok(())
    }

    /// What a caller reads once to give a moment its arrays: the senses' columns, the widths,
    /// the motor slots, the populations of the connectome (each its neurons' start and stop)
    /// and the map's cells, value groups and centers.
    fn layout(&self, out: &mut Named) -> Result<(), Error> {
        self.export_senses(out);
        out.put("inputs", Array::scalar_i64(self.inputs as i64));
        out.put("sensory", Array::scalar_i64(self.sensory.len() as i64));
        let sizes = &self.learner()?.slot_sizes;
        out.put("slots", Array::from_i64(&[sizes.len()], sizes));
        for (name, start, stop) in &self.populations {
            out.put(&format!("population.{name}"),
                    Array::from_i64(&[2], &[*start as i64, *stop as i64]));
        }
        if let Some(space) = &self.space {
            out.put("map.cells", Array::from_i64(&[2], &[space.nx as i64, space.ny as i64]));
            out.put("map.units", Array::scalar_i64(space.units as i64));
            out.put("map.width", Array::scalar_i64(space.width as i64));
            for (name, &(a, b)) in self.map_values.iter().zip(&space.groups) {
                out.put(&format!("map.value.{name}"), Array::from_i64(&[2], &[a as i64, b as i64]));
            }
            let centers: Vec<f64> = space.centers().iter().flat_map(|c| c.iter().copied()).collect();
            out.put("map.centers", Array::from_f64(&[space.count(), 2], &centers));
        }
        Ok(())
    }

    /// What a caller reads of the brain between moments: whether an action `live` issued
    /// awaits its outcome (`decision_id is not None`), the choice's own temperature
    /// (`learner.config.temperature`), the arousal's level and threshold (`arousal.level`,
    /// `arousal.threshold`, absent with no arousal), whether the brain holds records of bound moments (`bound is not None`) and
    /// the recall memory's consolidation (`recall.consolidation`, absent with no recall
    /// memory).
    fn status(&self, out: &mut Named) -> Result<(), Error> {
        out.put("pending", Array::from_bool(&[], &[self.decision_id().is_some()]));
        out.put("temperature", Array::scalar_f64(self.learner()?.config.temperature));
        if let Some(arousal) = &self.arousal {
            out.put("arousal.level", Array::scalar_f64(arousal.level));
            out.put("arousal.threshold", Array::scalar_f64(arousal.config.threshold));
        }
        out.put("records", Array::from_bool(&[], &[self.bound.is_some()]));
        if let Some(recall) = &self.recall {
            out.put("recall.consolidation", Array::scalar_f64(recall.config.consolidation));
        }
        Ok(())
    }

    /// `retune(**genes)` for the settings a life changes in a brain it takes, by the library's
    /// public names: `temperature` (the choice's, for the moments that follow, among them the
    /// outcome of an action issued before), the actor's steps `actor_eta`, `actor_eta_bias`
    /// (given with no entry it follows the synapses' step, `eta / 10`), `actor_eta_critic` and
    /// `actor_entropy`, the arousal's `arousal_threshold` and `arousal_heat`, the place
    /// records' `memory_rate` and `memory_amplitude`, and the recall memory's
    /// `recall_consolidation`. Every check comes before any change, in the library's order
    /// and with its words (`_configuration.real`, `Recall.setting`, `Recall._law`,
    /// `_configuration.configured` and each configuration's `__post_init__`): the memories'
    /// settings with their components, the learner's configuration (every retune of a learner
    /// whose nudge is the quadratic one is refused), the actor's, the arousal's. A setting
    /// crosses as a float64 of one entry; another array stands for what the library takes
    /// for no real scalar. Then, as `retune` publishes every setting: the reservoir is cut to
    /// its capacity (`_trim_episodes`), and where reward trains nothing of the recall
    /// memory's read (no `address_reward`, and no `position_reward` with position maps) the
    /// actor drops the read's eligibility and the contrast an awaited outcome holds. Another
    /// setting of the library's `retune` is a fault here.
    pub fn retune(&mut self, args: &Named) -> Result<(), Error> {
        if let Some(name) = args.order.iter().find(|name| !RETUNED.contains(&name.as_str())) {
            return Err(unported(&format!("retune of the setting {name}")));
        }
        const ALL: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);
        // the memories' settings, each with its component
        let mut rate = None;
        if args.has("memory_rate") {
            let memory = self.hippocampus.as_ref().ok_or_else(|| {
                refused("memory_rate requires its existing memory component")
            })?;
            let most = if memory.delta { 1.0 } else { f64::INFINITY };
            rate = Some(real(args, "memory_rate", "memory_rate", (0.0, most))?);
        }
        let mut amplitude = None;
        if args.has("memory_amplitude") {
            if self.hippocampus.is_none() {
                return Err(refused("memory_amplitude requires its existing memory component"));
            }
            amplitude = Some(real(args, "memory_amplitude", "memory_amplitude", ALL)?);
        }
        let mut consolidation = None;
        if args.has("recall_consolidation") {
            let recall = self.recall.as_ref().ok_or_else(|| {
                refused("recall_consolidation requires its existing memory component")
            })?;
            let value = real(args, "recall_consolidation", "consolidation",
                             (0.0, f64::INFINITY))?;
            if value != 0.0 && !recall.config.importance {
                return Err(refused("consolidation teaches the cortex the paid acts a read was \
                                    needed for, and releases the reads it was not: it needs \
                                    importance"));
            }
            consolidation = Some(value);
        }
        // the learner's configuration
        let mut temperature = None;
        if args.has("temperature") {
            let value = real(args, "temperature", "learning_temperature", ALL)?;
            if value <= 0.0 {
                return Err(refused("invalid learning configuration: temperature must be \
                                    finite and positive"));
            }
            temperature = Some(value);
        }
        if !self.learner()?.config.cross_entropy {
            return Err(refused("the quadratic nudge is retired: a learner with it is retuned \
                                nowhere"));
        }
        // the actor's: a bias step given with no entry follows the synapses' step
        let mut reward = self.actor()?.config.clone();
        let mut follows = false;
        if args.has("actor_eta") {
            reward.eta = real(args, "actor_eta", "actor_eta", ALL)?;
        }
        if args.has("actor_eta_bias") {
            follows = args.get("actor_eta_bias")?.f64s().is_some_and(|given| given.is_empty());
            if !follows {
                reward.eta_bias = real(args, "actor_eta_bias", "actor_eta_bias", ALL)?;
            }
        }
        if args.has("actor_eta_critic") {
            reward.eta_critic = real(args, "actor_eta_critic", "actor_eta_critic", ALL)?;
        }
        if args.has("actor_entropy") {
            reward.entropy = real(args, "actor_entropy", "actor_entropy", ALL)?;
        }
        if follows {
            if reward.eta < 0.0 {
                return Err(refused("invalid actor configuration: eta must be finite and \
                                    nonnegative"));
            }
            reward.eta_bias = reward.eta / 10.0;
        }
        for (name, value) in [("eta", reward.eta), ("eta_bias", reward.eta_bias),
                              ("eta_critic", reward.eta_critic), ("entropy", reward.entropy)] {
            if value < 0.0 {
                return Err(refused(&format!("invalid actor configuration: {name} must be \
                                             finite and nonnegative")));
            }
        }
        // the arousal's
        let mut roused = self.arousal.as_ref().map(|arousal| arousal.config.clone());
        for (key, name) in [("arousal_threshold", "threshold"), ("arousal_heat", "heat")] {
            if !args.has(key) {
                continue;
            }
            let config = roused.as_mut().ok_or_else(|| {
                refused("arousal settings require arousal=True or an arousal configuration")
            })?;
            let value = real(args, key, key, ALL)?;
            *(if name == "heat" { &mut config.heat } else { &mut config.threshold }) = value;
        }
        if let Some(config) = &roused {
            for (name, value) in [("threshold", config.threshold), ("heat", config.heat)] {
                if value < 0.0 {
                    return Err(refused(&format!("invalid arousal configuration: {name} is \
                                                 outside its range")));
                }
            }
        }
        // the critic reads on what it read: a centred one every neuron but the motor's
        let actor = self.actor()?;
        if actor.config.centred
            && actor.critic_index.len() + self.motor.len() != self.graph()?.n()
        {
            return Err(unported("retune of an actor whose critic reads other neurons"));
        }
        // every check passed: the settings are the brain's from here
        if let Some(temperature) = temperature {
            self.learner.as_mut().ok_or_else(|| fault("the brain holds no learner"))?
                .config.temperature = temperature;
        }
        self.trim_episodes()?;
        self.actor_mut()?.config = reward;
        if let (Some(arousal), Some(config)) = (self.arousal.as_mut(), roused) {
            arousal.config = config;
        }
        if let Some(memory) = self.hippocampus.as_mut() {
            memory.rate = rate.unwrap_or(memory.rate);
            memory.amplitude = amplitude.unwrap_or(memory.amplitude);
        }
        if let Some(records) = self.episodic.as_mut() {
            // the context records follow the place records; the direct payments keep theirs
            let memory = &mut records.temporal;
            memory.rate = rate.unwrap_or(memory.rate);
            memory.amplitude = amplitude.unwrap_or(memory.amplitude);
        }
        if let (Some(recall), Some(consolidation)) = (self.recall.as_mut(), consolidation) {
            recall.config.consolidation = consolidation;
        }
        let trained = self.recall.as_ref().map(|recall| {
            recall.config.address_reward != 0.0
                || (recall.config.position_reward != 0.0
                    && recall.maps.get(POSITION_MAPS).is_some_and(|maps| !maps.is_empty()))
        });
        if trained == Some(false) {
            let actor = self.actor_mut()?;
            actor.trace_memory = None;
            actor.pending_memory = None;
        }
        Ok(())
    }

    /// `arousal.level = level`: the level as given, which the next moment's law takes up. A
    /// brain with no arousal takes no notice.
    fn set_arousal(&mut self, args: &Named) -> Result<(), Error> {
        let level = args.f64("level")?;
        if let Some(arousal) = self.arousal.as_mut() {
            arousal.level = level;
        }
        Ok(())
    }

    /// `space.surprise.last[0]`: the map's surprise at each cell at this moment, for the first
    /// stream; nothing for a map with no surprise.
    fn map_surprise(&self, out: &mut Named) -> Result<(), Error> {
        let map = self.space.as_ref().ok_or_else(|| fault("the brain holds no map"))?;
        if let Some(surprise) = &map.surprise {
            let cells = surprise.last.len() / surprise.streams.max(1);
            out.put("last", Array::from_f64(&[cells], &surprise.last[..cells]));
        }
        Ok(())
    }

    /// `Map.reset()` of the brain's own map: the carried activity emptied, the map then holds
    /// no thing; with surprise the latest reading is emptied with it. What each cell is used
    /// to is learned and stays.
    fn map_reset(&mut self) -> Result<(), Error> {
        let map = self.space.as_mut().ok_or_else(|| fault("the brain holds no map"))?;
        if let Some(surprise) = map.surprise.as_mut() {
            surprise.reset(1);
        }
        map.potential.fill(0.0);
        map.clock.fill(0.0);
        map.lost.fill(0.0);
        map.doubt.fill(0.0);
        map.sensed.clear();
        map.reading.fill(0.0);
        map.views.clear();
        if map.physics.is_some() {
            map.motion.fill(0.0);
        }
        Ok(())
    }

    // -- calls by name (the handle's, and the replay's)

    /// The rows `x` of a check's call into the middle of a moment: one column an input.
    /// Rows of another width are refused.
    fn whole_rows(&self, args: &Named) -> Result<Rows, Error> {
        let x = Rows::read(args, "x")?;
        if x.cols != self.inputs {
            return Err(refused("the rows of a moment hold one column an input"));
        }
        Ok(x)
    }

    /// One call of the brain by name on named arguments. The senses a moment gives cross as
    /// `senses.<name>` (a field as `senses.<name>/<field>`), rows given whole as
    /// `observations`.
    pub fn call(&mut self, method: &str, args: &Named, out: &mut Named) -> Result<(), Error> {
        if let Some(inner) = method.strip_prefix("map.") {
            if inner == "reset" {
                return self.map_reset();
            }
            if inner == "surprise" {
                return self.map_surprise(out);
            }
            let map = self.space.as_mut().ok_or_else(|| fault("the brain holds no map"))?;
            return map.call(inner, args, out);
        }
        if let Some(inner) = method.strip_prefix("orienting.") {
            if !matches!(inner, "gains" | "bearing") {
                return Err(Error::Missing(method.to_string()));
            }
            let orienting = self.orienting.as_mut()
                .ok_or_else(|| fault("the brain holds no orienting"))?;
            return orienting.call(inner, args, out);
        }
        let n = self.graph()?.n();
        match method {
            "surprise.moment" => {
                let told = self.surprise.as_ref().ok_or_else(|| fault("the brain holds no surprise"))?
                    .moment();
                out.put("moment", Array::from_f64(&[told.len()], &told));
            }
            "focus" => {
                Focus::export(self.orienting.as_ref().and_then(|o| o.focus.as_ref()), "focus", out);
            }
            "places" => self.set_places(args)?,
            "status" => self.status(out)?,
            "retune" => self.retune(args)?,
            "arousal.set" => self.set_arousal(args)?,
            "last_rest" => put_readings(&self.last_rest, "rest.", out),
            "layout" => self.layout(out)?,
            "view" => self.view(out)?,
            "say" => out.put("said", self.say(args)?.array()),
            "bound.said_from" => {
                // where each stream's latest said sound came from, by its code
                let from = &self.bound.as_ref()
                    .ok_or_else(|| fault("the brain holds no bound records"))?.said_from;
                out.put("said_from", Array::from_i64(&[from.len()], from));
            }
            "lesson" => put_readings(&self.lesson(args)?, "", out),
            "live" => out.put("action", labels_array(&self.live(args)?)),
            "learn" => put_readings(&self.learn(args)?, "", out),
            "rest" => put_readings(&self.rest(args)?, "rest.", out),
            "reset" => {
                if args.has("keep.invalid") {
                    return Err(refused("keep names 'slots' and 'arousal'"));
                }
                if args.has("keep.slots") && flag(args, "keep.slots")? {
                    return Err(unported("reset that keeps the recall memory's slots"));
                }
                if args.has("keep.arousal") && !flag(args, "keep.arousal")? {
                    return Err(unported("reset of the arousal's state"));
                }
                self.reset()?;
            }
            "_observations" => {
                let complete = !(args.has("memory") && !flag(args, "memory")?);
                out.put("x", self.observations(args, complete)?.array());
            }
            "_settled" => {
                let (drive, free) = self.settled(&self.whole_rows(args)?)?;
                out.put("drive", drive.array());
                free.export("free", n, out);
            }
            "_surprised" => self.surprised(&self.whole_rows(args)?)?,
            "_choose" => {
                // one number heats every slot alike
                let heat = match args.has("temperature") {
                    true => Some(match args.f64s("temperature")? {
                        one if one.len() == 1 => Heat::One(one[0]),
                        each => Heat::Each(each),
                    }),
                    false => None,
                };
                let action = self.choose(&self.whole_rows(args)?, &Rows::read(args, "drive")?,
                                         State::import(args, "free", n)?, flag(args, "greedy")?,
                                         heat.as_ref())?;
                out.put("action", labels_array(&action));
            }
            "state" => {}  // the state as the core holds it: a round trip
            _ => return Err(Error::Missing(method.to_string())),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    /// A world's animals live on threads of their own.
    #[test]
    fn a_brain_moves_between_threads() {
        fn sent<T: Send + Sync>() {}
        sent::<super::Brain>();
    }

    /// The reservoir's draws are those of `learning._mixed` (splitmix64).
    #[test]
    fn the_reservoir_counts_as_the_library_does() {
        assert_eq!(super::mixed(0), 0xE220_A839_7B1D_CDAF);
        assert_eq!(super::reservoir_slot(5, 3, 8), Some(3));
        assert_eq!(super::reservoir_cut(9, 4, 8), vec![0, 1, 2, 3]);
    }
}
