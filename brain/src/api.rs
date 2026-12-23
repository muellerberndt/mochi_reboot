//! The typed API of the core: one animal's brain, owned, its calls as Rust functions on plain
//! types.
//!
//! `Animal` owns a brain (`parts::brain::Brain`). Each function packs its arguments as named
//! arrays, makes the call by name on `Brain::call` and unpacks what the call returned. The
//! module adds no arithmetic of its own: the path the checks hold against the library's Python
//! is the path a caller of this module runs. Two callers use it with the crate as an `rlib`: a
//! native runner and the WebAssembly module of a page.
//!
//! A call that gives no answer returns a `Failure`: the brain's refusal in its own words (what
//! the library raises as `ValueError` or `RuntimeError`), or a fault (an unknown call, an
//! argument that does not fit, bytes that are no state).
//!
//! An animal lives one stream. It is `Send` and moves between threads. It is used from one
//! thread at a time: the readings take `&self` and reach the brain through a `RefCell`.
//!
//! ```no_run
//! use cadence_core::api::{Animal, Observation};
//!
//! fn moment(bytes: &[u8]) -> Result<Vec<u8>, String> {
//!     let mut animal = Animal::load(bytes)?;
//!     animal.reset()?;
//!     let mut senses = Observation::new();
//!     for sense in animal.senses() {
//!         if sense.name == "touch" {
//!             senses.sense("touch", &vec![0.0; sense.width()]);
//!         }
//!     }
//!     let answers = animal.live(&senses, None, false)?;
//!     assert_eq!(answers.len(), animal.slots().len());
//!     Ok(animal.save())
//! }
//! ```

use std::cell::{Cell, OnceCell, RefCell};
use std::fmt;

use crate::parts::brain::Brain;
use crate::parts::surprise::SENSES;
use crate::state::{Array, Error, Named};

/// A lesson's label for a slot it leaves open (the library's `OPEN`).
pub use crate::parts::learner::OPEN;

// -- what a call gives ---------------------------------------------------------------------------

/// A call that gave no answer, as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// Whether the brain refused the call, as the library raises a `ValueError` or a
    /// `RuntimeError`: a caller may answer a refusal and live on. Any other failure is a fault.
    pub refused: bool,
    /// A refusal in the brain's words; for a fault the call and what failed in it.
    pub text: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Failure {}

impl From<Failure> for String {
    fn from(failure: Failure) -> String {
        failure.text
    }
}

/// What a call gives: its answer, or why it gave none.
pub type Answer<T> = Result<T, Failure>;

fn fault(call: &str, what: &str) -> Failure {
    Failure { refused: false, text: format!("{call}: {what}") }
}

/// An error of the core as a failure of the call `call`.
fn told(call: &str, error: Error) -> Failure {
    match error {
        Error::Refused(why) => Failure { refused: true, text: why },
        Error::Missing(what) => fault(call, &format!("missing: {what}")),
        Error::Shape(what) => fault(call, &format!("does not fit: {what}")),
        Error::Truncated => fault(call, "the named arrays end before their entries do"),
        Error::Magic => fault(call, "the bytes are no named arrays"),
        Error::Kind(code) => fault(call, &format!("an entry of the unknown type {code}")),
        Error::Name => fault(call, "an entry's name is no UTF-8"),
    }
}

/// What a call returned, read entry by entry; an entry that does not fit is a fault of the
/// call.
struct Read<'a> {
    call: &'static str,
    out: &'a Named,
}

impl Read<'_> {
    fn misfit(&self, name: &str) -> Failure {
        fault(self.call, &format!("the answer's entry {name} does not fit"))
    }
    fn has(&self, name: &str) -> bool {
        self.out.has(name)
    }
    fn shape(&self, name: &str) -> Answer<Vec<usize>> {
        self.out.shape(name).map_err(|e| told(self.call, e))
    }
    fn numbers(&self, name: &str) -> Answer<Vec<f64>> {
        self.out.f64s(name).map_err(|e| told(self.call, e))
    }
    fn wholes(&self, name: &str) -> Answer<Vec<i64>> {
        self.out.i64s(name).map_err(|e| told(self.call, e))
    }
    fn flags(&self, name: &str) -> Answer<Vec<bool>> {
        self.out.bools(name).map_err(|e| told(self.call, e))
    }
    fn number(&self, name: &str) -> Answer<f64> {
        match self.numbers(name)?.as_slice() {
            [one] => Ok(*one),
            _ => Err(self.misfit(name)),
        }
    }
    fn whole(&self, name: &str) -> Answer<i64> {
        match self.wholes(name)?.as_slice() {
            [one] => Ok(*one),
            _ => Err(self.misfit(name)),
        }
    }
    fn flag(&self, name: &str) -> Answer<bool> {
        match self.flags(name)?.as_slice() {
            [one] => Ok(*one),
            _ => Err(self.misfit(name)),
        }
    }
    /// A count or an index: a whole number of zero or more.
    fn count(&self, name: &str) -> Answer<usize> {
        usize::try_from(self.whole(name)?).map_err(|_| self.misfit(name))
    }
    fn counts(&self, name: &str) -> Answer<Vec<usize>> {
        self.wholes(name)?
            .into_iter()
            .map(|v| usize::try_from(v).map_err(|_| self.misfit(name)))
            .collect()
    }
    /// Rows of two numbers.
    fn pairs(&self, name: &str) -> Answer<Vec<[f64; 2]>> {
        let (shape, data) = (self.shape(name)?, self.numbers(name)?);
        if shape.len() != 2 || shape[1] != 2 || data.len() % 2 != 0 {
            return Err(self.misfit(name));
        }
        Ok(data.chunks_exact(2).map(|pair| [pair[0], pair[1]]).collect())
    }
    /// A start and a stop, the start at or before the stop.
    fn span(&self, name: &str) -> Answer<(usize, usize)> {
        match self.counts(name)?.as_slice() {
            [start, stop] if start <= stop => Ok((*start, *stop)),
            _ => Err(self.misfit(name)),
        }
    }
}

/// A count or an index as it crosses.
fn crossing(call: &str, value: usize) -> Answer<i64> {
    i64::try_from(value).map_err(|_| fault(call, "a count too large to cross"))
}

fn flag_of(value: bool) -> Array {
    Array::from_bool(&[], &[value])
}

// -- the layout ----------------------------------------------------------------------------------

/// One field of a sense: its name and its columns of an observation's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub start: usize,
    pub stop: usize,
}

impl Field {
    pub fn width(&self) -> usize {
        self.stop - self.start
    }
}

