//! `cadence.learning.Learner`: the plastic efficacies and biases of a graph and the rule's last
//! half (`apply`, and `_compiled_apply` where the compiled pass serves), the free phase
//! (`free`), a lesson's or an action's targets (`targets`, `_labels`, `soft_targets`) and a
//! lesson's step (`step`: the free phase and its check, the rows a surprise lesson teaches, the
//! slots it leaves open, the two nudged phases and their checks, the update, the credit window's
//! report). The configuration, the counts, the optimizer's running moments, the lesson counts
//! and the credit window's runs cross whole; the credit plan crosses as the Python built it
//! from the connectome's populations.
//!
//! The learner reads and replaces the graph a brain holds (the Python's `learner.brain`, held
//! by its `GraphHolder`): its methods take that graph from the caller. `LearnerPart` holds the
//! two together, as `cadence.core.parts.learner` crosses them.

use super::graph::{Graph, Nudge, Rows, State, Temperature};
use crate::lesson;
use crate::np;
use crate::state::{Array, Error, Named};
use crate::{Index, View};

fn refused(text: &str) -> Error {
    Error::Refused(text.to_string())
}

/// `learning._RELATIVE_TINY`: under the projection-relative floor.
const RELATIVE_TINY: f64 = 1e-12;

/// The three phases of a lesson (`LearnedState`), every row taught.
#[derive(Clone, Debug, PartialEq)]
pub struct Learned {
    pub free: State,
    pub nudged: State,
    pub opposite: State,
}

/// What `step` returns: the `LearnedState` (a phase that did not run is None; a lesson the free
/// answer agreed with holds the free state as `nudged` too), the rows taught under `surprise`
/// (one flag per row offered, None where every row is taught without judging) and the report.
#[derive(Clone, Debug, PartialEq)]
pub struct Stepped {
    pub free: Option<State>,
    pub nudged: Option<State>,
    pub opposite: Option<State>,
    pub taught: Option<Vec<bool>>,
    pub report: Vec<(String, f64)>,
}

impl Stepped {
    pub fn export(&self, n: usize, out: &mut Named) {
        for (name, state) in [("free", &self.free), ("nudged", &self.nudged),
                              ("opposite", &self.opposite)] {
            if let Some(state) = state {
                state.export(name, n, out);
            }
        }
        if let Some(taught) = &self.taught {
            out.put("taught", Array::from_bool(&[taught.len()], taught));
        }
        for (name, value) in &self.report {
            out.put(&format!("report.{name}"), Array::scalar_f64(*value));
        }
    }
}

/// `CreditPlan`: the hidden neurons (an input, and a path to the outputs), the regions the
/// credit report reads (a population's hidden neurons, by name, in the populations' order) and
/// each neuron's distance from the outputs along the synapses (-1 where none leads there).
#[derive(Clone, Debug, PartialEq)]
pub struct CreditPlan {
    pub hidden: Vec<bool>,
    pub regions: Vec<(String, Vec<usize>)>,
    pub motor_distance: Vec<i64>,
}

/// `_PHASE_KEYS`: what a report holds of each phase.
const PHASE_KEYS: [&str; 7] = ["steps", "residual", "residual_checks", "damping_halvings",
                               "stagnation_checks", "row_sweeps", "row_residual_checks"];

/// A finite phase of a lesson as its report reads it: its sweeps and its one check's residual
/// per row.
struct Phase {
    name: &'static str,
    steps: i64,
    residual: Vec<f64>,
}

/// A report's entry written as a dict writes it: over the entry of that name, else at the end.
fn put(report: &mut Vec<(String, f64)>, name: &str, value: f64) {
    match report.iter_mut().find(|(k, _)| k == name) {
        Some(entry) => entry.1 = value,
        None => report.push((name.to_string(), value)),
    }
}

/// `_phase_report(phases, accepted=True, qualified=False)`: the work of a finite lesson's
/// phases.
fn phase_report(phases: &[Phase]) -> Vec<(String, f64)> {
    let mut report = Vec::new();
    let offered = phases[0].residual.len() as f64;
    put(&mut report, "accepted", 1.0);
    put(&mut report, "qualified", 0.0);
    put(&mut report, "qualification_required", 0.0);
    put(&mut report, "attempted_presentations", offered);
    put(&mut report, "accepted_presentations", offered);
    let (mut steps, mut sweeps, mut rows_checked) = (0i64, 0i64, 0i64);
    for phase in phases {
        let rows = phase.residual.len() as i64;
        let name = phase.name;
        put(&mut report, &format!("{name}_steps"), phase.steps as f64);
        put(&mut report, &format!("{name}_residual"), np::max(&phase.residual));
        put(&mut report, &format!("{name}_residual_checks"), 1.0);
        put(&mut report, &format!("{name}_damping_halvings"), 0.0);
        put(&mut report, &format!("{name}_stagnation_checks"), 0.0);
        put(&mut report, &format!("{name}_row_sweeps"), (rows * phase.steps) as f64);
        put(&mut report, &format!("{name}_row_residual_checks"), rows as f64);
        steps += phase.steps;
        sweeps += rows * phase.steps;
        rows_checked += rows;
    }
    put(&mut report, "total_steps", steps as f64);
    put(&mut report, "total_residual_checks", phases.len() as f64);
    put(&mut report, "total_stagnation_checks", 0.0);
    put(&mut report, "total_row_sweeps", sweeps as f64);
    put(&mut report, "total_row_residual_checks", rows_checked as f64);
    report
}

/// `_taught_report(taught, batch)`: the rows offered, taught and agreed with.
fn taught_report(report: &mut Vec<(String, f64)>, taught: Option<&[bool]>, batch: usize) {
    let count = match taught {
        None => batch,
        Some(t) => t.iter().filter(|&&x| x).count(),
    } as f64;
    put(report, "attempted_presentations", batch as f64);
    put(report, "accepted_presentations", count);
    put(report, "agreed_presentations", batch as f64 - count);
}

/// The rows of `x` (`cols` a row) a mask marks, in order.
fn taken<T: Copy>(x: &[T], cols: usize, rows: &[bool]) -> Vec<T> {
    let mut out = Vec::with_capacity(x.len());
    for (r, &keep) in rows.iter().enumerate() {
        if keep {
            out.extend_from_slice(&x[r * cols..(r + 1) * cols]);
        }
    }
    out
}

/// `_rows(state, rows)`: a state restricted to the rows of a mask. A new state: it keeps no
/// record of its own, so a settle from it publishes from its potentials.
fn state_rows(state: &State, rows: &[bool], n: usize) -> State {
    State {
        batch: rows.iter().filter(|&&x| x).count(),
        v: taken(&state.v, n, rows),
        activation: taken(&state.activation, n, rows),
        adaptation: taken(&state.adaptation, n, rows),
        steps: state.steps,
        activity_change: state.activity_change.as_ref().map(|c| taken(c, 1, rows)),
        published: false,
    }
}

/// A view of a run a pass only reads.
fn seen(x: &[f64]) -> View<f64> {
    View { p: x.as_ptr() as *mut f64, n0: x.len(), n1: 1, len: x.len() }
}

/// A view of a run a pass writes.
fn held(x: &mut [f64]) -> View<f64> {
    View { p: x.as_mut_ptr(), n0: x.len(), n1: 1, len: x.len() }
}

fn index(x: &[i64]) -> Index {
    Index::Wide(View { p: x.as_ptr() as *mut i64, n0: x.len(), n1: 1, len: x.len() })
}

/// `_projections`: the block each synapse's entry lies in (`layout.block_of_edge`) and the
/// range each neuron lies in.
fn projections(graph: &Graph) -> (Vec<i64>, Vec<i64>) {
    let blocks = graph.edge_index.iter()
        .map(|&x| graph.offset.partition_point(|&o| o <= x) as i64 - 1).collect();
    let ranges = (0..graph.n() as i64)
        .map(|i| graph.starts.partition_point(|&s| s <= i) as i64 - 1).collect();
    (blocks, ranges)
}

/// Each group's root mean square, `sqrt(power / count)` of `_group_power` (its squares summed
/// in index order, its members at least one).
fn group_roots(values: &[f64], group: &[i64], size: usize) -> Result<Vec<f64>, Error> {
    let (mut power, mut count) = (vec![0.0; size], vec![0.0; size]);
    let code = unsafe {
        lesson::group_power_pass(seen(values), index(group), held(&mut power), held(&mut count))
    };
    if code < 0 {
        return Err(Error::Shape("the group power's pass refused its arrays".into()));
    }
    Ok(power.iter().zip(&count).map(|(p, c)| np::sqrt(p / c)).collect())
}

/// A lesson's label for a motor slot it leaves open (`learning.OPEN`).
pub const OPEN: i64 = -1;

/// `LearnerConfig`, its fields in the dataclass's order.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub beta: f64,
    pub eta: f64,
    pub eta_bias: f64,
    pub free_steps: i64,
    pub nudged_steps: i64,
    pub tolerance: Option<f64>,
    /// `nudge == "cross_entropy"` (else `"quadratic"`).
    pub cross_entropy: bool,
    pub temperature: f64,
    pub normalize: f64,
    pub normalize_floor: f64,
    pub momentum: f64,
    pub scale_cap: f64,
    pub qualified: bool,
    pub damping: i64,
    pub surprise: bool,
    pub surprise_share: bool,
    pub normalize_relative: f64,
    pub nudged_fixed: bool,
    /// The credit window: lessons with motor movement over which a region's contrast may stay
    /// low before a warning; 0 for no credit report. The drive budget, the credit transport and
    /// the surprise by slot are off in every learner the core holds.
    pub credit_window: i64,
    /// Composed lessons between two feedback calibrations, 0 for none. The core runs no
    /// calibration: `scheduled_credit` faults at the lesson where the library would run one.
    pub credit_calibration: i64,
    pub rehearsal: f64,
    pub rehearsal_capacity: i64,
    pub fast_settle: bool,
    pub compiled_moment: bool,
}

