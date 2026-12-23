//! The typed API (`cadence_core::api`) on a small composed brain: what it gives is what the
//! same calls by name give, bit for bit, and a failure is told as text.
//!
//! The state file is composed by the setup command (`common::SETUP`); with no file the tests
//! say so and pass without a brain.

mod common;

use cadence_core::api::{Animal, Kept, Observation, Report, ThingState, OPEN};
use cadence_core::parts::brain::Brain;
use cadence_core::state::{Array, Named};
use common::*;

/// The entries a refusal of a moment may leave changed: the row the brain's bound records
/// were given last and its completion, taken before the refusal as in the library.
const GIVEN: [&str; 2] = ["spine.given.filled", "spine.given.row"];

/// An animal and the brain it was loaded from, each after the same `moments` of a made-up
/// life, the first by the typed calls, the second by name.
fn lived(bytes: &[u8], moments: usize, seed: u64) -> (Animal, Brain) {
    let mut animal = Animal::load(bytes).unwrap();
    let mut brain = Brain::import(&Named::read(bytes).unwrap()).unwrap();
    let layout = animal.layout().clone();
    let mut draws = Draws(seed);
    for k in 0..moments {
        let moment = Moment::of(&layout, &mut draws, k);
        same_moment(&typed(&mut animal, &moment), &by_name(&mut brain, &layout, &moment));
    }
    (animal, brain)
}

/// A row for every sense and field the brain reads from outside.
fn whole(animal: &Animal, draws: &mut Draws) -> Vec<Sensed> {
    let mut senses = Vec::new();
    for sense in animal.senses().iter().filter(|sense| sense.name != "space") {
        if sense.fields.is_empty() {
            senses.push(Sensed::Row(sense.name.clone(), draws.row(sense.width())));
        } else {
            let fields = sense.fields.iter()
                .map(|field| (field.name.clone(), draws.row(field.width())))
                .collect();
            senses.push(Sensed::Fields(sense.name.clone(), fields));
        }
    }
    senses
}

#[test]
fn the_layout_is_the_composition() {
    let Some(bytes) = state() else { return };
    let animal = Animal::load(&bytes).unwrap();
    let layout = animal.layout();
    // the senses of the contract in its order, then the voice and the map's read
    let names: Vec<&str> = animal.senses().iter().map(|sense| sense.name.as_str()).collect();
    assert_eq!(names, ["ring", "eyes", "gaze", "rays", "touch", "body", "needs", "since", "ear",
                       "heart", "recall", "voice", "space"]);
    // the brain hears what it says under `voice`, in the ear's format
    assert_eq!(animal.sense("voice").unwrap().width(), animal.sense("ear").unwrap().width());
    // a sense after a sense on the observation's columns
    let mut at = 0;
    for sense in animal.senses() {
        assert_eq!(sense.start, at, "{}", sense.name);
        assert!(sense.width() > 0);
        at = sense.stop;
    }
    assert_eq!(at, layout.inputs);
    // the eyes are the look's eight readings, six tuned cells each
    let eyes = animal.sense("eyes").unwrap();
    let fields: Vec<&str> = eyes.fields.iter().map(|field| field.name.as_str()).collect();
    assert_eq!(fields, ["hue_a", "hue_b", "light", "size", "round", "tall", "hollow", "corners"]);
    assert!(eyes.fields.iter().enumerate().all(|(k, f)| f.width() == 6 && f.start == eyes.start + 6 * k));
    assert_eq!(eyes.field("light").map(|f| f.start), Some(eyes.start + 12));
    assert!(animal.sense("ring").unwrap().fields.is_empty() && animal.sense("tail").is_none());
    // six action slots
    assert_eq!(animal.slots(), [3, 3, 2, 3, 2, 2]);
    // the map of the room: 32 by 26 cells, the look's groups on its value units
    let map = layout.map.as_ref().unwrap();
    assert_eq!(map.cells, [32, 26]);
    assert_eq!(animal.map_centers().len(), 32 * 26);
    assert_eq!(map.groups.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), fields);
    assert!(map.groups.iter().all(|g| g.width() == 6));
    assert_eq!(map.width, map.units + 48);
    assert_eq!(animal.sense("space").unwrap().width(), animal.map_read().unwrap().len());
    eprintln!("inputs {} sensory {} units {} space {}", layout.inputs, layout.sensory, map.units,
              animal.sense("space").unwrap().width());
}

