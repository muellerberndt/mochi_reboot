//! What the tests of the typed API share: the state file, the made-up senses and reports of a
//! moment, and the same moment made by the typed calls and by name.
#![allow(dead_code)]

use std::path::PathBuf;

use cadence_core::api::{Animal, Focus, Layout, Observation, Report, Thing};
use cadence_core::parts::brain::Brain;
use cadence_core::state::{Array, Named};

/// The command that writes the state file of the tests, run in the crate.
pub const SETUP: &str = "python check/composed.py --size tiny --out target/test/tiny.cad1";

/// The state file of the tests: the one `CADENCE_CORE_STATE` names, or `target/test/tiny.cad1`
/// in the crate. None, with a message, where the crate holds none.
pub fn state() -> Option<Vec<u8>> {
    let named = std::env::var_os("CADENCE_CORE_STATE").map(PathBuf::from);
    let path = named.clone().unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test/tiny.cad1")
    });
    match std::fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(why) if named.is_some() => panic!("CADENCE_CORE_STATE names {}: {why}", path.display()),
        Err(_) => {
            eprintln!("skipped: no state file at {} (write it with: {SETUP})", path.display());
            None
        }
    }
}

/// Numbers in a fixed order from a seed (SplitMix64).
pub struct Draws(pub u64);

impl Draws {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 to 1.
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }

    pub fn row(&mut self, width: usize) -> Vec<f64> {
        (0..width).map(|_| self.unit()).collect()
    }
}

/// One sense of a moment: its whole row, or the rows of its fields.
#[derive(Clone, Debug)]
pub enum Sensed {
    Row(String, Vec<f64>),
    Fields(String, Vec<(String, Vec<f64>)>),
}

/// What one moment is given.
#[derive(Clone, Debug)]
pub struct Moment {
    pub senses: Vec<Sensed>,
    pub seen: Vec<Report>,
    pub heard: Vec<Report>,
    pub lit: Option<Vec<bool>>,
    pub places: Vec<[f64; 2]>,
    pub pay: Option<f64>,
    pub rest: bool,
}

impl Moment {
    /// The moment `k` of a made-up life: most senses given, some left out, the eyes by their
    /// fields with a field left out at times, reports of the eye with values and of the ear
    /// without, the cells in view or none said, a pay from the second moment on.
    pub fn of(layout: &Layout, draws: &mut Draws, k: usize) -> Moment {
        let mut senses = Vec::new();
        for sense in &layout.senses {
            // the map's read is the brain's own; a sense left out is silent
            if sense.name == "space" || draws.chance(0.15) {
                continue;
            }
            if sense.fields.is_empty() {
                senses.push(Sensed::Row(sense.name.clone(), draws.row(sense.width())));
            } else {
                let mut fields = Vec::new();
                for field in &sense.fields {
                    if !draws.chance(0.1) {
                        fields.push((field.name.clone(), draws.row(field.width())));
                    }
                }
                senses.push(Sensed::Fields(sense.name.clone(), fields));
            }
        }
        let map = layout.map.as_ref().expect("the tests' brain holds a map");
        let place = |draws: &mut Draws| {
            let center = map.centers[draws.below(map.centers.len())];
            [center[0] + 0.02 * (draws.unit() - 0.5), center[1] + 0.02 * (draws.unit() - 0.5)]
        };
        let mut seen = Vec::new();
        for _ in 0..draws.below(4) {
            let kind = draws.below(map.units);
            let at = place(draws);
            let mut values = Vec::new();
            for group in &map.groups {
                values.push(if draws.chance(0.2) { Vec::new() } else { draws.row(group.width()) });
            }
            seen.push(Report { kind, place: at, values });
        }
        let mut heard = Vec::new();
        for _ in 0..draws.below(2) {
            heard.push(Report { kind: draws.below(map.units), place: place(draws), values: Vec::new() });
        }
        let lit = (k % 7 != 3).then(|| (0..map.centers.len()).map(|_| draws.chance(0.4)).collect());
        let places = (0..3).map(|_| place(draws)).collect();
        let pay = (k > 0 && draws.chance(0.6)).then(|| 2.0 * draws.unit() - 1.0);
        Moment { senses, seen, heard, lit, places, pay, rest: k % 9 == 8 }
    }

    /// The senses as the typed API takes them.
    pub fn observation(&self) -> Observation {
        let mut observation = Observation::new();
        for sensed in &self.senses {
            match sensed {
                Sensed::Row(name, row) => {
                    observation.sense(name, row);
                }
                Sensed::Fields(name, fields) => {
                    observation.fielded(name);
                    for (field, row) in fields {
                        observation.field(name, field, row);
                    }
                }
            }
        }
        observation
    }