/// One sense of the brain: its name, its columns of an observation's row, and its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sense {
    pub name: String,
    pub start: usize,
    pub stop: usize,
    /// The fields of a sense given by its fields, in their order; empty for a sense of one row.
    pub fields: Vec<Field>,
}

impl Sense {
    pub fn width(&self) -> usize {
        self.stop - self.start
    }
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }
}

/// One group of values on the map: its name and its units of a cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub start: usize,
    pub stop: usize,
}

impl Group {
    pub fn width(&self) -> usize {
        self.stop - self.start
    }
}

/// The brain's map as a caller reads it once: its cells, the units of a cell, its groups of
/// values and the centre of each cell.
#[derive(Clone, Debug, PartialEq)]
pub struct MapLayout {
    /// The cells along x and along y.
    pub cells: [usize; 2],
    /// The units of a cell that hold a thing's kind.
    pub units: usize,
    /// The units of a cell: those of the kind, then those of the values.
    pub width: usize,
    /// The groups of values in the map's order.
    pub groups: Vec<Group>,
    /// The centre of each cell in the map's plane, in the order the lit flags and a thing's
    /// cells count them.
    pub centers: Vec<[f64; 2]>,
}

/// What a caller reads once to give a moment its arrays: the senses in the order of the
/// observation's columns, the widths, the action slots and the map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub senses: Vec<Sense>,
    /// The width of an observation's whole row.
    pub inputs: usize,
    /// The sensory neurons, the count of places the focus reads for the senses.
    pub sensory: usize,
    /// The answers of each action slot.
    pub slots: Vec<usize>,
    /// The map, for a brain that holds one.
    pub map: Option<MapLayout>,
}

impl Layout {
    /// The layout from what the call `layout` returned.
    fn read(out: &Named) -> Answer<Layout> {
        let read = Read { call: "layout", out };
        let mut senses: Vec<Sense> = Vec::new();
        for name in &out.order {
            let Some(rest) = name.strip_prefix("senses.") else { continue };
            let (start, stop) = read.span(name)?;
            match rest.split_once('/') {
                None => senses.push(Sense { name: rest.to_string(), start, stop, fields: Vec::new() }),
                Some((sense, field)) => match senses.last_mut() {
                    Some(last) if last.name == sense && last.start <= start && stop <= last.stop => {
                        last.fields.push(Field { name: field.to_string(), start, stop });
                    }
                    _ => return Err(read.misfit(name)),
                },
            }
        }
        let inputs = read.count("inputs")?;
        if senses.iter().any(|sense| sense.stop > inputs) {
            return Err(read.misfit("inputs"));
        }
        let map = if read.has("map.cells") { Some(MapLayout::read(&read)?) } else { None };
        Ok(Layout { senses, inputs, sensory: read.count("sensory")?, slots: read.counts("slots")?, map })
    }
}

impl MapLayout {
    fn read(read: &Read<'_>) -> Answer<MapLayout> {
        let cells: [usize; 2] =
            read.counts("map.cells")?.try_into().map_err(|_| read.misfit("map.cells"))?;
        let (units, width) = (read.count("map.units")?, read.count("map.width")?);
        if units > width {
            return Err(read.misfit("map.units"));
        }
        let mut groups = Vec::new();
        for name in &read.out.order {
            let Some(group) = name.strip_prefix("map.value.") else { continue };
            let (start, stop) = read.span(name)?;
            if start < units || stop > width {
                return Err(read.misfit(name));
            }
            groups.push(Group { name: group.to_string(), start, stop });
        }
        let centers = read.pairs("map.centers")?;
        if cells[0].checked_mul(cells[1]) != Some(centers.len()) {
            return Err(read.misfit("map.centers"));
        }
        Ok(MapLayout { cells, units, width, groups, centers })
    }
}

// -- what a moment is given ----------------------------------------------------------------------

/// The senses of one moment by name. A sense left out is silent, and so is a field left out of
/// a sense given by its fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Observation {
    given: Vec<(String, Given)>,
}

#[derive(Clone, Debug, PartialEq)]
enum Given {
    Row(Vec<f64>),
    Fields(Vec<(String, Vec<f64>)>),
}

impl Observation {
    pub fn new() -> Observation {
        Observation::default()
    }

    /// Gives the sense `name` its whole row. A sense given again keeps the later row.
    pub fn sense(&mut self, name: &str, row: &[f64]) -> &mut Observation {
        let given = Given::Row(row.to_vec());
        match self.given.iter_mut().find(|(held, _)| held == name) {
            Some(held) => held.1 = given,
            None => self.given.push((name.to_string(), given)),
        }
        self
    }

    /// Names the sense `name` as given by its fields. With no field given after it the sense
    /// is silent; a sense given a whole row before is given by its fields from here on.
    pub fn fielded(&mut self, name: &str) -> &mut Observation {
        match self.given.iter_mut().find(|(held, _)| held == name) {
            Some((_, Given::Fields(_))) => {}
            Some(held) => held.1 = Given::Fields(Vec::new()),
            None => self.given.push((name.to_string(), Given::Fields(Vec::new()))),
        }
        self
    }

    /// Gives the field `field` of the sense `sense` its row. A field given again keeps the
    /// later row.
    pub fn field(&mut self, sense: &str, field: &str, row: &[f64]) -> &mut Observation {
        self.fielded(sense);
        if let Some((_, Given::Fields(fields))) = self.given.iter_mut().find(|(held, _)| held == sense) {
            match fields.iter_mut().find(|(held, _)| held == field) {
                Some(held) => held.1 = row.to_vec(),
                None => fields.push((field.to_string(), row.to_vec())),
            }
        }
        self
    }

    /// Whether no sense is given: a moment of silence.
    pub fn is_empty(&self) -> bool {
        self.given.is_empty()
    }
}

/// The rows of one sense or field as they cross: `rows` rows of the first row's width.
fn rows_of(call: &str, name: &str, rows: &[&Vec<f64>]) -> Answer<Array> {
    let width = rows.first().map_or(0, |row| row.len());
    if rows.iter().any(|row| row.len() != width) {
        return Err(fault(call, &format!("the rows of {name} have one width")));
    }
    let data: Vec<f64> = rows.iter().flat_map(|row| row.iter().copied()).collect();
    Ok(Array::from_f64(&[rows.len(), width], &data))
}