impl Config {
    fn import(s: &Named) -> Result<Config, Error> {
        let f = |k: &str| s.f64(&format!("config.{k}"));
        let i = |k: &str| s.i64(&format!("config.{k}"));
        let b = |k: &str| -> Result<bool, Error> { Ok(s.bools(&format!("config.{k}"))?[0]) };
        Ok(Config {
            beta: f("beta")?,
            eta: f("eta")?,
            eta_bias: f("eta_bias")?,
            free_steps: i("free_steps")?,
            nudged_steps: i("nudged_steps")?,
            tolerance: if s.has("config.tolerance") { Some(f("tolerance")?) } else { None },
            cross_entropy: b("cross_entropy")?,
            temperature: f("temperature")?,
            normalize: f("normalize")?,
            normalize_floor: f("normalize_floor")?,
            momentum: f("momentum")?,
            scale_cap: f("scale_cap")?,
            qualified: b("qualified")?,
            damping: i("damping")?,
            surprise: b("surprise")?,
            surprise_share: b("surprise_share")?,
            normalize_relative: f("normalize_relative")?,
            nudged_fixed: b("nudged_fixed")?,
            credit_window: i("credit_window")?,
            credit_calibration: if s.has("config.credit_calibration") {
                i("credit_calibration")?
            } else {
                0
            },
            rehearsal: f("rehearsal")?,
            rehearsal_capacity: i("rehearsal_capacity")?,
            fast_settle: b("fast_settle")?,
            compiled_moment: b("compiled_moment")?,
        })
    }

    fn export(&self, out: &mut Named) {
        let f = |out: &mut Named, k: &str, x: f64| out.put(&format!("config.{k}"), Array::scalar_f64(x));
        let i = |out: &mut Named, k: &str, x: i64| out.put(&format!("config.{k}"), Array::scalar_i64(x));
        let b = |out: &mut Named, k: &str, x: bool| {
            out.put(&format!("config.{k}"), Array::from_bool(&[], &[x]))
        };
        f(out, "beta", self.beta);
        f(out, "eta", self.eta);
        f(out, "eta_bias", self.eta_bias);
        i(out, "free_steps", self.free_steps);
        i(out, "nudged_steps", self.nudged_steps);
        if let Some(t) = self.tolerance {
            f(out, "tolerance", t);
        }
        b(out, "cross_entropy", self.cross_entropy);
        f(out, "temperature", self.temperature);
        f(out, "normalize", self.normalize);
        f(out, "normalize_floor", self.normalize_floor);
        f(out, "momentum", self.momentum);
        f(out, "scale_cap", self.scale_cap);
        b(out, "qualified", self.qualified);
        i(out, "damping", self.damping);
        b(out, "surprise", self.surprise);
        b(out, "surprise_share", self.surprise_share);
        f(out, "normalize_relative", self.normalize_relative);
        b(out, "nudged_fixed", self.nudged_fixed);
        i(out, "credit_window", self.credit_window);
        i(out, "credit_calibration", self.credit_calibration);
        f(out, "rehearsal", self.rehearsal);
        i(out, "rehearsal_capacity", self.rehearsal_capacity);
        b(out, "fast_settle", self.fast_settle);
        b(out, "compiled_moment", self.compiled_moment);
    }
}

/// Labels of a lesson or an action: `(batch,)`, or `(batch, slots)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Labels {
    pub data: Vec<i64>,
    pub shape: Vec<usize>,
}

/// `np.abs(x).mean()`, the sizes written over `x`.
fn mean_size(x: &mut [f64]) -> f64 {
    x.iter_mut().for_each(|v| *v = v.abs());
    np::mean(x)
}

/// The buffers an update reuses, which hold no state: the step, and the efficacies, weights and
/// biases that go to the graph (and come back from it as its old ones). A copy starts without
/// them, and any two compare equal.
#[derive(Default)]
pub struct Rooms {
    d: Vec<f64>,
    scale: Vec<f64>,
    weights: Vec<f64>,
    bias: Vec<f64>,
}

impl Clone for Rooms {
    fn clone(&self) -> Rooms {
        Rooms::default()
    }
}

impl PartialEq for Rooms {
    fn eq(&self, _: &Rooms) -> bool {
        true
    }
}

impl std::fmt::Debug for Rooms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Rooms")
    }
}

/// `Learner`: a graph's plastic parameters and the rule's step.
#[derive(Clone, Debug, PartialEq)]
pub struct Learner {
    pub config: Config,
    pub output_index: Vec<i64>,
    pub slot_sizes: Vec<i64>,
    pub plastic_synapses: Vec<bool>,
    pub plastic_neurons: Vec<bool>,
    pub reciprocal: bool,
    pub tie_groups: Option<Vec<i64>>,
    pub synapse_rate: Option<Vec<f64>>,
    pub updates: i64,
    pub contrast_updates: i64,
    pub velocity: Vec<f64>,
    pub velocity_bias: Vec<f64>,
    pub second_moment: Vec<f64>,
    pub second_moment_bias: Vec<f64>,
    /// The finite lessons that ran a free phase, and those whose free phase used its whole
    /// budget (`_warn_exhausted`).
    pub finite_lessons: i64,
    pub exhausted_lessons: i64,
    /// The credit plan, where the credit window is on (`_credit_plan`).
    pub credit: Option<CreditPlan>,
    /// `_credit_streaks`: each region's run of lessons with motor movement its contrast stayed
    /// low over, in the order the runs began.
    pub credit_streaks: Vec<(String, i64)>,
    /// One for an output neuron, zero elsewhere.
    pub output_mask: Vec<f64>,
    pub slot_offsets: Vec<i64>,
    /// The slot of each output neuron, -1 elsewhere, with more than one slot.
    pub output_groups: Option<Vec<i64>>,
    /// Each synapse's reciprocal partner, -1 for none.
    partner: Vec<i64>,
    paired: Vec<usize>,
    paired_reverse: Vec<usize>,
    members: Vec<usize>,
    member_groups: Vec<usize>,
    member_count: Vec<f64>,
    rooms: Rooms,
}

impl Learner {
    /// The neurons of the learner's graph.
    pub fn n(&self) -> usize {
        self.output_mask.len()
    }
    pub fn slot_count(&self) -> usize {
        self.slot_sizes.len()
    }
    /// `slot_size`: the size every slot has, or 0 where they differ.
    pub fn slot_size(&self) -> i64 {
        let first = self.slot_sizes[0];
        if self.slot_sizes.iter().all(|&k| k == first) { first } else { 0 }
    }

    /// The learner of the state `s` (its own entries; a `graph.*` there is the graph's) on
    /// `graph`.
    pub fn import(s: &Named, graph: &Graph) -> Result<Learner, Error> {
        let (n, e) = (graph.n(), graph.synapses());
        let opt_i = |k: &str| -> Result<Option<Vec<i64>>, Error> {
            if s.has(k) { Ok(Some(s.i64s(k)?)) } else { Ok(None) }
        };
        let count = |k: &str| -> Result<i64, Error> { if s.has(k) { s.i64(k) } else { Ok(0) } };
        let credit = if s.has("credit.hidden") {
            let named = s.under("credit.regions");
            let mut regions = Vec::with_capacity(named.order.len());
            for name in &named.order {
                let index = named.i64s(name)?;
                if index.iter().any(|&i| i < 0 || i as usize >= n) {
                    return Err(refused("a credit region holds neurons of the graph"));
                }
                regions.push((name.clone(), index.iter().map(|&i| i as usize).collect()));
            }
            let plan = CreditPlan { hidden: s.bools("credit.hidden")?, regions,
                                    motor_distance: s.i64s("credit.motor_distance")? };
            if plan.hidden.len() != n || plan.motor_distance.len() != n {
                return Err(refused("the credit plan fits the graph"));
            }
            Some(plan)
        } else {
            None
        };
        let runs = s.under("credit.streaks");
        let mut credit_streaks = Vec::with_capacity(runs.order.len());
        for name in &runs.order {
            credit_streaks.push((name.clone(), runs.i64(name)?));
        }
        let mut learner = Learner {
            config: Config::import(s)?,
            output_index: s.i64s("outputs")?,
            slot_sizes: s.i64s("slot_sizes")?,
            plastic_synapses: s.bools("plastic_synapses")?,
            plastic_neurons: s.bools("plastic_neurons")?,
            reciprocal: s.bools("reciprocal")?[0],
            tie_groups: opt_i("tie_groups")?,
            synapse_rate: if s.has("synapse_rate") { Some(s.f64s("synapse_rate")?) } else { None },
            updates: s.i64("updates")?,
            contrast_updates: s.i64("contrast_updates")?,
            velocity: s.f64s("velocity")?,
            velocity_bias: s.f64s("velocity_bias")?,
            second_moment: s.f64s("second_moment")?,
            second_moment_bias: s.f64s("second_moment_bias")?,
            finite_lessons: count("finite_lessons")?,
            exhausted_lessons: count("exhausted_lessons")?,
            credit,
            credit_streaks,
            output_mask: vec![0.0; n],
            slot_offsets: vec![],
            output_groups: None,
            partner: vec![-1; e],
            paired: vec![],
            paired_reverse: vec![],
            members: vec![],
            member_groups: vec![],
            member_count: vec![],
            rooms: Rooms::default(),
        };
        learner.derive(graph)?;
        Ok(learner)
    }

