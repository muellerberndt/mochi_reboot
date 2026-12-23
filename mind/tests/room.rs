//! The adapter on the physical room itself (`world/`, through the calls the page makes).
//!
//! Each convention of `src/room.rs` is held against the room: the layout of the four buffers,
//! the mirror that carries the room's floor onto the mind's plane, the order of the map cells,
//! the bearing of a thing ahead, to the left and to the right as the ring and the gaze give
//! it, the head's turn, a left turn and a step ahead, the two readings the adapter gives as
//! the flat room does, the room's clock and the moments that passed, the events by their
//! names, and the places and the readings of the page's view.

mod support;

use mochi_mind::brain::Focus;
use mochi_mind::chance::{Seeded, STREAM_CALL};
use mochi_mind::coding::{look_rows, sounded, wrap};
use mochi_mind::mind::{Event, Genes, Mind, Sensed, GAZE_BEARING, GAZE_HEAD, GAZE_NEAR};
use mochi_mind::room::{
    clock, heading_to_room, in_sight, lit_index, sensed, to_mind, to_room, view_json, AT_BODY, AT_EVENT_COUNT, AT_HEAD,
    AT_HEADING, AT_NEEDS, AT_PAY, AT_PLACE, AT_RAW_NEEDS, AT_RAYS, AT_SEEN_COUNT, AT_SINCE, AT_TIME, AT_TOUCH,
    EVENT_FLOATS, EVENT_NAMES, HANDED, LIT_ROW, PAY_PARTS, SEEN_FLOATS, SEEN_KIND, SEEN_LOOK, SEEN_X, SEEN_Z,
    SENSE_FLOATS,
};
use mochi_mind::spec::{spec, BODY, BOREDOM, NEEDS, RAW_NEEDS, RAYS, READINGS, SINCE, TOUCH};
use mochi_mind::traits::Traits;
use serde_json::Value;
use std::f64::consts::{PI, TAU};
use support::{EchoBrain, Fed, Lab, Taken};

/// A thing of each of three kinds: straight ahead, 60 degrees to the left, 60 to the right.
const AHEAD: (&str, f64) = ("ball", 0.0);
const LEFT: (&str, f64) = ("block", PI / 3.0);
const RIGHT: (&str, f64) = ("box", -PI / 3.0);

fn kind(name: &str) -> usize {
    spec().kinds.iter().position(|k| k == name).unwrap_or_else(|| panic!("the contract names no kind {name}"))
}

fn answer(slot: &str, name: &str) -> i64 {
    let s = spec();
    let at = s.slot_names.iter().position(|n| n == slot).expect("a slot of the contract");
    s.answers[at].iter().position(|a| a == name).expect("an answer of the slot") as i64
}

/// The six answers that leave the body at rest, with the named ones changed.
fn answers(changed: &[(&str, &str)]) -> Vec<i64> {
    let s = spec();
    let mut out = mochi_mind::PlaceholderBrain::at_rest();
    for (slot, name) in changed {
        out[s.slot_names.iter().position(|n| n == slot).unwrap()] = answer(slot, name);
    }
    out
}

/// A room with Mochi at (x, z) with the heading `h`, and the three things at the distance `d`:
/// in the room a heading h points along (sin h, cos h), and a bearing counts to the left.
fn scene(x: f64, z: f64, h: f64, d: f64) -> Lab {
    let lab = Lab::new(3);
    lab.place(x, z, h);
    for (name, bearing) in [AHEAD, LEFT, RIGHT] {
        lab.add(name, x + d * (h + bearing).sin(), z + d * (h + bearing).cos());
    }
    lab
}

fn mind(tuned: bool) -> Mind<EchoBrain, Fed> {
    Mind::with_chance(
        EchoBrain::new(tuned),
        HANDED,
        Genes::born(),
        Traits::standard(),
        Fed::default(),
        Fed::default(),
        &mut Seeded::new(7, STREAM_CALL),
    )
    .expect("a mind around the stand-in")
}

fn taken(t: &Taken) -> Sensed {
    sensed(&t.buffers(), None).expect("the adapter reads the room's buffers")
}

/// The place of the largest value.
fn most(values: &[f64]) -> usize {
    let mut best = 0;
    for (k, v) in values.iter().enumerate() {
        if *v > values[best] {
            best = k;
        }
    }
    best
}

/// The field of `count` around the circle that a bearing falls on.
fn field(bearing: f64, count: usize) -> usize {
    ((bearing / (TAU / count as f64)).round() as i64).rem_euclid(count as i64) as usize
}

fn close(a: f64, b: f64, within: f64) -> bool {
    (a - b).abs() <= within
}