/// The senses of `rows` moments as they cross, a row a moment: each sense as `senses.<name>`,
/// a sense given by its fields as the mark `senses.<name>/` followed by each
/// `senses.<name>/<field>`. The moments name the same senses and fields in the same order.
fn sensed(call: &str, rows: &[&Observation], args: &mut Named) -> Answer<()> {
    let Some(first) = rows.first() else { return Ok(()) };
    let alike = |a: &Given, b: &Given| match (a, b) {
        (Given::Row(_), Given::Row(_)) => true,
        (Given::Fields(x), Given::Fields(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|((p, _), (q, _))| p == q)
        }
        _ => false,
    };
    for other in &rows[1..] {
        let same = other.given.len() == first.given.len()
            && first.given.iter().zip(&other.given).all(|((p, a), (q, b))| p == q && alike(a, b));
        if !same {
            return Err(fault(call, "the rows name the same senses and fields in the same order"));
        }
    }
    let plain = |name: &str| !name.is_empty() && !name.contains('/');
    for (k, (name, given)) in first.given.iter().enumerate() {
        if !plain(name) {
            return Err(fault(call, &format!("a sense's name is not empty and holds no '/': {name:?}")));
        }
        match given {
            Given::Row(_) => {
                let each: Vec<&Vec<f64>> = rows.iter()
                    .filter_map(|o| match &o.given[k].1 { Given::Row(row) => Some(row), _ => None })
                    .collect();
                args.put(&format!("senses.{name}"), rows_of(call, name, &each)?);
            }
            Given::Fields(fields) => {
                args.put(&format!("senses.{name}/"), Array::from_f64(&[0], &[]));
                for (j, (field, _)) in fields.iter().enumerate() {
                    if !plain(field) {
                        return Err(fault(call, &format!(
                            "a field's name is not empty and holds no '/': {field:?}")));
                    }
                    let each: Vec<&Vec<f64>> = rows.iter()
                        .filter_map(|o| match &o.given[k].1 {
                            Given::Fields(held) => Some(&held[j].1),
                            _ => None,
                        })
                        .collect();
                    let entry = format!("senses.{name}/{field}");
                    args.put(&entry, rows_of(call, &entry, &each)?);
                }
            }
        }
    }
    Ok(())
}

/// One report of a moment for the map: a kind at a place, with the values it tells.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub kind: usize,
    /// The place in the map's plane.
    pub place: [f64; 2],
    /// The amounts the report tells of each group of values, a row a group in the map's order
    /// (`MapLayout::groups`), each amount from 0 to 1 on the group's units. An empty row, or a
    /// row left out at the end, tells nothing of its group.
    pub values: Vec<Vec<f64>>,
}

/// A moment's reports as the map reads them: the seen reports, then the heard ones, each with
/// its amounts on the value units and a flag for each unit it names, and the cells in view.
fn reports(map: &MapLayout, seen: &[Report], heard: &[Report], lit: Option<&[bool]>)
           -> Answer<Named> {
    const CALL: &str = "map.moment";
    let valued = map.width - map.units;
    let count = seen.len() + heard.len();
    let (mut kinds, mut places, mut senses) = (Vec::new(), Vec::new(), Vec::new());
    let mut amounts = vec![0.0; count * valued];
    let mut named = vec![false; count * valued];
    for (sense, given) in [(0i64, seen), (1i64, heard)] {
        for report in given {
            let row = kinds.len();
            kinds.push(crossing(CALL, report.kind)?);
            places.extend(report.place);
            senses.push(sense);
            if report.values.len() > map.groups.len() {
                return Err(fault(CALL, &format!(
                    "a report tells {} groups of values, the map holds {}",
                    report.values.len(), map.groups.len())));
            }
            for (group, told) in map.groups.iter().zip(&report.values) {
                if told.is_empty() {
                    continue;
                }
                if told.len() != group.width() {
                    return Err(fault(CALL, &format!(
                        "the group {} takes {} amounts, got {}",
                        group.name, group.width(), told.len())));
                }
                let at = row * valued + group.start - map.units;
                amounts[at..at + told.len()].copy_from_slice(told);
                named[at..at + told.len()].fill(true);
            }
        }
    }
    let mut args = Named::new();
    args.put("reports.kind", Array::from_i64(&[count], &kinds));
    args.put("reports.place", Array::from_f64(&[count, 2], &places));
    args.put("reports.sense", Array::from_i64(&[count], &senses));
    args.put("reports.values", Array::from_f64(&[count, valued], &amounts));
    args.put("reports.named", Array::from_bool(&[count, valued], &named));
    args.put("lit.kind", Array::scalar_i64(lit.is_some() as i64));
    if let Some(flags) = lit {
        args.put("lit.flags", Array::from_bool(&[flags.len()], flags));
    }
    Ok(args)
}

/// The cells a question to the map keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kept<'a> {
    /// The cells within `within` metres of `place`, a cell and a half without a reach.
    Near { place: [f64; 2], within: Option<f64> },
    /// The cells flagged, a flag a cell.
    Cells(&'a [bool]),
}

impl Kept<'_> {
    fn pack(&self, args: &mut Named) {
        match self {
            Kept::Near { place, within } => {
                args.put("place", Array::from_f64(&[2], place));
                if let Some(within) = within {
                    args.put("within", Array::scalar_f64(*within));
                }
            }
            Kept::Cells(flags) => args.put("cells", Array::from_bool(&[flags.len()], flags)),
        }
    }
}

// -- what a moment gives -------------------------------------------------------------------------

/// The state of a thing the map holds, in the library's words (`name`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThingState {
    /// A sense wrote it at this moment: the eye, the ear or the body.
    Seen,
    Heard,
    Felt,
    /// At its last known place.
    Held,
    /// On the cells out of sight around where it was seen to be missing.
    Near,
    /// Out of view, and half or more of it moves.
    Moving,
    /// A kind known with no place.
    NotKnownWhere,
}

impl ThingState {
    /// The states in the order of their codes.
    const ALL: [ThingState; 7] = [
        ThingState::Seen, ThingState::Heard, ThingState::Felt, ThingState::Held,
        ThingState::Near, ThingState::Moving, ThingState::NotKnownWhere,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ThingState::Seen => "seen",
            ThingState::Heard => "heard",
            ThingState::Felt => "felt",
            ThingState::Held => "held",
            ThingState::Near => "near",
            ThingState::Moving => "moving",
            ThingState::NotKnownWhere => "not known where",
        }
    }
}

/// One thing the map holds (an entry of the map's `things`).
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub kind: usize,
    pub state: ThingState,
    /// The moments since a sense wrote it; None for a kind known with no place.
    pub since: Option<i64>,
    /// The mean of its activity; None for a kind known with no place.
    pub place: Option<[f64; 2]>,
    /// Its cells, numbers into the map's centres.
    pub cells: Vec<usize>,
    /// The count of cells of each connected piece, in the order of `cells`.
    pub pieces: Vec<usize>,
    /// With physics, the metres a moment of a thing out of view that moves.
    pub velocity: Option<[f64; 2]>,
    /// In each group of values the unit of most activity, None for a group its cells hold
    /// nothing of; a group in the map's order.
    pub values: Vec<Option<usize>>,
}