    /// The learner's own entries, after its graph's (`graph.*`, which the caller writes).
    pub fn export(&self, out: &mut Named) {
        self.config.export(out);
        let i = |x: &[i64]| Array::from_i64(&[x.len()], x);
        let f = |x: &[f64]| Array::from_f64(&[x.len()], x);
        out.put("outputs", i(&self.output_index));
        out.put("slot_sizes", i(&self.slot_sizes));
        out.put("plastic_synapses", Array::from_bool(&[self.plastic_synapses.len()],
                                                     &self.plastic_synapses));
        out.put("plastic_neurons", Array::from_bool(&[self.plastic_neurons.len()],
                                                    &self.plastic_neurons));
        out.put("reciprocal", Array::from_bool(&[], &[self.reciprocal]));
        if let Some(t) = &self.tie_groups {
            out.put("tie_groups", i(t));
        }
        if let Some(r) = &self.synapse_rate {
            out.put("synapse_rate", f(r));
        }
        out.put("updates", Array::scalar_i64(self.updates));
        out.put("contrast_updates", Array::scalar_i64(self.contrast_updates));
        out.put("velocity", f(&self.velocity));
        out.put("velocity_bias", f(&self.velocity_bias));
        out.put("second_moment", f(&self.second_moment));
        out.put("second_moment_bias", f(&self.second_moment_bias));
        out.put("finite_lessons", Array::scalar_i64(self.finite_lessons));
        out.put("exhausted_lessons", Array::scalar_i64(self.exhausted_lessons));
        if let Some(plan) = &self.credit {
            out.put("credit.hidden", Array::from_bool(&[plan.hidden.len()], &plan.hidden));
            out.put("credit.motor_distance", i(&plan.motor_distance));
            for (name, index) in &plan.regions {
                let index: Vec<i64> = index.iter().map(|&k| k as i64).collect();
                out.put(&format!("credit.regions.{name}"), i(&index));
            }
        }
        for (name, run) in &self.credit_streaks {
            out.put(&format!("credit.streaks.{name}"), Array::scalar_i64(*run));
        }
    }

    /// `__post_init__`: the outputs' mask and slots, the reciprocal pairs and the tied groups,
    /// with its refusals.
    fn derive(&mut self, graph: &Graph) -> Result<(), Error> {
        let (n, e) = (graph.n(), graph.synapses());
        let o = &self.output_index;
        if o.is_empty() || o.iter().any(|&i| i < 0 || i as usize >= n) {
            return Err(refused("outputs must contain neuron indices of the connectome"));
        }
        let mut sorted = o.clone();
        sorted.sort_unstable();
        if sorted.windows(2).any(|w| w[0] == w[1]) {
            return Err(refused("outputs must contain distinct neuron indices"));
        }
        if self.slot_sizes.is_empty() || self.slot_sizes.iter().any(|&k| k < 1)
            || self.slot_sizes.iter().sum::<i64>() != o.len() as i64
        {
            return Err(refused("slot sizes must be positive and add up to the output neurons"));
        }
        if self.plastic_synapses.len() != e || self.plastic_neurons.len() != n
            || [&self.velocity, &self.second_moment].iter().any(|x| x.len() != e)
            || [&self.velocity_bias, &self.second_moment_bias].iter().any(|x| x.len() != n)
        {
            return Err(refused("the learner's masks and moments fit the graph"));
        }
        if let Some(r) = &self.synapse_rate {
            if r.len() != e || r.iter().any(|x| !x.is_finite() || *x < 0.0) {
                return Err(refused("synapse_rate must be a finite nonnegative vector"));
            }
        }
        for &i in o {
            self.output_mask[i as usize] = 1.0;
        }
        let mut offset = 0i64;
        self.slot_offsets = self.slot_sizes.iter().map(|&k| {
            let at = offset;
            offset += k;
            at
        }).collect();
        if self.slot_count() > 1 {
            let mut groups = vec![-1i64; n];
            let mut at = 0usize;
            for (slot, &size) in self.slot_sizes.iter().enumerate() {
                for _ in 0..size {
                    groups[o[at] as usize] = slot as i64;
                    at += 1;
                }
            }
            self.output_groups = Some(groups);
        }
        // the reciprocal pairs: the synapse whose key is this one's reverse key
        if self.reciprocal && e > 0 {
            let (pre, post) = (&graph.pre, &graph.post);
            let key: Vec<i64> = (0..e).map(|k| post[k] * n as i64 + pre[k]).collect();
            let mut order: Vec<usize> = (0..e).collect();
            order.sort_by_key(|&k| key[k]);
            let sorted: Vec<i64> = order.iter().map(|&k| key[k]).collect();
            for k in 0..e {
                let want = pre[k] * n as i64 + post[k];
                let hit = sorted.partition_point(|&x| x < want).min(e - 1);
                if sorted[hit] == want {
                    self.partner[k] = order[hit] as i64;
                }
            }
        }
        self.paired = (0..e).filter(|&k| self.partner[k] >= 0).collect();
        self.paired_reverse = self.paired.iter().map(|&k| self.partner[k] as usize).collect();
        if self.paired_reverse.iter().zip(&self.paired).any(|(&r, &k)| self.partner[r] != k as i64) {
            return Err(refused("reciprocal learning needs unique pairs; merge with from_synapses first"));
        }
        if let Some(groups) = &self.tie_groups {
            if groups.len() != e || groups.iter().any(|&g| g < -1) {
                return Err(refused("tie_groups must be an integer per synapse, -1 for untied"));
            }
            let mut members: Vec<usize> = (0..e).filter(|&k| groups[k] >= 0).collect();
            let partners: Vec<usize> = members.iter().filter(|&&k| self.partner[k] >= 0)
                .map(|&k| self.partner[k] as usize).collect();
            members.extend(partners);
            members.sort_unstable();
            members.dedup();
            // the members joined over their pairs and their groups (any labels of the classes)
            let mut parent: std::collections::HashMap<usize, usize> =
                members.iter().map(|&k| (k, k)).collect();
            fn root(parent: &mut std::collections::HashMap<usize, usize>, mut i: usize) -> usize {
                while parent[&i] != i {
                    let up = parent[&parent[&i]];
                    parent.insert(i, up);
                    i = up;
                }
                i
            }
            let mut representatives: std::collections::HashMap<i64, usize> = Default::default();
            for &k in &members {
                if self.partner[k] >= 0 {
                    let (a, b) = (root(&mut parent, k), root(&mut parent, self.partner[k] as usize));
                    parent.insert(a, b);
                }
                let g = groups[k];
                if g >= 0 {
                    let rep = *representatives.entry(g).or_insert(k);
                    let (a, b) = (root(&mut parent, k), root(&mut parent, rep));
                    parent.insert(a, b);
                }
            }
            let roots: Vec<usize> = members.iter().map(|&k| root(&mut parent, k)).collect();
            let mut labels = roots.clone();
            labels.sort_unstable();
            labels.dedup();
            self.member_groups = roots.iter().map(|r| labels.partition_point(|x| x < r)).collect();
            self.member_count = vec![0.0; labels.len()];
            for &g in &self.member_groups {
                self.member_count[g] += 1.0;
            }
            self.members = members;
        }
        Ok(())
    }

    // -- phases

    /// `free(drive, warm=)`: the net's own answer on `graph`, settled with the input alone.
    pub fn free(&self, graph: &Graph, drive: &Rows, warm: Option<&State>)
                -> Result<State, Error> {
        let cfg = &self.config;
        if cfg.qualified {
            let tolerance = cfg.tolerance
                .ok_or_else(|| refused("qualified learning requires a finite residual tolerance"))?;
            let phase = graph.equilibrate(drive, cfg.free_steps, 32, tolerance, warm, None, None,
                                          cfg.damping, false)?;
            if !phase.qualified() {
                return Err(refused("the free phase did not qualify"));
            }
            // `replace(phase.state, steps=phase.steps)`: a new state, without the record
            return Ok(State { steps: phase.steps, published: false, ..phase.state });
        }
        graph.settle_batch(drive, cfg.free_steps, warm, None, None, cfg.tolerance)
    }

    /// `_labels(labels, open=)`: validated class labels.
    pub fn labels(&self, labels: &Labels, open: bool) -> Result<Labels, Error> {
        let slots = self.slot_count();
        let ndim = labels.shape.len();
        if slots > 1 {
            if ndim != 2 || labels.shape[1] != slots {
                return Err(refused("a slotted learner takes labels shaped (batch, slots)"));
            }
        } else if ndim != 1 {
            return Err(refused("labels must have shape (batch,) for a single output slot"));
        }
        let width = if ndim == 2 { labels.shape[1] } else { 1 };
        for (k, &x) in labels.data.iter().enumerate() {
            let size = self.slot_sizes[if slots > 1 { k % width } else { 0 }];
            if x >= size {
                return Err(refused("a label lies outside its output slot's choices"));
            }
        }
        if labels.data.iter().any(|&x| x < 0) {
            if !open || slots == 1 || labels.data.iter().any(|&x| x < OPEN) {
                return Err(refused("a label lies outside its output slot's choices"));
            }
            if labels.data.chunks(width).any(|row| row.iter().all(|&x| x < 0)) {
                return Err(refused("a lesson's row labels at least one slot: every slot is open"));
            }
        }
        Ok(labels.clone())
    }

    /// `targets(labels)`: each row's target activation, `(batch, n)`.
    pub fn targets(&self, labels: &Labels) -> Result<Vec<f64>, Error> {
        let labels = self.labels(labels, true)?;
        let n = self.n();
        let batch = labels.shape.first().copied().unwrap_or(0);
        let mut target = vec![0.0f64; batch * n];
        let slots = self.slot_count();
        for b in 0..batch {
            for k in 0..slots {
                let x = labels.data[b * slots + k];
                if x >= 0 {
                    let neuron = self.output_index[(x + self.slot_offsets[k]) as usize] as usize;
                    target[b * n + neuron] = 1.0;
                }
            }
        }
        Ok(target)
    }

    // -- the rule's step

