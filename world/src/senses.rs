//! The senses the room owns, and what the room gives the caller for the senses the
//! brain's own map fills: the things in view and the map cells in view.

use crate::kinds::{look, stock, Kind};
use crate::math::{bell, clamp, clamp01, exp, heading_dir, heading_of, hypot, log10, sqrt, wrap, TAU};
use crate::spec::{BODY, CELLS_X, CELLS_Z, LOOK, NEEDS, RAYS, SINCE, TOUCH};
use crate::world::{Event, Pay, World, HAND_ID, HAND_TREAT_ID, LIGHT_ID, MAX_THINGS};
use rapier3d::prelude::*;

/// Heights above the feet of the two rays cast along each of the 16 bearings.
pub const RAY_HEIGHTS: [f32; 2] = [0.025, 0.10];
/// The scale of the upward speed in the `body` sense, in m/s.
pub const UP_SPEED_SCALE: f32 = 3.0;

/// One thing in view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub id: u32,
    pub kind: Kind,
    /// Place on the floor: x and z.
    pub place: [f32; 2],
    pub look: [f32; LOOK],
    /// Distance on the floor from the body's place, in metres.
    pub distance: f32,
    /// Bearing in the body's frame, in radians, positive to the left.
    pub bearing: f32,
}

/// What the room gives at one moment.
#[derive(Clone, Debug)]
pub struct Senses {
    /// Nearness exp(-distance / 1 m) of the nearest wall or thing along 16 bearings,
    /// bearing 0 straight ahead, counted to the left. Distance is from the body's middle.
    pub rays: [f32; RAYS],
    /// Contact in 8 sectors of 45 degrees (sector 0 ahead, counted to the left) since the
    /// last call, feet on the ground, a thing in the mouth, a stroke, a hard hit.
    pub touch: [f32; TOUCH],
    /// Speed ahead, speed to the left, turn rate to the left, speed upward (each as
    /// 0.5 + 0.5 * clip(q / scale)), in the air, lying, mouth empty / holding / biting,
    /// sine and cosine of the heading (as 0.5 + 0.5 s), place x and z over the floor's
    /// size, the last drive, turn and voice answers as 0, 0.5, 1.
    pub body: [f32; BODY],
    /// Hunger, tiredness, boredom, loneliness, pain, each on 4 bell-shaped units.
    pub needs: [f32; NEEDS],
    /// Time since it ate, heard a voice, got a treat, was stroked, saw a new thing, woke,
    /// each on 4 bell-shaped units over log10 of the seconds.
    pub since: [f32; SINCE],
    /// The things in view.
    pub seen: Vec<Seen>,
    /// The map cells whose centre on the floor is in view: one word per row of z, bit i
    /// of word j is cell (i, j).
    pub lit: [u32; CELLS_Z],
    /// The pay since the last call, by component.
    pub pay: Pay,
    /// The events since the last call.
    pub events: Vec<Event>,
    /// The five needs as plain values from 0 to 1.
    pub raw_needs: [f32; 5],
    /// The head's turn from the body's heading, in radians to the left.
    pub head: f32,
    /// The body's heading in the room, in radians.
    pub heading: f32,
    /// Seconds of this life.
    pub time: f32,
}

impl Senses {
    /// Whether map cell (i, j) is in view.
    pub fn is_lit(&self, i: usize, j: usize) -> bool {
        i < CELLS_X && j < CELLS_Z && (self.lit[j] >> i) & 1 == 1
    }

    /// The `lit` mask as 104 bytes: cell (i, j) is bit i + 32 j, byte = bit / 8, least
    /// significant bit first.
    pub fn lit_bytes(&self) -> [u8; CELLS_Z * 4] {
        let mut out = [0u8; CELLS_Z * 4];
        for (j, row) in self.lit.iter().enumerate() {
            out[4 * j..4 * j + 4].copy_from_slice(&row.to_le_bytes());
        }
        out
    }

    /// The five sense arrays in the contract's order: rays, touch, body, needs, since.
    pub fn flat(&self) -> [f32; RAYS + TOUCH + BODY + NEEDS + SINCE] {
        let mut out = [0.0; RAYS + TOUCH + BODY + NEEDS + SINCE];
        let mut at = 0;
        for part in [
            &self.rays[..],
            &self.touch[..],
            &self.body[..],
            &self.needs[..],
            &self.since[..],
        ] {
            out[at..at + part.len()].copy_from_slice(part);
            at += part.len();
        }
        out
    }
}