/// The one thing at a place, read whole (the map's `thing_at`).
#[derive(Clone, Debug, PartialEq)]
pub struct ThingAt {
    pub kind: usize,
    /// Each group's amounts on its units, a row a group in the map's order.
    pub values: Vec<Vec<f64>>,
    /// The mean of where it is.
    pub place: [f64; 2],
    /// The angle in radians from the body's heading to the thing, positive to the left.
    pub bearing: f64,
    /// The metres from the body.
    pub distance: f64,
}

/// The one place the brain attends.
#[derive(Clone, Debug, PartialEq)]
pub struct Focus {
    /// The place, in the frame of the places the focus reads (the map's plane for a brain
    /// whose map draws the focus).
    pub place: Vec<f64>,
    /// What drew it: `"place"`, `"senses"`, `"map"` or `"named"`.
    pub sense: &'static str,
    /// The place's number among those of its sense.
    pub index: i64,
    /// The moments the focus has been held, 1 at the moment it was taken.
    pub held: i64,
    pub salience: f64,
    /// Whether it was taken at this moment.
    pub turned: bool,
}

/// Where a sound the bound records say came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// A sound the brain was paid for at moments like this one.
    Said,
    /// A sound it heard at moments like this one.
    Heard,
    /// A sound drawn from those the records hold.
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

/// What the bound records say at a moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    /// The sound, in the format of the sense the brain hears in; zeros where the records hold
    /// no sound.
    pub sound: Vec<f64>,
    /// Where the sound came from; None where the records say nothing.
    pub source: Option<Source>,
}

/// What a caller reads of a brain between moments.
#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    /// Whether an action `live` issued awaits its outcome.
    pub pending: bool,
    /// The choice's temperature.
    pub temperature: f64,
    /// The arousal's level; None for a brain with no arousal.
    pub arousal: Option<f64>,
    /// The arousal's threshold, at or above which a moment is aroused; None for a brain with
    /// no arousal.
    pub threshold: Option<f64>,
    /// Whether the brain holds records of bound moments.
    pub records: bool,
    /// The consolidation of the recall memory (`brain.recall.consolidation`); None for a brain
    /// with no recall memory.
    pub consolidation: Option<f64>,
}

/// What a view of the brain reads after a moment (`view`; `nursery/brainview.py`,
/// `BrainReading`): the settled activation and the dopamine. The regions it is read over are
/// `Animal::populations` and `Animal::sense_neurons`.
#[derive(Clone, Debug, PartialEq)]
pub struct BrainView {
    /// The settled activation of every neuron (`basal_ganglia.state.activation`, the first
    /// stream's), by the neuron's place in the connectome.
    pub activation: Vec<f64>,
    /// The mean of the latest outcome's dopamine (`basal_ganglia.dopamine`); None before the
    /// first outcome that learned.
    pub dopamine: Option<f64>,
    /// Whether an outcome set that dopamine since the view before (at the first view of this
    /// `Animal`: whether the brain holds one): the dopamine of a lesson, given once.
    pub dopamine_new: bool,
    /// How many times an outcome set the dopamine since the brain was loaded.
    pub dopamine_set: u64,
}

// -- the animal ----------------------------------------------------------------------------------

/// One animal's brain, held between moments.
#[derive(Clone)]
pub struct Animal {
    brain: RefCell<Brain>,
    layout: Layout,
    /// The map's surprise as the latest call that takes `&mut self` left it, asked for at most
    /// once between two such calls.
    map_surprise: OnceCell<Answer<Option<Vec<f64>>>>,
    /// The dopamine count the latest view read (`view`), None before the first view.
    viewed: Cell<Option<u64>>,
    /// The factor on the temperature of each motor slot where `live` draws its answers
    /// (`slot_heat`), None for the brain's own temperatures.
    slot_heat: Option<Vec<f64>>,
}

impl fmt::Debug for Animal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Animal").field("layout", &self.layout).finish_non_exhaustive()
    }
}

impl Animal {
    /// An animal from the bytes of a state file (named arrays, as `compose.py` writes them and
    /// `save` gives them).
    pub fn load(bytes: &[u8]) -> Answer<Animal> {
        let named = Named::read(bytes).map_err(|e| told("load", e))?;
        let brain = Brain::import(&named).map_err(|e| told("load", e))?;
        let mut animal = Animal {
            brain: RefCell::new(brain),
            layout: Layout::default(),
            map_surprise: OnceCell::new(),
            viewed: Cell::new(None),
            slot_heat: None,
        };
        animal.layout = Layout::read(&animal.ask("layout", &Named::new())?)?;
        Ok(animal)
    }

    /// The brain's whole state as named arrays: what `save` writes.
    pub fn state(&self) -> Named {
        let mut named = Named::new();
        self.brain.borrow().export(&mut named);
        named
    }

    /// The brain's whole state as the bytes of a state file.
    pub fn save(&self) -> Vec<u8> {
        self.state().write()
    }

    /// A call by name that changes nothing a caller can read back.
    fn ask(&self, call: &str, args: &Named) -> Answer<Named> {
        let mut brain = self.brain.try_borrow_mut()
            .map_err(|_| fault(call, "the brain is in another call"))?;
        let mut out = Named::new();
        brain.call(call, args, &mut out).map_err(|e| told(call, e))?;
        Ok(out)
    }

    /// A call by name that may change the brain.
    fn tell(&mut self, call: &str, args: &Named) -> Answer<Named> {
        self.map_surprise.take();
        let mut out = Named::new();
        self.brain.get_mut().call(call, args, &mut out).map_err(|e| told(call, e))?;
        Ok(out)
    }

    /// One call of the brain by name on named arrays, for a call this module gives no function
    /// of its own (the table of calls is in the crate's README).
    pub fn call(&mut self, name: &str, args: &Named) -> Answer<Named> {
        self.tell(name, args)
    }

    // -- what the brain was composed on

    /// The senses, the widths, the action slots and the map, read once when the animal was
    /// loaded.
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// The senses in the order of the observation's columns. The sense `space` is the map's
    /// read, which the brain takes from its map itself: a caller leaves it out of an
    /// observation. A brain with a voice hears what it says under the sense `voice`, in the
    /// format of the sense it speaks in: a caller gives the sound of `say` there at the moment
    /// it is said.
    pub fn senses(&self) -> &[Sense] {
        &self.layout.senses
    }