#[test]
fn a_state_saved_loads_to_the_same_state() {
    let Some(bytes) = state() else { return };
    let animal = Animal::load(&bytes).unwrap();
    let saved = animal.save();
    same_state(&Animal::load(&saved).unwrap().save(), &saved);
    // entry for entry what the file holds
    let (file, back) = (Named::read(&bytes).unwrap(), Named::read(&saved).unwrap());
    assert_eq!(file.order, back.order);
    let mut scalars = 0;
    for name in &file.order {
        let (a, b) = (file.get(name).unwrap(), back.get(name).unwrap());
        assert!(a.kind == b.kind && a.bytes == b.bytes, "{name}");
        // a single number the Python wrote with one dimension is written with none
        let scalar = a.shape == [1] && b.shape.is_empty();
        assert!(a.shape == b.shape || scalar, "{name}: {:?} {:?}", a.shape, b.shape);
        scalars += scalar as usize;
    }
    eprintln!("{} entries, {} single numbers written with no dimension, {} and {} bytes",
              file.order.len(), scalars, bytes.len(), saved.len());
    // a life, saved and loaded, goes on as the life that was never saved
    let (mut animal, _) = lived(&bytes, 5, 3);
    let mut loaded = Animal::load(&animal.save()).unwrap();
    let layout = animal.layout().clone();
    let mut draws = Draws(11);
    for k in 5..9 {
        let moment = Moment::of(&layout, &mut draws, k);
        let (a, b) = (typed(&mut animal, &moment), typed(&mut loaded, &moment));
        assert_eq!((a.action, bits(&a.gains), bits(&a.surprise)), (b.action, bits(&b.gains), bits(&b.surprise)));
    }
    same_state(&animal.save(), &loaded.save());
}

#[test]
fn the_typed_life_is_the_life_by_name() {
    let Some(bytes) = state() else { return };
    let mut animal = Animal::load(&bytes).unwrap();
    let mut brain = Brain::import(&Named::read(&bytes).unwrap()).unwrap();
    let layout = animal.layout().clone();
    let mut draws = Draws(7);
    let mut answers = std::collections::BTreeSet::new();
    for k in 0..40 {
        let mut moment = Moment::of(&layout, &mut draws, k);
        if k == 20 {
            // every stream afresh: no act awaits a pay
            animal.reset().unwrap();
            called(&mut brain, "reset", &Named::new());
            moment.pay = None;
        }
        let (a, b) = (typed(&mut animal, &moment), by_name(&mut brain, &layout, &moment));
        same_moment(&a, &b);
        assert_eq!(a.action.len(), layout.slots.len());
        for (answer, width) in a.action.iter().zip(&layout.slots) {
            assert!((0..*width as i64).contains(answer));
        }
        assert_eq!(a.gains.len(), moment.places.len());
        answers.insert(a.action);
    }
    same_state(&animal.save(), &saved(&brain));
    other_state(&animal.save(), &Animal::load(&bytes).unwrap().save());
    assert!(answers.len() > 1);
}

#[test]
fn readings_leave_the_brain_as_it_is() {
    let Some(bytes) = state() else { return };
    let (animal, _) = lived(&bytes, 6, 5);
    let before = animal.save();
    let things = animal.things().unwrap();
    let focus = animal.focus().unwrap();
    let gains = animal.gains(&[[1.0, 1.0], [3.0, 2.0]]).unwrap();
    let bearing = animal.bearing([2.0, 1.6]).unwrap();
    let surprise = animal.surprise().unwrap();
    let read = animal.map_read().unwrap();
    same_state(&animal.save(), &before);
    assert_eq!((gains.len(), read.len()), (2, animal.sense("space").unwrap().width()));
    assert_eq!(bearing.is_some(), focus.is_some());
    // the same readings again
    assert_eq!(animal.things().unwrap(), things);
    assert_eq!(bits(&animal.surprise().unwrap()), bits(&surprise));
    // a copy lives on its own
    let mut copy = animal.clone();
    copy.live(&Observation::new(), None, false).unwrap();
    same_state(&animal.save(), &before);
    other_state(&copy.save(), &before);
    eprintln!("{} things, focus {focus:?}, bearing {bearing:?}, surprise {surprise:?}", things.len());
}