/// The centre on the floor of map cell (i, j).
pub fn cell_centre(i: usize, j: usize) -> [f32; 2] {
    let plane = crate::spec::spec().map_plane;
    [
        plane[0] + (i as f32 + 0.5) * (plane[1] - plane[0]) / CELLS_X as f32,
        plane[2] + (j as f32 + 0.5) * (plane[3] - plane[2]) / CELLS_Z as f32,
    ]
}

/// What the view test on a point of the floor needs of the body.
struct FloorView {
    eye: Vector,
    /// The head's direction on the floor: x and z.
    gaze: [f32; 2],
    cos_half: f32,
    range2: f32,
}

/// Whether the line from `a` to `b` on the floor meets the rectangle with x from `r[0]`
/// to `r[1]` and z from `r[2]` to `r[3]`.
fn crosses(a: [f32; 2], b: [f32; 2], r: &[f32; 4]) -> bool {
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (p, d, lo, hi) in [(a[0], b[0] - a[0], r[0], r[1]), (a[1], b[1] - a[1], r[2], r[3])] {
        if d.abs() < 1e-9 {
            if p < lo || p > hi {
                return false;
            }
        } else {
            let (u, v) = ((lo - p) / d, (hi - p) / d);
            let (u, v) = if u <= v { (u, v) } else { (v, u) };
            t0 = t0.max(u);
            t1 = t1.min(v);
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

impl World {
    /// The senses of this instant. Pay, events and the touch of the 8 sectors cover the
    /// time since the last call.
    pub fn senses(&mut self) -> Senses {
        let sp = self.spec;
        let m = self.mochi();
        let p = Vector::new(m.pos[0], m.pos[1], m.pos[2]);
        let feet = p.y - sp.radius;
        let h = m.heading;
        let gaze = h + m.head;
        let eye = Vector::new(p.x, feet + sp.eye_height, p.z);
        let half_fov = 0.5 * sp.field_of_view;

        let mut rays = [0.0; RAYS];
        let mut seen: Vec<Seen> = Vec::new();
        let mut lit = [0u32; CELLS_Z];
        {
            let all = self
                .phys
                .query_pipeline_with_filter(QueryFilter::default().exclude_rigid_body(self.body));

            // Rays.
            for (i, ray) in rays.iter_mut().enumerate() {
                let (dx, dz) = heading_dir(h + i as f32 * (TAU / RAYS as f32));
                let dir = Vector::new(dx, 0.0, dz);
                let mut nearest = f32::MAX;
                for up in RAY_HEIGHTS {
                    let origin = Vector::new(p.x, feet + up, p.z);
                    if let Some((_, toi)) = all.cast_ray(&Ray::new(origin, dir), 8.0, true) {
                        nearest = nearest.min(toi);
                    }
                }
                *ray = if nearest < f32::MAX { clamp01(exp(-nearest)) } else { 0.0 };
            }

            // The view test: inside the field of view around the head's direction,
            // within sight range, and a clear line from the eye to the point.
            let in_field = |x: f32, z: f32| -> Option<(f32, f32)> {
                let (dx, dz) = (x - p.x, z - p.z);
                let dist = hypot(dx, dz);
                if dist > sp.sight_range {
                    return None;
                }
                if dist < 1e-3 {
                    return Some((dist, 0.0));
                }
                let dir = heading_of(dx, dz);
                if wrap(dir - gaze).abs() > half_fov {
                    return None;
                }
                Some((dist, wrap(dir - h)))
            };
            let clear = |target: Vector, skip: Option<ColliderHandle>| -> bool {
                let d = target - eye;
                let len = d.length();
                if len < 1e-3 {
                    return true;
                }
                let ray = Ray::new(eye, d / len);
                let mut filter = QueryFilter::default().exclude_rigid_body(self.body);
                if let Some(c) = skip {
                    filter = filter.exclude_collider(c);
                }
                self.phys
                    .query_pipeline_with_filter(filter)
                    .cast_ray(&ray, (len - 0.002).max(0.0), true)
                    .is_none()
            };

            for t in &self.things {
                let (tp, _) = self.pose_of(t);
                let held = t.held;
                let view = if held {
                    let (dx, dz) = (tp[0] - p.x, tp[2] - p.z);
                    Some((hypot(dx, dz), wrap(heading_of(dx, dz) - h)))
                } else {
                    let Some(c) = t.col.and_then(|c| self.phys.colliders.get(c)) else {
                        continue;
                    };
                    let aabb = c.compute_aabb();
                    let mid = (aabb.mins + aabb.maxs) * 0.5;
                    match in_field(mid.x, mid.z) {
                        Some(view) => {
                            let top = Vector::new(mid.x, aabb.maxs.y - 0.005, mid.z);
                            if clear(mid, t.col) || clear(top, t.col) {
                                Some(view)
                            } else {
                                None
                            }
                        }
                        None => None,
                    }
                };
                if let Some((distance, bearing)) = view {
                    seen.push(Seen {
                        id: t.id,
                        kind: t.kind,
                        place: [tp[0], tp[2]],
                        look: t.look(),
                        distance,
                        bearing,
                    });
                }
            }
            if let Some(hd) = &self.hand {
                if let Some((distance, bearing)) = in_field(hd.pos[0], hd.pos[2]) {
                    let target = Vector::new(hd.pos[0], hd.pos[1], hd.pos[2]);
                    if clear(target, Some(hd.col)) {
                        let st = stock(Kind::Hand);
                        seen.push(Seen {
                            id: HAND_ID,
                            kind: Kind::Hand,
                            place: [hd.pos[0], hd.pos[2]],
                            look: look(st.form, st.scale, st.color),
                            distance,
                            bearing,
                        });
                        if hd.treat {
                            let st = stock(Kind::Treat);
                            seen.push(Seen {
                                id: HAND_TREAT_ID,
                                kind: Kind::Treat,
                                place: [hd.pos[0], hd.pos[2]],
                                look: look(st.form, st.scale, st.color),
                                distance,
                                bearing,
                            });
                        }
                    }
                }
            }
            if let Some([lx, lz]) = self.light {
                if let Some((distance, bearing)) = in_field(lx, lz) {
                    if clear(Vector::new(lx, 0.01, lz), None) {
                        let st = stock(Kind::Light);
                        seen.push(Seen {
                            id: LIGHT_ID,
                            kind: Kind::Light,
                            place: [lx, lz],
                            look: look(st.form, st.scale, st.color),
                            distance,
                            bearing,
                        });
                    }
                }
            }
        }

        // The map cells in view, by the same test on each cell's centre on the floor.
        let view = self.floor_view();
        let blocks = self.floor_plans();
        for (j, row) in lit.iter_mut().enumerate() {
            for i in 0..CELLS_X {
                let [cx, cz] = cell_centre(i, j);
                if self.floor_seen(&view, cx, cz, Some(&blocks)) {
                    *row |= 1 << i;
                }
            }
        }

        // A thing seen for the first time resets the timer of the new.
        let mut fresh = false;
        for s in &seen {
            let shown = self
                .thing(s.id)
                .map(|t| t.shown > 0.0)
                .unwrap_or(false);
            if shown {
                continue;
            }
            if let Err(at) = self.known.binary_search(&s.id) {
                self.known.insert(at, s.id);
                fresh = true;
            }
        }
        if fresh {
            self.since[crate::world::SINCE_NEW] = 0;
        }
        if self.known.len() > 4 * MAX_THINGS {
            self.prune_known();
        }

        // Touch.
        let mut touch = [0.0; TOUCH];
        for k in 0..8 {
            touch[k] = if self.sectors[k] { 1.0 } else { 0.0 };
        }
        touch[8] = if m.on_ground { 1.0 } else { 0.0 };
        touch[9] = if m.carried.is_some() { 1.0 } else { 0.0 };
        touch[10] = if self.stroke_touch { 1.0 } else { 0.0 };
        touch[11] = if self.hit_touch { 1.0 } else { 0.0 };
        self.sectors = [false; 8];
        self.stroke_touch = false;
        self.hit_touch = false;

        // Body.
        let signed = |q: f32, scale: f32| 0.5 + 0.5 * clamp(q / scale, -1.0, 1.0);
        let (fx, fz) = heading_dir(h);
        let ahead = m.vel[0] * fx + m.vel[2] * fz;
        let left = m.vel[0] * fz - m.vel[2] * fx;
        let mut body = [0.0; BODY];
        body[0] = signed(ahead, sp.top_speed);
        body[1] = signed(left, sp.top_speed);
        body[2] = signed(m.turn, sp.turn_rate);
        body[3] = signed(m.vel[1], UP_SPEED_SCALE);
        body[4] = if m.in_air { 1.0 } else { 0.0 };
        body[5] = if m.lying { 1.0 } else { 0.0 };
        body[6 + m.mouth as usize] = 1.0;
        body[9] = 0.5 + 0.5 * fx;
        body[10] = 0.5 + 0.5 * fz;
        body[11] = clamp01(m.pos[0] / sp.floor[0]);
        body[12] = clamp01(m.pos[2] / sp.floor[1]);
        body[13] = 0.5 * self.answers[0] as f32;
        body[14] = 0.5 * self.answers[1] as f32;
        body[15] = self.answers[4] as f32;

        // Needs and timers.
        let raw_needs = self.needs();
        let mut needs = [0.0; NEEDS];
        for (n, v) in raw_needs.iter().enumerate() {
            for k in 0..4 {
                needs[4 * n + k] = clamp01(bell(*v, k as f32 / 3.0, 1.0 / 3.0));
            }
        }
        let mut since = [0.0; SINCE];
        for (n, s) in self.since().iter().enumerate() {
            let x = log10(clamp(*s, 0.1, 1.0e4));
            for k in 0..4 {
                since[4 * n + k] = clamp01(bell(x, k as f32, 1.0));
            }
        }

        let (events, cursor) = self.events_after(self.sense_cursor);
        self.sense_cursor = cursor;
        self.trim_events();
        self.pay.sleep += (sp.pay_sleep_gain as f64 * self.sleep_fall) as f32;
        self.sleep_fall = 0.0;
        let pay = std::mem::take(&mut self.pay);

        Senses {
            rays,
            touch,
            body,
            needs,
            since,
            seen,
            lit,
            pay,
            events,
            raw_needs,
            head: m.head,
            heading: h,
            time: self.time(),
        }
    }

    /// The eye and the head's direction, for the view test on points of the floor.
    fn floor_view(&self) -> FloorView {
        let sp = self.spec;
        let m = self.mochi();
        let (gx, gz) = heading_dir(m.heading + m.head);
        FloorView {
            eye: Vector::new(m.pos[0], m.pos[1] - sp.radius + sp.eye_height, m.pos[2]),
            gaze: [gx, gz],
            cos_half: crate::math::cos(0.5 * sp.field_of_view),
            range2: sp.sight_range * sp.sight_range,
        }
    }

    /// The floor plan of every collider that can stand between the eye and a point of
    /// the floor: the x and z bounds of each thing and of the hand, widened by 2 mm. The
    /// room's own walls, floor and ceiling enclose the eye and the floor, so a line from
    /// one to the other never meets them.
    fn floor_plans(&self) -> Vec<[f32; 4]> {
        const PAD: f32 = 0.002;
        self.phys
            .colliders
            .iter()
            .filter(|(_, c)| c.user_data != 0 && c.parent() != Some(self.body))
            .map(|(_, c)| {
                let a = c.compute_aabb();
                [a.mins.x - PAD, a.maxs.x + PAD, a.mins.z - PAD, a.maxs.z + PAD]
            })
            .collect()
    }

    /// The view test on the point (x, z) of the floor. With `blocks`, the ray is cast only
    /// when the line from the eye crosses the floor plan of a thing; the answer is the
    /// same as with no `blocks`.
    fn floor_seen(&self, view: &FloorView, x: f32, z: f32, blocks: Option<&[[f32; 4]]>) -> bool {
        let (dx, dz) = (x - view.eye.x, z - view.eye.z);
        let d2 = dx * dx + dz * dz;
        if d2 > view.range2 {
            return false;
        }
        if d2 > 1e-6 && dx * view.gaze[0] + dz * view.gaze[1] < view.cos_half * sqrt(d2) {
            return false;
        }
        if let Some(blocks) = blocks {
            let (a, b) = ([view.eye.x, view.eye.z], [x, z]);
            if !blocks.iter().any(|r| crosses(a, b, r)) {
                return true;
            }
        }
        let target = Vector::new(x, 0.005, z);
        let d = target - view.eye;
        let len = d.length();
        len < 1e-3
            || self
                .phys
                .query_pipeline_with_filter(QueryFilter::default().exclude_rigid_body(self.body))
                .cast_ray(&Ray::new(view.eye, d / len), (len - 0.01).max(0.0), true)
                .is_none()
    }

    /// Whether the point (x, z) of the floor is in view at this instant: inside the field
    /// of view around the head's direction, within sight range, with a clear line from
    /// the eye. `lit` holds this test for the centre of every map cell.
    pub fn floor_in_view(&self, x: f32, z: f32) -> bool {
        self.floor_seen(&self.floor_view(), x, z, None)
    }

    /// Forgets the ids of things that are gone: an id is never given twice.
    pub(crate) fn prune_known(&mut self) {
        let things = &self.things;
        self.known
            .retain(|id| *id < crate::world::FIRST_ID || things.iter().any(|t| t.id == *id));
    }
}