    /// The sense `name`, None for a brain composed without it.
    pub fn sense(&self, name: &str) -> Option<&Sense> {
        self.layout.senses.iter().find(|sense| sense.name == name)
    }

    /// The answers of each action slot.
    pub fn slots(&self) -> &[usize] {
        &self.layout.slots
    }

    /// The centre of each cell of the map, the places the lit flags answer for; empty for a
    /// brain with no map.
    pub fn map_centers(&self) -> &[[f64; 2]] {
        self.layout.map.as_ref().map_or(&[], |map| &map.centers)
    }

    // -- the moment

    /// One lived moment (`brain.live(observation, reward=, rest=)`): the outcome of the action
    /// before where `pay` gives one, a rest of the brain where `rest` says so, and the answer
    /// of each action slot. The brain refuses a pay with no action awaiting one; as in the
    /// library the refusal comes after the bound records took the moment's row, and nothing
    /// else of the brain is changed by it.
    pub fn live(&mut self, observation: &Observation, pay: Option<f64>, rest: bool)
                -> Answer<Vec<i64>> {
        const CALL: &str = "live";
        let mut args = Named::new();
        sensed(CALL, &[observation], &mut args)?;
        if let Some(pay) = pay {
            args.put("reward", Array::from_f64(&[1], &[pay]));
        }
        if rest {
            args.put("rest", flag_of(true));
        }
        if let Some(factors) = &self.slot_heat {
            args.put("slot_heat", Array::from_f64(&[factors.len()], factors));
        }
        let out = self.tell(CALL, &args)?;
        Read { call: CALL, out: &out }.wholes("action")
    }

    /// The factor on the temperature of each motor slot where `live` draws its answers: an
    /// aroused moment draws slot `k` at `factors[k]` times the temperature it would draw it at.
    /// None gives the brain's own temperatures back; a greedy answer is the same either way.
    /// The factors are no part of the brain's state and are not saved.
    pub fn set_slot_heat(&mut self, factors: Option<Vec<f64>>) -> Answer<()> {
        if let Some(f) = &factors {
            if f.len() != self.layout.slots.len() || f.iter().any(|&v| !v.is_finite() || v <= 0.0) {
                return Err(Failure { refused: true, text: "slot_heat must be one positive factor a motor slot".into() });
            }
        }
        self.slot_heat = factors;
        Ok(())
    }

    /// A lesson with shown answers (`brain.lesson(observations, labels)`): a row of senses and
    /// a row of answers a stream, an answer a slot, `OPEN` for a slot left open. The teaching
    /// report, a reading a name, in the order the lesson made them. In a life the brain
    /// refuses a lesson while an action awaits its outcome, and rows of another count than
    /// the streams it lives: `reset` comes first.
    pub fn lesson(&mut self, shown: &[Observation], answers: &[Vec<i64>])
                  -> Answer<Vec<(String, f64)>> {
        const CALL: &str = "lesson";
        let mut args = Named::new();
        sensed(CALL, &shown.iter().collect::<Vec<_>>(), &mut args)?;
        let slots = answers.first().map_or(0, |row| row.len());
        if answers.iter().any(|row| row.len() != slots) {
            return Err(fault(CALL, "the rows of answers have one width"));
        }
        let labels: Vec<i64> = answers.iter().flat_map(|row| row.iter().copied()).collect();
        args.put("labels", Array::from_i64(&[answers.len(), slots], &labels));
        let out = self.tell(CALL, &args)?;
        let read = Read { call: CALL, out: &out };
        out.order.iter().map(|name| Ok((name.clone(), read.number(name)?))).collect()
    }

    /// What the bound records say at a moment like this one (`brain.say(observation)`), with
    /// where the sound came from (`brain.bound.said_from`).
    pub fn say(&mut self, observation: &Observation) -> Answer<Said> {
        const CALL: &str = "say";
        let mut args = Named::new();
        sensed(CALL, &[observation], &mut args)?;
        let out = self.tell(CALL, &args)?;
        let sound = Read { call: CALL, out: &out }.numbers("said")?;
        const FROM: &str = "bound.said_from";
        let out = self.ask(FROM, &Named::new())?;
        let read = Read { call: FROM, out: &out };
        let source = match read.wholes("said_from")?.first() {
            Some(-1) => None,
            Some(0) => Some(Source::Said),
            Some(1) => Some(Source::Heard),
            Some(2) => Some(Source::Babble),
            _ => return Err(read.misfit("said_from")),
        };
        Ok(Said { sound, source })
    }

    /// Every stream starts afresh (`brain.reset()`): the records, what was learned and the
    /// arousal's state are kept.
    pub fn reset(&mut self) -> Answer<()> {
        self.tell("reset", &Named::new()).map(|_| ())
    }

    // -- the brain between moments

    /// Whether an action awaits its outcome, the choice's temperature, the arousal's level,
    /// whether records are held and the recall memory's consolidation.
    pub fn status(&self) -> Answer<Status> {
        const CALL: &str = "status";
        let out = self.ask(CALL, &Named::new())?;
        let read = Read { call: CALL, out: &out };
        let held = |name: &str| if read.has(name) { read.number(name).map(Some) } else { Ok(None) };
        Ok(Status {
            pending: read.flag("pending")?,
            temperature: read.number("temperature")?,
            arousal: held("arousal.level")?,
            threshold: held("arousal.threshold")?,
            records: read.flag("records")?,
            consolidation: held("recall.consolidation")?,
        })
    }

    /// What a view of the brain reads after a moment (the call `view`): the settled
    /// activation and the latest dopamine, with whether an outcome set it since the view
    /// before. None while the brain holds no settled state (before its first moment); the
    /// view before counts all the same. The view leaves the brain as it is.
    pub fn view(&self) -> Answer<Option<BrainView>> {
        const CALL: &str = "view";
        let out = self.ask(CALL, &Named::new())?;
        let read = Read { call: CALL, out: &out };
        let set = u64::try_from(read.whole("dopamine.set")?)
            .map_err(|_| read.misfit("dopamine.set"))?;
        let held = read.has("dopamine.mean");
        let new = held && self.viewed.get() != Some(set);
        self.viewed.set(Some(set));
        if !read.has("activation") {
            return Ok(None);
        }
        Ok(Some(BrainView {
            activation: read.numbers("activation")?,
            dopamine: if held { Some(read.number("dopamine.mean")?) } else { None },
            dopamine_new: new,
            dopamine_set: set,
        }))
    }