    /// `held()`: the synapses a rate of zero holds, and the neurons whose every inbound synapse
    /// it holds (None for each where there are none).
    fn held_neurons(&self, graph: &Graph) -> Option<Vec<bool>> {
        let rate = self.synapse_rate.as_ref()?;
        if rate.is_empty() || rate.iter().all(|&r| r > 0.0) {
            return None;
        }
        let n = self.n();
        let (mut inbound, mut stopped) = (vec![0usize; n], vec![0usize; n]);
        for (k, &j) in graph.post.iter().enumerate() {
            inbound[j as usize] += 1;
            if rate[k] == 0.0 {
                stopped[j as usize] += 1;
            }
        }
        let neurons: Vec<bool> = (0..n).map(|i| inbound[i] > 0 && stopped[i] == inbound[i]).collect();
        neurons.iter().any(|&x| x).then_some(neurons)
    }

    /// `_stepping_neurons()`: the neurons whose biases move, the plastic ones a rate of zero
    /// does not hold.
    fn stepping_neurons(&self, graph: &Graph) -> Vec<bool> {
        match self.held_neurons(graph) {
            None => self.plastic_neurons.clone(),
            Some(held) => self.plastic_neurons.iter().zip(&held).map(|(&p, &h)| p && !h).collect(),
        }
    }

    /// `_drive_gained(scale - prior, usual)`: the drive each neuron gains at the activities
    /// `usual` from its synapses' efficacies moving from the graph's to `scale`; a synapse on
    /// the apical compartment adds none. Each neuron's sum runs over its synapses in order.
    fn drive_gained(&self, graph: &Graph, scale: &[f64], usual: &[f64])
                    -> Result<Vec<f64>, Error> {
        let n = self.n();
        if usual.len() != n {
            return Err(Error::Shape("the usual activities hold one entry per neuron".into()));
        }
        let apical = graph.apical.as_ref().map(|ap| &ap.synapses);
        let mut gained = vec![0.0f64; n];
        for k in 0..graph.synapses() {
            let moved = scale[k] - graph.efficacy[k];
            let mut drive = moved * graph.gain_pre[k] * usual[graph.pre[k] as usize];
            if apical.is_some_and(|a| a[k]) {
                drive = 0.0;
            }
            gained[graph.post[k] as usize] += drive;
        }
        Ok(gained)
    }

    /// `apply(delta_scale, delta_bias, usual)`: masks, tying, bounds; then `graph` becomes the
    /// graph of the new parameters (one generation on). With `usual`, one activity per neuron,
    /// the step is taken about it: each bias also steps by minus the drive its neuron's
    /// synapses gained at those activities. Returns the report (`scale_step`, `bias_step`).
    pub fn apply(&mut self, graph: &mut Graph, delta_scale: &[f64], delta_bias: &[f64],
                 usual: Option<&[f64]>) -> Result<Vec<(&'static str, f64)>, Error> {
        let (n, e) = (self.n(), graph.synapses());
        if delta_scale.len() != e || delta_bias.len() != n
            || !delta_scale.iter().chain(delta_bias).all(|x| x.is_finite())
        {
            return Err(refused("steps must be finite vectors, one per synapse and one per neuron"));
        }
        let all_trainable = self.plastic_synapses.iter().all(|&x| x);
        if all_trainable && self.synapse_rate.is_none() && self.members.is_empty() && e > 0 {
            return self.compiled_apply(graph, delta_scale, delta_bias, usual);
        }
        let rooms = &mut self.rooms;
        let mut d = std::mem::take(&mut rooms.d);
        d.clear();
        d.extend_from_slice(delta_scale);
        if !all_trainable {
            for (x, &plastic) in d.iter_mut().zip(&self.plastic_synapses) {
                if !plastic {
                    *x = 0.0;
                }
            }
        }
        if let Some(rate) = &self.synapse_rate {
            for k in 0..e {
                d[k] *= rate[k];
            }
        }
        if !self.paired.is_empty() {
            let mean: Vec<f64> = self.paired.iter().zip(&self.paired_reverse)
                .map(|(&k, &r)| 0.5 * (d[k] + d[r])).collect();
            for (&k, m) in self.paired.iter().zip(mean) {
                d[k] = m;
            }
        }
        if !self.members.is_empty() {
            let mut total = vec![0.0f64; self.member_count.len()];
            for (&k, &g) in self.members.iter().zip(&self.member_groups) {
                total[g] += d[k];
            }
            let means: Vec<f64> = total.iter().zip(&self.member_count)
                .map(|(t, c)| t / np::maximum(*c, 1.0)).collect();
            for (&k, &g) in self.members.iter().zip(&self.member_groups) {
                d[k] = means[g];
            }
        }
        if !all_trainable {
            for (x, &plastic) in d.iter_mut().zip(&self.plastic_synapses) {
                if !plastic {
                    *x = 0.0;
                }
            }
        }
        if !d.iter().all(|x| x.is_finite()) {
            self.rooms.d = d;
            return Err(refused("scaled and tied steps must remain finite"));
        }
        let cap = self.config.scale_cap;
        let mut scale = std::mem::take(&mut self.rooms.scale);
        scale.clear();
        scale.extend((0..e).map(|k| {
            let s = graph.efficacy[k] + d[k];
            if self.plastic_synapses[k] { np::clip(s, -cap, cap) } else { s }
        }));
        let gained = match usual {
            Some(usual) => match self.drive_gained(graph, &scale, usual) {
                Ok(gained) => Some(gained),
                Err(e) => {
                    self.rooms.d = d;
                    self.rooms.scale = scale;
                    return Err(e);
                }
            },
            None => None,
        };
        let stepping = self.stepping_neurons(graph);
        let step_bias: Vec<f64> = (0..n).map(|i| {
            let step = match &gained {
                Some(g) => delta_bias[i] - g[i],
                None => delta_bias[i],
            };
            if stepping[i] { step } else { 0.0 }
        }).collect();
        let mut bias = std::mem::take(&mut self.rooms.bias);
        bias.clear();
        bias.extend(graph.bias.iter().zip(&step_bias).map(|(b, x)| b + x));
        let done = graph.set_parameters(Some(&mut scale), Some(&mut bias));
        // the buffers hold the graph's old efficacies and biases (or, refused, the new)
        self.rooms.scale = scale;
        self.rooms.bias = bias;
        if let Err(e) = done {
            self.rooms.d = d;
            return Err(e);
        }
        self.updates += 1;
        let scale_step = if d.is_empty() { 0.0 } else { mean_size(&mut d) };
        self.rooms.d = d;
        Ok(vec![("scale_step", scale_step), ("bias_step", mean_size(&mut step_bias.clone()))])
    }

    // -- a lesson's step (`step` with targets)

    /// `soft_targets(p)`: a distribution over the outputs per row (`rows` of `outputs`, each
    /// slot's summing to one) as the target activation over every neuron, `(rows, n)`.
    pub fn soft_targets(&self, p: &[f64], rows: usize, cols: usize) -> Result<Vec<f64>, Error> {
        if cols != self.output_index.len() || p.len() != rows * cols {
            return Err(refused(
                "targets must have shape (batch, outputs): one probability per output neuron"));
        }
        if !p.iter().all(|x| x.is_finite() && *x >= 0.0) {
            return Err(refused("target probabilities must be finite and nonnegative"));
        }
        for row in p.chunks_exact(cols.max(1)) {
            for (k, &start) in self.slot_offsets.iter().enumerate() {
                let stop = self.slot_offsets.get(k + 1).map_or(cols, |&s| s as usize);
                let total = np::sum(&row[start as usize..stop]);
                if !((total - 1.0).abs() <= 1e-6) {
                    return Err(refused("target probabilities must sum to one over each output slot"));
                }
            }
        }
        let n = self.n();
        let mut target = vec![0.0; rows * n];
        for r in 0..rows {
            for (j, &k) in self.output_index.iter().enumerate() {
                target[r * n + k as usize] = p[r * cols + j];
            }
        }
        Ok(target)
    }

    /// `nudge_for(target, beta, weight, apical_gain)`: the outputs pulled toward `target`.
    fn nudge_for(&self, target: &[f64], batch: usize, beta: f64, weight: Option<&[f64]>,
                 held: Option<&Vec<f64>>, pools: usize) -> Nudge {
        let cfg = &self.config;
        Nudge {
            target: Rows { data: target.to_vec(), rows: batch, cols: self.n(), ndim: 2 },
            mask: self.output_mask.clone(),
            beta: beta / self.slot_count() as f64,
            temperature: cfg.cross_entropy.then_some(Temperature::One(cfg.temperature)),
            weight: weight.map(|w| w.to_vec()),
            groups: self.output_groups.clone(),
            anchor: None,
            anchor_gain: None,
            apical_gain: held.map(|g| Rows { data: g.clone(), rows: batch, cols: pools, ndim: 2 }),
        }
    }

    /// `_finite_nudge_tolerance(nudge)`: the movement at which a finite nudged phase stops, or
    /// None where it runs its whole budget: with `nudged_fixed`, without a tolerance, and where
    /// the tolerance is too coarse to see the pull (from a fixed point the first sweep moves a
    /// taught output by at most the step times the force times the activation's Lipschitz
    /// bound, `certificate.lipschitz_constant`).
    fn finite_nudge_tolerance(&self, graph: &Graph, nudge: &Nudge) -> Option<f64> {
        let cfg = &self.config;
        let tolerance = cfg.tolerance.filter(|&t| t != 0.0)?;
        if cfg.nudged_fixed {
            return None;
        }
        if nudge.anchor_gain.is_none() {
            let rule = &graph.neuron;
            let weight = match &nudge.weight {
                None => 1.0,
                Some(w) => np::max(&w.iter().map(|x| x.abs()).collect::<Vec<f64>>()),
            };
            let span = if cfg.cross_entropy { 1.0 } else { 1.0 + rule.leak };
            // Python's `max(a, b)`: the second only where it is the larger
            let (above, below) = (1.0 / (1.0 - rule.rest), rule.leak / rule.rest);
            let lipschitz = rule.slope / 4.0 * if below > above { below } else { above };
            let moved = nudge.beta.abs() * weight * span * rule.dt * lipschitz;
            if moved <= tolerance {
                return None;
            }
        }
        Some(tolerance)
    }