#[test]
fn the_adapter_reads_the_rooms_own_layout() {
    let s = spec();
    let layout: Value = serde_json::from_str(&mochi_world::abi::layout_json()).unwrap();
    let fields: Vec<(String, usize, usize)> = layout["senses"]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["name"].as_str().unwrap().to_string(), f["at"].as_u64().unwrap() as usize, f["width"].as_u64().unwrap() as usize))
        .collect();
    let mine = [
        ("rays", AT_RAYS, RAYS),
        ("touch", AT_TOUCH, TOUCH),
        ("body", AT_BODY, BODY),
        ("needs", AT_NEEDS, NEEDS),
        ("since", AT_SINCE, SINCE),
        ("pay", AT_PAY, PAY_PARTS),
        ("raw_needs", AT_RAW_NEEDS, RAW_NEEDS),
        ("time", AT_TIME, 1),
        ("heading", AT_HEADING, 1),
        ("head", AT_HEAD, 1),
        ("seen_count", AT_SEEN_COUNT, 1),
        ("event_count", AT_EVENT_COUNT, 1),
        ("place", AT_PLACE, 3),
    ];
    assert_eq!(fields.len(), mine.len(), "the fields of the room's senses");
    for ((name, at, width), (mine_name, mine_at, mine_width)) in fields.iter().zip(mine) {
        assert_eq!((name.as_str(), *at, *width), (mine_name, mine_at, mine_width), "the field {name}");
    }
    assert_eq!(layout["senses"]["floats"].as_u64(), Some(SENSE_FLOATS as u64));
    assert_eq!(mochi_world::abi::SENSE_FLOATS, SENSE_FLOATS);
    assert_eq!(layout["senses"]["pay"], serde_json::json!(["meal", "treat", "stroke", "sleep", "hit"]));
    assert_eq!(layout["senses"]["needs"][BOREDOM], "boredom");
    let body: Vec<&str> = layout["senses"]["body"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
    assert_eq!((body[5], body[9], body[10], body[11], body[12]), ("lying", "heading_sin", "heading_cos", "x", "z"));

    assert_eq!(layout["seen"]["floats_per_thing"].as_u64(), Some(SEEN_FLOATS as u64));
    let seen: Vec<&str> = layout["seen"]["fields"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
    assert_eq!((seen[SEEN_KIND], seen[SEEN_X], seen[SEEN_Z]), ("kind", "x", "z"));
    assert_eq!(&seen[SEEN_LOOK..SEEN_LOOK + READINGS], &s.readings.iter().map(|r| r.as_str()).collect::<Vec<_>>()[..]);
    assert_eq!((seen[SEEN_FLOATS - 2], seen[SEEN_FLOATS - 1]), ("distance", "bearing"));

    assert_eq!(layout["lit"]["cells"], serde_json::json!(s.map_cells));
    assert_eq!(layout["lit"]["bytes"].as_u64(), Some((LIT_ROW * s.map_cells[1] / 8) as u64));
    assert_eq!(layout["events"]["floats_per_event"].as_u64(), Some(EVENT_FLOATS as u64));
    assert_eq!(layout["events"]["names"], serde_json::json!(EVENT_NAMES), "the events in the room's order");
    assert_eq!(mochi_world::EVENT_NAMES, EVENT_NAMES);
    let kinds: Vec<&str> = layout["kinds"].as_array().unwrap().iter().map(|k| k["name"].as_str().unwrap()).collect();
    assert_eq!(kinds, s.kinds.iter().map(|k| k.as_str()).collect::<Vec<_>>(), "the kinds in the contract's order");
}

#[test]
fn the_mirror_carries_the_rooms_cells_onto_the_maps() {
    let s = spec();
    let centres = s.map_centers();
    let [cells_x, cells_z] = s.map_cells;
    let mut met = vec![false; centres.len()];
    for i in 0..cells_x {
        for j in 0..cells_z {
            let [x, z] = mochi_world::cell_centre(i, j);
            let mine = to_mind([x as f64, z as f64]);
            let at = lit_index(i, j);
            assert!(
                close(mine[0], centres[at][0], 1e-5) && close(mine[1], centres[at][1], 1e-5),
                "the room's cell ({i}, {j}) lies at the map's centre {at}"
            );
            assert_eq!(EchoBrain::cell(mine), at, "the map's cell that holds the mirrored centre");
            met[at] = true;
        }
    }
    assert!(met.iter().all(|m| *m), "every centre of the map is a cell of the room");

    // the mask of a moment: each flag of the mind is the room's bit of the mirrored cell
    let lab = scene(1.3, 1.1, 0.8, 0.7);
    let t = lab.sense();
    let got = taken(&t);
    let mut lit = 0;
    for i in 0..cells_x {
        for j in 0..cells_z {
            let bit = i + LIT_ROW * j;
            let rooms = t.lit[bit >> 3] & (1 << (bit & 7)) != 0;
            assert_eq!(got.lit[lit_index(i, j)], rooms, "the flag of the room's cell ({i}, {j})");
            // and the flag answers for the place the mind holds the cell at
            assert_eq!(in_sight(&got.lit, centres[lit_index(i, j)]), rooms);
            lit += rooms as usize;
        }
    }
    assert!(lit > 20 && lit < centres.len() - 20, "a part of the floor is in view: {lit} cells");
    // the cell right ahead of the head is in view, the one behind the body is not
    let (x, z, h) = (1.3, 1.1, 0.8f64);
    assert!(in_sight(&got.lit, to_mind([x + 0.5 * h.sin(), z + 0.5 * h.cos()])));
    assert!(!in_sight(&got.lit, to_mind([x - 0.5 * h.sin(), z - 0.5 * h.cos()])));
}

#[test]
fn a_thing_ahead_to_the_left_and_to_the_right() {
    let s = spec();
    assert_eq!([field(AHEAD.1, 12), field(LEFT.1, 12), field(RIGHT.1, 12)], [0, 2, 10]);
    for (x, z, h, d) in [(2.0, 1.6, 0.0, 0.9), (1.7, 1.5, 2.1, 0.8), (2.4, 1.4, -2.6, 0.75)] {
        let lab = scene(x, z, h, d);
        let t = lab.sense();
        assert_eq!(t.things(), 3, "the three things are in view");
        let got = taken(&t);
        for tuned in [true, false] {
            let mut mind = mind(tuned);
            mind.sense(&got).unwrap();
            let now = mind.now.clone().unwrap();
            // the pose the mind reads is the room's, mirrored
            let at = to_mind([x, z]);
            assert!(close(now.at[0], at[0], 1e-5) && close(now.at[1], at[1], 1e-5), "the body's place");
            assert!(wrap(now.heading - (h + PI / 2.0)).abs() < 1e-5, "the body's heading");
            assert!(close(heading_to_room(now.heading), wrap(h), 1e-5));
            assert_eq!(mind.things.len(), 3);
            let ring = now.observation.get("ring").unwrap();
            let mut filled = 0;
            for (name, bearing) in [AHEAD, LEFT, RIGHT] {
                let k = kind(name);
                let thing = mind.things.iter().find(|t| t.kind == k).expect("the thing is on the map");
                let row = t.row(k);
                // the mind's bearing and distance are the room's own
                let (far, round) = (row[SEEN_FLOATS - 2] as f64, row[SEEN_FLOATS - 1] as f64);
                assert!(wrap(thing.bearing - round).abs() < 1e-4, "{name}: bearing {} against the room's {round}", thing.bearing);
                assert!(close(thing.distance, far, 1e-4), "{name}: distance");
                assert!(wrap(thing.bearing - bearing).abs() < 0.02, "{name} lies at the bearing {bearing}");
                assert!(close(thing.distance, d, 0.02) && thing.seen);
                let look: Vec<f64> = row[SEEN_LOOK..SEEN_LOOK + READINGS].iter().map(|v| *v as f64).collect();
                assert_eq!(thing.look.to_vec(), look, "{name}: the eye's own reading");
                if tuned {
                    // the ring by kind: the bearing on fields around the body, the nearness, in view
                    let per = s.ring_bearing + s.ring_distance + 1;
                    let cells = &ring[k * per..(k + 1) * per];
                    assert_eq!(most(&cells[..s.ring_bearing]), field(bearing, s.ring_bearing), "{name}: field of the bearing");
                    let octaves = (d / 0.06).log2() / 0.75;
                    assert_eq!(most(&cells[s.ring_bearing..per - 1]), octaves.round() as usize, "{name}: field of the distance");
                    assert_eq!(cells[per - 1], 1.0, "{name} is in view");
                    filled += per;
                } else {
                    // the ring by bearing: the look, the nearness, in view, the focus's gain
                    let per = s.ring_per_bearing;
                    let slot = field(bearing, s.ring_bearings);
                    let cells = &ring[slot * per..(slot + 1) * per];
                    assert_eq!(&cells[..READINGS], &thing.look[..], "{name}: the look at its bearing");
                    assert!(close(cells[READINGS], (-thing.distance).exp(), 1e-12), "{name}: nearness");
                    assert_eq!((cells[READINGS + 1], cells[READINGS + 2]), (1.0, 0.0));
                    filled += per;
                }
            }
            let nonzero = ring.iter().filter(|v| **v != 0.0).count();
            assert!(nonzero <= filled, "the ring holds the three things and nothing beside them");
        }
    }
}

#[test]
fn the_focus_turns_the_head_and_the_eyes_follow() {
    let (x, z, h, d) = (2.0, 1.6, 0.4, 0.9);
    let (ball, block) = (kind("ball"), kind("block"));
    let (fields, head_at) = (GAZE_BEARING, GAZE_BEARING + GAZE_NEAR);
    for tuned in [true, false] {
        let lab = scene(x, z, h, d);
        let first = lab.sense();
        let got = taken(&first);
        let mut mind = mind(tuned);

        // with no focus the eyes rest on the thing straight ahead of the head
        mind.sense(&got).unwrap();
        let (thing, focused) = mind.attended;
        assert_eq!((mind.things[thing.unwrap()].kind, focused), (ball, false));
        assert_eq!(mind.head_to(), 0.0, "with no focus the head is told straight ahead");
        let now = mind.now.clone().unwrap();
        let look: [f64; READINGS] = std::array::from_fn(|r| first.row(ball)[SEEN_LOOK + r] as f64);
        assert_eq!(now.observation.get("eyes").unwrap(), &look_rows(&look).concat()[..], "the eyes hold the ball's look");

        // the focus on the thing to the left
        let left = mind.things.iter().position(|t| t.kind == block).unwrap();
        let place = mind.things[left].place;
        mind.brain.focus = Some(Focus { place, held: 3, salience: 1.0 });
        mind.sense(&got).unwrap();
        assert_eq!(mind.attended, (Some(left), true));
        let head_to = mind.head_to();
        assert_eq!(head_to, mind.things[left].bearing, "the head is told the bearing of the focus's thing");
        assert!(wrap(head_to - PI / 3.0).abs() < 0.02, "which lies to the left: {head_to}");
        let gaze = mind.now.clone().unwrap().observation.get("gaze").unwrap().to_vec();
        if tuned {
            // bearing on 12 fields, distance on 8, the head's turn on 3, focused, in view
            assert_eq!(most(&gaze[..fields]), 2, "the gaze holds the thing two fields to the left");
            assert_eq!(most(&gaze[head_at..head_at + GAZE_HEAD]), 1, "the head points straight ahead");
            assert_eq!((gaze[head_at + GAZE_HEAD], gaze[head_at + GAZE_HEAD + 1]), (1.0, 1.0));
        } else {
            // sine and cosine of the head's turn and of the bearing, held, head on, in view, nearness
            assert!(close(gaze[0], 0.5, 1e-12) && close(gaze[1], 1.0, 1e-12));
            assert!(close(gaze[2], 0.5 + 0.5 * head_to.sin(), 1e-12) && gaze[2] > 0.9, "the sine of a bearing to the left");
            assert!(close(gaze[4], 3.0 / 20.0, 1e-12), "the focus held three moments");
            assert_eq!((gaze[5], gaze[6]), (0.0, 1.0));
        }

        // the room turns the head to the bearing told, to the left
        lab.act(&answers(&[]), head_to, 0.0);
        let mut t = lab.moment();
        for _ in 0..30 {
            if close(t.senses[AT_HEAD] as f64, head_to, 0.01) {
                break;
            }
            t = lab.moment();
        }
        let head = t.senses[AT_HEAD] as f64;
        assert!(close(head, head_to, 0.01), "the room's head turned to {head}, told {head_to}");
        let turned = taken(&t);
        assert_eq!(turned.head, head);
        assert_eq!(t.things(), 2, "the thing to the right left the view");

        // with the head on it and no focus, the eyes rest on the thing to the left
        mind.brain.focus = None;
        mind.sense(&turned).unwrap();
        let (thing, focused) = mind.attended;
        assert_eq!((mind.things[thing.unwrap()].kind, focused), (block, false));
        let gaze = mind.now.clone().unwrap().observation.get("gaze").unwrap().to_vec();
        if tuned {
            assert_eq!(most(&gaze[head_at..head_at + GAZE_HEAD]), 2, "the head's turn to the left lies on the last field");
            assert_eq!((gaze[head_at + GAZE_HEAD], gaze[head_at + GAZE_HEAD + 1]), (0.0, 1.0));
        } else {
            assert!(gaze[0] > 0.9, "the sine of the head's turn to the left");
            assert_eq!(gaze[5], 1.0, "the head is on the thing");
        }
    }
}

#[test]
fn a_left_turn_grows_the_heading_and_a_step_ahead_follows_it() {
    let lab = Lab::new(5);
    lab.place(2.0, 1.6, 0.7);
    let mut mind = mind(true);
    let mut pose = |t: &Taken| {
        let got = taken(t);
        mind.sense(&got).unwrap();
        let now = mind.now.clone().unwrap();
        // the mind's heading is the room's, a quarter turn on
        assert!(wrap(now.heading - (t.senses[AT_HEADING] as f64 + PI / 2.0)).abs() < 1e-4);
        let place = to_mind([t.senses[AT_PLACE] as f64, t.senses[AT_PLACE + 2] as f64]);
        assert!(close(now.at[0], place[0], 1e-4) && close(now.at[1], place[1], 1e-4));
        (now.at, now.heading, got)
    };
    let (_, mut heading, _) = pose(&lab.sense());

    // a left turn: the heading grows at every moment, and the turn rate reads to the left
    lab.act(&answers(&[("turn", "left")]), 0.0, 0.0);
    lab.moment();
    for _ in 0..3 {
        let (_, next, got) = pose(&lab.moment());
        let turned = wrap(next - heading);
        assert!(turned > 0.05 && turned < 1.0, "a left turn grows the mind's heading: {heading} to {next}");
        assert!(got.body[2] > 0.6, "the turn rate reads to the left: {}", got.body[2]);
        heading = next;
    }

    // a step ahead: in the mind's plane a heading h points along (cos h, sin h)
    lab.act(&answers(&[]), 0.0, 0.0);
    for _ in 0..4 {
        lab.moment();
    }
    lab.act(&answers(&[("drive", "ahead")]), 0.0, 0.0);
    lab.moment();
    let (from, heading, _) = pose(&lab.moment());
    for _ in 0..3 {
        lab.moment();
    }
    let (to, _, got) = pose(&lab.moment());
    let step = [to[0] - from[0], to[1] - from[1]];
    assert!(step[0].hypot(step[1]) > 0.1, "the body moved");
    assert!(wrap(step[1].atan2(step[0]) - heading).abs() < 0.05, "a step ahead goes along the mind's heading");
    assert!(got.body[0] > 0.6, "the speed ahead reads ahead: {}", got.body[0]);
}

#[test]
fn a_rays_nearness_counts_from_the_bodys_surface() {
    let s = spec();
    let lab = Lab::new(1);
    lab.place(2.0, 1.6, 0.0);
    // the room's rays meet its walls from the first step of its physics on
    let t = lab.moment();
    let got = taken(&t);
    for (k, ray) in got.rays.iter().enumerate() {
        let rooms = t.senses[AT_RAYS + k] as f64;
        assert!(close(*ray, (rooms * s.body_radius.exp()).min(1.0), 1e-12), "ray {k}");
    }
    // facing +z from the middle of the floor: the wall ahead is half the floor's depth away,
    // the wall to the left (ray 4 of 16) half its width
    for (k, wall) in [(0, s.floor[1] / 2.0), (4, s.floor[0] / 2.0), (8, s.floor[1] / 2.0), (12, s.floor[0] / 2.0)] {
        let rooms = -(t.senses[AT_RAYS + k] as f64).ln();
        assert!(close(rooms, wall, 0.02), "the room counts ray {k} from the body's middle: {rooms} for {wall}");
        assert!(close(-got.rays[k].ln(), wall - s.body_radius, 0.02), "the mind takes it from the body's surface");
    }
    // a thing at a bearing to the left is nearest on the ray of that bearing
    let lab = Lab::new(1);
    lab.place(2.0, 1.6, 0.0);
    let bearing = PI / 4.0;
    lab.add("ball", 2.0 + 0.7 * bearing.sin(), 1.6 + 0.7 * bearing.cos());
    let got = taken(&lab.moment());
    assert_eq!(most(&got.rays), field(bearing, RAYS), "the ray toward the thing reads nearest");
    let mut mind = mind(true);
    mind.sense(&got).unwrap();
    assert!(wrap(mind.things[0].bearing - bearing).abs() < 0.02);

    // a nearness the surface brings past 1 reads 1
    let mut senses = t.senses.clone();
    senses[AT_RAYS] = 0.99;
    let near = taken(&Taken { senses, seen: Vec::new(), lit: t.lit.clone(), events: Vec::new() });
    assert_eq!(near.rays[0], 1.0);
}

#[test]
fn a_timer_under_one_second_reads_as_one_second() {
    // the room's timer: bells over log10 of the seconds from 0.1, centred at 0, 1, 2 and 3
    let rooms = |seconds: f64| -> [f32; 4] {
        let x = seconds.clamp(0.1, 1.0e4).log10();
        std::array::from_fn(|k| (-0.5 * (x - k as f64).powi(2)).exp() as f32)
    };
    // the flat room's: the same bells over log10 of the seconds from 1
    let flat = |seconds: f64| -> [f64; 4] {
        let x = seconds.max(1.0).log10();
        std::array::from_fn(|k| (-0.5 * (x - k as f64).powi(2)).exp())
    };
    let lab = Lab::new(1);
    let t = lab.moment();
    let times = [0.1, 0.3, 0.99, 1.0, 30.0, 5000.0];
    let mut senses = t.senses.clone();
    for (n, seconds) in times.iter().enumerate() {
        senses[AT_SINCE + 4 * n..AT_SINCE + 4 * n + 4].copy_from_slice(&rooms(*seconds));
    }
    let got = taken(&Taken { senses: senses.clone(), seen: Vec::new(), lit: t.lit.clone(), events: Vec::new() });
    for (n, seconds) in times.iter().enumerate() {
        let want = flat(*seconds);
        for k in 0..4 {
            assert!(close(got.since[4 * n + k], want[k], 1e-6), "a timer at {seconds} s, field {k}");
        }
        if *seconds > 1.0 {
            // a timer over one second passes as the room gives it
            assert_eq!(got.since[4 * n], senses[AT_SINCE + 4 * n] as f64);
        }
    }
    // no timer of a room at its first moment reads under one second
    let fresh = taken(&t);
    for timer in fresh.since.chunks_exact(4) {
        assert!(timer[0] <= (0.5f64).exp() * timer[1] + 1e-6, "a timer under one second: {timer:?}");
    }
}

#[test]
fn the_room_tells_of_sleep_in_the_event_slept() {
    let lab = Lab::new(2);
    lab.place(2.0, 1.6, 0.0);
    lab.needs([0.1, 0.9, 0.2, 0.1, 0.0]);
    // a mind with the genes it is born with, whose sleep holds no rest, and one whose genes
    // give its sleep a rest
    let (mut plain, mut mind) = (mind(true), mind(true));
    assert_eq!((plain.gene.rest_every, plain.gene.consolidation), (0, Some(0.0)), "the genes a mind is born with");
    (mind.gene.rest_every, mind.gene.consolidation) = (4, None);
    let slept = |got: &Sensed| got.events.contains(&Event::Slept);
    let awake = taken(&lab.moment());
    assert!(!slept(&awake) && awake.body[5] < 0.5);
    mind.moment(&awake).unwrap();
    plain.moment(&awake).unwrap();
    assert_eq!(mind.asleep_for, 0);

    lab.act(&answers(&[("lie", "down")]), 0.0, 0.0);
    let mut fell = None;
    for moment in 0..20 {
        let t = lab.moment();
        let got = taken(&t);
        assert_eq!(slept(&got), t.events().contains(&"slept"), "the adapter's event is the room's");
        mind.moment(&got).unwrap();
        plain.moment(&got).unwrap();
        if slept(&got) {
            fell = Some(moment);
            assert!(got.body[5] > 0.5, "the body lies");
            // the first moment asleep is a rest of the brain where its genes give it one
            assert_eq!((mind.asleep_for, plain.asleep_for), (1, 1));
            assert!(mind.view.resting && !plain.view.resting);
            break;
        }
    }
    assert!(fell.is_some(), "lying down, the body fell asleep");
    let got = taken(&lab.moment());
    assert!(!slept(&got), "the event is told once");
    mind.moment(&got).unwrap();
    assert_eq!(mind.asleep_for, 2, "lying on, the mind counts the moments asleep");
    assert!(!mind.view.resting);
}

#[test]
fn lying_the_brain_lives_calm_and_up_at_its_own_threshold() {
    let lab = Lab::new(2);
    lab.place(2.0, 1.6, 0.0);
    lab.needs([0.1, 0.9, 0.2, 0.1, 0.0]);
    let calm = spec().sleep_calm;
    let mut mind = mind(true);
    assert!(calm > 0.0 && mind.gene.sleep_calm == calm, "a mind is born with the spec's `sleep_calm`");
    mind.brain.threshold = Some(0.0);
    let lies = |got: &Sensed| got.body[5] > 0.5;
    let got = taken(&lab.moment());
    assert!(!lies(&got));
    mind.moment(&got).unwrap();
    assert!(mind.brain.thresholds.is_empty(), "up, the brain keeps its own threshold");
    // lying down, the brain lives at `sleep_calm`, once set
    lab.act(&answers(&[("lie", "down")]), 0.0, 0.0);
    let mut lay = 0;
    for _ in 0..20 {
        let got = taken(&lab.moment());
        mind.moment(&got).unwrap();
        lay += lies(&got) as usize;
    }
    assert!(lay > 5, "the body lay");
    assert_eq!(mind.brain.thresholds, vec![calm], "lying, the brain lives at the calm threshold");
    // up again, its own threshold back
    lab.act(&answers(&[("lie", "up")]), 0.0, 0.0);
    for _ in 0..5 {
        let got = taken(&lab.moment());
        mind.moment(&got).unwrap();
    }
    assert_eq!(mind.brain.thresholds, vec![calm, 0.0], "up, the brain's own threshold again");
    // lying, then saved: the brain is saved at its own threshold
    lab.act(&answers(&[("lie", "down")]), 0.0, 0.0);
    for _ in 0..5 {
        let got = taken(&lab.moment());
        mind.moment(&got).unwrap();
    }
    mind.calm().unwrap();
    assert_eq!(mind.brain.thresholds, vec![calm, 0.0, calm, 0.0], "before a save, its own threshold");
    // the gene at 0 leaves the brain's own threshold
    let mut own = self::mind(true);
    own.gene.sleep_calm = 0.0;
    own.brain.threshold = Some(0.0);
    for _ in 0..5 {
        let got = taken(&lab.moment());
        own.moment(&got).unwrap();
    }
    assert!(own.brain.thresholds.is_empty());
}

#[test]
fn the_rooms_clock_tells_the_moments_that_passed() {
    let lab = Lab::new(4);
    let first = lab.moment();
    assert_eq!(sensed(&first.buffers(), None).unwrap().passed, 1, "a first moment counts as one");
    let at = clock(&first.buffers()).expect("the room's clock");
    assert_eq!(at, first.senses[AT_TIME] as f64);
    let next = lab.moment();
    assert!(close(clock(&next.buffers()).unwrap() - at, spec().moment, 1e-6), "the clock runs one moment a moment");
    assert_eq!(sensed(&next.buffers(), Some(at)).unwrap().passed, 1);
    // the room ran three moments since the last one the mind was given
    lab.moment();
    lab.moment();
    let late = lab.moment();
    assert_eq!(sensed(&late.buffers(), clock(&next.buffers())).unwrap().passed, 3);
    assert_eq!(sensed(&late.buffers(), Some(at)).unwrap().passed, 4);
    // a clock that stood, or one that ran back, counts as one moment
    assert_eq!(sensed(&late.buffers(), clock(&late.buffers())).unwrap().passed, 1);
    assert_eq!(sensed(&next.buffers(), clock(&late.buffers())).unwrap().passed, 1);
    // a room that ran long: the count holds a minute on
    for _ in 0..600 {
        lab.moment();
    }
    let on = lab.moment();
    assert_eq!(sensed(&on.buffers(), clock(&late.buffers())).unwrap().passed, 601);
    assert_eq!(clock(&mochi_mind::room::Buffers { senses: &[], seen: &[], lit: &[], events: &[] }), None);
}

#[test]
fn the_rooms_events_reach_the_mind_by_their_names() {
    // each event the mind reads, as the room's buffer names it
    let place = |name: &str| EVENT_NAMES.iter().position(|n| *n == name).unwrap_or_else(|| panic!("the room has no event {name}"));
    let lab = Lab::new(6);
    let t = lab.moment();
    let with = |events: &[&str]| -> Sensed {
        let told: Vec<f32> = events.iter().flat_map(|name| [place(name) as f32, 7.0, 0.5]).collect();
        taken(&Taken { senses: t.senses.clone(), seen: t.seen.clone(), lit: t.lit.clone(), events: told })
    };
    for (name, event) in [
        ("hopped", Event::Hopped),
        ("took", Event::Took),
        ("dropped", Event::Dropped),
        ("treat", Event::Treat),
        ("stroke", Event::Stroke),
        ("hit", Event::Hit),
        ("slept", Event::Slept),
        ("lifted", Event::Lifted),
    ] {
        assert_eq!(with(&[name]).events, vec![event], "the event {name}");
        assert_eq!(Event::named(name), Some(event));
    }
    // the mind reads no other event of the room, and keeps the order of those it reads
    let read = ["hopped", "took", "dropped", "treat", "stroke", "hit", "slept", "lifted"];
    for name in EVENT_NAMES {
        if !read.contains(&name) {
            assert!(with(&[name]).events.is_empty(), "the mind reads nothing of the event {name}");
            assert_eq!(Event::named(name), None);
        }
    }
    assert_eq!(with(&["ate", "treat", "landed", "hopped", "woke"]).events, vec![Event::Treat, Event::Hopped]);
    assert_eq!(with(&EVENT_NAMES).events.len(), read.len());
    // the orienting reflex reads the events of `mind.orient.events`, with the id of their thing
    let sudden: Vec<(String, i64)> =
        EVENT_NAMES.iter().filter(|name| spec().orient.events.iter().any(|e| e == *name)).map(|name| (name.to_string(), 7)).collect();
    assert_eq!(sudden.len(), spec().orient.events.len(), "the room tells every event the reflex reads");
    assert_eq!(with(&EVENT_NAMES).sounds, sudden, "the sudden events in the room's order");
    assert_eq!(with(&["hopped", "rang", "treat"]).sounds, vec![("rang".to_string(), 7)]);
    assert!(with(&["hopped", "said", "heard"]).sounds.is_empty());

    // the room's own telling: a hop that took place, a treat and a stroke of the hand
    let lab = Lab::new(6);
    lab.place(2.0, 1.6, 0.0);
    lab.moment();
    lab.act(&answers(&[("hop", "hop")]), 0.0, 0.0);
    let mut hopped = false;
    for _ in 0..6 {
        let t = lab.moment();
        let got = taken(&t);
        assert_eq!(got.events.contains(&Event::Hopped), t.events().contains(&"hopped"));
        hopped |= got.events.contains(&Event::Hopped);
    }
    assert!(hopped, "told to hop, the body hopped and the room told of it");
    lab.act(&answers(&[]), 0.0, 0.0);
    lab.tell("{\"treat\": {}}");
    let mut treat = None;
    for _ in 0..40 {
        let t = lab.moment();
        let got = taken(&t);
        if got.events.contains(&Event::Treat) {
            assert!(t.events().contains(&"treat"));
            treat = Some(got);
            break;
        }
    }
    let treat = treat.expect("a treat given reaches the mouth, and the room tells of it");
    assert!(treat.pay.treat > 0.0, "the moment of the event pays the treat: {:?}", treat.pay);
}

#[test]
fn the_view_gives_places_in_the_rooms_frame() {
    let (x, z, h, d) = (1.7, 1.5, 2.1, 0.8);
    let lab = scene(x, z, h, d);
    let t = lab.sense();
    let got = taken(&t);
    let mut mind = mind(true);
    mind.sense(&got).unwrap();
    let block = kind("block");
    let left = mind.things.iter().position(|t| t.kind == block).unwrap();
    mind.brain.focus = Some(Focus { place: mind.things[left].place, held: 4, salience: 0.75 });
    mind.brain.answers = answers(&[("voice", "speak")]);
    mind.chance.feed(&[0.9]); // the draw against `recite`: no word, so the call is said
    mind.moment(&got).unwrap();
    assert!(mind.chance.spent());
    let view: Value = serde_json::from_str(&view_json(&mind, &got.lit, [1.23456, 0.5], false)).unwrap();

    let pair = |v: &Value| [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()];
    let at = pair(&view["at"]);
    assert!(close(at[0], x, 1e-4) && close(at[1], z, 1e-4), "the body's place on the room's floor: {at:?}");
    assert!(wrap(view["heading"].as_f64().unwrap() - h).abs() < 1e-4, "the room's heading");
    let believed = view["believed"].as_array().unwrap();
    assert_eq!(believed.len(), 3);
    for (name, _) in [AHEAD, LEFT, RIGHT] {
        let row = t.row(kind(name));
        let held = believed.iter().find(|b| b["kind"].as_u64() == Some(kind(name) as u64)).expect("the kind is believed");
        let place = pair(&held["place"]);
        assert!(close(place[0], row[SEEN_X] as f64, 1e-4) && close(place[1], row[SEEN_Z] as f64, 1e-4), "{name}: {place:?}");
        assert_eq!((held["seen"].as_bool(), held["age"].as_i64()), (Some(true), Some(0)));
        let look = held["look"].as_array().unwrap();
        assert_eq!(look.len(), READINGS);
        for (r, reading) in look.iter().enumerate() {
            assert!(close(reading.as_f64().unwrap(), row[SEEN_LOOK + r] as f64, 5e-5));
        }
    }
    let focus = &view["focus"];
    let place = pair(&focus["place"]);
    let row = t.row(block);
    assert!(close(place[0], row[SEEN_X] as f64, 1e-4) && close(place[1], row[SEEN_Z] as f64, 1e-4));
    let back = to_room(mind.things[left].place);
    assert_eq!([back[0] as f32, back[1] as f32], [row[SEEN_X], row[SEEN_Z]], "the mirror is its own way back");
    assert_eq!((focus["held"].as_i64(), focus["seen"].as_bool(), focus["salience"].as_f64()), (Some(4), Some(true), Some(0.75)));
    assert_eq!(view["surprise"], serde_json::json!([1.2346, 0.5]));
    let pay = view["pay"].as_object().unwrap();
    let mut parts: Vec<&str> = pay.keys().map(|k| k.as_str()).collect();
    parts.sort();
    assert_eq!(parts, ["curiosity", "hit", "meal", "sleep", "stroke", "total", "treat"]);
    assert_eq!(view["answers"], serde_json::json!(mind.brain.answers));
    assert_eq!(view["resting"], false);
    assert_eq!(view["attended"].as_u64(), Some(block as u64));
    assert_eq!(view["mode"], "alone");
    // the heart and the memory of words, as the mind gives them
    assert!(close(view["mood"].as_f64().unwrap(), mind.mood, 5.1e-6) && close(view["trust"].as_f64().unwrap(), mind.trust, 5.1e-6));
    assert_eq!(view["fright"], false);
    assert_eq!(view["recall"], serde_json::json!({ "acts": {}, "wanted": null, "word": false, "event": null }));
    assert!(view["shown"].is_null(), "no hand shows a thing");
    // what it was born with is told where the caller asks for it: each trait by its name, the
    // taste by the name of the kind of toy
    assert!(view.get("born").is_none());
    mind.traits = Traits::born(7);
    let told: Value = serde_json::from_str(&view_json(&mind, &got.lit, [0.0, 0.0], true)).unwrap();
    let born = told["born"].as_object().expect("the view tells the traits");
    let mut names: Vec<&str> = born.keys().map(|k| k.as_str()).collect();
    names.sort();
    assert_eq!(names, ["bold", "jumpy", "keen", "sunny", "taste", "touchy", "warm"]);
    assert_eq!(born["bold"].as_f64(), Some(mind.traits.bold));
    assert_eq!(born["sunny"].as_f64(), Some(mind.traits.sunny));
    let taste = born["taste"].as_object().expect("the taste by the kind's name");
    assert_eq!(taste.len(), spec().traits.tasted.len());
    for (kind, value) in spec().traits.tasted.iter().zip(&mind.traits.taste) {
        assert_eq!(taste[&spec().kinds[*kind]].as_f64(), Some(*value), "the taste of the kind {kind}");
    }
    assert_eq!(taste["ball"].as_f64(), Some(mind.traits.taste[0]), "the first kind of the contract's taste is the ball");
    mind.traits = Traits::standard();
    // the utterance begun at this moment: its code as the voice takes it, and what it is
    assert_eq!(view["said"]["what"], "call");
    let code: Vec<f64> = view["said"]["code"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    let want = sounded(&mind.call);
    assert_eq!(code.len(), spec().ear_width());
    for (g, w) in code.iter().zip(&want) {
        assert!(close(*g, *w, 5.1e-6), "the call as the voice takes it, at five decimals");
    }

    // at the next moment nothing begins, and the view names no utterance
    mind.brain.answers = answers(&[]);
    mind.moment(&got).unwrap();
    let view: Value = serde_json::from_str(&view_json(&mind, &got.lit, [0.0, 0.0], false)).unwrap();
    assert!(view.get("said").is_none());

    // a focus that chose no thing: `seen` tells whether its cell of the map is in view
    for (ahead, in_view) in [(0.4, true), (-0.4, false)] {
        let place = to_mind([x + ahead * h.sin(), z + ahead * h.cos()]);
        mind.brain.focus = Some(Focus { place, held: 1, salience: 0.1 });
        mind.moment(&got).unwrap();
        assert_eq!(mind.attended.1, false, "the focus chose no thing");
        let view: Value = serde_json::from_str(&view_json(&mind, &got.lit, [0.0, 0.0], false)).unwrap();
        assert_eq!(view["focus"]["seen"].as_bool(), Some(in_view));
    }
    mind.brain.focus = None;
    mind.moment(&got).unwrap();
    let view: Value = serde_json::from_str(&view_json(&mind, &got.lit, [0.0, 0.0], false)).unwrap();
    assert!(view["focus"].is_null());
}

#[test]
fn buffers_the_room_did_not_write_are_refused() {
    let lab = Lab::new(1);
    let t = lab.sense();
    assert!(sensed(&t.buffers(), None).is_ok());
    let short = Taken { senses: t.senses[..SENSE_FLOATS - 1].to_vec(), seen: Vec::new(), lit: t.lit.clone(), events: Vec::new() };
    assert!(sensed(&short.buffers(), None).is_err(), "too few sense floats");
    let mut senses = t.senses.clone();
    senses[AT_BODY] = f32::NAN;
    let wrong = Taken { senses, seen: Vec::new(), lit: t.lit.clone(), events: Vec::new() };
    assert!(sensed(&wrong.buffers(), None).is_err(), "a value that is no number");
    let dark = Taken { senses: t.senses.clone(), seen: Vec::new(), lit: t.lit[..8].to_vec(), events: Vec::new() };
    assert!(sensed(&dark.buffers(), None).is_err(), "a mask that holds too few cells");
    let mut row = vec![0.0f32; SEEN_FLOATS];
    row[SEEN_KIND] = spec().kinds.len() as f32;
    let odd = Taken { senses: t.senses.clone(), seen: row, lit: t.lit.clone(), events: Vec::new() };
    assert!(sensed(&odd.buffers(), None).is_err(), "a kind the contract does not name");
    let torn = Taken { senses: t.senses.clone(), seen: vec![0.0; SEEN_FLOATS + 1], lit: t.lit.clone(), events: Vec::new() };
    assert!(sensed(&torn.buffers(), None).is_err(), "a thing in view that is no whole row");
    for (events, what) in [
        (vec![EVENT_NAMES.len() as f32, 0.0, 0.0], "an event the room has none of"),
        (vec![-1.0, 0.0, 0.0], "an event before the first"),
        (vec![0.0, 0.0], "an event that is no whole row"),
        (vec![0.0, f32::INFINITY, 0.0], "an event with a value that is no number"),
    ] {
        let odd = Taken { senses: t.senses.clone(), seen: Vec::new(), lit: t.lit.clone(), events };
        assert!(sensed(&odd.buffers(), None).is_err(), "{what}");
    }
    let last = Taken { senses: t.senses.clone(), seen: Vec::new(), lit: t.lit.clone(), events: vec![(EVENT_NAMES.len() - 1) as f32, 0.0, 0.0] };
    assert!(sensed(&last.buffers(), None).is_ok(), "the last event of the room's names is read");
}