    /// The neurons of each population of the connectome by name, `start..stop`, in the
    /// connectome's order (`sensory`, the modules, `association`, `prefrontal`, `motor`, the
    /// memories, `observation`); empty for a state file that holds none.
    pub fn populations(&self) -> Vec<(String, std::ops::Range<usize>)> {
        self.brain.borrow().populations.iter()
            .map(|(name, start, stop)| (name.clone(), *start..*stop)).collect()
    }

    /// The neurons of the observation population that read each sense, in the senses' order:
    /// the population `observation` from the observation's first column, a sense with fields
    /// over all of its fields' columns. Empty without the population.
    pub fn sense_neurons(&self) -> Vec<(String, Vec<usize>)> {
        let base = self.populations().into_iter()
            .find(|(name, span)| name == "observation" && !span.is_empty())
            .map(|(_, span)| span.start);
        let Some(base) = base else { return Vec::new() };
        self.layout.senses.iter().map(|sense| {
            let spans: Vec<(usize, usize)> = match sense.fields.is_empty() {
                true => vec![(sense.start, sense.stop)],
                false => sense.fields.iter().map(|f| (f.start, f.stop)).collect(),
            };
            let neurons = spans.into_iter().flat_map(|(a, b)| (a..b).map(|c| base + c)).collect();
            (sense.name.clone(), neurons)
        }).collect()
    }

    /// Sets the choice's temperature (`brain.retune(temperature=)`).
    pub fn retune(&mut self, temperature: f64) -> Answer<()> {
        self.retune_settings(&[("temperature", temperature)])
    }

    /// Sets settings of the brain by the library's names (`brain.retune(**settings)`), among
    /// them `temperature` and `recall_consolidation`. The brain checks every setting before
    /// it changes one: a refusal leaves all of them as they were. A setting given twice keeps
    /// its later value.
    pub fn retune_settings(&mut self, settings: &[(&str, f64)]) -> Answer<()> {
        let mut args = Named::new();
        for (name, value) in settings {
            args.put(name, Array::scalar_f64(*value));
        }
        self.tell("retune", &args).map(|_| ())
    }

    /// Sets the arousal's level (`brain.arousal.level = level`). A brain with no arousal takes
    /// no notice.
    pub fn set_arousal(&mut self, level: f64) -> Answer<()> {
        let mut args = Named::new();
        args.put("level", Array::scalar_f64(level));
        self.tell("arousal.set", &args).map(|_| ())
    }

    /// The brain's own surprise at the latest moment, a number a stream
    /// (`brain.surprise.moment`).
    pub fn surprise(&self) -> Answer<Vec<f64>> {
        const CALL: &str = "surprise.moment";
        let out = self.ask(CALL, &Named::new())?;
        Read { call: CALL, out: &out }.numbers("moment")
    }

    /// The one place attended (`brain.focus`), None with no focus.
    pub fn focus(&self) -> Answer<Option<Focus>> {
        const CALL: &str = "focus";
        let out = self.ask(CALL, &Named::new())?;
        let read = Read { call: CALL, out: &out };
        if !read.flag("focused")? {
            return Ok(None);
        }
        let sense = usize::try_from(read.whole("focus.sense")?).ok()
            .and_then(|code| SENSES.get(code).copied())
            .ok_or_else(|| read.misfit("focus.sense"))?;
        Ok(Some(Focus {
            place: read.numbers("focus.place")?,
            sense,
            index: read.whole("focus.index")?,
            held: read.whole("focus.held")?,
            salience: read.number("focus.salience")?,
            turned: read.flag("focus.turned")?,
        }))
    }

    /// The top-down gain at each of `places` (`brain.orienting.gains(places)`): above one at
    /// the focus, one far from it and with no focus.
    pub fn gains(&self, places: &[[f64; 2]]) -> Answer<Vec<f64>> {
        const CALL: &str = "orienting.gains";
        let mut args = Named::new();
        args.put("places", Array::from_f64(&[places.len(), 2], places.as_flattened()));
        let out = self.ask(CALL, &args)?;
        Read { call: CALL, out: &out }.numbers("gains")
    }

    /// The direction from `origin` to the focus in radians (`brain.orienting.bearing(origin)`),
    /// None with no focus.
    pub fn bearing(&self, origin: [f64; 2]) -> Answer<Option<f64>> {
        const CALL: &str = "orienting.bearing";
        let mut args = Named::new();
        args.put("origin", Array::from_f64(&[2], &origin));
        let out = self.ask(CALL, &args)?;
        let read = Read { call: CALL, out: &out };
        Ok(if read.flag("found")? { Some(read.number("bearing")?) } else { None })
    }

    // -- the map (`brain.space`)

    /// One moment of the map (`space.moment(seen=, heard=, lit=)`): the reports of the eye and
    /// of the ear, and for each cell whether its centre is in view; None where nothing says
    /// what is in view.
    pub fn map_moment(&mut self, seen: &[Report], heard: &[Report], lit: Option<&[bool]>)
                      -> Answer<()> {
        const CALL: &str = "map.moment";
        let map = self.layout.map.as_ref().ok_or_else(|| fault(CALL, "the brain holds no map"))?;
        let args = reports(map, seen, heard, lit)?;
        self.tell(CALL, &args).map(|_| ())
    }

    /// Every thing the map holds (`space.things()`).
    pub fn things(&self) -> Answer<Vec<Thing>> {
        const CALL: &str = "map.things";
        let out = self.ask(CALL, &Named::new())?;
        let read = Read { call: CALL, out: &out };
        let kinds = read.counts("things.kind")?;
        let (states, since) = (read.counts("things.state")?, read.wholes("things.since")?);
        let (places, velocity) = (read.pairs("things.place")?, read.pairs("things.velocity")?);
        let (cells, bounds) = (read.counts("things.cells")?, read.counts("things.cell_bounds")?);
        let (pieces, sizes) = (read.counts("things.pieces")?, read.counts("things.piece_sizes")?);
        let (moving, values) = (read.flags("things.moving")?, read.wholes("things.values")?);
        let n = kinds.len();
        let groups = match read.shape("things.values")?.as_slice() {
            [rows, groups] if *rows == n && values.len() == rows * groups => *groups,
            _ => return Err(read.misfit("things.values")),
        };
        for (name, len) in [("things.state", states.len()), ("things.since", since.len()),
                            ("things.place", places.len()), ("things.velocity", velocity.len()),
                            ("things.pieces", pieces.len()), ("things.moving", moving.len()),
                            ("things.cell_bounds", bounds.len().wrapping_sub(1))] {
            if len != n {
                return Err(read.misfit(name));
            }
        }
        let mut out = Vec::with_capacity(n);
        let mut piece = 0usize;
        for k in 0..n {
            let state = *ThingState::ALL.get(states[k]).ok_or_else(|| read.misfit("things.state"))?;
            let held = cells.get(bounds[k]..bounds[k + 1])
                .ok_or_else(|| read.misfit("things.cell_bounds"))?;
            let ends = piece.checked_add(pieces[k]).ok_or_else(|| read.misfit("things.pieces"))?;
            let parts = sizes.get(piece..ends).ok_or_else(|| read.misfit("things.piece_sizes"))?;
            piece = ends;
            out.push(Thing {
                kind: kinds[k],
                state,
                since: (since[k] >= 0).then_some(since[k]),
                place: (!places[k][0].is_nan() && !places[k][1].is_nan()).then_some(places[k]),
                cells: held.to_vec(),
                pieces: parts.to_vec(),
                velocity: moving[k].then_some(velocity[k]),
                values: values[k * groups..(k + 1) * groups].iter()
                    .map(|&value| usize::try_from(value).ok())
                    .collect(),
            });
        }
        Ok(out)
    }