#[test]
fn the_view_reads_the_settled_brain_and_each_dopamine_once() {
    let Some(bytes) = state() else { return };
    let (mut animal, _) = lived(&bytes, 6, 5);
    let before = animal.save();
    let view = animal.view().unwrap().unwrap();
    same_state(&animal.save(), &before);
    let populations = animal.populations();
    let neurons = populations.iter().map(|(_, span)| span.end).max().unwrap();
    assert_eq!(view.activation.len(), neurons);
    let senses = animal.sense_neurons();
    assert_eq!(senses.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(),
               animal.senses().iter().map(|s| s.name.as_str()).collect::<Vec<_>>());
    let observation = populations.iter().find(|(n, _)| n == "observation").unwrap().1.clone();
    assert!(senses.iter().all(|(_, held)| held.iter().all(|k| observation.contains(k))));
    // the dopamine an outcome set is new at the first view after it and at no later one
    let again = animal.view().unwrap().unwrap();
    assert!(!again.dopamine_new);
    assert_eq!((again.dopamine_set, again.dopamine), (view.dopamine_set, view.dopamine));
    let layout = animal.layout().clone();
    let mut draws = Draws(23);
    let mut moment = Moment::of(&layout, &mut draws, 6);
    moment.pay = Some(0.5);
    typed(&mut animal, &moment);
    let after = animal.view().unwrap().unwrap();
    assert_eq!(after.dopamine_new, after.dopamine_set > view.dopamine_set);
    eprintln!("view: {} neurons, {} populations, dopamine set {} times, {:?} new {}",
              view.activation.len(), populations.len(), after.dopamine_set, after.dopamine,
              after.dopamine_new);
}

#[test]
fn the_brain_refuses_a_pay_with_no_action() {
    let Some(bytes) = state() else { return };
    let mut animal = Animal::load(&bytes).unwrap();
    let before = animal.save();
    let failure = animal.live(&Observation::new(), Some(1.0), false).unwrap_err();
    assert!(failure.refused);
    assert_eq!(failure.text, "feedback needs a preceding action; start with live(observations)");
    assert_eq!(failure.to_string(), failure.text);
    // the refusal comes after the bound records took the row, as in the library
    assert_eq!(apart(&animal.save(), &before), GIVEN);
    // with an action made, its pay is taken
    animal.live(&Observation::new(), None, false).unwrap();
    animal.live(&Observation::new(), Some(1.0), false).unwrap();
    // after a reset no act awaits one
    animal.reset().unwrap();
    assert!(animal.live(&Observation::new(), Some(1.0), false).unwrap_err().refused);
}