    /// The senses as they cross by name, written out by the table of calls: `senses.<name>`,
    /// and for a sense given by its fields the mark `senses.<name>/` with each
    /// `senses.<name>/<field>` after it, one row each.
    pub fn senses_by_name(&self, args: &mut Named) {
        for sensed in &self.senses {
            match sensed {
                Sensed::Row(name, row) => {
                    args.put(&format!("senses.{name}"), Array::from_f64(&[1, row.len()], row));
                }
                Sensed::Fields(name, fields) => {
                    args.put(&format!("senses.{name}/"), Array::from_f64(&[0], &[]));
                    for (field, row) in fields {
                        let entry = format!("senses.{name}/{field}");
                        args.put(&entry, Array::from_f64(&[1, row.len()], row));
                    }
                }
            }
        }
    }

    /// The reports as they cross by name, written out by the table of calls.
    pub fn reports_by_name(&self, layout: &Layout) -> Named {
        let map = layout.map.as_ref().expect("the tests' brain holds a map");
        let valued = map.width - map.units;
        let all: Vec<(&Report, i64)> =
            self.seen.iter().map(|r| (r, 0)).chain(self.heard.iter().map(|r| (r, 1))).collect();
        let (mut values, mut named) = (Vec::new(), Vec::new());
        for (report, _) in &all {
            for (g, group) in map.groups.iter().enumerate() {
                match report.values.get(g).filter(|row| !row.is_empty()) {
                    Some(row) => {
                        values.extend_from_slice(row);
                        named.extend(std::iter::repeat(true).take(group.width()));
                    }
                    None => {
                        values.extend(std::iter::repeat(0.0).take(group.width()));
                        named.extend(std::iter::repeat(false).take(group.width()));
                    }
                }
            }
        }
        let kinds: Vec<i64> = all.iter().map(|(r, _)| r.kind as i64).collect();
        let places: Vec<f64> = all.iter().flat_map(|(r, _)| r.place).collect();
        let senses: Vec<i64> = all.iter().map(|(_, sense)| *sense).collect();
        let mut args = Named::new();
        args.put("reports.kind", Array::from_i64(&[all.len()], &kinds));
        args.put("reports.place", Array::from_f64(&[all.len(), 2], &places));
        args.put("reports.sense", Array::from_i64(&[all.len()], &senses));
        args.put("reports.values", Array::from_f64(&[all.len(), valued], &values));
        args.put("reports.named", Array::from_bool(&[all.len(), valued], &named));
        match &self.lit {
            Some(flags) => {
                args.put("lit.kind", Array::scalar_i64(1));
                args.put("lit.flags", Array::from_bool(&[flags.len()], flags));
            }
            None => args.put("lit.kind", Array::scalar_i64(0)),
        }
        args
    }
}

/// What a moment gave through the typed calls.
pub struct Typed {
    pub things: Vec<Thing>,
    pub gains: Vec<f64>,
    pub focus: Option<Focus>,
    pub action: Vec<i64>,
    pub surprise: Vec<f64>,
}

/// One whole moment as a page makes it, by the typed calls: the map's moment, the things, the
/// gains, the focus, the lived moment, the surprise.
pub fn typed(animal: &mut Animal, moment: &Moment) -> Typed {
    animal.map_moment(&moment.seen, &moment.heard, moment.lit.as_deref()).unwrap();
    let things = animal.things().unwrap();
    let gains = animal.gains(&moment.places).unwrap();
    let focus = animal.focus().unwrap();
    let action = animal.live(&moment.observation(), moment.pay, moment.rest).unwrap();
    let surprise = animal.surprise().unwrap();
    Typed { things, gains, focus, action, surprise }
}

/// What the same moment gave by name: each call's named arrays as the brain returned them.
pub struct ByName {
    pub things: Named,
    pub gains: Named,
    pub focus: Named,
    pub live: Named,
    pub surprise: Named,
}

pub fn called(brain: &mut Brain, name: &str, args: &Named) -> Named {
    let mut out = Named::new();
    brain.call(name, args, &mut out).unwrap_or_else(|why| panic!("{name}: {why:?}"));
    out
}

/// The same moment by name on `Brain::call`, its arguments written out by the table of calls.
pub fn by_name(brain: &mut Brain, layout: &Layout, moment: &Moment) -> ByName {
    let none = Named::new();
    called(brain, "map.moment", &moment.reports_by_name(layout));
    let things = called(brain, "map.things", &none);
    let mut places = Named::new();
    places.put("places", Array::from_f64(&[moment.places.len(), 2], moment.places.as_flattened()));
    let gains = called(brain, "orienting.gains", &places);
    let focus = called(brain, "focus", &none);
    let mut args = Named::new();
    moment.senses_by_name(&mut args);
    if let Some(pay) = moment.pay {
        args.put("reward", Array::from_f64(&[1], &[pay]));
    }
    if moment.rest {
        args.put("rest", Array::from_bool(&[1], &[true]));
    }
    let live = called(brain, "live", &args);
    let surprise = called(brain, "surprise.moment", &none);
    ByName { things, gains, focus, live, surprise }
}

/// The bits of each number: equal numbers are the same bits, a NaN among them too.
pub fn bits(numbers: &[f64]) -> Vec<u64> {
    numbers.iter().map(|x| x.to_bits()).collect()
}

