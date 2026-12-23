//! Tests of the room against the contract. Each test states a number that a wrong room
//! would miss.

use mochi_world::math::{wrap, Rng, PI};
use mochi_world::spec::{CELLS_X, CELLS_Z};
use mochi_world::world::{
    HIT_SPEED, LEVER_COOL, SHAKE_SPEED, STRING_LENGTH, STRING_REST, SWING_HOLD, TOSS_SPEED,
};
use mochi_world::{cell_centre, spec, AddThing, Event, EventKind, Kind, Pay, Senses, World};

const STAY: [u8; 6] = [1, 1, 0, 1, 0, 0];
const AHEAD: [u8; 6] = [2, 1, 0, 1, 0, 0];
const BACK: [u8; 6] = [0, 1, 0, 1, 0, 0];
const LEFT: [u8; 6] = [1, 2, 0, 1, 0, 0];
const RIGHT: [u8; 6] = [1, 0, 0, 1, 0, 0];
const HOP: [u8; 6] = [1, 1, 1, 1, 0, 0];
const AHEAD_HOP: [u8; 6] = [2, 1, 1, 1, 0, 0];
const TAKE: [u8; 6] = [1, 1, 0, 2, 0, 0];
const LET_GO: [u8; 6] = [1, 1, 0, 0, 0, 0];
const LIE: [u8; 6] = [1, 1, 0, 1, 0, 1];

/// Facing +x.
const EAST: f32 = PI / 2.0;

fn run(w: &mut World, answers: [u8; 6], moments: usize) -> Vec<Senses> {
    w.act(answers);
    (0..moments).map(|_| w.moment()).collect()
}

fn sum_pay(senses: &[Senses]) -> Pay {
    let mut p = Pay::default();
    for s in senses {
        p.meal += s.pay.meal;
        p.treat += s.pay.treat;
        p.stroke += s.pay.stroke;
        p.sleep += s.pay.sleep;
        p.hit += s.pay.hit;
    }
    p
}

fn happened(senses: &[Senses], e: EventKind) -> usize {
    senses
        .iter()
        .map(|s| s.events.iter().filter(|x| x.e == e).count())
        .sum()
}