#[test]
fn what_does_not_fit_is_told_as_text() {
    let Some(bytes) = state() else { return };
    let (mut animal, _) = lived(&bytes, 3, 9);
    let before = animal.save();
    let cells = animal.map_centers().len();
    let units = animal.layout().map.as_ref().unwrap().units;
    let mut told = Vec::new();
    let mut note = |what: &str, failure: cadence_core::api::Failure| {
        assert!(!failure.text.is_empty(), "{what}");
        told.push(format!("{what}: {} [{}]", failure.text, if failure.refused { "refusal" } else { "fault" }));
    };
    // a failure leaves the brain as it was, but for the row the bound records took before a
    // refusal that comes after it (`GIVEN`)
    let kept = |what: &str, animal: &Animal| {
        let changed = apart(&animal.save(), &before);
        assert!(changed.is_empty() || changed == GIVEN, "{what}: {changed:?}");
        changed.len()
    };
    let mut narrow = Observation::new();
    narrow.sense("ring", &[0.0; 3]);
    note("a sense of another width", animal.live(&narrow, None, false).unwrap_err());
    kept("a sense of another width", &animal);
    let mut unknown = Observation::new();
    unknown.sense("tail", &[0.0; 3]);
    note("a sense the brain has none of", animal.live(&unknown, None, false).unwrap_err());
    kept("a sense the brain has none of", &animal);
    let mut own = Observation::new();
    own.sense("space", &vec![0.0; animal.sense("space").unwrap().width()]);
    note("the map's read given from outside", animal.live(&own, None, false).unwrap_err());
    kept("the map's read given from outside", &animal);
    let mut field = Observation::new();
    field.field("eyes", "smell", &[0.0; 6]);
    note("a field the sense has none of", animal.live(&field, None, false).unwrap_err());
    kept("a field the sense has none of", &animal);
    let mut wide = Observation::new();
    wide.field("eyes", "light", &[0.0; 7]);
    note("a field of another width", animal.live(&wide, None, false).unwrap_err());
    kept("a field of another width", &animal);
    let mut fielded = Observation::new();
    fielded.field("ring", "light", &[0.0; 6]);
    note("fields for a sense with none", animal.live(&fielded, None, false).unwrap_err());
    kept("fields for a sense with none", &animal);
    let mut slashed = Observation::new();
    slashed.sense("eyes/light", &[0.0; 6]);
    note("a name with a slash", animal.live(&slashed, None, false).unwrap_err());
    kept("a name with a slash", &animal);
    let far = Report { kind: units, place: [1.0, 1.0], values: Vec::new() };
    note("a kind the map has none of", animal.map_moment(&[far], &[], None).unwrap_err());
    kept("a kind the map has none of", &animal);
    let here = Report { kind: 0, place: [1.0, 1.0], values: Vec::new() };
    note("lit flags for other cells",
         animal.map_moment(&[here.clone()], &[], Some(&[true; 3])).unwrap_err());
    kept("lit flags for other cells", &animal);
    let off = Report { kind: 0, place: [f64::NAN, 1.0], values: Vec::new() };
    note("a place that is no number", animal.map_moment(&[off], &[], None).unwrap_err());
    kept("a place that is no number", &animal);
    let many = Report { kind: 0, place: [1.0, 1.0], values: vec![vec![0.5; 6]; 9] };
    note("more groups of values than the map holds", animal.map_moment(&[many], &[], None).unwrap_err());
    kept("more groups of values than the map holds", &animal);
    let short = Report { kind: 0, place: [1.0, 1.0], values: vec![vec![0.5; 5]] };
    note("a group of another width", animal.map_moment(&[short], &[], None).unwrap_err());
    kept("a group of another width", &animal);
    note("cells of another count", animal.what_is_at(Kept::Cells(&[true; 3])).unwrap_err());
    kept("cells of another count", &animal);
    note("a kind the map has none of, asked for", animal.where_is(units).unwrap_err());
    kept("a kind the map has none of, asked for", &animal);
    note("a group the map has none of", animal.where_is_value(8, 0).unwrap_err());
    kept("a group the map has none of", &animal);
    note("a value the group has none of", animal.where_is_value(0, 6).unwrap_err());
    kept("a value the group has none of", &animal);
    note("a call of no name", animal.call("no such call", &Named::new()).unwrap_err());
    kept("a call of no name", &animal);
    let mut args = Named::new();
    args.put("places", Array::from_f64(&[3], &[0.0, 1.0, 2.0]));
    note("places that are no pairs", animal.call("orienting.gains", &args).unwrap_err());
    kept("places that are no pairs", &animal);
    let rows = [Observation::new(), Observation::new()];
    note("answers of two widths", animal.lesson(&rows, &[vec![0; 6], vec![0; 5]]).unwrap_err());
    kept("answers of two widths", &animal);
    note("an answer the slot has none of", animal.lesson(&rows, &vec![vec![0, 0, 0, 0, 0, 2]; 2]).unwrap_err());
    kept("an answer the slot has none of", &animal);
    note("bytes that are no state", Animal::load(b"CAD1 and no more").unwrap_err());
    note("a state with nothing in it", Animal::load(&Named::new().write()).unwrap_err());
    for line in &told {
        eprintln!("{line}");
    }

    assert_eq!(animal.map_centers().len(), cells);
}