    /// `_answer(state)`: the most active output of each slot, `(batch, slots)` with several
    /// slots, `(batch,)` with one.
    pub fn answer(&self, state: &State) -> Labels {
        let (n, slots) = (self.n(), self.slot_count());
        let mut data = Vec::with_capacity(state.batch * slots);
        for b in 0..state.batch {
            for k in 0..slots {
                let (start, size) = (self.slot_offsets[k] as usize, self.slot_sizes[k] as usize);
                let out: Vec<f64> = self.output_index[start..start + size].iter()
                    .map(|&i| state.activation[b * n + i as usize]).collect();
                data.push(np::argmax(&out) as i64);
            }
        }
        let shape = if slots > 1 { vec![state.batch, slots] } else { vec![state.batch] };
        Labels { data, shape }
    }

    /// `_differs(answer, labels)`: per row, whether the answer differs from its label in any
    /// slot; a slot the lesson leaves open agrees.
    fn differs(&self, answer: &Labels, labels: &Labels) -> Result<Vec<bool>, Error> {
        if answer.shape != labels.shape {
            return Err(refused("answer must have the labels' shape"));
        }
        if labels.shape.len() != 2 {
            return Ok(answer.data.iter().zip(&labels.data).map(|(a, l)| a != l).collect());
        }
        let (rows, width) = (labels.shape[0], labels.shape[1]);
        Ok((0..rows).map(|r| {
            (0..width).any(|k| {
                let (a, l) = (answer.data[r * width + k], labels.data[r * width + k]);
                l >= 0 && a != l
            })
        }).collect())
    }

    /// `_share(taught)`: under `surprise_share`, the share of the lesson's rows it taught;
    /// else one.
    fn share(&self, taught: Option<&[bool]>) -> f64 {
        match taught {
            Some(t) if self.config.surprise && self.config.surprise_share => {
                t.iter().filter(|&&x| x).count() as f64 / t.len() as f64
            }
            _ => 1.0,
        }
    }

    /// `_open_targets(target, free, open)`: `target` with every slot the lesson leaves open
    /// (`open`, `(rows, slots)`) holding what the slot says in the free phase: its own softmax
    /// at the nudge's temperature under the cross-entropy nudge, its own activation under the
    /// quadratic one. The pull on an open slot is then zero at the free state.
    fn open_targets(&self, mut target: Vec<f64>, free: &State, open: Option<&[bool]>,
                    rows: usize) -> Result<Vec<f64>, Error> {
        let Some(open) = open else { return Ok(target) };
        if !open.iter().any(|&x| x) {
            return Ok(target);
        }
        let (n, slots) = (self.n(), self.slot_count());
        if free.batch != rows || target.len() != rows * n || open.len() != rows * slots {
            return Err(refused("the open slots, the targets and the free state hold the same rows"));
        }
        let cfg = &self.config;
        for k in 0..slots {
            let (start, size) = (self.slot_offsets[k] as usize, self.slot_sizes[k] as usize);
            let neurons = &self.output_index[start..start + size];
            for r in 0..rows {
                if !open[r * slots + k] {
                    continue;
                }
                let mut own: Vec<f64> = neurons.iter()
                    .map(|&i| free.activation[r * n + i as usize]).collect();
                if cfg.cross_entropy {
                    let mut z: Vec<f64> = own.iter().map(|x| x / cfg.temperature).collect();
                    let top = np::max(&z);
                    z.iter_mut().for_each(|x| *x -= top);
                    own = z.iter().map(|&x| np::exp(x)).collect();
                    let total = np::sum(&own);
                    own.iter_mut().for_each(|x| *x /= total);
                }
                for (&i, &x) in neurons.iter().zip(&own) {
                    target[r * n + i as usize] = x;
                }
            }
        }
        Ok(target)
    }

    /// `_untaught(taught)`: the lesson of a batch whose answer, as the caller read it, matches
    /// every label (or whose rows all weigh zero). No phase runs and nothing changes; every
    /// phase counts zero work.
    pub fn untaught(&self, taught: &[bool]) -> Stepped {
        let qualified = if self.config.qualified { 1.0 } else { 0.0 };
        let mut report = Vec::new();
        put(&mut report, "accepted", 1.0);
        put(&mut report, "qualified", qualified);
        put(&mut report, "qualification_required", qualified);
        put(&mut report, "attempted_presentations", taught.len() as f64);
        for name in ["free", "nudged", "opposite"] {
            for key in PHASE_KEYS {
                put(&mut report, &format!("{name}_{key}"), 0.0);
            }
        }
        for key in ["steps", "residual_checks", "stagnation_checks", "row_sweeps",
                    "row_residual_checks"] {
            put(&mut report, &format!("total_{key}"), 0.0);
        }
        taught_report(&mut report, Some(taught), taught.len());
        if !self.config.qualified {
            put(&mut report, "free_budget_exhausted", 0.0);
        }
        Stepped { free: None, nudged: None, opposite: None, taught: Some(taught.to_vec()), report }
    }

    /// `_warn_exhausted(exhausted)`: a finite lesson counted, and counted again where its free
    /// phase used its whole budget.
    fn warn_exhausted(&mut self, exhausted: bool) {
        self.finite_lessons += 1;
        if exhausted {
            self.exhausted_lessons += 1;
        }
    }

    /// `_scheduled_credit(drive)`: the feedback calibration a composed lesson triggers every
    /// `credit_calibration` updates with contrast. With no interval, before the first such
    /// update and between two multiples of the interval nothing runs and the report is empty.
    /// The calibration itself is a fault: the core holds no port of it.
    pub fn scheduled_credit(&mut self, _graph: &mut Graph, _drive: &Rows)
                            -> Result<Vec<(String, f64)>, Error> {
        let interval = self.config.credit_calibration;
        if interval == 0 || self.contrast_updates == 0 || self.contrast_updates % interval != 0 {
            return Ok(Vec::new());
        }
        Err(Error::Missing("the core holds no feedback calibration of a lesson \
                            (credit_calibration)".into()))
    }