    /// Where the things of a kind are (`space.where_is(kind)`), a place a connected piece.
    pub fn where_is(&mut self, kind: usize) -> Answer<Vec<[f64; 2]>> {
        const CALL: &str = "map.where_is";
        let mut args = Named::new();
        args.put("kind", Array::scalar_i64(crossing(CALL, kind)?));
        let out = self.tell(CALL, &args)?;
        Read { call: CALL, out: &out }.pairs("places")
    }

    /// Where the things with a value are (`space.where_is_value(group, value)`): `group` is the
    /// group's place among the map's groups, `value` the unit within it.
    pub fn where_is_value(&mut self, group: usize, value: usize) -> Answer<Vec<[f64; 2]>> {
        const CALL: &str = "map.where_is_value";
        let mut args = Named::new();
        args.put("group", Array::scalar_i64(crossing(CALL, group)?));
        args.put("value", Array::scalar_i64(crossing(CALL, value)?));
        let out = self.tell(CALL, &args)?;
        Read { call: CALL, out: &out }.pairs("places")
    }

    /// The kind of the thing on the cells kept (`space.what_is_at(place, within, cells=)`),
    /// None where they hold no thing.
    pub fn what_is_at(&mut self, kept: Kept<'_>) -> Answer<Option<usize>> {
        const CALL: &str = "map.what_is_at";
        let mut args = Named::new();
        kept.pack(&mut args);
        let out = self.tell(CALL, &args)?;
        let read = Read { call: CALL, out: &out };
        match read.whole("kind")? {
            -1 => Ok(None),
            kind => usize::try_from(kind).map(Some).map_err(|_| read.misfit("kind")),
        }
    }