/// The rows of a lesson as they cross by name: each sense and field a row a stream.
fn rows_by_name(rows: &[Vec<Sensed>], args: &mut Named) {
    let n = rows.len();
    for (k, sensed) in rows[0].iter().enumerate() {
        match sensed {
            Sensed::Row(name, _) => {
                let all: Vec<f64> = rows.iter().flat_map(|row| match &row[k] {
                    Sensed::Row(_, values) => values.clone(),
                    _ => unreachable!(),
                }).collect();
                args.put(&format!("senses.{name}"), Array::from_f64(&[n, all.len() / n], &all));
            }
            Sensed::Fields(name, fields) => {
                args.put(&format!("senses.{name}/"), Array::from_f64(&[0], &[]));
                for (j, (field, _)) in fields.iter().enumerate() {
                    let all: Vec<f64> = rows.iter().flat_map(|row| match &row[k] {
                        Sensed::Fields(_, held) => held[j].1.clone(),
                        _ => unreachable!(),
                    }).collect();
                    let entry = format!("senses.{name}/{field}");
                    args.put(&entry, Array::from_f64(&[n, all.len() / n], &all));
                }
            }
        }
    }
}

/// One lesson by the typed call and by name: the same report and the same brain after it.
fn taught(animal: &mut Animal, brain: &mut Brain, rows: &[Vec<Sensed>], answers: &[Vec<i64>]) {
    let before = animal.save();
    let shown: Vec<Observation> = rows.iter().map(|senses| {
        Moment { senses: senses.clone(), seen: vec![], heard: vec![], lit: None, places: vec![],
                 pay: None, rest: false }.observation()
    }).collect();
    let report = animal.lesson(&shown, answers).unwrap();
    let mut args = Named::new();
    rows_by_name(rows, &mut args);
    let labels: Vec<i64> = answers.iter().flatten().copied().collect();
    args.put("labels", Array::from_i64(&[answers.len(), answers[0].len()], &labels));
    let raw = called(brain, "lesson", &args);
    assert_eq!(report.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), raw.order);
    for (name, value) in &report {
        assert_eq!(value.to_bits(), raw.f64(name).unwrap().to_bits(), "{name}");
    }
    same_state(&animal.save(), &saved(brain));
    other_state(&animal.save(), &before);
    eprintln!("a lesson of {} rows: {} readings, the first {:?}", rows.len(), report.len(), report[0]);
}

#[test]
fn a_lesson_by_the_typed_call_is_the_lesson_by_name() {
    let Some(bytes) = state() else { return };
    let (mut animal, mut brain) = lived(&bytes, 4, 13);
    let mut draws = Draws(17);
    let shown = |rows: &[Vec<Sensed>]| -> Vec<Observation> {
        rows.iter().map(|senses| {
            Moment { senses: senses.clone(), seen: vec![], heard: vec![], lit: None,
                     places: vec![], pay: None, rest: false }.observation()
        }).collect()
    };
    let one = vec![whole(&animal, &mut draws)];
    let three: Vec<Vec<Sensed>> = (0..3).map(|_| whole(&animal, &mut draws)).collect();
    let open = vec![vec![2, 1, OPEN, 0, 1, 0], vec![0, 0, 1, OPEN, OPEN, 1], vec![1, 2, 0, 2, 0, OPEN]];
    // a brain with episodic records keeps the shown action of every slot: its lessons label
    // every slot, and it refuses a lesson that leaves one open
    let episodic = animal.state().has("episodic.width");
    let answers: Vec<Vec<i64>> = match episodic {
        true => open.iter().map(|row| row.iter().map(|&a| a.max(0)).collect()).collect(),
        false => open.clone(),
    };
    // in a life the brain refuses a lesson: an action awaits its outcome, and rows of another
    // count are other streams
    let failure = animal.lesson(&shown(&one), &answers[..1]).unwrap_err();
    assert!(failure.refused);
    assert_eq!(failure.text, "a sampled action awaits its outcome; report it with step or learn first");
    let failure = animal.lesson(&shown(&three), &answers).unwrap_err();
    assert!(failure.refused);
    assert_eq!(failure.text, "lesson batch must match the live streams; reset for new streams");
    let mut args = Named::new();
    rows_by_name(&three, &mut args);
    let labels: Vec<i64> = answers.iter().flatten().copied().collect();
    args.put("labels", Array::from_i64(&[3, 6], &labels));
    assert!(brain.call("lesson", &args, &mut Named::new()).unwrap_err().refused());
    let mut args = Named::new();
    rows_by_name(&one, &mut args);
    args.put("labels", Array::from_i64(&[1, 6], &answers[0]));
    assert!(brain.call("lesson", &args, &mut Named::new()).unwrap_err().refused());
    // after a reset it takes one row, and rows of another count after that
    animal.reset().unwrap();
    called(&mut brain, "reset", &Named::new());
    if episodic {
        let failure = animal.lesson(&shown(&one), &open[..1]).unwrap_err();
        assert!(failure.refused);
        assert_eq!(failure.text, "the episodic records keep a shown action's every slot; label \
                                  every slot of a brain with an episodic memory");
    }
    taught(&mut animal, &mut brain, &one, &answers[..1]);
    taught(&mut animal, &mut brain, &three, &answers);
    // and a life of one stream goes on from a reset
    animal.reset().unwrap();
    called(&mut brain, "reset", &Named::new());
    let layout = animal.layout().clone();
    let moment = Moment::of(&layout, &mut draws, 0);
    same_moment(&typed(&mut animal, &moment), &by_name(&mut brain, &layout, &moment));
    same_state(&animal.save(), &saved(&brain));
}