    /// `step(drive, labels, warm, weight, answer=, targets=)` on the finite path: one lesson.
    /// `labels` (`(batch,)`, or `(batch, slots)` where a slot may be `OPEN`) or `targets` (a
    /// distribution over the outputs per row, `soft_targets`). Under `surprise` only the rows
    /// that disagree with their labels are taught: by `answer`, the answer the caller read
    /// (the agreeing rows are dropped before the free phase, and a batch without a disagreeing
    /// row runs no phase), else by the free phase's own answer after it ran on every row. The
    /// free phase starts from `warm`; its check, the apical gain it set, the two nudged phases
    /// from it and their checks, then the update from their contrast: `graph` becomes the
    /// update's graph. A slot left open is pulled toward what it says in the free phase. The
    /// config is read as it stands at the call: a caller that teaches under another config
    /// replaces `self.config` around the call. Qualified teaching is not held here.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, graph: &mut Graph, drive: &Rows, labels: Option<&Labels>,
                warm: Option<&State>, weight: Option<&[f64]>, answer: Option<&Labels>,
                targets: Option<&Rows>) -> Result<Stepped, Error> {
        match (labels, targets) {
            (None, None) => Err(refused("a lesson needs labels or targets")),
            (Some(_), Some(_)) => Err(refused("a lesson takes labels or targets, not both")),
            (None, Some(p)) => {
                if p.ndim != 2 {
                    return Err(refused(
                        "targets must have shape (batch, outputs): one probability per output neuron"));
                }
                let target = self.soft_targets(&p.data, p.rows, p.cols)?;
                self.taught_step(graph, drive, p.rows, None, Some(target), warm, weight, None)
            }
            (Some(labels), None) => {
                let labels = self.labels(labels, true)?;
                let batch = labels.shape.first().copied().unwrap_or(0);
                self.taught_step(graph, drive, batch, Some(&labels), None, warm, weight, answer)
            }
        }
    }

    /// `step` from its validated labels, or from the target its distributions make.
    #[allow(clippy::too_many_arguments)]
    fn taught_step(&mut self, graph: &mut Graph, drive: &Rows, batch: usize,
                   labels: Option<&Labels>, target: Option<Vec<f64>>, warm: Option<&State>,
                   weight: Option<&[f64]>, answer: Option<&Labels>) -> Result<Stepped, Error> {
        let (n, slots) = (self.n(), self.slot_count());
        if drive.ndim == 0 || drive.rows != batch {
            return Err(refused("drive and labels must have the same batch size"));
        }
        // the drive, the weights and the warm state refused as the solver refuses them, before
        // any answer is compared (`_refuse_drive`, `_row_weights`)
        if drive.cols != n {
            return Err(refused("drive must have one column per neuron"));
        }
        if n == 0 || !drive.data.iter().all(|x| x.is_finite()) {
            return Err(refused("drive must be finite and the brain must contain neurons"));
        }
        if let Some(w) = weight {
            if w.len() != batch {
                return Err(refused("nudge weight must have one entry per batch row"));
            }
            if !w.iter().all(|x| x.is_finite()) {
                return Err(refused("nudge weight must be finite"));
            }
        }
        if warm.is_some_and(|w| w.batch != batch) {
            return Err(refused("state batch does not match the drive batch"));
        }
        let cfg = self.config.clone();
        // the rows the caller's answer judges, before any phase
        let mut judged: Option<Vec<bool>> = None;
        if let (true, Some(answer), Some(labels)) = (cfg.surprise, answer, labels) {
            let differs = self.differs(answer, labels)?;
            if !differs.iter().any(|&x| x) {
                return Ok(self.untaught(&differs));
            }
            judged = Some(differs);
        }
        if let Some(w) = weight {
            let pulls = match &judged {
                None => w.iter().any(|&x| x != 0.0),
                Some(rows) => w.iter().zip(rows).any(|(&x, &row)| row && x != 0.0),
            };
            if !pulls {
                return Ok(self.untaught(&vec![false; batch])); // no row pulls: no phase runs
            }
        }
        // the slots the lesson leaves open, at the rows the phases run on
        let mut open: Option<Vec<bool>> = None;
        let mut target = match target {
            Some(target) => target,
            None => {
                let labels = labels.ok_or_else(|| refused("a lesson needs labels or targets"))?;
                if slots > 1 && labels.data.iter().any(|&x| x < 0) {
                    open = Some(labels.data.iter().map(|&x| x < 0).collect());
                }
                self.targets(labels)?
            }
        };
        let mut rows = batch;
        let mut data = drive.data.clone();
        let mut weight: Option<Vec<f64>> = weight.map(<[f64]>::to_vec);
        let mut warm_rows: Option<State> = None;
        if let Some(taught) = &judged {
            if !taught.iter().all(|&x| x) {
                data = taken(&data, n, taught);
                target = taken(&target, n, taught);
                weight = weight.map(|w| taken(&w, 1, taught));
                warm_rows = warm.map(|w| state_rows(w, taught, n));
                rows = taught.iter().filter(|&&x| x).count();
            }
            open = open.map(|o| taken(&o, slots, taught));
        }
        let warm = warm_rows.as_ref().or(warm);
        if cfg.qualified {
            return Err(Error::Missing("qualified teaching in the core's lesson".into()));
        }
        let mut lesson_drive = Rows { data, rows, cols: n, ndim: 2 };
        let mut free = self.free(graph, &lesson_drive, warm)?;
        // `_diagnostic`: the free phase's check keeps its record on the state, as the nudged
        // phases read it
        let residual = graph.check(&lesson_drive, &mut free, None, None)?;
        let mut phases = vec![Phase { name: "free", steps: free.steps, residual }];
        let exhausted = cfg.tolerance.is_some() && cfg.free_steps > 0
            && free.steps >= cfg.free_steps;
        let mut taught: Option<Vec<bool>> = match (&judged, labels) {
            (Some(rows), _) => Some(rows.clone()),
            (None, Some(labels)) if cfg.surprise => {
                Some(self.differs(&self.answer(&free), labels)?) // judged by the free answer
            }
            _ => None,
        };
        if judged.is_none() {
            if let Some(w) = &weight {
                let pulls = match &taught {
                    None => w.iter().any(|&x| x != 0.0),
                    Some(rows) => w.iter().zip(rows).any(|(&x, &row)| row && x != 0.0),
                };
                if !pulls {
                    taught = Some(vec![false; batch]); // the taught rows pull nothing
                }
            }
        }
        if let Some(none) = taught.as_ref().filter(|t| !t.iter().any(|&x| x)) {
            // `_agreed`: the free phase alone, no nudged phase, no update
            let mut report = phase_report(&phases);
            for name in ["nudged", "opposite"] {
                for key in PHASE_KEYS {
                    put(&mut report, &format!("{name}_{key}"), 0.0);
                }
            }
            taught_report(&mut report, Some(none), none.len());
            put(&mut report, "free_budget_exhausted", if exhausted { 1.0 } else { 0.0 });
            self.warn_exhausted(exhausted);
            return Ok(Stepped { free: Some(free.clone()), nudged: Some(free), opposite: None,
                                taught, report });
        }
        if judged.is_none() {
            if let Some(mask) = &taught {
                if !mask.iter().all(|&x| x) {
                    lesson_drive = Rows { data: taken(&lesson_drive.data, n, mask),
                                          rows: mask.iter().filter(|&&x| x).count(), cols: n,
                                          ndim: 2 };
                    target = taken(&target, n, mask);
                    weight = weight.map(|w| taken(&w, 1, mask));
                    free = state_rows(&free, mask, n);
                    rows = lesson_drive.rows;
                }
                open = open.map(|o| taken(&o, slots, mask));
            }
        }
        let target = self.open_targets(target, &free, open.as_deref(), rows)?;
        let held = graph.apical_gain(&lesson_drive, &free)?; // read once, by both phases
        let pools = graph.pools();
        // one nudge per phase, read by the phase and by its check
        let pull = self.nudge_for(&target, rows, cfg.beta, weight.as_deref(), held.as_ref(), pools);
        let push = self.nudge_for(&target, rows, -cfg.beta, weight.as_deref(), held.as_ref(), pools);
        let mut nudged = graph.settle_batch(&lesson_drive, cfg.nudged_steps, Some(&free), None,
                                            Some(&pull), self.finite_nudge_tolerance(graph, &pull))?;
        let mut opposite = graph.settle_batch(&lesson_drive, cfg.nudged_steps, Some(&free), None,
                                              Some(&push), self.finite_nudge_tolerance(graph, &push))?;
        let residual = graph.check(&lesson_drive, &mut nudged, Some(&pull), None)?;
        phases.push(Phase { name: "nudged", steps: nudged.steps, residual });
        let residual = graph.check(&lesson_drive, &mut opposite, Some(&push), None)?;
        phases.push(Phase { name: "opposite", steps: opposite.steps, residual });
        let share = self.share(taught.as_deref());
        let mut report = self.update(graph, &free, &nudged, &opposite, share)?;
        for (name, value) in phase_report(&phases) {
            put(&mut report, &name, value);
        }
        taught_report(&mut report, taught.as_deref(), batch);
        put(&mut report, "free_budget_exhausted", if exhausted { 1.0 } else { 0.0 });
        self.warn_exhausted(exhausted);
        Ok(Stepped { free: Some(free), nudged: Some(nudged), opposite: Some(opposite), taught,
                     report })
    }

    /// `step(drive, None, warm=, weight=, targets=)` from the target `soft_targets` made
    /// (`(batch, n)`): the three phases where the lesson taught, None where no nudged phase
    /// ran (rows that all weigh zero).
    pub fn lesson(&mut self, graph: &mut Graph, drive: &Rows, warm: Option<&State>,
                  target: &[f64], weight: Option<&[f64]>) -> Result<Option<Learned>, Error> {
        let batch = target.len() / self.n().max(1);
        if drive.ndim != 2 {
            return Err(refused("drive and labels must have the same batch size"));
        }
        let stepped = self.taught_step(graph, drive, batch, None, Some(target.to_vec()), warm,
                                       weight, None)?;
        Ok(match (stepped.free, stepped.nudged, stepped.opposite) {
            (Some(free), Some(nudged), Some(opposite)) => Some(Learned { free, nudged, opposite }),
            _ => None,
        })
    }

    /// `contrast(free, nudged, opposite)`: each synapse's and each neuron's contrast of the two
    /// nudged phases over their span, the mean over the rows (`block_contrast` where the graph
    /// is in blocks and has more than four synapses a neuron).
    pub fn contrast(&self, graph: &Graph, plus: &State, minus: &State)
                    -> Result<(Vec<f64>, Vec<f64>), Error> {
        let n = self.n();
        let batch = plus.batch;
        if batch == 0 || minus.batch != batch || plus.activation.len() != batch * n
            || minus.activation.len() != batch * n
        {
            return Err(refused("all phases must have the same nonempty (batch, neurons) shape"));
        }
        let span = 2.0 * self.config.beta;
        let (s_plus, s_minus) = (&plus.activation, &minus.activation);
        let e = graph.synapses();
        let mut edges = vec![0.0; e];
        if e > 4 * n {
            // `block_contrast`: each block's `a+ᵀ (b+ - b-)`, plus `(a+ - a-)ᵀ b-` where the
            // block's sources moved, then each synapse's entry over `batch * span` (`gather`)
            let size = *graph.offset.last().unwrap_or(&0) as usize;
            let mut g = vec![0.0; size];
            let at = |s: &[f64], b: usize, i: usize| s[b * n + i];
            for k in 0..graph.pair_pre.len() {
                let (a, bb) = (graph.pair_pre[k] as usize, graph.pair_post[k] as usize);
                let (a0, a1) = (graph.starts[a] as usize, graph.starts[a + 1] as usize);
                let (b0, b1) = (graph.starts[bb] as usize, graph.starts[bb + 1] as usize);
                let (rows, cols) = (a1 - a0, b1 - b0);
                let place = &mut g[graph.offset[k] as usize..graph.offset[k + 1] as usize];
                let moved = (0..batch).any(|b| (a0..a1).any(|i| at(s_plus, b, i) != at(s_minus, b, i)));
                for i in 0..rows {
                    let ap: Vec<f64> = (0..batch).map(|b| at(s_plus, b, a0 + i)).collect();
                    let ad: Vec<f64> = (0..batch).map(|b| at(s_plus, b, a0 + i) - at(s_minus, b, a0 + i)).collect();
                    for j in 0..cols {
                        let bd: Vec<f64> = (0..batch).map(|b| at(s_plus, b, b0 + j) - at(s_minus, b, b0 + j)).collect();
                        let mut v = if batch == 1 { ap[0] * bd[0] } else { np::dot(&ap, &bd) };
                        if moved {
                            let bm: Vec<f64> = (0..batch).map(|b| at(s_minus, b, b0 + j)).collect();
                            v += if batch == 1 { ad[0] * bm[0] } else { np::dot(&ad, &bm) };
                        }
                        place[i * cols + j] = v;
                    }
                }
            }
            let code = unsafe {
                let index = Index::Wide(View { p: graph.edge_index.as_ptr() as *mut i64, n0: e,
                                               n1: 1, len: e });
                lesson::pick_pass(seen(&g), index, batch as f64 * span, held(&mut edges))
            };
            if code < 0 {
                return Err(Error::Shape("the gather refused its arrays".into()));
            }
        } else {
            for (k, edge) in edges.iter_mut().enumerate() {
                let (i, j) = (graph.pre[k] as usize, graph.post[k] as usize);
                // `products.mean(axis=0)`: the rows added in order to +0.0
                let mut total = 0.0;
                for b in 0..batch {
                    let (a_plus, a_minus) = (s_plus[b * n + i], s_minus[b * n + i]);
                    let (b_plus, b_minus) = (s_plus[b * n + j], s_minus[b * n + j]);
                    total += a_plus * (b_plus - b_minus) + (a_plus - a_minus) * b_minus;
                }
                *edge = total / batch as f64 / span;
            }
        }
        let moved: Vec<f64> = s_plus.iter().zip(s_minus).map(|(p, m)| p - m).collect();
        let neurons = np::sum_rows(&moved, n).iter().map(|s| s / batch as f64 / span).collect();
        Ok((edges, neurons))
    }

    /// `update(free, nudged, opposite, share=)`: the contrast's step through the optimizer's
    /// moments (`_compiled_step`), scaled by `share`, then `apply`; the moments as they were
    /// where it is refused. Then the credit window's report of the three phases
    /// (`_report_credit`), after the step's.
    pub fn update(&mut self, graph: &mut Graph, free: &State, nudged: &State, opposite: &State,
                  share: f64) -> Result<Vec<(String, f64)>, Error> {
        if free.batch != nudged.batch || free.activation.len() != nudged.activation.len() {
            return Err(refused("all phases must have the same nonempty (batch, neurons) shape"));
        }
        let before = (self.velocity.clone(), self.velocity_bias.clone(),
                      self.second_moment.clone(), self.second_moment_bias.clone());
        let found = self.updated(graph, nudged, opposite, share);
        let step = match found {
            Ok(step) => step,
            Err(e) => {
                (self.velocity, self.velocity_bias, self.second_moment,
                 self.second_moment_bias) = before;
                return Err(e);
            }
        };
        let mut report: Vec<(String, f64)> =
            step.into_iter().map(|(name, value)| (name.to_string(), value)).collect();
        for (name, value) in self.report_credit(graph, free, nudged, opposite)? {
            put(&mut report, &name, value);
        }
        Ok(report)
    }

    /// `_report_credit(free, nudged, opposite)`: with a credit window, how far the two nudged
    /// phases moved the outputs and each region of the credit plan apart (activations and
    /// potentials, the mean over the rows and the region's plastic neurons), the region's mean
    /// slope at the free state, the share of it a path from the outputs reaches and its
    /// farthest such neuron. A region whose contrast stays within a thousandth of the outputs'
    /// over lessons with motor movement counts a run (`credit_streaks`); the Python warns when
    /// a run reaches the window.
    fn report_credit(&mut self, graph: &Graph, free: &State, nudged: &State, opposite: &State)
                     -> Result<Vec<(String, f64)>, Error> {
        let window = self.config.credit_window;
        let mut report = Vec::new();
        if window == 0 {
            return Ok(report);
        }
        let Some(plan) = self.credit.clone() else {
            return Err(Error::Missing("the credit plan of a learner with a credit window".into()));
        };
        let (n, batch) = (self.n(), free.batch);
        let apart = |x: &[f64], y: &[f64]| -> Vec<f64> {
            x.iter().zip(y).map(|(a, b)| (a - b).abs()).collect()
        };
        let movement = apart(&nudged.activation, &opposite.activation);
        let voltage = apart(&nudged.v, &opposite.v);
        let slope: Vec<f64> = free.v.iter().map(|&v| graph.neuron.slope_at(v)).collect();
        // the mean over the rows and the neurons `index`
        let over = |x: &[f64], index: &[usize]| -> f64 {
            let read: Vec<f64> = (0..batch)
                .flat_map(|b| index.iter().map(move |&i| x[b * n + i])).collect();
            np::mean(&read)
        };
        let outputs: Vec<usize> = self.output_index.iter().map(|&i| i as usize).collect();
        let motor = over(&movement, &outputs);
        put(&mut report, "credit_motor_contrast", motor);
        put(&mut report, "credit_motor_voltage_contrast", over(&voltage, &outputs));
        // the neurons a plastic synapse that steps lands on, and those whose biases move
        let mut plastic = self.stepping_neurons(graph);
        for (k, &j) in graph.post.iter().enumerate() {
            if self.plastic_synapses[k] && self.synapse_rate.as_ref().is_none_or(|r| r[k] > 0.0) {
                plastic[j as usize] = true;
            }
        }
        for (name, index) in &plan.regions {
            let index: Vec<usize> = index.iter().copied().filter(|&i| plastic[i]).collect();
            if index.is_empty() {
                self.credit_streaks.retain(|(held, _)| held != name);
                continue;
            }
            let region = over(&movement, &index);
            let reachable = index.iter().filter(|&&i| plan.motor_distance[i] >= 0).count();
            let farthest = index.iter().map(|&i| plan.motor_distance[i]).max().unwrap_or(-1);
            put(&mut report, &format!("credit_{name}_contrast"), region);
            put(&mut report, &format!("credit_{name}_voltage_contrast"), over(&voltage, &index));
            put(&mut report, &format!("credit_{name}_slope"), over(&slope, &index));
            put(&mut report, &format!("credit_{name}_return_share"),
                reachable as f64 / index.len() as f64);
            put(&mut report, &format!("credit_{name}_max_return_hops"), farthest as f64);
            if motor > 0.0 {
                let low = region <= 1e-3 * motor;
                match self.credit_streaks.iter_mut().find(|(held, _)| held == name) {
                    Some(run) => run.1 = if low { run.1 + 1 } else { 0 },
                    None => self.credit_streaks.push((name.clone(), if low { 1 } else { 0 })),
                }
            }
        }
        Ok(report)
    }

    fn updated(&mut self, graph: &mut Graph, nudged: &State, opposite: &State, share: f64)
               -> Result<Vec<(&'static str, f64)>, Error> {
        let (synapse_term, neuron_term) = self.contrast(graph, nudged, opposite)?;
        if !synapse_term.iter().chain(&neuron_term).all(|x| x.is_finite()) {
            return Err(refused("phase contrasts must be finite"));
        }
        if synapse_term.is_empty() {
            return Err(Error::Missing("a lesson of a graph without synapses in the core".into()));
        }
        let count = self.contrast_updates + 1;
        let held = (self.velocity.clone(), self.second_moment.clone(),
                    self.velocity_bias.clone(), self.second_moment_bias.clone());
        let (delta_scale, delta_bias) = self.compiled_step(graph, &synapse_term, &neuron_term,
                                                           count)?;
        self.hold_moments(graph, held);
        if ![&self.velocity, &self.velocity_bias, &self.second_moment, &self.second_moment_bias]
            .iter().all(|m| m.iter().all(|x| x.is_finite()))
        {
            return Err(refused("optimizer moments must remain finite"));
        }
        // `share * delta`: the step as it is at a share of one
        let scaled = |delta: Vec<f64>| -> Vec<f64> {
            if share == 1.0 { delta } else { delta.iter().map(|x| share * x).collect() }
        };
        let report = self.apply(graph, &scaled(delta_scale), &scaled(delta_bias), None)?;
        self.contrast_updates += 1;
        Ok(report)
    }

    /// `_hold_moments(before)`: the moments of the synapses (and the neurons) a rate of zero
    /// holds stay as they were.
    fn hold_moments(&mut self, graph: &Graph, before: (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>)) {
        let Some(rate) = &self.synapse_rate else { return };
        if rate.is_empty() || rate.iter().all(|&r| r > 0.0) {
            return;
        }
        let zero: Vec<bool> = rate.iter().map(|&r| r == 0.0).collect();
        for (k, &z) in zero.iter().enumerate() {
            if z {
                self.velocity[k] = before.0[k];
                self.second_moment[k] = before.1[k];
            }
        }
        if let Some(neurons) = self.held_neurons(graph) {
            for (i, &h) in neurons.iter().enumerate() {
                if h {
                    self.velocity_bias[i] = before.2[i];
                    self.second_moment_bias[i] = before.3[i];
                }
            }
        }
    }

    /// `_compiled_step(raw_synapse, raw_neuron, count)`: the moments, the normalization and
    /// the rates of a contrast in the compiled passes (`optimizer_step`, `relative_floor`).
    fn compiled_step(&mut self, graph: &Graph, raw_synapse: &[f64], raw_neuron: &[f64],
                     count: i64) -> Result<(Vec<f64>, Vec<f64>), Error> {
        let cfg = self.config.clone();
        let (m, rho) = (cfg.momentum, cfg.normalize);
        // Python's float ** int: the C library's pow
        let momentum_correction = if m > 0.0 { 1.0 - np::pow(m, count as f64) } else { 1.0 };
        let rho_correction = if rho > 0.0 { 1.0 - np::pow(rho, count as f64) } else { 1.0 };
        let mut neuron_term = raw_neuron.to_vec();
        if m > 0.0 {
            for (i, v) in self.velocity_bias.iter_mut().enumerate() {
                *v = m * *v + (1.0 - m) * raw_neuron[i];
                neuron_term[i] = *v / momentum_correction;
            }
        }
        let (group, ranges) = projections(graph);
        let e = raw_synapse.len();
        let (has_momentum, has_normalize) = (m > 0.0, rho > 0.0);
        let mut velocity = if has_momentum { vec![0.0; e] } else { self.velocity.clone() };
        let mut second = if has_normalize { vec![0.0; e] } else { self.second_moment.clone() };
        let mut step = vec![0.0; e];
        let code = unsafe {
            if !(has_normalize && cfg.normalize_relative != 0.0) {
                lesson::plain_pass(seen(raw_synapse), seen(&self.velocity),
                                   seen(&self.second_moment), m, 1.0 - m, momentum_correction,
                                   rho, 1.0 - rho, rho_correction, has_momentum as i32,
                                   has_normalize as i32, cfg.eta, cfg.normalize_floor,
                                   held(&mut velocity), held(&mut second), held(&mut step))
            } else {
                let (mut term, mut root) = (vec![0.0; e], vec![0.0; e]);
                let mut code = lesson::moments_pass(
                    seen(raw_synapse), seen(&self.velocity), seen(&self.second_moment), m,
                    1.0 - m, momentum_correction, rho, 1.0 - rho, rho_correction,
                    has_momentum as i32, held(&mut velocity), held(&mut second), held(&mut term),
                    held(&mut root));
                if code >= 0 {
                    let groups = group.iter().max().map_or(0, |&g| g as usize + 1);
                    let group_root = group_roots(&root, &group, groups)?;
                    code = lesson::step_pass(seen(&term), seen(&root), index(&group),
                                             seen(&group_root), cfg.eta, cfg.normalize_relative,
                                             RELATIVE_TINY, held(&mut step));
                }
                code
            }
        };
        if code < 0 {
            return Err(Error::Shape("the optimizer's pass refused its arrays".into()));
        }
        if has_momentum {
            self.velocity = velocity;
        }
        if has_normalize {
            self.second_moment = second;
            for (i, v) in self.second_moment_bias.iter_mut().enumerate() {
                *v = rho * *v + (1.0 - rho) * (raw_neuron[i] * raw_neuron[i]);
            }
            let root: Vec<f64> = self.second_moment_bias.iter()
                .map(|v| np::sqrt(v / rho_correction)).collect();
            let rms_bias = if cfg.normalize_relative != 0.0 {
                // `_relative_divisor`: `relative_floor` over each neuron's range
                let size = ranges.iter().max().map_or(0, |&g| g as usize + 1);
                let group_root = group_roots(&root, &ranges, size)?;
                let mut out = vec![0.0; root.len()];
                let code = unsafe {
                    lesson::divisor_pass(seen(&root), index(&ranges), seen(&group_root),
                                         cfg.normalize_relative, RELATIVE_TINY, held(&mut out))
                };
                if code < 0 {
                    return Err(Error::Shape("the divisor's pass refused its arrays".into()));
                }
                out
            } else {
                root.iter().map(|r| r + cfg.normalize_floor).collect()
            };
            for (t, r) in neuron_term.iter_mut().zip(&rms_bias) {
                *t /= r;
            }
        }
        let delta_bias = neuron_term.iter().map(|t| cfg.eta_bias * t).collect();
        Ok((step, delta_bias))
    }

    /// The efficacies the graph held before the latest update (`apply`), which the update
    /// replaced; empty before the first.
    pub fn previous_efficacy(&self) -> &[f64] {
        &self.rooms.scale
    }

    /// `_compiled_apply`: the pair tying, the bound and the effective weights in one pass
    /// (`lesson::tied_pass`), which the graph takes as they are.
    fn compiled_apply(&mut self, graph: &mut Graph, delta_scale: &[f64], delta_bias: &[f64],
                      usual: Option<&[f64]>) -> Result<Vec<(&'static str, f64)>, Error> {
        let (n, e) = (self.n(), graph.synapses());
        let mut rooms = std::mem::take(&mut self.rooms);
        let done = self.compiled_apply_in(graph, delta_scale, delta_bias, usual, &mut rooms, n, e);
        self.rooms = rooms;
        if done.is_ok() {
            self.updates += 1;
        }
        done
    }

    #[allow(clippy::too_many_arguments)]
    fn compiled_apply_in(&self, graph: &mut Graph, delta_scale: &[f64], delta_bias: &[f64],
                         usual: Option<&[f64]>, rooms: &mut Rooms, n: usize, e: usize)
                         -> Result<Vec<(&'static str, f64)>, Error> {
        for room in [&mut rooms.d, &mut rooms.scale, &mut rooms.weights] {
            room.resize(e, 0.0); // every entry is written by the pass
        }
        let (d, scale, weights) = (&mut rooms.d, &mut rooms.scale, &mut rooms.weights);
        let mut report = [0i64; 3];
        let seen = |x: &[f64]| View { p: x.as_ptr() as *mut f64, n0: x.len(), n1: 1, len: x.len() };
        let held = |x: &mut [f64]| View { p: x.as_mut_ptr(), n0: x.len(), n1: 1, len: x.len() };
        let code = unsafe {
            let partner = Index::Wide(View { p: self.partner.as_ptr() as *mut i64, n0: e, n1: 1,
                                             len: e });
            lesson::tied_pass(seen(delta_scale), partner, seen(&graph.efficacy),
                              seen(&graph.gain_pre), self.config.scale_cap, held(d),
                              held(scale), held(weights),
                              View { p: report.as_mut_ptr(), n0: 3, n1: 1, len: 3 })
        };
        if code < 0 {
            return Err(Error::Shape("the tied pass refused its arrays".into()));
        }
        if report[0] != 0 {
            return Err(refused("scaled and tied steps must remain finite"));
        }

        let gained = match usual {
            Some(usual) => Some(self.drive_gained(graph, scale, usual)?),
            None => None,
        };
        let mut step_bias: Vec<f64> = (0..n).map(|i| {
            let step = match &gained {
                Some(g) => delta_bias[i] - g[i],
                None => delta_bias[i],
            };
            if self.plastic_neurons[i] { step } else { 0.0 }
        }).collect();
        let bias = &mut rooms.bias;
        bias.clear();
        bias.extend(graph.bias.iter().zip(&step_bias).map(|(b, x)| b + x));
        // the graph takes the new efficacies, weights and biases; the rooms its old ones
        graph.update(scale, weights, bias, (report[1] == 0, report[2] == 0))?;
        Ok(vec![("scale_step", mean_size(d)), ("bias_step", mean_size(&mut step_bias))])
    }
}