/// A brain's whole state as bytes.
pub fn saved(brain: &Brain) -> Vec<u8> {
    let mut named = Named::new();
    brain.export(&mut named);
    named.write()
}

/// The states of a thing in the order of their codes.
pub const STATES: [&str; 7] = ["seen", "heard", "felt", "held", "near", "moving", "not known where"];

/// Checks the things of the typed call against the arrays the brain returned by name.
pub fn same_things(typed: &[Thing], raw: &Named) {
    let kinds = raw.i64s("things.kind").unwrap();
    assert_eq!(typed.iter().map(|t| t.kind as i64).collect::<Vec<_>>(), kinds);
    let states = raw.i64s("things.state").unwrap();
    let named: Vec<&str> = states.iter().map(|&code| STATES[code as usize]).collect();
    assert_eq!(typed.iter().map(|t| t.state.name()).collect::<Vec<_>>(), named);
    let since = raw.i64s("things.since").unwrap();
    let places = raw.f64s("things.place").unwrap();
    let velocity = raw.f64s("things.velocity").unwrap();
    let moving = raw.bools("things.moving").unwrap();
    let bounds = raw.i64s("things.cell_bounds").unwrap();
    let cells = raw.i64s("things.cells").unwrap();
    let pieces = raw.i64s("things.pieces").unwrap();
    let sizes = raw.i64s("things.piece_sizes").unwrap();
    let values = raw.i64s("things.values").unwrap();
    let groups = raw.shape("things.values").unwrap()[1];
    let (mut all_cells, mut all_sizes) = (Vec::new(), Vec::new());
    for (k, thing) in typed.iter().enumerate() {
        assert_eq!(thing.since, (since[k] >= 0).then_some(since[k]));
        match thing.place {
            Some(place) => assert_eq!(bits(&place), bits(&places[2 * k..2 * k + 2])),
            None => assert!(places[2 * k].is_nan() || places[2 * k + 1].is_nan()),
        }
        match thing.velocity {
            Some(v) => assert!(moving[k] && bits(&v) == bits(&velocity[2 * k..2 * k + 2])),
            None => assert!(!moving[k]),
        }
        assert_eq!(thing.cells.len() as i64, bounds[k + 1] - bounds[k]);
        assert_eq!(thing.pieces.len() as i64, pieces[k]);
        all_cells.extend(thing.cells.iter().map(|&c| c as i64));
        all_sizes.extend(thing.pieces.iter().map(|&c| c as i64));
        let told: Vec<i64> = thing.values.iter().map(|v| v.map_or(-1, |v| v as i64)).collect();
        let held: Vec<i64> =
            values[k * groups..(k + 1) * groups].iter().map(|&v| v.max(-1)).collect();
        assert_eq!(told, held);
    }
    assert_eq!(all_cells, cells);
    assert_eq!(all_sizes, sizes);
}

/// Checks a moment of the typed calls against the same moment by name.
pub fn same_moment(typed: &Typed, raw: &ByName) {
    same_things(&typed.things, &raw.things);
    assert_eq!(bits(&typed.gains), bits(&raw.gains.f64s("gains").unwrap()));
    assert_eq!(typed.action, raw.live.i64s("action").unwrap());
    assert_eq!(bits(&typed.surprise), bits(&raw.surprise.f64s("moment").unwrap()));
    let focused = raw.focus.bools("focused").unwrap()[0];
    assert_eq!(typed.focus.is_some(), focused);
    if let Some(focus) = &typed.focus {
        const SENSES: [&str; 4] = ["place", "senses", "map", "named"];
        assert_eq!(bits(&focus.place), bits(&raw.focus.f64s("focus.place").unwrap()));
        assert_eq!(focus.sense, SENSES[raw.focus.i64("focus.sense").unwrap() as usize]);
        assert_eq!(focus.index, raw.focus.i64("focus.index").unwrap());
        assert_eq!(focus.held, raw.focus.i64("focus.held").unwrap());
        assert_eq!(focus.salience.to_bits(), raw.focus.f64("focus.salience").unwrap().to_bits());
        assert_eq!(focus.turned, raw.focus.bools("focus.turned").unwrap()[0]);
    }
}

/// The names of the entries in which two states differ (a name held by one alone counts).
pub fn apart(a: &[u8], b: &[u8]) -> Vec<String> {
    let (a, b) = (Named::read(a).unwrap(), Named::read(b).unwrap());
    let mut names: Vec<String> = a.order.iter().filter(|name| a.get(name).ok() != b.get(name).ok())
        .cloned().collect();
    names.extend(b.order.iter().filter(|name| !a.has(name)).cloned());
    names
}

/// Checks that two states are the same bytes; where they differ, the entries are named.
#[track_caller]
pub fn same_state(a: &[u8], b: &[u8]) {
    if a != b {
        panic!("the states differ in {:?}", apart(a, b));
    }
}

/// Checks that two states differ.
#[track_caller]
pub fn other_state(a: &[u8], b: &[u8]) {
    assert!(a != b, "the states are the same bytes");
}