#[test]
fn the_map_answers_its_questions() {
    let Some(bytes) = state() else { return };
    let mut animal = Animal::load(&bytes).unwrap();
    let mut brain = Brain::import(&Named::read(&bytes).unwrap()).unwrap();
    let layout = animal.layout().clone();
    let map = layout.map.as_ref().unwrap();
    let (near, far) = (map.centers[5 * 26 + 6], map.centers[25 * 26 + 20]);
    eprintln!("centres {near:?} {far:?} first {:?} second {:?}", map.centers[0], map.centers[1]);
    // two things seen with every cell in view, the first with the third unit of each reading
    let pointed: Vec<Vec<f64>> = map.groups.iter()
        .map(|g| (0..g.width()).map(|u| if u == 2 { 1.0 } else { 0.0 }).collect())
        .collect();
    let moment = Moment {
        senses: Vec::new(),
        seen: vec![Report { kind: 0, place: near, values: pointed },
                   Report { kind: 1, place: far, values: Vec::new() }],
        heard: Vec::new(),
        lit: Some(vec![true; map.centers.len()]),
        places: vec![near, far],
        pay: None,
        rest: false,
    };
    let (a, b) = (typed(&mut animal, &moment), by_name(&mut brain, &layout, &moment));
    same_moment(&a, &b);
    let close = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() < 0.2 && (p[1] - q[1]).abs() < 0.2;
    let things = animal.things().unwrap();
    eprintln!("things {things:?}");
    let first = things.iter().find(|t| t.kind == 0).unwrap();
    assert_eq!(first.state, ThingState::Seen);
    assert!(close(first.place.unwrap(), near) && !first.cells.is_empty());
    // where a kind is
    let places = animal.where_is(0).unwrap();
    let mut args = Named::new();
    args.put("kind", Array::scalar_i64(0));
    let raw = called(&mut brain, "map.where_is", &args);
    assert_eq!(bits(places.as_flattened()), bits(&raw.f64s("places").unwrap()));
    assert!(places.len() == 1 && close(places[0], near));
    // what is at a place, and nothing where nothing is
    let kept = Kept::Near { place: near, within: None };
    assert_eq!(animal.what_is_at(kept).unwrap(), Some(0));
    assert_eq!(animal.what_is_at(Kept::Near { place: far, within: Some(0.3) }).unwrap(), Some(1));
    assert_eq!(animal.what_is_at(Kept::Near { place: [2.0, 0.2], within: None }).unwrap(), None);
    let mut flags = vec![false; map.centers.len()];
    flags[5 * 26 + 6] = true;
    assert_eq!(animal.what_is_at(Kept::Cells(&flags)).unwrap(), Some(0));
    for (place, within, cells) in [(Some(near), None, None), (Some(far), Some(0.3), None),
                                   (Some([2.0, 0.2]), None, None), (None, None, Some(&flags))] {
        let mut args = Named::new();
        if let Some(place) = place {
            args.put("place", Array::from_f64(&[2], &place));
        }
        if let Some(within) = within {
            args.put("within", Array::scalar_f64(within));
        }
        if let Some(cells) = cells {
            args.put("cells", Array::from_bool(&[cells.len()], cells));
        }
        called(&mut brain, "map.what_is_at", &args);
    }
    // the thing at a place, read whole, in the frame of a body
    let body = [2.0, 1.6];
    let thing = animal.thing_at(kept, body, 0.5).unwrap().unwrap();
    let mut args = Named::new();
    args.put("place", Array::from_f64(&[2], &near));
    args.put("body", Array::from_f64(&[2], &body));
    args.put("heading", Array::scalar_f64(0.5));
    let raw = called(&mut brain, "map.thing_at", &args);
    assert_eq!(thing.kind, 0);
    assert_eq!(bits(&thing.values.concat()), bits(&raw.f64s("values").unwrap()));
    assert_eq!(bits(&thing.place), bits(&raw.f64s("place").unwrap()));
    assert_eq!(thing.bearing.to_bits(), raw.f64("bearing").unwrap().to_bits());
    assert_eq!(thing.distance.to_bits(), raw.f64("distance").unwrap().to_bits());
    assert_eq!(thing.values.len(), map.groups.len());
    let away = ((thing.place[0] - body[0]).powi(2) + (thing.place[1] - body[1]).powi(2)).sqrt();
    assert!((thing.distance - away).abs() < 1e-9 && close(thing.place, near));
    assert_eq!(animal.thing_at(Kept::Near { place: [2.0, 0.2], within: None }, body, 0.0).unwrap(), None);
    let mut args = Named::new();
    args.put("place", Array::from_f64(&[2], &[2.0, 0.2]));
    args.put("body", Array::from_f64(&[2], &body));
    args.put("heading", Array::scalar_f64(0.0));
    called(&mut brain, "map.thing_at", &args);
    eprintln!("thing at {:?}: bearing {} distance {} values {:?}", thing.place, thing.bearing,
              thing.distance, thing.values[0]);
    // where a value is
    let valued = animal.where_is_value(0, 2).unwrap();
    let mut args = Named::new();
    args.put("group", Array::scalar_i64(0));
    args.put("value", Array::scalar_i64(2));
    let raw = called(&mut brain, "map.where_is_value", &args);
    assert_eq!(bits(valued.as_flattened()), bits(&raw.f64s("places").unwrap()));
    eprintln!("where the value is: {valued:?}; the other unit: {:?}", animal.where_is_value(0, 4).unwrap());
    called(&mut brain, "map.where_is_value", &{
        let mut args = Named::new();
        args.put("group", Array::scalar_i64(0));
        args.put("value", Array::scalar_i64(4));
        args
    });
    // the questions count as the map's work: the two brains are one state
    same_state(&animal.save(), &saved(&brain));
    // the map emptied
    animal.map_reset().unwrap();
    called(&mut brain, "map.reset", &Named::new());
    eprintln!("after the reset: {:?}", animal.things().unwrap());
    assert!(animal.where_is(0).unwrap().is_empty());
    called(&mut brain, "map.where_is", &{
        let mut args = Named::new();
        args.put("kind", Array::scalar_i64(0));
        args
    });
    same_state(&animal.save(), &saved(&brain));
}