/// A learner with the graph it reads and replaces, as `cadence.core.parts.learner` crosses
/// them: the graph's entries (`graph.*`), then the learner's.
#[derive(Clone, Debug, PartialEq)]
pub struct LearnerPart {
    pub graph: Graph,
    pub learner: Learner,
}

impl LearnerPart {
    pub fn import(s: &Named) -> Result<LearnerPart, Error> {
        let graph = Graph::import(&s.under("graph"))?;
        let learner = Learner::import(s, &graph)?;
        Ok(LearnerPart { graph, learner })
    }

    pub fn export(&self, out: &mut Named) {
        let mut graph = Named::new();
        self.graph.export(&mut graph);
        out.put_under("graph", &graph);
        self.learner.export(out);
    }

    pub fn call(&mut self, method: &str, args: &Named, out: &mut Named) -> Result<(), Error> {
        let n = self.learner.n();
        match method {
            "free" => {
                let drive = Rows::of(args, "drive")?;
                let warm = if args.has("warm.v") { Some(State::import(args, "warm", n)?) }
                           else { None };
                self.learner.free(&self.graph, &drive, warm.as_ref())?.export("state", n, out);
            }
            "targets" => {
                let labels = labels_of(args, "labels")?;
                let target = self.learner.targets(&labels)?;
                let batch = labels.shape.first().copied().unwrap_or(0);
                out.put("target", Array::from_f64(&[batch, n], &target));
            }
            "apply" => {
                let usual = if args.has("usual") { Some(args.f64s("usual")?) } else { None };
                let report = self.learner.apply(&mut self.graph, &args.f64s("delta_scale")?,
                                                &args.f64s("delta_bias")?, usual.as_deref())?;
                for (name, value) in report {
                    out.put(&format!("report.{name}"), Array::scalar_f64(value));
                }
            }
            "step" => {
                let drive = Rows::of(args, "drive")?;
                let labels = if args.has("labels") { Some(labels_of(args, "labels")?) }
                             else { None };
                let warm = if args.has("warm.v") { Some(State::import(args, "warm", n)?) }
                           else { None };
                let weight = if args.has("weight") {
                    if args.shape("weight")?.len() != 1 {
                        return Err(refused("nudge weight must have one entry per batch row"));
                    }
                    Some(args.f64s("weight")?)
                } else {
                    None
                };
                let answer = if args.has("answer") { Some(labels_of(args, "answer")?) }
                             else { None };
                let targets = if args.has("targets") { Some(Rows::of(args, "targets")?) }
                              else { None };
                let stepped = self.learner.step(&mut self.graph, &drive, labels.as_ref(),
                                                warm.as_ref(), weight.as_deref(),
                                                answer.as_ref(), targets.as_ref())?;
                stepped.export(n, out);
            }
            "_untaught" => self.learner.untaught(&args.bools("taught")?).export(n, out),
            "_scheduled_credit" => {
                let drive = Rows::of(args, "drive")?;
                for (name, value) in self.learner.scheduled_credit(&mut self.graph, &drive)? {
                    out.put(&format!("report.{name}"), Array::scalar_f64(value));
                }
            }
            "_labels" => {
                let labels = self.learner.labels(&labels_of(args, "labels")?,
                                                 args.bools("open")?[0])?;
                out.put("labels", Array::from_i64(&labels.shape, &labels.data));
            }
            "soft_targets" => {
                let p = Rows::of(args, "probabilities")?;
                if p.ndim != 2 {
                    return Err(refused(
                        "targets must have shape (batch, outputs): one probability per output neuron"));
                }
                let target = self.learner.soft_targets(&p.data, p.rows, p.cols)?;
                out.put("target", Array::from_f64(&[p.rows, n], &target));
            }
            // the torch kernel both states rest on: the CPU backend has none
            "_device_kernel" => {}
            "state" => {} // the state as the core holds it: a round trip
            _ => return Err(Error::Missing(method.to_string())),
        }
        Ok(())
    }
}

/// Labels as named arrays: integers, or refused as the Python refuses any other kind.
pub fn labels_of(args: &Named, name: &str) -> Result<Labels, Error> {
    let shape = args.shape(name)?;
    let data = args.i64s(name)
        .map_err(|_| refused("labels must be integer class indices"))?;
    Ok(Labels { data, shape })
}