fn speed(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn count(w: &World, kind: Kind) -> usize {
    w.things().iter().filter(|t| t.kind == kind).count()
}

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn the_contract_is_read() {
    let sp = spec();
    assert_eq!(sp.floor, [4.0, 3.2]);
    assert_eq!(sp.physics_hz, 60);
    assert_eq!(sp.steps_per_moment(), 6);
    assert_eq!(sp.radius, 0.12);
    assert_eq!(sp.top_speed, 0.9);
    assert_eq!(sp.hop_height, 0.28);
    assert_eq!(sp.carry_mass, 0.35);
    assert_eq!(sp.paw_speed, 1.8);
    assert_eq!(sp.paw_mass, 0.1);
    assert!(close(sp.paw_cone, PI / 4.0, 1e-6));
    assert_eq!(sp.mass, 1.0);
    assert_eq!(sp.meal, 0.25);
    assert_eq!(sp.sleep_fall, 3.0);
    assert_eq!(sp.pay_treat, 2.0);
    assert_eq!(sp.pay_stroke_gain, 4.0);
    assert_eq!(sp.lonely_stroke, 0.15);
    assert_eq!(sp.pay_meal_gain, 4.0);
    assert_eq!(sp.pay_hit_gain, 2.0);
    assert_eq!(sp.action_widths, [3, 3, 2, 3, 2, 2]);
    assert_eq!(sp.kinds.len(), 16);
    for (i, name) in sp.kinds.iter().enumerate() {
        assert_eq!(Kind::from_index(i).unwrap().name(), name, "kind {i} is in the contract's order");
    }
}

#[test]
fn driving_reaches_top_speed_and_stops_at_a_wall() {
    let mut w = World::new(1);
    w.place_mochi(2.0, 0.5, 0.0);
    run(&mut w, AHEAD, 10);
    let m = w.mochi();
    assert!(close(m.vel[2], 0.9, 0.05), "speed ahead after 1 s is {}", m.vel[2]);
    assert!(m.vel[0].abs() < 0.02, "it drives straight");
    let s = run(&mut w, AHEAD, 60);
    let m = w.mochi();
    assert!(close(m.pos[2], 3.2 - 0.12, 0.02), "it rests against the wall at z = {}", m.pos[2]);
    assert!(speed(m.vel) < 0.05, "it stands at the wall, speed {}", speed(m.vel));
    let last = s.last().unwrap();
    assert!(last.rays[0] > 0.85, "the ray ahead reads the wall, {}", last.rays[0]);
    assert_eq!(last.touch[0], 1.0, "the wall touches the sector ahead");
    assert_eq!(last.touch[4], 0.0, "nothing touches the sector behind");

    // Driving back runs at half the top speed.
    run(&mut w, BACK, 10);
    assert!(close(w.mochi().vel[2], -0.45, 0.04), "speed back is {}", w.mochi().vel[2]);
}

#[test]
fn turning_turns_at_the_stated_rate() {
    for (answers, sign) in [(LEFT, 1.0), (RIGHT, -1.0)] {
        let mut w = World::new(2);
        run(&mut w, answers, 5);
        let mut turned = 0.0;
        let mut before = w.mochi().heading;
        w.act(answers);
        for _ in 0..10 {
            w.moment();
            let h = w.mochi().heading;
            turned += wrap(h - before);
            before = h;
        }
        assert!(
            close(turned, sign * 3.2, 0.1),
            "one second of turning gives {turned} rad, wanted {}",
            sign * 3.2
        );
        let m = w.mochi();
        assert!(close(m.pos[0], 2.0, 0.01) && close(m.pos[2], 1.6, 0.01), "it turns on the spot");
    }
}

#[test]
fn a_hop_reaches_hop_height_and_lands() {
    let mut w = World::new(3);
    run(&mut w, STAY, 3);
    let rest = w.mochi().pos[1];
    assert!(close(rest, 0.12, 0.01), "it rests on the floor at {rest}");
    w.act(HOP);
    let mut top: f32 = 0.0;
    let mut events = Vec::new();
    let mut air = false;
    for i in 0..15 {
        if i == 1 {
            w.act(STAY);
        }
        for _ in 0..6 {
            w.step();
            top = top.max(w.mochi().pos[1]);
        }
        let s = w.senses();
        air |= s.body[4] == 1.0 && s.touch[8] == 0.0;
        events.push(s);
    }
    assert!(close(top - rest, 0.28, 0.02), "the hop rises {} m", top - rest);
    assert!(air, "the body sense reports the flight");
    assert_eq!(happened(&events, EventKind::Hopped), 1);
    assert_eq!(happened(&events, EventKind::Landed), 1);
    let m = w.mochi();
    assert!(close(m.pos[1], rest, 0.01) && m.on_ground, "it stands again");
    assert_eq!(w.needs()[4], 0.0, "a hop on level ground does not hurt");
    assert_eq!(sum_pay(&events).hit, 0.0);

    // No hop from the air: holding the answer gives one hop per landing.
    let mut w = World::new(3);
    let s = run(&mut w, HOP, 4);
    assert_eq!(happened(&s, EventKind::Hopped), 1, "one hop while it is in the air");
}

#[test]
fn it_climbs_the_ramp_and_hops_from_it_onto_the_box() {
    // The ramp rises along +x from x = 1.0 to x = 1.6 (0.20 m high). The box (0.26 m
    // high) stands behind it.
    let mut w = World::new(4);
    let ramp = w.put(Kind::Ramp, 1.3, 1.6);
    let boxy = w.put(Kind::Box, 1.83, 1.6);
    w.place_mochi(0.6, 1.6, EAST);
    run(&mut w, STAY, 2);

    let mut top_on_ramp: f32 = 0.0;
    let mut hopped = false;
    for _ in 0..90 {
        let m = w.mochi();
        let on_box = m.pos[1] > 0.36 && m.on_ground && m.pos[0] > 1.62;
        if on_box {
            w.act(STAY);
        } else if m.pos[0] >= 1.42 && !hopped && m.on_ground {
            w.act(AHEAD_HOP);
            hopped = true;
        } else {
            w.act(AHEAD);
        }
        if !hopped {
            top_on_ramp = top_on_ramp.max(m.pos[1]);
        }
        w.moment();
    }
    assert!(top_on_ramp > 0.24, "it climbs the ramp to a height of {top_on_ramp}");
    assert!(hopped, "it reached the upper part of the ramp");
    let m = w.mochi();
    assert!(close(m.pos[1], 0.26 + 0.12, 0.02), "it stands on the box at height {}", m.pos[1]);
    assert!(m.pos[0] > 1.61 && m.pos[0] < 2.05, "it stands over the box at x = {}", m.pos[0]);
    assert!(m.on_ground);
    let (rp, _) = w.pose(ramp).unwrap();
    let (bp, _) = w.pose(boxy).unwrap();
    assert!(close(rp[0], 1.3, 0.05), "the ramp stays");
    assert!(close(bp[0], 1.83, 0.08), "the box stays");
}

#[test]
fn it_hops_from_the_floor_onto_the_box() {
    // The box is 0.26 m high and a hop rises 0.28 m.
    for (start, hop_at) in [(1.0, 1.33), (1.47, 1.40)] {
        let mut w = World::new(5);
        w.put(Kind::Box, 1.83, 1.6);
        w.place_mochi(start, 1.6, EAST);
        run(&mut w, STAY, 2);
        let mut hopped = false;
        for _ in 0..50 {
            let m = w.mochi();
            if m.pos[1] > 0.36 && m.on_ground && m.pos[0] > 1.64 {
                w.act(STAY);
            } else if m.pos[0] >= hop_at && !hopped && m.on_ground {
                w.act(AHEAD_HOP);
                hopped = true;
            } else {
                w.act(AHEAD);
            }
            w.moment();
        }
        let m = w.mochi();
        assert!(
            close(m.pos[1], 0.26 + 0.12, 0.02) && m.pos[0] > 1.61,
            "from x = {start} it stands on the box: place {:?}",
            m.pos
        );
    }
    // A box of 0.40 m is too high for a hop from the floor.
    let mut w = World::new(5);
    w.add(AddThing::new(Kind::Box, 1.83, 1.6).scale([0.44, 0.40, 0.40])).unwrap();
    w.place_mochi(1.0, 1.6, EAST);
    for _ in 0..50 {
        let m = w.mochi();
        w.act(if m.pos[0] >= 1.33 && m.on_ground { AHEAD_HOP } else { AHEAD });
        w.moment();
    }
    assert!(w.mochi().pos[1] < 0.45, "it does not stand on a box of 0.40 m");
    assert!(w.mochi().pos[0] < 1.55, "the high box blocks it");
}

#[test]
fn it_drives_into_the_box_and_is_blocked_by_its_wall() {
    // The box opens toward +z. From +z the body drives in; from -x a plate blocks it.
    let mut w = World::new(6);
    w.put(Kind::Box, 2.0, 1.0);
    w.place_mochi(2.0, 1.8, PI);
    run(&mut w, AHEAD, 15);
    let m = w.mochi();
    assert!(m.pos[2] < 1.02 && m.pos[2] > 0.9, "it stands inside the box at z = {}", m.pos[2]);
    assert!(close(m.pos[1], 0.12, 0.01), "it stays on the floor inside");

    let mut w = World::new(6);
    let boxy = w.put(Kind::Box, 2.0, 1.0);
    w.place_mochi(1.2, 1.0, EAST);
    run(&mut w, AHEAD, 20);
    let m = w.mochi();
    assert!(close(m.pos[0], 2.0 - 0.22 - 0.12, 0.03), "the side plate stops it at x = {}", m.pos[0]);
    assert!(close(w.pose(boxy).unwrap().0[0], 2.0, 0.02), "the box of 3 kg is not pushed");
}

#[test]
fn a_pushed_ball_rolls_on_and_comes_to_rest() {
    let mut w = World::new(7);
    let ball = w.put(Kind::Ball, 2.0, 1.2);
    w.place_mochi(2.0, 0.6, 0.0);
    run(&mut w, STAY, 3);
    let start = w.pose(ball).unwrap().0;
    run(&mut w, AHEAD, 9);
    run(&mut w, BACK, 3);
    let at_stop = w.pose(ball).unwrap().0;
    assert!(at_stop[2] > start[2] + 0.1, "the push moved the ball to z = {}", at_stop[2]);
    let fast = speed(w.velocity(ball).unwrap());
    assert!(fast > 0.3, "the ball leaves the push at {fast} m/s");
    run(&mut w, STAY, 20);
    let later = w.pose(ball).unwrap().0;
    assert!(later[2] > at_stop[2] + 0.15, "the ball rolls on by {} m", later[2] - at_stop[2]);
    run(&mut w, STAY, 150);
    let a = w.pose(ball).unwrap().0;
    run(&mut w, STAY, 10);
    let b = w.pose(ball).unwrap().0;
    let moved = ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    assert!(moved < 0.002, "the ball rests: it moved {moved} m in a second");
    assert!(close(b[1], 0.07, 0.01), "the ball lies on the floor");
}

#[test]
fn a_bite_of_food_lowers_hunger_by_one_meal_and_pays() {
    let mut w = World::new(8);
    let mut needs = w.needs();
    needs[0] = 0.6;
    w.set_needs(needs);
    let food = w.put(Kind::Food, 2.0, 1.8);
    run(&mut w, STAY, 3);
    assert_eq!(count(&w, Kind::Food), 1);
    let before = w.needs()[0];
    let s = run(&mut w, TAKE, 1);
    assert!(close(s[0].pay.meal, 1.0, 0.01), "a bite at hunger 0.6 pays {}", s[0].pay.meal);
    assert!(close(before - w.needs()[0], 0.25, 0.005), "hunger fell by {}", before - w.needs()[0]);
    assert!(w.thing(food).is_none(), "the food is gone");
    assert_eq!(count(&w, Kind::Food), 0);
    assert!(s[0].events.iter().any(|e| e.e == EventKind::Ate && e.id == food));
    assert!(w.since()[0] < 0.2, "the timer since eating starts again");

    // A bite at low hunger pays only the fall there is.
    let mut w = World::new(8);
    w.set_needs([0.1, 0.0, 0.0, 0.0, 0.0]);
    w.put(Kind::Food, 2.0, 1.8);
    run(&mut w, STAY, 3);
    let s = run(&mut w, TAKE, 1);
    assert!(close(s[0].pay.meal, 0.4, 0.02), "a bite at hunger 0.1 pays {}", s[0].pay.meal);
    assert!(w.needs()[0] < 0.001);

    // Taste scales the meal: a berry is one and a half meals, a leaf half a meal.
    for (variety, pay) in [(1, 1.5), (2, 0.5)] {
        let mut w = World::new(8);
        w.set_needs([0.8, 0.0, 0.0, 0.0, 0.0]);
        w.add(AddThing::new(Kind::Food, 2.0, 1.8).variety(variety)).unwrap();
        run(&mut w, STAY, 3);
        let s = run(&mut w, TAKE, 1);
        assert!(close(s[0].pay.meal, pay, 0.02), "food {variety} pays {}", s[0].pay.meal);
    }

    // Food out of reach, and food behind, is not eaten.
    for (x, z) in [(2.0, 2.0), (2.0, 1.4)] {
        let mut w = World::new(8);
        w.set_needs([0.6, 0.0, 0.0, 0.0, 0.0]);
        w.put(Kind::Food, x, z);
        let s = run(&mut w, TAKE, 5);
        assert_eq!(sum_pay(&s).meal, 0.0, "food at ({x}, {z}) is not eaten");
        assert_eq!(count(&w, Kind::Food), 1);
    }

    // One take eats one piece, and chewing takes half a second.
    let mut w = World::new(8);
    w.set_needs([0.9, 0.0, 0.0, 0.0, 0.0]);
    w.put(Kind::Food, 1.97, 1.8);
    w.put(Kind::Food, 2.03, 1.8);
    run(&mut w, STAY, 3);
    let s = run(&mut w, TAKE, 1);
    assert_eq!(count(&w, Kind::Food), 1, "one piece per bite");
    assert!(close(s[0].pay.meal, 1.0, 0.01));
    run(&mut w, TAKE, 6);
    assert_eq!(count(&w, Kind::Food), 0, "the second bite comes after chewing");
}

#[test]
fn food_in_the_bowl_is_reached() {
    let mut w = World::new(9);
    w.set_needs([0.6, 0.0, 0.0, 0.0, 0.0]);
    w.put(Kind::Bowl, 2.0, 2.2);
    w.add(AddThing::new(Kind::Food, 2.0, 2.2).height(0.05)).unwrap();
    run(&mut w, STAY, 5);
    let piece = w.things().iter().find(|t| t.kind == Kind::Food).unwrap().id;
    let (p, _) = w.pose(piece).unwrap();
    assert!((p[0] - 2.0).abs() < 0.09 && (p[2] - 2.2).abs() < 0.09 && p[1] < 0.04, "the piece lies in the bowl: {p:?}");
    // Drive up to the bowl and bite.
    let mut paid = 0.0;
    for _ in 0..25 {
        w.act([2, 1, 0, 2, 0, 0]);
        paid += w.moment().pay.meal;
    }
    assert!(close(paid, 1.0, 0.01), "the food in the bowl is eaten, pay {paid}");
}

#[test]
fn a_block_is_carried_and_dropped() {
    let mut w = World::new(10);
    let block = w.put(Kind::Block, 2.0, 1.82);
    run(&mut w, STAY, 3);
    let s = run(&mut w, TAKE, 1);
    assert_eq!(w.mochi().carried, Some(block), "the block is in the mouth");
    assert!(s[0].events.iter().any(|e| e.e == EventKind::Took && e.id == block));
    assert_eq!(s[0].touch[9], 1.0, "touch reports a thing in the mouth");
    assert_eq!(s[0].body[7], 1.0, "the mouth holds");

    // "hold" keeps it while the body drives and turns.
    run(&mut w, [2, 2, 0, 1, 0, 0], 8);
    assert_eq!(w.mochi().carried, Some(block));
    let m = w.mochi();
    let (p, _) = w.pose(block).unwrap();
    let d = ((p[0] - m.pos[0]).powi(2) + (p[2] - m.pos[2]).powi(2)).sqrt();
    assert!(d > 0.12 && d < 0.26, "the block rides at the mouth, {d} m from the middle");
    assert!(w.thing(block).unwrap().held);
    let seen = w.senses().seen;
    let entry = seen.iter().find(|x| x.id == block).expect("the carried block is seen");
    assert!(close(entry.place[0], p[0], 1e-4) && close(entry.place[1], p[2], 1e-4), "it is seen at the mouth");
    let scene: serde_json::Value = serde_json::from_str(&w.scene_json()).unwrap();
    let held = scene["things"].as_array().unwrap().iter().any(|t| t["id"] == block && t["held"] == true);
    assert!(held, "the scene marks the block as held");
    assert_eq!(scene["mochi"]["mouth"], 1);

    let s = run(&mut w, LET_GO, 1);
    assert_eq!(w.mochi().carried, None);
    assert!(s[0].events.iter().any(|e| e.e == EventKind::Dropped && e.id == block));
    run(&mut w, STAY, 15);
    let (p, _) = w.pose(block).unwrap();
    assert!(close(p[1], 0.05, 0.01), "the dropped block lies on the floor at height {}", p[1]);
    assert!(!w.thing(block).unwrap().held);
    assert_eq!(w.senses().touch[9], 0.0);
}

#[test]
fn a_thing_heavier_than_carry_mass_is_not_carried() {
    for (mass, carried) in [(0.34, true), (0.36, false), (2.0, false)] {
        let mut w = World::new(11);
        let id = w.add(AddThing::new(Kind::Block, 2.0, 1.82).mass(mass)).unwrap();
        run(&mut w, STAY, 3);
        run(&mut w, TAKE, 3);
        assert_eq!(w.mochi().carried.is_some(), carried, "a block of {mass} kg");
        assert_eq!(w.thing(id).unwrap().held, carried);
    }
    // The stock bowl and bed are too heavy as well.
    for kind in [Kind::Bowl, Kind::Bed, Kind::Radio] {
        let mut w = World::new(11);
        w.put(kind, 2.0, 2.0);
        run(&mut w, [2, 1, 0, 2, 0, 0], 8);
        assert_eq!(w.mochi().carried, None, "{} is not carried", kind.name());
    }
}

#[test]
fn blocks_stack() {
    let mut w = World::new(12);
    let a = w.put(Kind::Block, 1.0, 1.0);
    let b = w.add(AddThing::new(Kind::Block, 1.0, 1.0).height(0.16)).unwrap();
    run(&mut w, STAY, 30);
    assert!(close(w.pose(a).unwrap().0[1], 0.05, 0.01));
    assert!(close(w.pose(b).unwrap().0[1], 0.15, 0.01), "the second block rests on the first");
}

#[test]
fn the_bell_rings_when_hit() {
    let mut w = World::new(13);
    let bell = w.put(Kind::Bell, 2.0, 2.0);
    let quiet = run(&mut w, STAY, 20);
    assert_eq!(happened(&quiet, EventKind::Rang), 0, "a bell at rest is silent");
    let s = run(&mut w, AHEAD, 8);
    let rings: Vec<_> = s
        .iter()
        .flat_map(|x| x.events.iter())
        .filter(|e| e.e == EventKind::Rang)
        .collect();
    assert!(!rings.is_empty(), "the bell rings when Mochi runs into it");
    assert_eq!(rings[0].id, bell);
    assert!(rings[0].v > 0.5, "the ring carries the speed of the hit, {}", rings[0].v);

    // A ball that rolls into the bell rings it as well.
    let mut w = World::new(13);
    w.put(Kind::Bell, 2.0, 2.4);
    w.put(Kind::Ball, 2.0, 1.85);
    let s = run(&mut w, AHEAD, 12);
    assert!(happened(&s, EventKind::Rang) >= 1, "the ball rings the bell");
}

#[test]
fn the_mouse_runs_when_bumped() {
    let mut w = World::new(14);
    let mouse = w.put(Kind::Mouse, 2.0, 2.0);
    let resting = run(&mut w, STAY, 20);
    assert_eq!(happened(&resting, EventKind::Ran), 0);
    let start = w.pose(mouse).unwrap().0;
    let s = run(&mut w, AHEAD, 5);
    assert_eq!(happened(&s, EventKind::Ran), 1, "the bump starts the mouse");
    assert_eq!(w.thing(mouse).unwrap().state, 1.0);
    run(&mut w, STAY, 15);
    let p = w.pose(mouse).unwrap().0;
    let ran = ((p[0] - start[0]).powi(2) + (p[2] - start[2]).powi(2)).sqrt();
    assert!(ran > 0.5, "after a second and a half the mouse is {ran} m away");
    assert!(p[2] > start[2], "it runs away from the bump");
    run(&mut w, STAY, 50);
    assert_eq!(w.thing(mouse).unwrap().state, 0.0, "the spring has run down");
    let a = w.pose(mouse).unwrap().0;
    run(&mut w, STAY, 10);
    let b = w.pose(mouse).unwrap().0;
    assert!(((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() < 0.01, "the mouse stands");
}

#[test]
fn the_lamp_switches_when_bumped() {
    let mut w = World::new(15);
    let lamp = w.put(Kind::Lamp, 2.0, 2.0);
    run(&mut w, STAY, 5);
    let dark = w.thing(lamp).unwrap().look();
    let s = run(&mut w, AHEAD, 6);
    assert_eq!(happened(&s, EventKind::Switched), 1);
    assert_eq!(w.thing(lamp).unwrap().state, 1.0);
    let lit = w.thing(lamp).unwrap().look();
    assert!(lit[2] > dark[2] + 0.5, "the lamp's lightness rises from {} to {}", dark[2], lit[2]);
    for i in [0, 1, 3, 4, 5, 6, 7] {
        assert_eq!(lit[i], dark[i], "only the lightness changes");
    }
    run(&mut w, BACK, 8);
    let s = run(&mut w, AHEAD, 10);
    assert_eq!(happened(&s, EventKind::Switched), 1);
    assert_eq!(w.thing(lamp).unwrap().state, 0.0, "a second bump switches it off");
}

#[test]
fn the_lever_drops_food_and_respects_its_cool_down() {
    let mut w = World::new(16);
    let lever = w.put(Kind::Lever, 2.0, 2.0);
    run(&mut w, STAY, 5);
    assert_eq!(count(&w, Kind::Food), 0);
    let s = run(&mut w, AHEAD, 6);
    let pressed: Vec<_> = s
        .iter()
        .flat_map(|x| x.events.iter())
        .filter(|e| e.e == EventKind::Pressed)
        .collect();
    assert_eq!(pressed.len(), 1, "pushing the lever presses it");
    assert_eq!(pressed[0].id, lever);
    assert_eq!(count(&w, Kind::Food), 1, "one piece drops");
    let t0 = w.time();

    // A second push inside the cool-down gives nothing.
    w.place_mochi(2.0, 1.6, 0.0);
    run(&mut w, STAY, 2);
    let s = run(&mut w, AHEAD, 4);
    assert!(w.time() - t0 < LEVER_COOL);
    assert_eq!(s.iter().filter(|x| x.touch[0] == 1.0).count() > 0, true, "it touches the lever again");
    assert_eq!(happened(&s, EventKind::Pressed), 0);
    assert_eq!(count(&w, Kind::Food), 1, "the cool-down holds");
    assert_eq!(w.thing(lever).unwrap().state, 1.0, "the lever shows its cool-down");

    // After the cool-down a push gives the next piece.
    w.place_mochi(2.0, 1.6, 0.0);
    while w.time() - t0 < LEVER_COOL + 0.2 {
        run(&mut w, STAY, 1);
    }
    assert_eq!(w.thing(lever).unwrap().state, 0.0);
    let s = run(&mut w, AHEAD, 4);
    assert_eq!(happened(&s, EventKind::Pressed), 1);
    assert_eq!(count(&w, Kind::Food), 2);

    // The piece lies beside the lever, on the floor.
    run(&mut w, STAY, 10);
    let (lp, _) = w.pose(lever).unwrap();
    for t in w.things().iter().filter(|t| t.kind == Kind::Food) {
        let (p, _) = w.pose(t.id).unwrap();
        let d = ((p[0] - lp[0]).powi(2) + (p[2] - lp[2]).powi(2)).sqrt();
        assert!(d < 0.5 && p[1] < 0.06, "food at {p:?}, {d} m from the lever");
    }

    // Hopping onto the lever presses it too.
    let mut w = World::new(16);
    w.put(Kind::Lever, 2.0, 1.95);
    w.place_mochi(2.0, 1.55, 0.0);
    run(&mut w, STAY, 2);
    let mut s = run(&mut w, AHEAD_HOP, 1);
    s.extend(run(&mut w, AHEAD, 4));
    assert!(w.mochi().pos[1] > 0.14 || happened(&s, EventKind::Pressed) == 1);
    s.extend(run(&mut w, STAY, 6));
    assert_eq!(happened(&s, EventKind::Pressed), 1, "landing on the lever presses it");
}

#[test]
fn the_radio_sounds_while_it_is_on() {
    let mut w = World::new(17);
    let radio = w.put(Kind::Radio, 1.0, 1.0);
    let s = run(&mut w, STAY, 50);
    assert_eq!(happened(&s, EventKind::Sound), 0, "a radio that is off is silent");
    let answer = w.message(&format!("{{\"switch\": {{\"id\": {radio}}}}}"));
    assert!(answer.contains("ok"), "{answer}");
    let s = run(&mut w, STAY, 100);
    let sounds: Vec<_> = s
        .iter()
        .flat_map(|x| x.events.iter())
        .filter(|e| e.e == EventKind::Sound)
        .collect();
    assert_eq!(sounds.len(), 5, "ten seconds give five sounds");
    assert!(sounds.iter().all(|e| e.id == radio && e.v >= 0.0 && e.v < 8.0));
    assert_ne!(sounds[0].v, sounds[1].v, "the pattern moves on");

    // The hand's finger on the radio switches it off; the hand held on it switches nothing.
    w.message("{\"hand\": {\"pos\": [1.0, 0.3, 1.0], \"down\": false}}");
    run(&mut w, STAY, 2);
    w.message("{\"hand\": {\"pos\": [1.0, 0.3, 1.0], \"down\": true}}");
    run(&mut w, STAY, 2);
    assert_eq!(w.thing(radio).unwrap().state, 1.0, "a pressing hand alone switches nothing");
    w.message(&format!("{{\"poke\": {{\"id\": {radio}}}}}"));
    assert_eq!(w.thing(radio).unwrap().state, 0.0, "the poke switches the radio");
    let s = run(&mut w, STAY, 50);
    assert_eq!(happened(&s, EventKind::Sound), 0);
}

#[test]
fn lying_on_the_bed_lowers_tiredness_at_the_sleep_rate_and_pays_sleep() {
    let seconds = 10.0;
    let rate = 3.0 / 3600.0;

    // On the bed.
    let mut w = World::new(18);
    w.put(Kind::Bed, 2.0, 1.6);
    w.place_mochi_at([2.0, 0.03 + 0.12, 1.6], 0.0);
    w.set_needs([0.0, 0.8, 0.0, 0.0, 0.0]);
    run(&mut w, STAY, 5);
    let before = w.needs()[1];
    let s = run(&mut w, LIE, 100);
    assert!(w.mochi().lying);
    let fall = before - w.needs()[1];
    assert!(close(fall, rate * seconds, 2e-6), "tiredness fell by {fall}, wanted {}", rate * seconds);
    let paid = sum_pay(&s).sleep;
    assert!(close(paid, 4.0 * fall, 1e-5), "sleep pays 4 times the fall: {paid} for {fall}");
    assert!(paid > 0.03);
    assert_eq!(s.last().unwrap().body[5], 1.0, "the body sense reports lying");
    assert_eq!(happened(&s, EventKind::Slept), 1);

    // On the floor: half the rate.
    let mut w = World::new(18);
    w.set_needs([0.0, 0.8, 0.0, 0.0, 0.0]);
    let s = run(&mut w, LIE, 100);
    let fall_floor = 0.8 - w.needs()[1];
    assert!(close(fall_floor, 0.5 * rate * seconds, 2e-6), "on the floor tiredness fell by {fall_floor}");
    assert!(close(sum_pay(&s).sleep, 4.0 * fall_floor, 1e-5));

    // Up: tiredness rises, and nothing is paid.
    let mut w = World::new(18);
    w.set_needs([0.0, 0.5, 0.0, 0.0, 0.0]);
    let s = run(&mut w, STAY, 100);
    assert!(close(w.needs()[1] - 0.5, 0.5 / 3600.0 * seconds, 1e-5), "awake it tires");
    assert_eq!(sum_pay(&s).sleep, 0.0);

    // Lying stops driving, and getting up is the `woke` event.
    let mut w = World::new(18);
    run(&mut w, [2, 2, 0, 1, 0, 1], 10);
    let m = w.mochi();
    assert!(close(m.pos[2], 1.6, 0.01) && m.heading.abs() < 0.01, "a lying body does not drive or turn");
    let s = run(&mut w, STAY, 1);
    assert_eq!(happened(&s, EventKind::Woke), 1);
    assert!(w.since()[5] < 0.2);

    // The day setting runs the needs' clock faster: 60 times the fall in the same steps.
    let mut w = World::new(18);
    w.put(Kind::Bed, 2.0, 1.6);
    w.place_mochi_at([2.0, 0.15, 1.6], 0.0);
    w.set_needs([0.0, 0.8, 0.0, 0.0, 0.0]);
    w.set_day(60.0);
    let s = run(&mut w, LIE, 100);
    assert!(close(0.8 - w.needs()[1], 60.0 * rate * seconds, 0.01), "with day 60 tiredness fell by {}", 0.8 - w.needs()[1]);
    assert!(close(sum_pay(&s).sleep, 4.0 * 60.0 * rate * seconds, 0.04));
    assert!(close(w.needs()[0], 60.0 * 1.2 / 3600.0 * seconds, 0.005), "hunger rose with the fast clock");
}

#[test]
fn needs_rise_with_the_clock_and_curiosity_lowers_boredom() {
    let mut w = World::new(19);
    w.set_needs([0.2, 0.2, 0.2, 0.2, 0.5]);
    w.set_day(180.0);
    run(&mut w, STAY, 100); // half an hour of the needs' clock
    let n = w.needs();
    assert!(close(n[0], 0.8, 1e-4), "hunger rises 1.2 an hour: {}", n[0]);
    assert!(close(n[1], 0.45, 1e-4), "tiredness rises 0.5 an hour: {}", n[1]);
    assert!(close(n[2], 1.0, 1e-6), "boredom rises 2.0 an hour and stops at 1: {}", n[2]);
    assert!(close(n[3], 0.7, 1e-4), "loneliness rises 1.0 an hour: {}", n[3]);
    // Pain decays in physics time: 10 s at 4 per minute leave exp(-2/3) of it.
    assert!(close(n[4], 0.5 * (-4.0f32 / 60.0 * 10.0).exp(), 1e-4), "pain after 10 s is {}", n[4]);

    w.curiosity(0.4);
    assert!(close(w.needs()[2], 0.9, 1e-4), "a curiosity pay of 0.4 lowers boredom by 0.1");
    w.message("{\"heard\": {\"code\": []}}");
    assert!(close(w.needs()[3], 0.6, 1e-4), "a voice lowers loneliness by 0.1");
    assert!(w.since()[1] < 0.01);
}

#[test]
fn the_reward_button_pays_two_once() {
    let mut w = World::new(20);
    run(&mut w, STAY, 3);
    let answer = w.message("{\"treat\": {}}");
    assert!(answer.contains("id"), "{answer}");
    let s = run(&mut w, STAY, 1);
    assert_eq!(s[0].pay.treat, 2.0, "the button pays at once");
    assert_eq!(s[0].pay.total(), 2.0);
    assert!(s[0].events.iter().any(|e| e.e == EventKind::Treat && e.v == 2.0));
    let shown = s[0].seen.iter().find(|x| x.kind == Kind::Treat).expect("a treat shows at the mouth");
    assert!(shown.distance < 0.25 && shown.bearing.abs() < 0.2, "it shows at the mouth");
    let later = run(&mut w, STAY, 20);
    assert_eq!(sum_pay(&later).treat, 0.0, "it pays once");
    assert!(later.last().unwrap().seen.iter().all(|x| x.kind != Kind::Treat), "the shown treat is gone");
    assert_eq!(count(&w, Kind::Treat), 0);
    assert!(close(w.needs()[0], 0.3 + 1.2 / 3600.0 * w.time(), 1e-4), "the button does not feed");
}

#[test]
fn a_treat_from_the_hand_is_taken_with_the_mouth() {
    let mut w = World::new(21);
    w.message("{\"hand\": {\"pos\": [2.0, 0.12, 1.85], \"down\": false, \"treat\": true}}");
    let s = run(&mut w, STAY, 3);
    assert!(w.hand().unwrap().treat);
    assert!(s.last().unwrap().seen.iter().any(|x| x.kind == Kind::Treat), "the treat in the hand is seen");
    assert!(s.last().unwrap().seen.iter().any(|x| x.kind == Kind::Hand), "the hand is seen");
    assert_eq!(sum_pay(&s).treat, 0.0, "a treat in the hand pays nothing by itself");
    let s = run(&mut w, TAKE, 2);
    assert_eq!(sum_pay(&s).treat, 2.0);
    assert!(!w.hand().unwrap().treat, "the treat left the hand");
    let scene: serde_json::Value = serde_json::from_str(&w.scene_json()).unwrap();
    assert_eq!(scene["hand"]["treat"], false);
}

#[test]
fn a_stroke_pays_by_the_loneliness_it_takes() {
    let mut w = World::new(22);
    w.set_needs([0.0, 0.0, 0.0, 0.6, 0.0]);
    run(&mut w, STAY, 3);
    let lonely = w.needs()[3];
    w.message("{\"stroke\": {}}");
    let s = run(&mut w, STAY, 1);
    assert!(close(s[0].pay.stroke, 0.6, 1e-6), "4 times a fall of 0.15: {}", s[0].pay.stroke);
    assert_eq!(s[0].touch[10], 1.0, "touch reports the stroke");
    assert!(close(lonely - w.needs()[3], 0.15, 0.002), "loneliness fell by {}", lonely - w.needs()[3]);
    assert!(w.since()[3] < 0.2);
    let s = run(&mut w, STAY, 5);
    assert_eq!(sum_pay(&s).stroke, 0.0);
    assert_eq!(s[1].touch[10], 0.0);

    // A Mochi that is not lonely feels a stroke and is paid nothing for it: no pay without end.
    let mut w = World::new(22);
    w.set_needs([0.0, 0.0, 0.0, 0.0, 0.0]);
    w.message("{\"stroke\": {}}");
    let s = run(&mut w, STAY, 1);
    assert!(s[0].pay.stroke < 1e-3, "a stroke at no loneliness pays {}", s[0].pay.stroke);
    assert_eq!(s[0].touch[10], 1.0, "it is felt all the same");
    assert_eq!(happened(&s, EventKind::Stroke), 1, "and told");

    // A little loneliness: the pay is 4 times what there was to take.
    let mut w = World::new(22);
    w.set_needs([0.0, 0.0, 0.0, 0.05, 0.0]);
    w.message("{\"stroke\": {}}");
    let s = run(&mut w, STAY, 1);
    assert!(close(s[0].pay.stroke, 0.2, 0.01), "4 times 0.05: {}", s[0].pay.stroke);

    // A second stroke inside one second is felt and not paid.
    let mut w = World::new(22);
    w.set_needs([0.0, 0.0, 0.0, 0.6, 0.0]);
    w.message("{\"stroke\": {}}");
    run(&mut w, STAY, 2);
    w.message("{\"stroke\": {}}");
    let s = run(&mut w, STAY, 1);
    assert_eq!(s[0].pay.stroke, 0.0);
    assert_eq!(s[0].touch[10], 1.0);

    // The hand moving slowly on top of Mochi strokes.
    let mut w = World::new(22);
    w.set_needs([0.0, 0.0, 0.0, 0.9, 0.0]);
    w.message("{\"hand\": {\"pos\": [2.0, 0.33, 1.6], \"down\": true}}");
    run(&mut w, STAY, 5);
    let mut paid = 0.0;
    for k in 0..24 {
        let x = 2.0 + 0.04 * if (k / 3) % 2 == 0 { 1.0 } else { -1.0 };
        w.message(&format!("{{\"hand\": {{\"pos\": [{x}, 0.33, 1.6], \"down\": true}}}}"));
        paid += w.moment().pay.stroke;
    }
    assert!(
        close(paid, 0.6, 1e-5) || close(paid, 1.2, 1e-5) || close(paid, 1.8, 1e-5),
        "2.4 s of slow strokes on a lonely Mochi pay 0.6 each, at most one a second: {paid}"
    );
    let m = w.mochi();
    assert!(close(m.pos[0], 2.0, 0.02) && close(m.pos[1], 0.12, 0.01), "the stroking hand does not push Mochi");

    // A hand that rests on top without moving does not stroke.
    let mut w = World::new(22);
    w.message("{\"hand\": {\"pos\": [2.0, 0.33, 1.6], \"down\": true}}");
    let s = run(&mut w, STAY, 30);
    assert_eq!(sum_pay(&s).stroke, 0.0, "a hand at rest does not stroke");

    // A fast pass over the top does not stroke.
    let mut w = World::new(22);
    w.message("{\"hand\": {\"pos\": [1.0, 0.33, 1.6], \"down\": true}}");
    run(&mut w, STAY, 3);
    w.message("{\"hand\": {\"pos\": [3.0, 0.33, 1.6], \"down\": true}}");
    let s = run(&mut w, STAY, 15);
    assert!(close(w.hand().unwrap().pos[0], 3.0, 0.01), "the hand crossed the room");
    assert_eq!(sum_pay(&s).stroke, 0.0, "a fast pass does not stroke");
}

#[test]
fn a_fall_from_the_box_at_speed_adds_pain_and_a_negative_hit() {
    // Hopping off the box: a fall of 0.26 m + 0.28 m lands at about 3.2 m/s.
    let mut w = World::new(23);
    w.put(Kind::Box, 2.0, 1.6);
    w.place_mochi_at([2.0, 0.26 + 0.12 + 0.002, 1.6], EAST);
    run(&mut w, STAY, 5);
    assert!(close(w.mochi().pos[1], 0.38, 0.01), "it stands on the box");
    assert_eq!(w.needs()[4], 0.0);
    let mut s = run(&mut w, AHEAD_HOP, 1);
    s.extend(run(&mut w, AHEAD, 9));
    let m = w.mochi();
    assert!(close(m.pos[1], 0.12, 0.01) && m.pos[0] > 2.3, "it landed on the floor at {:?}", m.pos);
    let pay = sum_pay(&s);
    assert!(pay.hit < -0.1, "the hit pays {}", pay.hit);
    let hits: Vec<_> = s
        .iter()
        .flat_map(|x| x.events.iter())
        .filter(|e| e.e == EventKind::Hit)
        .collect();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].v > HIT_SPEED && hits[0].v < 3.5, "landing speed {}", hits[0].v);
    let added = 0.5 * (hits[0].v - HIT_SPEED);
    assert!(close(pay.hit, -2.0 * added, 1e-4), "the hit pays -2 times the pain it adds");
    assert!(w.needs()[4] > 0.5 * added && w.needs()[4] <= added, "pain is {}", w.needs()[4]);
    assert_eq!(s.iter().filter(|x| x.touch[11] == 1.0).count(), 1, "touch reports the hard hit once");

    // Driving off the box lands at about 2.3 m/s, slower than a hop lands: no pain.
    let mut w = World::new(23);
    w.put(Kind::Box, 2.0, 1.6);
    w.place_mochi_at([2.0, 0.382, 1.6], EAST);
    run(&mut w, STAY, 5);
    let s = run(&mut w, AHEAD, 10);
    assert!(close(w.mochi().pos[1], 0.12, 0.01));
    assert_eq!(sum_pay(&s).hit, 0.0);
    assert_eq!(w.needs()[4], 0.0);

    // A pressed hand that strikes fast hurts.
    let mut w = World::new(23);
    w.message("{\"hand\": {\"pos\": [1.0, 0.12, 1.6], \"down\": true}}");
    run(&mut w, STAY, 2);
    w.message("{\"hand\": {\"pos\": [3.0, 0.12, 1.6], \"down\": true}}");
    let s = run(&mut w, STAY, 6);
    assert!(sum_pay(&s).hit < 0.0, "a strike at 4 m/s hurts");
    assert!(w.needs()[4] > 0.0);

    // The same way with the hand held up: it touches nothing, and nothing hurts.
    let mut w = World::new(23);
    let block = w.put(Kind::Block, 2.6, 1.6);
    run(&mut w, STAY, 2);
    let (stood, at) = (w.pose(block).unwrap().0, w.mochi().pos);
    w.message("{\"hand\": {\"pos\": [1.0, 0.12, 1.6], \"down\": false}}");
    run(&mut w, STAY, 2);
    w.message("{\"hand\": {\"pos\": [3.0, 0.12, 1.6], \"down\": false}}");
    let s = run(&mut w, STAY, 8);
    assert!(close(w.hand().unwrap().pos[0], 3.0, 0.02), "the hand went through to {:?}", w.hand().unwrap().pos);
    assert_eq!(happened(&s, EventKind::Hit), 0, "a hand held up strikes nothing");
    assert_eq!(sum_pay(&s).hit, 0.0);
    assert_eq!(w.needs()[4], 0.0);
    let (after, block_at) = (w.mochi().pos, w.pose(block).unwrap().0);
    assert!(close(after[0], at[0], 0.005) && close(after[2], at[2], 0.005), "Mochi stays: {after:?}");
    assert!(close(block_at[0], stood[0], 0.005) && close(block_at[2], stood[2], 0.005), "the block stays: {block_at:?}");
}

#[test]
fn a_thing_behind_the_body_is_not_seen() {
    let mut w = World::new(24);
    let ahead = w.put(Kind::Ball, 2.0, 2.4);
    let behind = w.put(Kind::Ball, 2.0, 0.8);
    let left_back = w.put(Kind::Block, 2.0 + 0.985, 1.6 - 0.174); // bearing 100 degrees
    let s = run(&mut w, STAY, 2).pop().unwrap();
    let ids: Vec<u32> = s.seen.iter().map(|x| x.id).collect();
    assert!(ids.contains(&ahead), "the ball ahead is seen");
    assert!(!ids.contains(&behind), "the ball behind is not seen");
    assert!(!ids.contains(&left_back), "a thing at 100 degrees is outside the field of 150");
    let e = s.seen.iter().find(|x| x.id == ahead).unwrap();
    assert!(close(e.distance, 0.8, 0.01) && e.bearing.abs() < 0.02, "distance {} bearing {}", e.distance, e.bearing);
    assert_eq!(e.kind, Kind::Ball);
    assert!(close(e.place[0], 2.0, 0.01) && close(e.place[1], 2.4, 0.01));

    // The field of view follows the head: with the head turned left the block comes in
    // view, and its bearing stays in the body's frame.
    w.set_head(75.0 * PI / 180.0);
    let s = run(&mut w, STAY, 5).pop().unwrap();
    assert!(close(s.head, 75.0 * PI / 180.0, 0.01), "the head reached its bearing: {}", s.head);
    let e = s.seen.iter().find(|x| x.id == left_back).expect("the block is in view of the turned head");
    assert!(close(e.bearing, 100.0 * PI / 180.0, 0.02), "bearing {}", e.bearing);
    assert!(s.seen.iter().all(|x| x.id != behind));
    // The head is limited to 75 degrees.
    w.set_head(3.0);
    run(&mut w, STAY, 10);
    assert!(close(w.mochi().head, 75.0 * PI / 180.0, 1e-3));
}

#[test]
fn a_thing_behind_a_box_is_not_seen() {
    let mut w = World::new(25);
    w.place_mochi(1.0, 1.6, EAST);
    let boxy = w.put(Kind::Box, 1.8, 1.6);
    let block = w.put(Kind::Block, 2.4, 1.6);
    let lamp = w.put(Kind::Lamp, 2.4, 0.8);
    let s = run(&mut w, STAY, 2).pop().unwrap();
    let ids: Vec<u32> = s.seen.iter().map(|x| x.id).collect();
    assert!(ids.contains(&boxy), "the box is seen");
    assert!(!ids.contains(&block), "the block behind the box is hidden");
    assert!(ids.contains(&lamp), "the lamp beside the box is seen");
    // The light dot behind the box is hidden too; beside it, it is seen.
    w.message("{\"light\": {\"at\": [2.4, 1.6]}}");
    let s = run(&mut w, STAY, 1).pop().unwrap();
    assert!(s.seen.iter().all(|x| x.kind != Kind::Light));
    w.message("{\"light\": {\"at\": [1.6, 2.2]}}");
    let s = run(&mut w, STAY, 1).pop().unwrap();
    assert!(s.seen.iter().any(|x| x.kind == Kind::Light));

    // Without the box the block is seen.
    w.remove(boxy);
    let s = run(&mut w, STAY, 2).pop().unwrap();
    assert!(s.seen.iter().any(|x| x.id == block), "with the box gone the block is seen");
}

#[test]
fn lit_covers_the_cells_ahead_and_none_behind() {
    let mut w = World::new(26);
    let s = run(&mut w, STAY, 2).pop().unwrap();
    let m = w.mochi();
    let half = 75.0 * PI / 180.0;
    let (mut ahead, mut behind, mut lit_count) = (0, 0, 0);
    for j in 0..CELLS_Z {
        for i in 0..CELLS_X {
            let [cx, cz] = cell_centre(i, j);
            let (dx, dz) = (cx - m.pos[0], cz - m.pos[2]);
            let d = (dx * dx + dz * dz).sqrt();
            let off = wrap(dx.atan2(dz) - m.heading).abs();
            let lit = s.is_lit(i, j);
            lit_count += lit as usize;
            if d < 0.2 {
                continue;
            }
            if off < half - 0.03 {
                ahead += 1;
                assert!(lit, "cell ({i}, {j}) ahead at {off} rad is lit");
            } else if off > half + 0.03 {
                behind += 1;
                assert!(!lit, "cell ({i}, {j}) at {off} rad is outside the view");
            }
        }
    }
    assert!(ahead > 300 && behind > 400, "{ahead} cells ahead, {behind} behind");
    assert!(lit_count >= ahead);
    let bytes = s.lit_bytes();
    let ones: u32 = bytes.iter().map(|b| b.count_ones()).sum();
    assert_eq!(ones as usize, lit_count, "the byte mask holds the same cells");

    // A box hides the cells behind it, and the cells in front of it stay lit.
    let mut w = World::new(26);
    w.place_mochi(1.0, 1.6, EAST);
    w.put(Kind::Box, 1.8, 1.6);
    let s = run(&mut w, STAY, 2).pop().unwrap();
    let cell = |x: f32, z: f32| ((x / 4.0 * 32.0) as usize, (z / 3.2 * 26.0) as usize);
    let (i, j) = cell(2.6, 1.6);
    assert!(!s.is_lit(i, j), "the floor behind the box is hidden");
    let (i, j) = cell(1.35, 1.6);
    assert!(s.is_lit(i, j), "the floor before the box is lit");
    let (i, j) = cell(2.6, 2.6);
    assert!(s.is_lit(i, j), "the floor beside the box is lit");
}

#[test]
fn lit_holds_the_view_test_of_every_cell_in_furnished_rooms() {
    // `lit` casts a ray only where the line from the eye crosses a thing. The mask must
    // equal the plain test, cell by cell, with things and the hand in the way.
    let (mut lit_cells, mut hidden) = (0, 0);
    for seed in 0..6u64 {
        let mut w = World::furnished(seed, 0.9);
        w.play(Some(seed));
        let mut rng = Rng::new(seed + 40);
        for m in 0..60 {
            w.act([rng.below(3) as u8, rng.below(3) as u8, (m % 9 == 0) as u8, 1, 0, 0]);
            w.set_head(rng.range(-1.2, 1.2));
            if m == 20 {
                let p = w.mochi().pos;
                w.message(&format!(r#"{{"hand": {{"pos": [{}, 0.1, {}], "down": false}}}}"#, p[0] + 0.3, p[2] + 0.2));
            }
            let s = w.moment();
            if m % 6 != 5 {
                continue;
            }
            let view = w.mochi();
            for j in 0..CELLS_Z {
                for i in 0..CELLS_X {
                    let [cx, cz] = cell_centre(i, j);
                    let plain = w.floor_in_view(cx, cz);
                    assert_eq!(s.is_lit(i, j), plain, "seed {seed}, moment {m}, cell ({i}, {j})");
                    lit_cells += plain as usize;
                    // A cell inside the field of view that the plain test refuses is hidden by a thing.
                    let (dx, dz) = (cx - view.pos[0], cz - view.pos[2]);
                    let off = wrap(dx.atan2(dz) - view.heading - view.head).abs();
                    hidden += (!plain && off < 1.2 && dx.hypot(dz) > 0.2) as usize;
                }
            }
        }
    }
    assert!(lit_cells > 5000, "{lit_cells} cells in view over the six rooms");
    assert!(hidden > 200, "{hidden} cells hidden behind things over the six rooms");
}

#[test]
fn the_looks_of_a_red_and_a_blue_ball_differ_in_hue_only() {
    let mut w = World::new(27);
    let red = w.put(Kind::Ball, 1.0, 1.0);
    let blue = w.add(AddThing::new(Kind::Ball, 2.0, 1.0).color(240.0, 0.85, 0.5)).unwrap();
    let a = w.thing(red).unwrap().look();
    let b = w.thing(blue).unwrap().look();
    assert!((a[0] - b[0]).abs() > 0.1 || (a[1] - b[1]).abs() > 0.1, "the hue readings differ");
    assert_eq!(a[2..], b[2..], "light, size, round, tall, hollow and corners are the same");
    // The coding of the contract: hue_a = 0.5 + 0.5 s sin(h), hue_b = 0.5 + 0.5 s cos(h).
    assert!(close(a[0], 0.5, 1e-6) && close(a[1], 0.5 + 0.5 * 0.85, 1e-6), "red: {a:?}");
    let h = 240.0f32.to_radians();
    assert!(close(b[0], 0.5 + 0.425 * h.sin(), 1e-5) && close(b[1], 0.5 + 0.425 * h.cos(), 1e-5), "blue: {b:?}");
    // A ball: size 0.07 / 0.5, round 1, as tall as wide (halved), not hollow, no corners.
    assert!(close(a[3], 0.14, 1e-6));
    assert_eq!(a[4..], [1.0, 0.5, 0.0, 0.0]);

    // No kind enters the look: a block and an `other` of the same box and colour look alike.
    let block = w.put(Kind::Block, 3.0, 1.0);
    let st = w.thing(block).unwrap();
    let (scale, color) = (st.scale, st.color);
    let other = w
        .add(AddThing::new(Kind::Other, 3.0, 2.0).scale(scale).color(color[0], color[1], color[2]))
        .unwrap();
    assert_eq!(w.thing(block).unwrap().look(), w.thing(other).unwrap().look());

    // Every stock kind and food has a look inside 0..1, and the box is hollow.
    let mut w = World::new(27);
    for (k, kind) in [
        Kind::Food, Kind::Bowl, Kind::Bed, Kind::Ball, Kind::Block, Kind::Box, Kind::Ramp, Kind::Bell,
        Kind::Mouse, Kind::Lamp, Kind::Lever, Kind::Radio, Kind::Treat, Kind::Other,
    ]
    .into_iter()
    .enumerate()
    {
        let id = w.put(kind, 0.4 + 0.24 * k as f32, 0.5 + 0.15 * k as f32);
        let look = w.thing(id).unwrap().look();
        assert!(look.iter().all(|v| (0.0..=1.0).contains(v)), "{}: {look:?}", kind.name());
    }
    let hollow = |kind| w.things().iter().find(|t| t.kind == kind).unwrap().look()[6];
    assert!(hollow(Kind::Box) > 0.7 && hollow(Kind::Bowl) > 0.3 && hollow(Kind::Block) == 0.0);
    let looks: Vec<[f32; 8]> = (0..3)
        .map(|v| {
            let id = w.add(AddThing::new(Kind::Food, 3.5, 0.4 + 0.2 * v as f32).variety(v)).unwrap();
            w.thing(id).unwrap().look()
        })
        .collect();
    assert!(looks[0] != looks[1] && looks[1] != looks[2] && looks[0] != looks[2], "each food has its own look");
}

fn check_senses(s: &Senses, at: usize) {
    assert_eq!(s.rays.len(), 16);
    assert_eq!(s.touch.len(), 12);
    assert_eq!(s.body.len(), 16);
    assert_eq!(s.needs.len(), 20);
    assert_eq!(s.since.len(), 24);
    let flat = s.flat();
    assert_eq!(flat.len(), 88);
    for (i, v) in flat.iter().enumerate() {
        assert!(v.is_finite() && (0.0..=1.0).contains(v), "moment {at}: sense value {i} is {v}");
    }
    for t in &s.seen {
        for v in t.look {
            assert!(v.is_finite() && (0.0..=1.0).contains(&v), "moment {at}: look reading {v} of thing {}", t.id);
        }
        assert!(t.distance.is_finite() && t.distance >= 0.0 && t.distance <= 5.0);
        assert!(t.bearing.is_finite() && t.bearing.abs() <= PI + 1e-4);
        assert!(t.place.iter().all(|v| v.is_finite()));
    }
    for row in s.lit {
        let _ = row; // 32 cells fill the word
    }
    for v in [s.pay.meal, s.pay.treat, s.pay.stroke, s.pay.sleep, s.pay.hit] {
        assert!(v.is_finite());
    }
    assert!(s.pay.hit <= 0.0 && s.pay.sleep >= 0.0 && s.pay.treat >= 0.0 && s.pay.stroke >= 0.0);
    assert!(s.raw_needs.iter().all(|v| (0.0..=1.0).contains(v)));
}

/// Drives a room for `moments` with random answers and random player messages.
fn random_life(w: &mut World, seed: u64, moments: usize, mut each: impl FnMut(&mut World, &Senses, usize)) {
    let mut rng = Rng::new(seed);
    let mut answers = STAY;
    for k in 0..moments {
        if rng.below(4) == 0 {
            answers = [
                rng.below(3) as u8,
                rng.below(3) as u8,
                (rng.below(8) == 0) as u8,
                rng.below(3) as u8,
                (rng.below(10) == 0) as u8,
                (rng.below(12) == 0) as u8,
            ];
        }
        w.act(answers);
        if rng.below(6) == 0 {
            w.set_head(rng.range(-2.0, 2.0));
        }
        match rng.below(400) {
            0 => {
                w.message("{\"treat\": {}}");
            }
            1 => {
                w.message("{\"stroke\": {}}");
            }
            2..=5 => {
                let (x, y, z) = (rng.range(-0.5, 4.5), rng.range(0.0, 1.5), rng.range(-0.5, 3.7));
                let down = rng.below(2) == 0;
                w.message(&format!("{{\"hand\": {{\"pos\": [{x}, {y}, {z}], \"down\": {down}}}}}"));
            }
            6 => {
                w.message("{\"hand\": null}");
            }
            7 => {
                let (x, z) = (rng.range(0.0, 4.0), rng.range(0.0, 3.2));
                w.message(&format!("{{\"light\": {{\"at\": [{x}, {z}]}}}}"));
            }
            8 => {
                let kind = mochi_world::KIND_NAMES[rng.below(16) as usize];
                let (x, y, z) = (rng.range(0.0, 4.0), rng.range(0.0, 1.0), rng.range(0.0, 3.2));
                w.message(&format!("{{\"add\": {{\"kind\": \"{kind}\", \"pos\": [{x}, {y}, {z}]}}}}"));
            }
            9 => {
                if let Some(t) = w.things().first() {
                    let id = t.id;
                    let (x, z) = (rng.range(0.0, 4.0), rng.range(0.0, 3.2));
                    w.message(&format!("{{\"move\": {{\"id\": {id}, \"pos\": [{x}, 0.5, {z}]}}}}"));
                }
            }
            10 => {
                let n = w.things().len();
                if n > 12 {
                    let id = w.things()[rng.below(n as u32) as usize].id;
                    w.message(&format!("{{\"remove\": {{\"id\": {id}}}}}"));
                }
            }
            11 => {
                w.message("{\"heard\": {\"code\": [0.1, 0.2]}}");
            }
            _ => {}
        }
        if rng.below(5) == 0 {
            w.curiosity(rng.range(0.0, 0.5));
        }
        let s = w.moment();
        each(w, &s, k);
    }
}

#[test]
fn the_senses_keep_their_widths_and_ranges_over_a_random_life_of_ten_minutes() {
    let mut w = World::furnished(11, 0.7);
    w.play(Some(5));
    w.set_day(40.0);
    let (mut events, mut paid, mut seen_most) = (0usize, 0.0f32, 0usize);
    random_life(&mut w, 99, 6000, |w, s, k| {
        check_senses(s, k);
        events += s.events.len();
        paid += s.pay.total().abs();
        seen_most = seen_most.max(s.seen.len());
        let m = w.mochi();
        assert!(m.pos.iter().all(|v| v.is_finite()));
        assert!(m.pos[0] > 0.0 && m.pos[0] < 4.0 && m.pos[2] > 0.0 && m.pos[2] < 3.2 && m.pos[1] > 0.0 && m.pos[1] < 1.2, "moment {k}: Mochi left the room: {:?}", m.pos);
        if k % 200 == 0 {
            let scene: serde_json::Value = serde_json::from_str(&w.scene_json()).expect("the scene is JSON");
            assert!(scene["t"].as_f64().unwrap() > 0.0);
            assert_eq!(scene["mochi"]["needs"].as_array().unwrap().len(), 5);
            for t in scene["things"].as_array().unwrap() {
                assert_eq!(t["look"].as_array().unwrap().len(), 8);
                assert_eq!(t["scale"].as_array().unwrap().len(), 3);
                assert_eq!(t["quat"].as_array().unwrap().len(), 4);
            }
        }
    });
    assert!(close(w.time(), 600.0, 0.01), "ten minutes passed: {}", w.time());
    assert!(events > 20, "things happened: {events} events");
    assert!(paid > 1.0, "something was paid: {paid}");
    assert!(seen_most >= 3, "things were seen");
    for t in w.things() {
        let (p, _) = w.pose(t.id).unwrap();
        assert!(p.iter().all(|v| v.is_finite()) && p[0] > -0.1 && p[0] < 4.1 && p[2] > -0.1 && p[2] < 3.3, "thing {} at {p:?}", t.id);
    }
}

#[test]
fn the_same_seed_and_inputs_give_the_same_scene_hash() {
    let life = |seed: u64| {
        let mut w = World::furnished(seed, 0.5);
        w.play(Some(9));
        random_life(&mut w, 1234, 600, |_, _, _| {});
        (w.hash(), w.scene_json())
    };
    let (h1, s1) = life(42);
    let (h2, s2) = life(42);
    assert_eq!(h1, h2, "the same seed and inputs give the same state hash");
    assert_eq!(s1, s2, "and the same scene");
    let (h3, _) = life(43);
    assert_ne!(h1, h3, "another seed gives another room");
}

#[test]
fn save_then_load_gives_the_same_room() {
    let mut w = World::furnished(77, 0.8);
    w.play(Some(3));
    w.set_day(20.0);
    random_life(&mut w, 5, 300, |_, _, _| {});
    // Carry something if a block lies in the room.
    w.message("{\"hand\": {\"pos\": [1.0, 0.5, 1.0], \"down\": false, \"treat\": true}}");
    w.message("{\"light\": {\"at\": [3.0, 2.0]}}");
    run(&mut w, STAY, 2);

    let text = w.save();
    assert!(text.len() < 20_000, "the save is compact: {} bytes", text.len());
    assert!(!text.contains("rapier") && !text.contains("islands"), "the save is the room's own description");
    let mut l = World::load(&text).expect("the save loads");

    assert_eq!(l.things().len(), w.things().len());
    assert!(w.things().len() >= 8);
    for (a, b) in w.things().iter().zip(l.things()) {
        assert_eq!((a.id, a.kind, a.form, a.held), (b.id, b.kind, b.form, b.held));
        assert_eq!(a.look(), b.look());
        assert_eq!((a.state, a.scale, a.mass, a.taste), (b.state, b.scale, b.mass, b.taste));
        let (pa, qa) = w.pose(a.id).unwrap();
        let (pb, qb) = l.pose(b.id).unwrap();
        for i in 0..3 {
            assert!((pa[i] - pb[i]).abs() < 1e-3, "thing {} moved {} m", a.id, (pa[i] - pb[i]).abs());
        }
        for i in 0..4 {
            assert!((qa[i] - qb[i]).abs() < 1e-3);
        }
    }
    let (ma, mb) = (w.mochi(), l.mochi());
    for i in 0..3 {
        assert!((ma.pos[i] - mb.pos[i]).abs() < 1e-3);
    }
    assert!(wrap(ma.heading - mb.heading).abs() < 1e-3);
    assert_eq!((ma.lying, ma.carried, ma.head), (mb.lying, mb.carried, mb.head));
    assert_eq!(w.needs(), l.needs(), "the needs are the same");
    assert_eq!(w.since(), l.since());
    assert_eq!((w.time(), w.day(), w.answers(), w.playing()), (l.time(), l.day(), l.answers(), l.playing()));
    assert_eq!(w.light(), l.light());
    let (ha, hb) = (w.hand().unwrap(), l.hand().unwrap());
    assert_eq!((ha.pos, ha.down, ha.treat), (hb.pos, hb.down, hb.treat));

    // A new thing gets an id that no saved thing has.
    let fresh = l.put(Kind::Ball, 2.0, 1.0);
    assert!(w.things().iter().all(|t| t.id != fresh));
    l.remove(fresh);

    // The loaded room goes on: both rooms run the same answers and stay near each other.
    for _ in 0..50 {
        w.act(AHEAD);
        l.act(AHEAD);
        let (sa, sb) = (w.moment(), l.moment());
        check_senses(&sb, 0);
        let _ = sa;
    }
    let (ma, mb) = (w.mochi(), l.mochi());
    let apart = ((ma.pos[0] - mb.pos[0]).powi(2) + (ma.pos[2] - mb.pos[2]).powi(2)).sqrt();
    assert!(apart < 0.5, "five seconds on, the two rooms have Mochi {apart} m apart");

    // A broken save is refused.
    assert!(World::load("{").is_err());
    assert!(World::load("{\"version\": 9}").is_err());
}

#[test]
fn a_save_carries_a_thing_in_the_mouth() {
    let mut w = World::new(30);
    let block = w.put(Kind::Block, 2.0, 1.82);
    run(&mut w, STAY, 3);
    run(&mut w, TAKE, 1);
    assert_eq!(w.mochi().carried, Some(block));
    let mut l = World::load(&w.save()).unwrap();
    assert_eq!(l.mochi().carried, Some(block));
    assert!(l.thing(block).unwrap().held);
    run(&mut l, LET_GO, 1);
    run(&mut l, STAY, 15);
    assert!(close(l.pose(block).unwrap().0[1], 0.05, 0.01), "the loaded room drops the block to the floor");
}

#[test]
fn messages_answer_and_refuse() {
    let mut w = World::new(31);
    let answer: serde_json::Value = serde_json::from_str(&w.message("{\"add\": {\"kind\": \"ball\", \"pos\": [1.0, 0.0, 2.0]}}")).unwrap();
    let id = answer["id"].as_u64().expect("add answers with the id") as u32;
    assert_eq!(w.thing(id).unwrap().kind, Kind::Ball);
    let (p, _) = w.pose(id).unwrap();
    assert!(close(p[0], 1.0, 1e-4) && close(p[2], 2.0, 1e-4) && close(p[1], 0.07, 0.005), "the ball lies on the floor at {p:?}");

    // The second form of a line, a look and a scale.
    let line = "{\"type\": \"add\", \"kind\": \"other\", \"pos\": [3.0, 1.0], \"scale\": [0.3, 0.1, 0.2], \"look\": [0.9, 0.5, 0.4, 0.3, 0.2, 0.1, 0.0, 1.0]}";
    let answer: serde_json::Value = serde_json::from_str(&w.message(line)).unwrap();
    let other = answer["id"].as_u64().unwrap() as u32;
    let t = w.thing(other).unwrap();
    assert_eq!(t.scale, [0.3, 0.1, 0.2]);
    assert_eq!(t.look(), [0.9, 0.5, 0.4, 0.3, 0.2, 0.1, 0.0, 1.0], "the player's look of an `other` is kept");

    assert!(w.message(&format!("{{\"move\": {{\"id\": {id}, \"pos\": [3.0, 0.07, 2.5]}}}}")).contains("ok"));
    let (p, _) = w.pose(id).unwrap();
    assert!(close(p[0], 3.0, 1e-4) && close(p[2], 2.5, 1e-4));
    assert!(w.message(&format!("{{\"remove\": {{\"id\": {id}}}}}")).contains("ok"));
    assert!(w.thing(id).is_none());
    assert!(w.message(&format!("{{\"remove\": {{\"id\": {id}}}}}")).contains("error"));

    assert!(w.message("{\"light\": {\"at\": [1.5, 2.5]}}").contains("ok"));
    assert_eq!(w.light(), Some([1.5, 2.5]));
    w.message("{\"light\": {\"at\": null}}");
    assert_eq!(w.light(), None);

    w.message("{\"hand\": {\"pos\": [9.0, 9.0, 9.0], \"down\": true}}");
    let h = w.hand().unwrap();
    assert!(h.pos[0] < 4.0 && h.pos[1] < 1.2 && h.pos[2] < 3.2, "the hand stays in the room");
    let scene: serde_json::Value = serde_json::from_str(&w.scene_json()).unwrap();
    assert_eq!(scene["hand"]["down"], true);
    assert!(scene["light"].is_null());

    for bad in ["", "[]", "{\"add\": {\"kind\": \"dragon\", \"pos\": [1, 1]}}", "{\"add\": {\"kind\": \"ball\"}}", "{\"fly\": {}}", "{\"move\": {\"id\": 99999, \"pos\": [1, 1]}}"] {
        assert!(w.message(bad).contains("error"), "{bad} is refused");
    }
    // The room holds at most 64 things.
    let mut w = World::new(31);
    let mut last = String::new();
    for k in 0..70 {
        last = w.message(&format!("{{\"add\": {{\"kind\": \"food\", \"pos\": [{}, {}]}}}}", 0.2 + 0.05 * k as f32, 1.0));
    }
    assert!(last.contains("error"));
    assert_eq!(w.things().len(), 64);
}

#[test]
fn the_hand_pushes_things() {
    let mut w = World::new(32);
    let block = w.put(Kind::Block, 1.0, 1.0);
    w.message("{\"hand\": {\"pos\": [0.6, 0.06, 1.0], \"down\": true}}");
    run(&mut w, STAY, 2);
    for k in 0..20 {
        let x = 0.6 + 0.04 * k as f32;
        w.message(&format!("{{\"hand\": {{\"pos\": [{x}, 0.06, 1.0], \"down\": true}}}}"));
        w.moment();
    }
    let (p, _) = w.pose(block).unwrap();
    assert!(p[0] > 1.3, "the hand pushed the block to x = {}", p[0]);
    // The hand near lowers loneliness; far away it does not.
    let mut near = World::new(32);
    near.set_needs([0.0, 0.0, 0.0, 0.5, 0.0]);
    near.message("{\"hand\": {\"pos\": [2.3, 0.4, 1.6], \"down\": false}}");
    run(&mut near, STAY, 50);
    assert!(close(0.5 - near.needs()[3], 0.02 * 5.0, 0.01), "five seconds of company lower loneliness by {}", 0.5 - near.needs()[3]);
}

#[test]
fn furnished_rooms_vary_with_the_seed_and_hold_a_bowl_food_and_a_bed() {
    let mut kinds_seen = std::collections::HashSet::new();
    let mut sizes = Vec::new();
    for seed in 0..12u64 {
        let w = World::furnished(seed, 0.6);
        assert_eq!(count(&w, Kind::Bowl), 1, "seed {seed}: one bowl");
        assert_eq!(count(&w, Kind::Bed), 1, "seed {seed}: one bed");
        assert!(count(&w, Kind::Food) >= 3, "seed {seed}: food");
        let toys = w.things().iter().filter(|t| !matches!(t.kind, Kind::Bowl | Kind::Bed | Kind::Food)).count();
        assert!((3..=10).contains(&toys), "seed {seed}: {toys} toys");
        sizes.push(w.things().len());
        // Nothing overlaps: every pair of large things keeps its distance.
        let places: Vec<_> = w
            .things()
            .iter()
            .filter(|t| t.kind != Kind::Food)
            .map(|t| (w.pose(t.id).unwrap().0, t.form.floor_radius(t.scale)))
            .collect();
        for (a, (pa, ra)) in places.iter().enumerate() {
            assert!(pa[0] > *ra && pa[0] < 4.0 - ra && pa[2] > *ra && pa[2] < 3.2 - ra, "seed {seed}: a thing in the wall");
            for (pb, rb) in places.iter().skip(a + 1) {
                let d = ((pa[0] - pb[0]).powi(2) + (pa[2] - pb[2]).powi(2)).sqrt();
                assert!(d >= ra + rb, "seed {seed}: two things overlap");
            }
        }
        for t in w.things() {
            kinds_seen.insert(t.kind);
        }
        // The same seed gives the same room.
        assert_eq!(World::furnished(seed, 0.6).hash(), w.hash());
    }
    assert!(kinds_seen.len() >= 11, "the rooms hold {} kinds", kinds_seen.len());
    assert!(sizes.iter().any(|n| *n != sizes[0]), "the rooms differ in size");
    let mean = sizes.iter().sum::<usize>() as f32 / sizes.len() as f32;
    assert!(mean > 10.0 && mean < 18.0, "a room holds about 15 things: {mean}");
    assert!(World::furnished(1, 0.0).things().len() < World::furnished(1, 1.0).things().len());

    // The food stays in the bowl once the room has settled.
    let mut w = World::furnished(3, 0.2);
    w.place_mochi(0.3, 0.3, 0.0);
    run(&mut w, STAY, 30);
    let bowl = w.things().iter().find(|t| t.kind == Kind::Bowl).unwrap().id;
    let (bp, _) = w.pose(bowl).unwrap();
    let inside = w
        .things()
        .iter()
        .filter(|t| t.kind == Kind::Food)
        .filter(|t| {
            let (p, _) = w.pose(t.id).unwrap();
            ((p[0] - bp[0]).powi(2) + (p[2] - bp[2]).powi(2)).sqrt() < 0.1
        })
        .count();
    assert!(inside >= 3, "{inside} pieces lie in the bowl");
}

#[test]
fn the_scripted_player_moves_hand_light_and_toys_and_never_mochi() {
    let mut w = World::furnished(21, 0.3);
    w.play(Some(8));
    let start = w.mochi();
    let hunger_at_start = w.needs()[0];
    let things_at_start = w.things().len();
    let (mut light, mut hand, mut stroked, mut treat_offered) = (0, 0, 0.0, false);
    let mut far = 0.0f32;
    for _ in 0..3000 {
        // Five minutes with every answer at rest.
        let s = run(&mut w, STAY, 1).pop().unwrap();
        light += w.light().is_some() as usize;
        hand += w.hand().is_some() as usize;
        treat_offered |= w.hand().map(|h| h.treat).unwrap_or(false);
        stroked += s.pay.stroke;
        let m = w.mochi();
        far = far.max(((m.pos[0] - start.pos[0]).powi(2) + (m.pos[2] - start.pos[2]).powi(2)).sqrt());
    }
    assert!(light > 50, "the light dot was out for {light} moments");
    assert!(hand > 20, "the hand was in the room for {hand} moments");
    assert!(stroked >= 0.3 || treat_offered, "the hand stroked ({stroked}) or offered a treat");
    assert!(w.things().len() > things_at_start, "a toy appeared");
    assert!(far < 0.35, "with every answer at rest Mochi stays where it is: it moved {far} m");
    assert_eq!(w.mochi().carried, None);
    assert!(close(w.needs()[0], hunger_at_start + 1.2 / 3600.0 * 300.0, 1e-3), "nobody fed it");
}

#[test]
fn the_c_abi_gives_the_same_senses() {
    use mochi_world::abi::*;
    unsafe {
        let layout_ptr = world_layout();
        let layout = std::slice::from_raw_parts(layout_ptr, world_buffer_len(layout_ptr)).to_vec();
        world_release(layout_ptr);
        let layout: serde_json::Value = serde_json::from_slice(&layout).unwrap();
        assert_eq!(layout["senses"]["floats"], SENSE_FLOATS);
        let mut at = 0;
        for f in layout["senses"]["fields"].as_array().unwrap() {
            assert_eq!(f["at"], at);
            at += f["width"].as_u64().unwrap();
        }
        assert_eq!(at as usize, SENSE_FLOATS);
        assert_eq!(layout["senses"]["fields"][0]["name"], "rays");
        assert_eq!(layout["kinds"].as_array().unwrap().len(), 16);

        let h = world_furnished(5, 0.5);
        let mut twin = World::furnished(5, 0.5);
        let line = b"{\"add\": {\"kind\": \"ball\", \"pos\": [2.0, 0.0, 2.0]}}";
        let buf = world_buffer(line.len());
        std::ptr::copy_nonoverlapping(line.as_ptr(), buf, line.len());
        let ans = world_message(h, buf, line.len());
        let text = String::from_utf8(std::slice::from_raw_parts(ans, world_buffer_len(ans)).to_vec()).unwrap();
        world_release(ans);
        world_release(buf);
        assert_eq!(text, twin.message(std::str::from_utf8(line).unwrap()));
        assert!(text.contains("id"));

        let mut out = vec![0.0f32; SENSE_FLOATS];
        let mut seen = vec![0.0f32; SEEN_FLOATS * 80];
        let mut lit = vec![0u8; LIT_BYTES];
        let mut events = vec![0.0f32; EVENT_FLOATS * 64];
        let (mut seen_total, mut lit_total) = (0, 0);
        for k in 0..40 {
            let a = [(k % 3) as u8, ((k / 3) % 3) as u8, 0, 2, (k == 20) as u8, 0];
            world_act(h, a[0] as u32, a[1] as u32, a[2] as u32, a[3] as u32, a[4] as u32, a[5] as u32);
            world_set_head(h, 0.4);
            world_curiosity(h, 0.01);
            world_moment(h);
            twin.act(a);
            twin.set_head(0.4);
            twin.curiosity(0.01);
            let s = twin.moment();

            assert_eq!(world_senses(h, out.as_mut_ptr(), out.len()), SENSE_FLOATS);
            assert_eq!(&out[..88], &s.flat()[..]);
            assert_eq!(out[88..93], [s.pay.meal, s.pay.treat, s.pay.stroke, s.pay.sleep, s.pay.hit]);
            assert_eq!(out[93..98], s.raw_needs);
            assert_eq!((out[98], out[99], out[100]), (s.time, s.heading, s.head));
            assert_eq!(out[101] as usize, s.seen.len());
            assert_eq!(out[102] as usize, s.events.len());
            assert_eq!(out[103..106], twin.mochi().pos);

            let n = world_seen(h, seen.as_mut_ptr(), seen.len());
            assert_eq!(n, s.seen.len());
            seen_total += n;
            for (i, t) in s.seen.iter().enumerate() {
                let row = &seen[i * SEEN_FLOATS..(i + 1) * SEEN_FLOATS];
                assert_eq!(row[0] as u32, t.id);
                assert_eq!(row[1] as usize, t.kind.index());
                assert_eq!((row[2], row[3]), (t.place[0], t.place[1]));
                assert_eq!(row[4..12], t.look);
                assert_eq!((row[12], row[13]), (t.distance, t.bearing));
            }
            assert_eq!(world_lit(h, lit.as_mut_ptr(), lit.len()), LIT_BYTES);
            assert_eq!(lit, s.lit_bytes());
            lit_total += lit.iter().map(|b| b.count_ones()).sum::<u32>();
            let n = world_events(h, events.as_mut_ptr(), events.len());
            assert_eq!(n, s.events.len());
            for (i, e) in s.events.iter().enumerate() {
                assert_eq!(events[3 * i] as usize, e.e as usize);
                assert_eq!((events[3 * i + 1] as u32, events[3 * i + 2]), (e.id, e.v));
            }
            if k == 20 {
                assert!(s.events.iter().any(|e| e.e == EventKind::Said), "speaking is an event");
            }
        }
        assert!(seen_total > 0 && lit_total > 0, "{seen_total} things and {lit_total} cells were in view");

        assert_eq!(world_hash(h, 0), twin.hash() as u32);
        assert_eq!(world_hash(h, 1), (twin.hash() >> 32) as u32);

        let scene = world_scene(h);
        let scene_text = String::from_utf8(std::slice::from_raw_parts(scene, world_buffer_len(scene)).to_vec()).unwrap();
        world_release(scene);
        assert_eq!(scene_text, twin.scene_json());

        let save = world_save(h);
        let len = world_buffer_len(save);
        let loaded = world_load(save, len);
        world_release(save);
        assert!(!loaded.is_null());
        assert_eq!(world_hash(loaded, 0), world_hash(h, 0), "a loaded room has the same state");
        world_drop(loaded);
        world_drop(h);
        assert!(world_load(b"nonsense".as_ptr(), 8).is_null());
    }
}

#[test]
fn the_hand_lifts_mochi_carries_it_and_sets_it_down() {
    let mut w = World::new(31);
    run(&mut w, STAY, 3);
    let start = w.mochi().pos;
    w.message("{\"lift\": {\"pos\": [2.0, 0.45, 1.6]}}");
    let mut all = run(&mut w, AHEAD, 6);
    assert_eq!(happened(&all, EventKind::Lifted), 1, "the lift is told once");
    let m = w.mochi();
    assert!(m.lifted && !m.on_ground, "it is in the hand");
    assert!(close(m.pos[1], 0.45, 0.03), "its middle is held at 0.45 m: {}", m.pos[1]);
    assert!(
        close(m.pos[0], start[0], 0.02) && close(m.pos[2], start[2], 0.02),
        "a lifted Mochi that answers ahead goes nowhere: {:?}",
        m.pos
    );
    assert_eq!(all.last().unwrap().touch[8], 0.0, "touch reports no ground");

    // Carried across the room: it follows the place the hand gives.
    w.message("{\"lift\": {\"pos\": [3.2, 0.45, 0.8]}}");
    all.extend(run(&mut w, STAY, 10));
    let m = w.mochi();
    assert!(close(m.pos[0], 3.2, 0.03) && close(m.pos[2], 0.8, 0.03), "carried to {:?}", m.pos);
    assert_eq!(happened(&all, EventKind::Lifted), 1, "one lift, however far it is carried");

    // Set down: it comes to the floor where it was held, and nothing hurts.
    w.message("{\"lift\": null}");
    all.extend(run(&mut w, STAY, 12));
    let m = w.mochi();
    assert!(!m.lifted && m.on_ground, "it stands on the floor again");
    assert!(close(m.pos[1], 0.12, 0.01), "at the height of its radius: {}", m.pos[1]);
    assert!(close(m.pos[0], 3.2, 0.03) && close(m.pos[2], 0.8, 0.03), "set down at {:?}", m.pos);
    assert_eq!(happened(&all, EventKind::Hit), 0, "a carry and a set down are no hit");
    assert_eq!(sum_pay(&all).hit, 0.0);
    assert_eq!(w.needs()[4], 0.0, "no pain");

    // On the floor it walks as before.
    let before = w.mochi().pos;
    run(&mut w, AHEAD, 5);
    let after = w.mochi().pos;
    let moved = ((after[0] - before[0]).powi(2) + (after[2] - before[2]).powi(2)).sqrt();
    assert!(moved > 0.1, "it walks {moved} m in half a second");

    // A Mochi that lies gets up as it is lifted.
    let mut w = World::new(31);
    run(&mut w, LIE, 3);
    assert!(w.mochi().lying);
    w.message("{\"lift\": {\"pos\": [2.0, 0.45, 1.6]}}");
    let s = run(&mut w, LIE, 3);
    assert!(!w.mochi().lying, "no one lies in the air");
    assert_eq!(happened(&s, EventKind::Woke), 1);

    // The hand that rides on a lifted Mochi does not stroke it.
    let mut w = World::new(31);
    w.message("{\"lift\": {\"pos\": [2.0, 0.45, 1.6]}}");
    run(&mut w, STAY, 5);
    let mut paid = 0.0;
    for k in 0..20 {
        let x = 2.0 + 0.04 * if (k / 3) % 2 == 0 { 1.0 } else { -1.0 };
        w.message(&format!("{{\"hand\": {{\"pos\": [{x}, 0.66, 1.6], \"down\": true}}}}"));
        paid += w.moment().pay.stroke;
    }
    assert_eq!(paid, 0.0, "a carry is no stroke");

    // A hand that gives no place for two seconds sets Mochi down.
    let mut w = World::new(31);
    w.message("{\"lift\": {\"pos\": [2.0, 0.45, 1.6]}}");
    run(&mut w, STAY, 15);
    assert!(w.mochi().lifted, "held for 1.5 s on one word of the hand");
    let s = run(&mut w, STAY, 15);
    let m = w.mochi();
    assert!(!m.lifted && m.on_ground, "set down after the hand went silent");
    assert_eq!(happened(&s, EventKind::Hit), 0);
}

#[test]
fn a_toy_is_tossed_and_a_poke_works_the_devices() {
    // A tossed ball leaves at the speed given and comes down further on.
    let mut w = World::new(32);
    let ball = w.put(Kind::Ball, 1.0, 1.0);
    run(&mut w, STAY, 3);
    let from = w.pose(ball).unwrap().0;
    let answer = w.message(&format!("{{\"toss\": {{\"id\": {ball}, \"vel\": [2.0, 1.5, 0.0]}}}}"));
    assert!(answer.contains("ok"), "{answer}");
    run(&mut w, STAY, 1);
    let soon = w.pose(ball).unwrap().0;
    assert!(close(soon[0] - from[0], 0.2, 0.04), "0.1 s at 2 m/s: {} m", soon[0] - from[0]);
    assert!(soon[1] > from[1] + 0.05, "it rises: {} m", soon[1] - from[1]);
    run(&mut w, STAY, 15);
    let far = w.pose(ball).unwrap().0;
    assert!(far[0] - from[0] > 0.8, "it lands and rolls on, {} m", far[0] - from[0]);

    // A toss is no faster than TOSS_SPEED.
    let mut w = World::new(32);
    let ball = w.put(Kind::Ball, 0.5, 1.6);
    run(&mut w, STAY, 3);
    let from = w.pose(ball).unwrap().0;
    w.message(&format!("{{\"toss\": {{\"id\": {ball}, \"vel\": [50.0, 0.0, 0.0]}}}}"));
    run(&mut w, STAY, 1);
    let gone = w.pose(ball).unwrap().0[0] - from[0];
    assert!(gone <= TOSS_SPEED * 0.1 + 0.01 && gone > 0.3, "0.1 s at the most speed: {gone} m");
    assert!(w.message("{\"toss\": {\"id\": 99999, \"vel\": [1.0, 0.0, 0.0]}}").contains("error"));

    // The hand throws what the mouth can carry: a ramp stays where it stands.
    let ramp = w.put(Kind::Ramp, 2.5, 1.0);
    run(&mut w, STAY, 3);
    let stood = w.pose(ramp).unwrap().0;
    let answer = w.message(&format!("{{\"toss\": {{\"id\": {ramp}, \"vel\": [3.0, 1.0, 0.0]}}}}"));
    assert!(answer.contains("error"), "{answer}");
    run(&mut w, STAY, 3);
    let stands = w.pose(ramp).unwrap().0;
    assert!(close(stands[0], stood[0], 0.01) && close(stands[2], stood[2], 0.01), "a ramp is not thrown");

    // A ball thrown at Mochi at the most speed is no hit.
    let mut w = World::new(34);
    w.place_mochi(2.0, 1.6, 0.0);
    let ball = w.put(Kind::Ball, 1.2, 1.6);
    run(&mut w, STAY, 3);
    w.message(&format!("{{\"toss\": {{\"id\": {ball}, \"vel\": [5.0, 0.3, 0.0]}}}}"));
    let s = run(&mut w, STAY, 8);
    assert!(s.iter().any(|m| m.touch[..8].iter().any(|&x| x > 0.0)), "the ball reaches the body");
    assert_eq!(happened(&s, EventKind::Hit), 0, "a thrown ball is no hit");
    assert_eq!(w.needs()[4], 0.0, "no pain");

    // A poke: the lever gives one piece and holds its cool-down, the bell rings, the lamp and
    // the radio switch, the mouse runs. A ball takes no notice.
    let mut w = World::new(33);
    w.place_mochi(0.5, 0.5, 0.0);
    let lever = w.put(Kind::Lever, 2.0, 2.0);
    let bell = w.put(Kind::Bell, 3.0, 2.0);
    let lamp = w.put(Kind::Lamp, 3.0, 1.0);
    let radio = w.put(Kind::Radio, 1.0, 2.5);
    let mouse = w.put(Kind::Mouse, 2.0, 0.8);
    let ball = w.put(Kind::Ball, 1.5, 1.5);
    run(&mut w, STAY, 5);
    let poke = |w: &mut World, id: u32| w.message(&format!("{{\"poke\": {{\"id\": {id}}}}}"));
    assert!(poke(&mut w, lever).contains("ok"));
    assert!(poke(&mut w, lever).contains("ok"));
    let s = run(&mut w, STAY, 2);
    assert_eq!(happened(&s, EventKind::Pressed), 1, "one press inside the cool-down");
    assert_eq!(count(&w, Kind::Food), 1, "one piece drops");
    poke(&mut w, bell);
    poke(&mut w, lamp);
    poke(&mut w, radio);
    poke(&mut w, mouse);
    poke(&mut w, ball);
    let s = run(&mut w, STAY, 2);
    assert_eq!(happened(&s, EventKind::Rang), 1, "the bell rings");
    assert_eq!(happened(&s, EventKind::Switched), 2, "the lamp and the radio switch");
    assert_eq!(w.thing(lamp).unwrap().state, 1.0);
    assert_eq!(w.thing(radio).unwrap().state, 1.0);
    assert_eq!(happened(&s, EventKind::Ran), 1, "the mouse runs");
    assert_eq!(w.thing(mouse).unwrap().state, 1.0);
    assert!(poke(&mut w, 99999).contains("error"), "no thing has that id");
}

/// The bell carried along x by `move`s, one per physics step, to `x(step)`. Gives the rings
/// with the step each came at.
fn carry_bell(w: &mut World, bell: u32, steps: usize, x: impl Fn(usize) -> f32) -> Vec<(usize, f32)> {
    let mut rings = Vec::new();
    for i in 0..steps {
        let answer = w.message(&format!("{{\"move\": {{\"id\": {bell}, \"pos\": [{}, 0.04, 1.6]}}}}", x(i)));
        assert!(answer.contains("ok"), "{answer}");
        w.step();
        for e in w.senses().events {
            if e.e == EventKind::Rang {
                assert_eq!(e.id, bell);
                rings.push((i, e.v));
            }
        }
    }
    rings
}

#[test]
fn a_bell_shaken_in_the_hand_rings() {
    // A shake of 6 cm at 4 turns a second: the fastest speed is 2 pi 4 0.06 = 1.51 m/s, and
    // the hand turns back 8 times a second.
    let mut w = World::new(40);
    w.place_mochi(0.5, 0.5, 0.0);
    let bell = w.put(Kind::Bell, 2.0, 1.6);
    run(&mut w, STAY, 3);
    w.senses();
    let dt = 1.0 / 60.0;
    let shake = |i: usize| 2.0 + 0.06 * (2.0 * PI * 4.0 * i as f32 * dt).sin();
    let rings = carry_bell(&mut w, bell, 120, shake);
    assert!(rings.len() >= 5, "a shake of two seconds rings the bell: {rings:?}");
    for (_, v) in &rings {
        assert!(*v >= SHAKE_SPEED && close(*v, 1.51, 0.12), "the ring carries the stroke's speed: {v}");
    }

    // The bell's 0.3 s limits the rate: 8 turns a second ring at most once in 18 steps.
    for pair in rings.windows(2) {
        assert!(pair[1].0 - pair[0].0 >= 18, "two rings 0.3 s apart at least: {rings:?}");
    }
    assert!(rings.len() <= 7, "at most one ring in 0.3 s over 2 s: {}", rings.len());

    // A faster shake (8 turns a second, 16 turns back) rings no more often.
    let shake = |i: usize| 2.0 + 0.05 * (2.0 * PI * 8.0 * i as f32 * dt).sin();
    let rings = carry_bell(&mut w, bell, 120, shake);
    assert!(rings.len() >= 5 && rings.len() <= 7, "{rings:?}");
    for pair in rings.windows(2) {
        assert!(pair[1].0 - pair[0].0 >= 18, "{rings:?}");
    }
}

#[test]
fn a_slow_carry_of_the_bell_rings_nothing() {
    let mut w = World::new(41);
    w.place_mochi(0.5, 0.5, 0.0);
    let bell = w.put(Kind::Bell, 1.0, 1.6);
    run(&mut w, STAY, 3);
    w.senses();
    let dt = 1.0 / 60.0;
    // Across the room at 0.4 m/s and back again at the same speed.
    let rings = carry_bell(&mut w, bell, 240, |i| {
        let t = i as f32 * dt;
        if t < 2.0 { 1.0 + 0.4 * t } else { 1.8 - 0.4 * (t - 2.0) }
    });
    assert!(rings.is_empty(), "a carry that turns back slowly is no shake: {rings:?}");
    run(&mut w, STAY, 10);
    w.senses();
    // A slow wiggle: 5 cm at one turn a second, 0.31 m/s at the most.
    let rings = carry_bell(&mut w, bell, 180, |i| 1.5 + 0.05 * (2.0 * PI * i as f32 * dt).sin());
    assert!(rings.is_empty(), "a slow wiggle is no shake: {rings:?}");
    run(&mut w, STAY, 10);
    w.senses();
    // A twitch of 2 cm at every step is fast (1.2 m/s) but shorter than a stroke of a shake.
    let rings = carry_bell(&mut w, bell, 60, |i| 1.5 + 0.02 * (i % 2) as f32);
    assert!(rings.is_empty(), "a twitch of the pointer is no shake: {rings:?}");
    // Carries with a pause of a second between them are separate: no turn is read across it.
    carry_bell(&mut w, bell, 20, |i| 1.5 + 0.02 * i as f32);
    run(&mut w, STAY, 10);
    w.senses();
    let rings = carry_bell(&mut w, bell, 20, |i| 1.9 - 0.02 * i as f32);
    assert!(rings.is_empty(), "a new carry in the other way is no turn: {rings:?}");
}

fn ball_on_a_string(w: &mut World, x: f32, z: f32) -> u32 {
    let answer = w.message(&format!("{{\"add\": {{\"kind\": \"ball\", \"pos\": [{x}, 0.0, {z}], \"string\": true}}}}"));
    let v: serde_json::Value = serde_json::from_str(&answer).unwrap();
    v["id"].as_u64().unwrap_or_else(|| panic!("{answer}")) as u32
}

fn swing(w: &mut World, id: u32, pos: [f32; 3]) -> String {
    w.message(&format!("{{\"swing\": {{\"id\": {id}, \"pos\": [{}, {}, {}]}}}}", pos[0], pos[1], pos[2]))
}

/// The hand holds the string at `pos` for `steps` physics steps, saying so every step.
fn hold_string(w: &mut World, id: u32, pos: [f32; 3], steps: usize, mut each: impl FnMut(&World)) {
    for _ in 0..steps {
        assert!(swing(w, id, pos).contains("ok"));
        w.step();
        each(w);
    }
}

fn gap(a: [f32; 3], b: [f32; 3]) -> f32 {
    speed([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}

#[test]
fn a_ball_on_a_string_hangs_below_the_hand() {
    let mut w = World::new(42);
    w.place_mochi(0.5, 0.5, 0.0);
    let ball = ball_on_a_string(&mut w, 2.0, 1.4);
    let (end, held) = w.string_end(ball).unwrap();
    assert!(!held && close(end[1], STRING_REST, 1e-6), "the end lies on the floor: {end:?}");
    assert!(close(gap(end, w.pose(ball).unwrap().0), 0.8 * STRING_LENGTH, 0.02), "beside the ball");
    let scene = w.scene_json();
    assert!(scene.contains("\"tether\":[") && scene.contains("\"string\":0.35"), "{scene}");
    assert!(scene.contains("\"kind\":\"ball\""), "the senses and the page see a ball");

    // Held at 0.55 m, the ball's middle hangs a string and a radius below the hand.
    let hold = [2.0, 0.55, 1.4];
    let reach = STRING_LENGTH + 0.07;
    let mut longest: f32 = 0.0;
    hold_string(&mut w, ball, hold, 360, |w| {
        let (end, _) = w.string_end(ball).unwrap();
        longest = longest.max(gap(end, w.pose(ball).unwrap().0));
    });
    let (end, held) = w.string_end(ball).unwrap();
    let p = w.pose(ball).unwrap().0;
    assert!(held && gap(end, hold) < 1e-3, "the end is in the hand: {end:?}");
    assert!(longest <= reach + 0.01, "the string never stretches: {longest} m");
    assert!(close(p[0], hold[0], 0.02) && close(p[2], hold[2], 0.02), "it hangs straight down: {p:?}");
    assert!(close(p[1], hold[1] - reach, 0.02), "a string below the hand: {} m", p[1]);
    assert!(p[1] > 0.07 + 0.03, "off the floor");
    assert!(speed(w.velocity(ball).unwrap()) < 0.05, "and at rest");
    assert_eq!(w.physics_counts().1, 1, "one rope while it is held");
}

#[test]
fn a_swing_of_the_hand_swings_the_ball() {
    let mut w = World::new(43);
    w.place_mochi(0.5, 0.5, 0.0);
    let ball = ball_on_a_string(&mut w, 1.8, 1.4);
    hold_string(&mut w, ball, [1.8, 0.55, 1.6], 300, |_| {});
    // The hand moves 0.4 m to the right and stays there.
    let mut xs = Vec::new();
    let mut arrived = None;
    hold_string(&mut w, ball, [2.2, 0.55, 1.6], 240, |w| {
        let (end, _) = w.string_end(ball).unwrap();
        xs.push(w.pose(ball).unwrap().0[0]);
        if arrived.is_none() && end[0] > 2.199 {
            arrived = Some((xs.len() - 1, end[0]));
        }
    });
    let (at, _) = arrived.expect("the hand arrives");
    assert!(xs[at] < 2.2 - 0.1, "the ball lags behind the hand: {} m when the hand arrives", xs[at]);
    let most = xs.iter().cloned().fold(f32::MIN, f32::max);
    assert!(most > 2.2 + 0.05, "it swings past the hand: {most} m");
    let next_low = xs[xs.iter().position(|&x| x == most).unwrap()..].iter().cloned().fold(f32::MAX, f32::min);
    assert!(next_low < 2.2 - 0.02, "and back: {next_low} m");
    let late = &xs[xs.len() - 30..];
    let swing_late = late.iter().cloned().fold(f32::MIN, f32::max) - late.iter().cloned().fold(f32::MAX, f32::min);
    assert!(swing_late < most - next_low, "the swing dies down: {swing_late} m");
}

#[test]
fn a_string_let_go_lies_on_the_floor() {
    let mut w = World::new(44);
    w.place_mochi(0.5, 0.5, 0.0);
    let ball = ball_on_a_string(&mut w, 2.0, 1.4);
    hold_string(&mut w, ball, [2.0, 0.55, 1.6], 120, |_| {});
    assert!(w.message(&format!("{{\"swing\": {{\"id\": {ball}, \"pos\": null}}}}")).contains("ok"));
    run(&mut w, STAY, 20);
    let (end, held) = w.string_end(ball).unwrap();
    let p = w.pose(ball).unwrap().0;
    assert!(!held && end[1] == STRING_REST, "the end lies on the floor: {end:?}");
    assert!(close(p[1], 0.07, 0.01), "the ball lies on the floor: {p:?}");
    assert!(gap(end, p) <= STRING_LENGTH + 0.07 + 0.01, "within a string of the ball");
    assert_eq!(w.physics_counts().1, 0, "no rope while nobody holds the string");
    let lies = end;
    run(&mut w, STAY, 10);
    assert_eq!(w.string_end(ball).unwrap().0, lies, "and stays there");

    // A ball thrown away pulls the end along behind it and is not held back.
    w.message(&format!("{{\"toss\": {{\"id\": {ball}, \"vel\": [3.0, 0.5, 0.0]}}}}"));
    let mut longest: f32 = 0.0;
    for _ in 0..30 {
        w.step();
        let (end, _) = w.string_end(ball).unwrap();
        longest = longest.max(gap(end, w.pose(ball).unwrap().0));
    }
    let p = w.pose(ball).unwrap().0;
    assert!(p[0] > 2.8, "the ball flies on: {p:?}");
    assert!(longest <= STRING_LENGTH + 0.07 + 0.06, "the end follows: {longest} m");

    // A hand that says nothing for two seconds lets go.
    hold_string(&mut w, ball, [3.0, 0.55, 1.6], 30, |_| {});
    for _ in 0..SWING_HOLD + 2 {
        w.step();
    }
    assert!(!w.string_end(ball).unwrap().1, "a silent hand lets go");

    // Carried by `move`, the ball leaves the string to the floor.
    hold_string(&mut w, ball, [3.0, 0.55, 1.6], 30, |_| {});
    w.message(&format!("{{\"move\": {{\"id\": {ball}, \"pos\": [1.0, 0.07, 1.0]}}}}"));
    run(&mut w, STAY, 10);
    let (end, held) = w.string_end(ball).unwrap();
    assert!(!held && end[1] == STRING_REST, "a move lets go of the string");
    assert!(gap(end, w.pose(ball).unwrap().0) <= STRING_LENGTH + 0.07 + 0.01, "the end comes along: {end:?}");
}

#[test]
fn mochi_takes_the_ball_from_the_string() {
    // The ball hangs in front of Mochi; Mochi takes it and the hand lets go of the string.
    let mut w = World::new(45);
    w.place_mochi(1.75, 1.6, EAST);
    let ball = ball_on_a_string(&mut w, 2.0, 1.4);
    hold_string(&mut w, ball, [2.0, 0.55, 1.6], 240, |_| {});
    w.act(TAKE);
    let mut took = false;
    for _ in 0..30 {
        assert!(swing(&mut w, ball, [2.0, 0.55, 1.6]).contains("ok") || took);
        w.step();
        took |= w.senses().events.iter().any(|e| e.e == EventKind::Took && e.id == ball);
        if took {
            break;
        }
    }
    assert!(took, "Mochi takes the hanging ball");
    assert_eq!(w.mochi().carried, Some(ball));
    assert!(!w.string_end(ball).unwrap().1, "the hand lets go of the string");
    assert!(swing(&mut w, ball, [2.0, 0.55, 1.6]).contains("error"), "a ball in the mouth is not swung");
    // Mochi carries it away; the string trails on the floor.
    run(&mut w, [1, 0, 0, 1, 0, 0], 8);
    run(&mut w, [2, 1, 0, 1, 0, 0], 15);
    let (end, _) = w.string_end(ball).unwrap();
    assert!(end[1] == STRING_REST, "the end lies on the floor");
    assert!(gap(end, w.pose(ball).unwrap().0) <= STRING_LENGTH + 0.07 + 0.03, "and trails behind: {end:?}");
    run(&mut w, LET_GO, 3);
    assert_eq!(w.mochi().carried, None);
    assert!(swing(&mut w, ball, [2.0, 0.55, 1.6]).contains("ok"), "let go, it is swung again");
}

#[test]
fn removing_a_ball_on_a_string_removes_both() {
    let mut w = World::new(46);
    let before = w.physics_counts();
    let ball = ball_on_a_string(&mut w, 2.0, 1.4);
    hold_string(&mut w, ball, [2.0, 0.55, 1.6], 30, |_| {});
    assert_eq!(w.physics_counts(), (before.0 + 2, before.1 + 1), "a ball, its string's end and a rope");
    assert!(w.message(&format!("{{\"remove\": {{\"id\": {ball}}}}}")).contains("ok"));
    assert_eq!(w.physics_counts(), before, "all three go");
    assert!(w.thing(ball).is_none() && w.string_end(ball).is_none());
    assert!(!w.scene_json().contains("tether"));
    run(&mut w, STAY, 3);

    // The messages refuse what is not a ball on a string.
    let block = w.put(Kind::Block, 1.0, 1.0);
    let plain = w.put(Kind::Ball, 1.5, 1.0);
    assert!(w.message("{\"add\": {\"kind\": \"block\", \"pos\": [1.0, 0.0, 2.0], \"string\": true}}").contains("error"));
    assert!(swing(&mut w, block, [1.0, 0.5, 1.0]).contains("error"));
    assert!(swing(&mut w, plain, [1.0, 0.5, 1.0]).contains("error"));
    assert!(w.message("{\"swing\": {\"id\": 99999, \"pos\": null}}").contains("error"));
    let long = w.message("{\"add\": {\"kind\": \"ball\", \"pos\": [3.0, 0.0, 2.0], \"string\": true, \"length\": 0.6}}");
    assert!(long.contains("id"), "{long}");
}

#[test]
fn a_ball_on_a_string_is_saved_and_runs_the_same_twice() {
    let life = || {
        let mut w = World::new(47);
        w.place_mochi(0.5, 0.5, 0.0);
        let ball = ball_on_a_string(&mut w, 2.0, 1.4);
        for i in 0..200 {
            let x = 2.0 + 0.3 * (i as f32 * 0.08).sin();
            swing(&mut w, ball, [x, 0.55, 1.6]);
            w.step();
        }
        (w, ball)
    };
    let (mut a, ball) = life();
    let (b, _) = life();
    assert_eq!(a.hash(), b.hash(), "the same swings give the same room");
    let saved = a.save();
    let c = World::load(&saved).unwrap();
    let (end, held) = c.string_end(ball).expect("the string is saved");
    assert!(!held, "a save holds no hand on the string");
    assert_eq!(end, a.string_end(ball).unwrap().0);
}

// ----------------------------------------------------------------- the paw

/// A stock thing of `kind` `distance` m from Mochi's middle at `bearing` (to the left of its
/// heading), on the floor.
fn in_front(w: &mut World, kind: Kind, distance: f32, bearing: f32) -> u32 {
    let m = w.mochi();
    let way = m.heading + bearing;
    w.put(kind, m.pos[0] + distance * way.sin(), m.pos[2] + distance * way.cos())
}

/// One hop: the answer holds for one step, then the body rests for `steps` steps. Gives the
/// events of those steps.
fn hop_once(w: &mut World, steps: usize) -> Vec<Event> {
    w.senses();
    w.act(HOP);
    w.step();
    w.act(STAY);
    for _ in 0..steps {
        w.step();
    }
    w.senses().events
}

fn told(events: &[Event], e: EventKind) -> Vec<(u32, f32)> {
    events.iter().filter(|x| x.e == e).map(|x| (x.id, x.v)).collect()
}

/// The way a thing went over the floor from `from`: its length and its bearing from `heading`.
fn way_from(w: &World, id: u32, from: [f32; 3], heading: f32) -> (f32, f32) {
    let p = w.pose(id).unwrap().0;
    let (dx, dz) = (p[0] - from[0], p[2] - from[2]);
    ((dx * dx + dz * dz).sqrt(), wrap(dx.atan2(dz) - heading))
}

#[test]
fn a_hop_kicks_a_ball_along_the_heading() {
    let sp = spec();
    for (heading, bearing) in [(0.0, 0.0), (EAST, 0.5), (-2.3, -0.6)] {
        let mut w = World::new(40);
        w.place_mochi(2.0, 1.6, heading);
        let ball = in_front(&mut w, Kind::Ball, 0.3, bearing);
        run(&mut w, STAY, 3);
        let from = w.pose(ball).unwrap().0;
        let events = hop_once(&mut w, 0);
        assert_eq!(told(&events, EventKind::Hopped).len(), 1);
        let v = w.velocity(ball).unwrap();
        let (dx, dz) = (heading.sin(), heading.cos());
        let along = v[0] * dx + v[2] * dz;
        let aside = v[0] * dz - v[2] * dx;
        assert!(close(along, sp.paw_speed, 0.05), "the ball leaves at {along} m/s along the heading");
        assert!(aside.abs() < 0.02, "and {aside} m/s across it: the heading gives the way");
        let mut top: f32 = 0.0;
        for _ in 0..60 {
            w.step();
            top = top.max(w.pose(ball).unwrap().0[1]);
        }
        assert!(top < 0.08, "it rolls on the floor: its middle rises to {top} m");
        let (gone, off) = way_from(&w, ball, from, heading);
        assert!(gone > 1.0, "it rolls {gone} m in a second");
        assert!(off.abs() < 0.03, "along the heading: {off} rad off it");
    }
}

#[test]
fn a_paw_reaches_what_lies_within_reach_in_front() {
    // Beside the heading, beyond reach and behind: the ball stays.
    for (distance, bearing) in [(0.3, 1.05), (0.45, 0.0), (0.3, PI)] {
        let mut w = World::new(41);
        w.place_mochi(2.0, 1.6, 0.0);
        let ball = in_front(&mut w, Kind::Ball, distance, bearing);
        run(&mut w, STAY, 3);
        let from = w.pose(ball).unwrap().0;
        hop_once(&mut w, 30);
        let (gone, _) = way_from(&w, ball, from, 0.0);
        assert!(gone < 0.005, "a ball {distance} m at {bearing} rad moved {gone} m");
    }
    // The nearest of two balls in front takes the paw.
    let mut w = World::new(41);
    w.place_mochi(2.0, 1.6, 0.0);
    let near = in_front(&mut w, Kind::Ball, 0.25, 0.6);
    let far = in_front(&mut w, Kind::Ball, 0.36, -0.2);
    run(&mut w, STAY, 3);
    let from = w.pose(far).unwrap().0;
    hop_once(&mut w, 0);
    assert!(speed(w.velocity(near).unwrap()) > 1.5, "the nearer ball is kicked");
    let (gone, _) = way_from(&w, far, from, 0.0);
    assert!(speed(w.velocity(far).unwrap()) < 0.05 && gone < 0.005, "the farther one is not");

    // Lying, in the hand and in the air, a hop paws nothing.
    let mut w = World::new(42);
    w.place_mochi(2.0, 1.6, 0.0);
    let ball = in_front(&mut w, Kind::Ball, 0.3, 0.0);
    run(&mut w, LIE, 3);
    let from = w.pose(ball).unwrap().0;
    let s = run(&mut w, [1, 1, 1, 1, 0, 1], 5);
    assert_eq!(happened(&s, EventKind::Hopped), 0, "no hop while lying");
    assert!(way_from(&w, ball, from, 0.0).0 < 0.005, "and no paw");

    let mut w = World::new(42);
    w.place_mochi(2.0, 1.6, 0.0);
    let ball = in_front(&mut w, Kind::Ball, 0.3, 0.0);
    run(&mut w, STAY, 3);
    let from = w.pose(ball).unwrap().0;
    w.lift_mochi(Some([2.0, 0.2, 1.6]));
    let s = run(&mut w, HOP, 5);
    assert!(w.lifted() && happened(&s, EventKind::Hopped) == 0, "no hop in the hand");
    assert!(way_from(&w, ball, from, 0.0).0 < 0.005, "and no paw");

    let mut w = World::new(43);
    w.place_mochi(2.0, 1.6, 0.0);
    run(&mut w, STAY, 3);
    w.act(HOP);
    for _ in 0..4 {
        w.step();
    }
    assert!(!w.mochi().on_ground, "it is in the air");
    let ball = in_front(&mut w, Kind::Ball, 0.3, 0.0);
    let from = w.pose(ball).unwrap().0;
    w.act(STAY);
    for _ in 0..40 {
        w.step();
    }
    assert!(way_from(&w, ball, from, 0.0).0 < 0.005, "a thing that comes in reach in the air is not pawed");
}

#[test]
fn a_kicked_ball_reaches_the_bowl_it_is_aimed_at() {
    // Mochi faces the bowl along +x with the ball between them: a hop sends the ball to the bowl.
    let mut w = World::new(44);
    w.place_mochi(0.8, 1.6, EAST);
    let ball = w.put(Kind::Ball, 1.1, 1.6);
    let bowl = w.put(Kind::Bowl, 2.6, 1.6);
    run(&mut w, STAY, 3);
    let at = w.pose(bowl).unwrap().0;
    hop_once(&mut w, 0);
    let mut nearest = f32::MAX;
    for _ in 0..30 {
        run(&mut w, STAY, 1);
        let p = w.pose(ball).unwrap().0;
        nearest = nearest.min(((p[0] - at[0]).powi(2) + (p[2] - at[2]).powi(2)).sqrt());
    }
    assert!(nearest < 0.2, "the ball comes within {nearest} m of the bowl's middle");

    // Turned a quarter turn away, the same hop sends it past the bowl.
    let mut w = World::new(44);
    w.place_mochi(1.1, 1.3, 0.0);
    let ball = w.put(Kind::Ball, 1.1, 1.6);
    let bowl = w.put(Kind::Bowl, 2.6, 1.6);
    run(&mut w, STAY, 3);
    let at = w.pose(bowl).unwrap().0;
    hop_once(&mut w, 0);
    let mut nearest = f32::MAX;
    for _ in 0..30 {
        run(&mut w, STAY, 1);
        let p = w.pose(ball).unwrap().0;
        nearest = nearest.min(((p[0] - at[0]).powi(2) + (p[2] - at[2]).powi(2)).sqrt());
    }
    assert!(nearest > 1.0, "kicked along +z, the ball stays {nearest} m from the bowl");
}

#[test]
fn a_paw_works_each_kind_by_its_rule() {
    let sp = spec();
    let fresh = |seed: u64| {
        let mut w = World::new(seed);
        w.place_mochi(2.0, 1.6, EAST);
        w
    };

    // A radio switches on, then off, once a hop; the body driving into it switches nothing.
    let mut w = fresh(45);
    let radio = in_front(&mut w, Kind::Radio, 0.3, 0.0);
    run(&mut w, STAY, 3);
    let on = hop_once(&mut w, 40);
    assert_eq!(told(&on, EventKind::Switched), vec![(radio, 1.0)], "one hop, one switch on");
    let off = hop_once(&mut w, 40);
    assert_eq!(told(&off, EventKind::Switched), vec![(radio, 0.0)], "the next hop switches it off");
    let s = run(&mut w, AHEAD, 10);
    assert!(s.iter().any(|x| x.touch[0] == 1.0), "it runs into the radio");
    assert_eq!(happened(&s, EventKind::Switched), 0, "a bump of the body does not switch a radio");
    assert_eq!(w.thing(radio).unwrap().state, 0.0);
    assert!(w.thing(radio).unwrap().mass > sp.carry_mass, "a radio is too heavy for the mouth");

    // A hop that flies into a lamp switches it once, and one that flies into a bell rings it once:
    // the body lands on top of each, and that touch works nothing more.
    for (kind, e, r) in [(Kind::Lamp, EventKind::Switched, 0.06), (Kind::Bell, EventKind::Rang, 0.05)] {
        let mut w = fresh(46);
        let id = in_front(&mut w, kind, 0.3, 0.0);
        run(&mut w, STAY, 3);
        w.senses();
        w.act(AHEAD_HOP);
        w.step();
        w.act(AHEAD);
        let mut nearest = f32::MAX;
        let mut events = Vec::new();
        for _ in 0..45 {
            w.step();
            let (m, p) = (w.mochi().pos, w.pose(id).unwrap().0);
            nearest = nearest.min(((m[0] - p[0]).powi(2) + (m[2] - p[2]).powi(2)).sqrt());
            events.extend(told(&w.senses().events, e));
        }
        assert!(nearest < 0.12 + r + 0.01, "the hop flies into the {kind:?}: {nearest} m between middles");
        assert_eq!(events.len(), 1, "one {e:?} in the hop and its landing: {events:?}");
        assert_eq!(events[0].0, id);
    }

    // A lever drops one piece of food.
    let mut w = fresh(47);
    let lever = in_front(&mut w, Kind::Lever, 0.3, 0.0);
    run(&mut w, STAY, 3);
    let s = hop_once(&mut w, 40);
    assert_eq!(told(&s, EventKind::Pressed), vec![(lever, 1.0)]);
    assert_eq!(count(&w, Kind::Food), 1);

    // A bell rings and slides along the heading; a block slides at its own speed.
    for (kind, mass) in [(Kind::Bell, 0.2), (Kind::Block, 0.15)] {
        let mut w = fresh(48);
        let id = in_front(&mut w, kind, 0.3, 0.3);
        run(&mut w, STAY, 3);
        let from = w.pose(id).unwrap().0;
        let s = hop_once(&mut w, 0);
        let want = sp.paw_speed * (sp.paw_mass / mass).min(1.0);
        let v = w.velocity(id).unwrap();
        assert!(close(v[0], want, 0.15) && v[2].abs() < 0.05, "a {kind:?} leaves at {v:?}, want {want} along +x");
        if kind == Kind::Bell {
            let rang = told(&s, EventKind::Rang);
            assert_eq!(rang.len(), 1, "the bell rings");
            assert!(rang[0].0 == id && close(rang[0].1, want, 1e-4), "{rang:?}");
        }
        run(&mut w, STAY, 10);
        let (gone, off) = way_from(&w, id, from, EAST);
        assert!(gone > 0.03 && off.abs() < 0.1, "the {kind:?} went {gone} m at {off} rad");
    }

    // A mouse that stands starts to run along the heading.
    let mut w = fresh(49);
    let mouse = in_front(&mut w, Kind::Mouse, 0.3, 0.5);
    run(&mut w, STAY, 3);
    let from = w.pose(mouse).unwrap().0;
    let s = hop_once(&mut w, 0);
    assert_eq!(told(&s, EventKind::Ran).len(), 1, "the paw starts the mouse");
    assert_eq!(w.thing(mouse).unwrap().state, 1.0);
    run(&mut w, STAY, 10);
    let (gone, off) = way_from(&w, mouse, from, EAST);
    assert!(gone > 0.3 && off.abs() < PI / 4.0, "the mouse ran {gone} m at {off} rad from the heading");

    // A box and a ramp heavier than the body stand.
    for kind in [Kind::Box, Kind::Ramp] {
        let mut w = fresh(50);
        let id = in_front(&mut w, kind, 0.45, 0.0);
        run(&mut w, STAY, 3);
        let from = w.pose(id).unwrap().0;
        hop_once(&mut w, 40);
        assert!(way_from(&w, id, from, EAST).0 < 0.005, "the {kind:?} stands");
    }

    // A box light enough is pushed a little.
    let mut w = fresh(51);
    let m = w.mochi();
    let small = w
        .add(AddThing::new(Kind::Box, m.pos[0] + 0.3, m.pos[2]).scale([0.2, 0.12, 0.2]))
        .unwrap();
    let mass = w.thing(small).unwrap().mass;
    assert!(mass <= sp.mass, "the small box weighs {mass} kg");
    run(&mut w, STAY, 3);
    hop_once(&mut w, 0);
    let v = w.velocity(small).unwrap();
    let want = sp.paw_speed * (sp.paw_mass / mass).min(1.0);
    assert!(close(v[0], want, 0.15), "the small box leaves at {} m/s, want {want}", v[0]);

    // Food, a bowl and a bed in front take no paw.
    for (kind, distance) in [(Kind::Food, 0.25), (Kind::Bowl, 0.3), (Kind::Bed, 0.5)] {
        let mut w = fresh(52);
        let id = in_front(&mut w, kind, distance, 0.0);
        run(&mut w, STAY, 3);
        let from = w.pose(id).unwrap().0;
        let s = hop_once(&mut w, 40);
        assert!(way_from(&w, id, from, EAST).0 < 0.005, "the {kind:?} stays");
        assert_eq!(s.len(), told(&s, EventKind::Hopped).len() + told(&s, EventKind::Landed).len());
    }
}