    /// The one thing on the cells kept, read whole (`space.thing_at(place, within, cells=,
    /// body=, heading=)`), with its place in the frame of a body at `body` that points along
    /// `heading`; None where the cells hold no thing.
    pub fn thing_at(&mut self, kept: Kept<'_>, body: [f64; 2], heading: f64)
                    -> Answer<Option<ThingAt>> {
        const CALL: &str = "map.thing_at";
        let mut args = Named::new();
        kept.pack(&mut args);
        args.put("body", Array::from_f64(&[2], &body));
        args.put("heading", Array::scalar_f64(heading));
        let out = self.tell(CALL, &args)?;
        let read = Read { call: CALL, out: &out };
        if !read.flag("found")? {
            return Ok(None);
        }
        let amounts = read.numbers("values")?;
        let mut values = Vec::new();
        let mut at = 0usize;
        for group in self.layout.map.iter().flat_map(|map| &map.groups) {
            let row = amounts.get(at..at + group.width()).ok_or_else(|| read.misfit("values"))?;
            values.push(row.to_vec());
            at += group.width();
        }
        if at != amounts.len() {
            return Err(read.misfit("values"));
        }
        let place: [f64; 2] =
            read.numbers("place")?.try_into().map_err(|_| read.misfit("place"))?;
        Ok(Some(ThingAt {
            kind: read.count("kind")?,
            values,
            place,
            bearing: read.number("bearing")?,
            distance: read.number("distance")?,
        }))
    }

    /// What the brain reads of its map (`space.observation()`): the columns of the sense
    /// `space`.
    pub fn map_read(&self) -> Answer<Vec<f64>> {
        const CALL: &str = "map.observation";
        let out = self.ask(CALL, &Named::new())?;
        Read { call: CALL, out: &out }.numbers("observation")
    }

    /// The map is emptied and keeps what it learned (`space.reset()`).
    pub fn map_reset(&mut self) -> Answer<()> {
        self.tell("map.reset", &Named::new()).map(|_| ())
    }

    /// The map's surprise at each cell at the latest moment, for the first stream
    /// (`space.surprise.last[0]`); None for a map with no surprise.
    pub fn map_surprise(&self) -> Answer<Option<&[f64]>> {
        const CALL: &str = "map.surprise";
        let held = self.map_surprise.get_or_init(|| {
            let out = self.ask(CALL, &Named::new())?;
            let read = Read { call: CALL, out: &out };
            if read.has("last") { read.numbers("last").map(Some) } else { Ok(None) }
        });
        match held {
            Ok(last) => Ok(last.as_deref()),
            Err(failure) => Err(failure.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> MapLayout {
        MapLayout {
            cells: [2, 1],
            units: 3,
            width: 8,
            groups: vec![
                Group { name: "hue".into(), start: 3, stop: 5 },
                Group { name: "size".into(), start: 5, stop: 8 },
            ],
            centers: vec![[0.5, 0.5], [1.5, 0.5]],
        }
    }

    /// An animal moves to the thread that lives it.
    #[test]
    fn an_animal_moves_between_threads() {
        fn sent<T: Send>() {}
        sent::<Animal>();
    }

    /// The senses cross in the caller's order, a sense's fields together after its mark, as the
    /// brain reads them.
    #[test]
    fn the_senses_cross_field_after_field() {
        let mut given = Observation::new();
        given.field("eyes", "hue", &[0.25, 0.5]).sense("touch", &[1.0]).field("eyes", "size", &[0.75]);
        given.sense("touch", &[0.5]);
        let mut args = Named::new();
        sensed("live", &[&given], &mut args).unwrap();
        assert_eq!(args.order, ["senses.eyes/", "senses.eyes/hue", "senses.eyes/size", "senses.touch"]);
        assert_eq!(args.shape("senses.eyes/").unwrap(), [0]);
        assert_eq!(args.shape("senses.eyes/hue").unwrap(), [1, 2]);
        assert_eq!(args.f64s("senses.touch").unwrap(), [0.5]);
    }

    /// A sense named by its fields with none given crosses as its mark alone, and a whole row
    /// given after takes the fields' place.
    #[test]
    fn a_sense_keeps_what_it_was_given_last() {
        let mut given = Observation::new();
        given.fielded("eyes");
        let mut args = Named::new();
        sensed("live", &[&given], &mut args).unwrap();
        assert_eq!(args.order, ["senses.eyes/"]);
        given.sense("eyes", &[0.0, 1.0]);
        let mut args = Named::new();
        sensed("live", &[&given], &mut args).unwrap();
        assert_eq!(args.order, ["senses.eyes"]);
        assert_eq!(args.shape("senses.eyes").unwrap(), [1, 2]);
    }

    /// A lesson's rows cross as rows of one array a sense; rows that name other senses are a
    /// fault.
    #[test]
    fn the_rows_of_a_lesson_cross_together() {
        let (mut a, mut b, mut c) = (Observation::new(), Observation::new(), Observation::new());
        a.sense("touch", &[0.0, 1.0]);
        b.sense("touch", &[2.0, 3.0]);
        c.sense("ear", &[2.0, 3.0]);
        let mut args = Named::new();
        sensed("lesson", &[&a, &b], &mut args).unwrap();
        assert_eq!(args.shape("senses.touch").unwrap(), [2, 2]);
        assert_eq!(args.f64s("senses.touch").unwrap(), [0.0, 1.0, 2.0, 3.0]);
        let failure = sensed("lesson", &[&a, &c], &mut Named::new()).unwrap_err();
        assert!(!failure.refused && failure.text.starts_with("lesson: "));
        assert!(sensed("live", &[Observation::new().sense("a/b", &[0.0])], &mut Named::new()).is_err());
    }

    /// The reports cross as the map reads them: seen before heard, each group's amounts on its
    /// units with a flag a unit named.
    #[test]
    fn the_reports_cross_on_the_value_units() {
        let seen = [Report { kind: 2, place: [0.5, 0.25], values: vec![vec![], vec![0.1, 0.2, 0.3]] }];
        let heard = [Report { kind: 1, place: [1.5, 0.5], values: vec![] }];
        let args = reports(&map(), &seen, &heard, Some(&[true, false])).unwrap();
        assert_eq!(args.i64s("reports.kind").unwrap(), [2, 1]);
        assert_eq!(args.i64s("reports.sense").unwrap(), [0, 1]);
        assert_eq!(args.shape("reports.place").unwrap(), [2, 2]);
        assert_eq!(args.shape("reports.values").unwrap(), [2, 5]);
        assert_eq!(args.f64s("reports.values").unwrap(),
                   [0.0, 0.0, 0.1, 0.2, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(args.bools("reports.named").unwrap(),
                   [false, false, true, true, true, false, false, false, false, false]);
        assert_eq!(args.i64("lit.kind").unwrap(), 1);
        assert_eq!(args.bools("lit.flags").unwrap(), [true, false]);
        let none = reports(&map(), &[], &[], None).unwrap();
        assert_eq!(none.i64("lit.kind").unwrap(), 0);
        assert!(!none.has("lit.flags"));
        assert_eq!(none.shape("reports.values").unwrap(), [0, 5]);
    }

    /// A report whose amounts do not fit their group, or that tells more groups than the map
    /// holds, is a fault before the call.
    #[test]
    fn a_report_that_does_not_fit_is_a_fault() {
        let wide = [Report { kind: 0, place: [0.0, 0.0], values: vec![vec![0.5]] }];
        let many = [Report { kind: 0, place: [0.0, 0.0], values: vec![vec![], vec![], vec![]] }];
        for given in [&wide, &many] {
            let failure = reports(&map(), given, &[], None).unwrap_err();
            assert!(!failure.refused && failure.text.starts_with("map.moment: "));
        }
    }

    /// The layout is read from the call's entries in their order.
    #[test]
    fn the_layout_is_read_in_the_order_of_the_columns() {
        let span = |a: i64, b: i64| Array::from_i64(&[2], &[a, b]);
        let mut out = Named::new();
        out.put("senses.touch", span(0, 2));
        out.put("senses.eyes", span(2, 6));
        out.put("senses.eyes/hue", span(2, 4));
        out.put("senses.eyes/size", span(4, 6));
        out.put("inputs", Array::scalar_i64(6));
        out.put("sensory", Array::scalar_i64(9));
        out.put("slots", Array::from_i64(&[2], &[3, 2]));
        let layout = Layout::read(&out).unwrap();
        assert_eq!(layout.senses.len(), 2);
        assert_eq!(layout.senses[1].fields[1], Field { name: "size".into(), start: 4, stop: 6 });
        assert_eq!((layout.senses[1].width(), layout.inputs, layout.sensory), (4, 6, 9));
        assert_eq!(layout.slots, [3, 2]);
        assert!(layout.map.is_none());
        out.put("map.cells", Array::from_i64(&[2], &[2, 1]));
        out.put("map.units", Array::scalar_i64(3));
        out.put("map.width", Array::scalar_i64(8));
        out.put("map.value.hue", span(3, 5));
        out.put("map.value.size", span(5, 8));
        out.put("map.centers", Array::from_f64(&[2, 2], &[0.5, 0.5, 1.5, 0.5]));
        assert_eq!(Layout::read(&out).unwrap().map, Some(map()));
        out.put("map.value.size", span(2, 8));
        assert!(Layout::read(&out).is_err());
    }

    /// Bytes that are no state are a fault, told as text.
    #[test]
    fn bytes_that_are_no_state_are_a_fault() {
        let failure = Animal::load(b"no state").unwrap_err();
        assert!(!failure.refused);
        assert_eq!(String::from(failure), "load: the bytes are no named arrays");
        let failure = Animal::load(&Named::new().write()).unwrap_err();
        assert!(!failure.refused && failure.text.starts_with("load: "));
    }

    /// A refusal keeps the brain's words; a fault names its call.
    #[test]
    fn a_failure_is_told_as_text() {
        let refusal = told("live", crate::state::refused("the brain's words"));
        assert_eq!((refusal.refused, refusal.to_string().as_str()), (true, "the brain's words"));
        let missing = told("status", Error::Missing("status".into()));
        assert_eq!((missing.refused, missing.text.as_str()), (false, "status: missing: status"));
    }
}