#[test]
fn say_gives_a_sound_and_where_it_came_from() {
    let Some(bytes) = state() else { return };
    let (mut animal, mut brain) = lived(&bytes, 12, 21);
    let mut draws = Draws(23);
    let senses = whole(&animal, &mut draws);
    let moment = Moment { senses, seen: vec![], heard: vec![], lit: None, places: vec![], pay: None,
                          rest: false };
    let said = animal.say(&moment.observation()).unwrap();
    let mut args = Named::new();
    moment.senses_by_name(&mut args);
    let raw = called(&mut brain, "say", &args);
    let from = called(&mut brain, "bound.said_from", &Named::new()).i64s("said_from").unwrap();
    assert_eq!(bits(&said.sound), bits(&raw.f64s("said").unwrap()));
    assert_eq!(said.source.map(|s| s.name()), [None, Some("said"), Some("heard"), Some("babble")][(from[0] + 1) as usize]);
    assert_eq!(said.sound.len(), animal.sense("ear").unwrap().width());
    same_state(&animal.save(), &saved(&brain));
    eprintln!("said from {:?}, {} of {} units sound", said.source,
              said.sound.iter().filter(|x| **x != 0.0).count(), said.sound.len());
}

// -- `status`, `retune`, `arousal.set` and `map.surprise`: the calls the page's mind makes beside
// -- a moment.

#[test]
fn the_status_tells_what_the_brain_holds() {
    let Some(bytes) = state() else { return };
    let mut animal = Animal::load(&bytes).unwrap();
    let before = animal.save();
    let status = animal.status().unwrap();
    assert!(!status.pending);
    // each reading is the state's own entry
    let held = animal.state();
    assert_eq!(status.temperature, held.f64("learner.config.temperature").unwrap());
    assert_eq!(status.arousal, held.f64("arousal.level").ok());
    assert_eq!(status.consolidation, held.f64("recall.config.consolidation").ok());
    assert!(status.arousal.is_some() && status.consolidation.is_some() && status.records);
    same_state(&animal.save(), &before);
    animal.live(&Observation::new(), None, false).unwrap();
    assert!(animal.status().unwrap().pending);
    animal.reset().unwrap();
    assert!(!animal.status().unwrap().pending);
    eprintln!("status {status:?}, after a life {:?}", lived(&bytes, 12, 21).0.status().unwrap());
}

#[test]
fn retune_sets_the_temperature() {
    let Some(bytes) = state() else { return };
    let mut animal = Animal::load(&bytes).unwrap();
    animal.retune(0.35).unwrap();
    assert_eq!(animal.status().unwrap().temperature, 0.35);
    let mut loaded = Animal::load(&animal.save()).unwrap();
    assert_eq!(loaded.status().unwrap().temperature, 0.35);
    loaded.retune(0.1).unwrap();
    same_state(&loaded.save(), &Animal::load(&bytes).unwrap().save());
}

#[test]
fn settings_are_retuned_by_name_all_or_none() {
    let Some(bytes) = state() else { return };
    let mut animal = Animal::load(&bytes).unwrap();
    let first = animal.status().unwrap();
    animal.retune_settings(&[("recall_consolidation", 1.5), ("temperature", 0.3)]).unwrap();
    let status = animal.status().unwrap();
    assert_eq!((status.consolidation, status.temperature), (Some(1.5), 0.3));
    // a refused setting leaves every setting as it was
    let refusal = animal
        .retune_settings(&[("recall_consolidation", 1.0), ("temperature", -1.0)])
        .unwrap_err();
    assert!(refusal.refused, "{refusal:?}");
    assert_eq!(animal.status().unwrap(), status);
    // a setting the core holds no retune of is a fault that names it
    let fault = animal.retune_settings(&[("learning_eta", 0.1)]).unwrap_err();
    assert!(!fault.refused && fault.text.contains("learning_eta"), "{fault:?}");
    assert_eq!(animal.status().unwrap(), status);
    let back = [("recall_consolidation", first.consolidation.unwrap()),
                ("temperature", first.temperature)];
    animal.retune_settings(&back).unwrap();
    assert_eq!(animal.status().unwrap(), first);
    eprintln!("retuned and back: {first:?}; refused with: {}; a fault: {}", refusal.text, fault.text);
}

#[test]
fn the_arousal_keeps_the_level_it_is_set() {
    let Some(bytes) = state() else { return };
    let mut animal = Animal::load(&bytes).unwrap();
    animal.set_arousal(0.25).unwrap();
    assert_eq!(animal.status().unwrap().arousal, Some(0.25));
    assert_eq!(Animal::load(&animal.save()).unwrap().status().unwrap().arousal, Some(0.25));
}

#[test]
fn the_maps_surprise_is_a_number_a_cell() {
    let Some(bytes) = state() else { return };
    let (mut animal, _) = lived(&bytes, 4, 29);
    let before = animal.save();
    let cells = animal.map_centers().len();
    let first = animal.map_surprise().unwrap().expect("the map was composed with its surprise").to_vec();
    assert_eq!(first.len(), cells);
    // read again it is the same numbers, and reading changes nothing
    assert_eq!(bits(animal.map_surprise().unwrap().unwrap()), bits(&first));
    same_state(&animal.save(), &before);
    // after another moment of the map it is read anew
    let report = Report { kind: 0, place: animal.map_centers()[40], values: Vec::new() };
    animal.map_moment(&[report], &[], Some(&vec![true; cells])).unwrap();
    let second = animal.map_surprise().unwrap().unwrap();
    assert_ne!(bits(second), bits(&first));
    eprintln!("the map's surprise: {} cells, the most {}", cells, second.iter().cloned().fold(0.0, f64::max));
}
