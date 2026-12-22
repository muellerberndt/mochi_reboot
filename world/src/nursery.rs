//! Rooms for the nursery: a seeded generator of furnished rooms, and a scripted player
//! that moves the hand, the light and the toys. Nothing here moves Mochi.

use crate::kinds::{stock, Kind, FOODS};
use crate::math::{clamp, heading_dir, hypot, sin, Rng, PI};
use crate::world::{AddThing, World, HAND_RADIUS};
use serde::{Deserialize, Serialize};

impl World {
    /// A free place on the floor for a footprint of radius `radius`: clear of the walls,
    /// of every thing and of Mochi.
    pub fn free_place(&self, rng: &mut Rng, radius: f32) -> Option<[f32; 2]> {
        let [fx, fz] = self.spec.floor;
        let edge = radius + 0.08;
        if 2.0 * edge >= fx.min(fz) {
            return None;
        }
        let m = self.mochi();
        for _ in 0..80 {
            let x = rng.range(edge, fx - edge);
            let z = rng.range(edge, fz - edge);
            if hypot(x - m.pos[0], z - m.pos[2]) < radius + self.spec.radius + 0.10 {
                continue;
            }
            let free = self.things.iter().all(|t| {
                if t.held {
                    return true;
                }
                let (p, _) = self.pose_of(t);
                hypot(x - p[0], z - p[2]) >= radius + t.form.floor_radius(t.scale) + 0.06
            });
            if free {
                return Some([x, z]);
            }
        }
        None
    }

    /// A furnished room for training: a bowl with food, a bed and a handful of toys at
    /// free places, all drawn from the seed. `difficulty` from 0 to 1 sets how far the
    /// bowl may stand from Mochi, how many toys there are and how mixed the food is.
    pub fn furnished(seed: u64, difficulty: f32) -> World {
        let difficulty = if difficulty.is_finite() { clamp(difficulty, 0.0, 1.0) } else { 0.0 };
        let mut w = World::new(seed);
        let mut rng = Rng::new(seed ^ 0x5EED_F00D_0000_0001);
        let [fx, fz] = w.spec.floor;

        let (mx, mz) = (rng.range(0.5, fx - 0.5), rng.range(0.5, fz - 0.5));
        w.place_mochi(mx, mz, rng.range(-PI, PI));
        w.set_needs([
            rng.range(0.3, 0.7),
            rng.range(0.1, 0.5),
            rng.range(0.0, 0.4),
            rng.range(0.0, 0.4),
            0.0,
        ]);

        // The bowl, within a distance of Mochi that grows with the difficulty.
        let bowl_r = 0.5 * stock(Kind::Bowl).scale[0];
        let far = 0.8 + 2.6 * difficulty;
        let mut bowl_at = None;
        for _ in 0..40 {
            if let Some(p) = w.free_place(&mut rng, bowl_r) {
                let d = hypot(p[0] - mx, p[1] - mz);
                if d >= 0.4 && d <= far {
                    bowl_at = Some(p);
                    break;
                }
                bowl_at = bowl_at.or(Some(p));
            }
        }
        if let Some([bx, bz]) = bowl_at {
            w.put(Kind::Bowl, bx, bz);
            let pieces = 3 + rng.below(3);
            for k in 0..pieces {
                let variety = if difficulty < 0.25 { 0 } else { rng.below(FOODS.len() as u32) as usize };
                let a = k as f32 * 2.1 + rng.range(0.0, 1.0);
                let (dx, dz) = heading_dir(a);
                let _ = w.add(
                    AddThing::new(Kind::Food, bx + 0.045 * dx, bz + 0.045 * dz)
                        .height(0.03 + 0.03 * k as f32)
                        .variety(variety),
                );
            }
        }

        // The bed.
        let bed = stock(Kind::Bed);
        if let Some([x, z]) = w.free_place(&mut rng, bed.form.floor_radius(bed.scale)) {
            let _ = w.add(AddThing::new(Kind::Bed, x, z).yaw(rng.range(-PI, PI)));
        }

        // The toys: at most one of each piece of furniture, any number of small toys.
        let small = [Kind::Ball, Kind::Block, Kind::Block, Kind::Bell, Kind::Mouse, Kind::Ball];
        let mut large = vec![Kind::Box, Kind::Ramp, Kind::Lamp, Kind::Lever, Kind::Radio];
        let toys = 2 + (6.0 * difficulty) as u32 + rng.below(3);
        for _ in 0..toys {
            let kind = if !large.is_empty() && rng.unit() < 0.45 {
                large.remove(rng.below(large.len() as u32) as usize)
            } else {
                small[rng.below(small.len() as u32) as usize]
            };
            let st = stock(kind);
            let Some([x, z]) = w.free_place(&mut rng, st.form.floor_radius(st.scale)) else {
                continue;
            };
            let mut a = AddThing::new(kind, x, z).yaw(rng.range(-PI, PI));
            if matches!(kind, Kind::Ball | Kind::Block) {
                a = a.color(rng.range(0.0, 360.0), st.color[1], st.color[2]);
            }
            if kind == Kind::Radio && rng.unit() < 0.5 {
                a = a.on(true);
            }
            let _ = w.add(a);
        }

        // Loose food on the floor in the harder rooms.
        if difficulty >= 0.5 {
            for _ in 0..1 + rng.below(3) {
                if let Some([x, z]) = w.free_place(&mut rng, 0.03) {
                    let variety = rng.below(FOODS.len() as u32) as usize;
                    let _ = w.add(AddThing::new(Kind::Food, x, z).variety(variety));
                }
            }
        }
        w
    }

    /// Starts the scripted player with a seed, or stops it with `None`.
    pub fn play(&mut self, seed: Option<u64>) {
        self.script = seed.map(Script::new);
    }

    /// Whether the scripted player runs.
    pub fn playing(&self) -> bool {
        self.script.is_some()
    }
}

/// The scripted player of the nursery. It sends what a player could send: the hand comes
/// and strokes or offers a treat, the light dot wanders, a toy appears, the bowl moves and
/// is filled. Its times are in physics seconds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Script {
    rng: Rng,
    light_on: bool,
    light_timer: f32,
    light_goal: [f32; 2],
    /// 0 away, 1 coming to stroke, 2 stroking, 3 offering a treat, 4 leaving.
    hand_phase: u8,
    hand_timer: f32,
    hand_swing: f32,
    hand_spot: [f32; 3],
    toy_timer: f32,
    toys: Vec<u32>,
    bowl_timer: f32,
    food_timer: f32,
}

/// Speed of the wandering light dot, in m/s.
pub const LIGHT_SPEED: f32 = 0.5;

impl Script {
    pub fn new(seed: u64) -> Script {
        let mut rng = Rng::new(seed ^ 0x0000_5C81_97ED_0002);
        Script {
            light_on: false,
            light_timer: rng.range(5.0, 40.0),
            light_goal: [0.0, 0.0],
            hand_phase: 0,
            hand_timer: rng.range(10.0, 60.0),
            hand_swing: 0.0,
            hand_spot: [0.0; 3],
            toy_timer: rng.range(30.0, 120.0),
            toys: Vec::new(),
            bowl_timer: rng.range(120.0, 400.0),
            food_timer: rng.range(5.0, 20.0),
            rng,
        }
    }

    pub(crate) fn step(&mut self, w: &mut World, dt: f32) {
        self.step_light(w, dt);
        self.step_hand(w, dt);
        self.step_toys(w, dt);
        self.step_bowl(w, dt);
        self.step_food(w, dt);
    }

    fn spot(&mut self, w: &World, margin: f32) -> [f32; 2] {
        let [fx, fz] = w.spec.floor;
        [self.rng.range(margin, fx - margin), self.rng.range(margin, fz - margin)]
    }

    fn step_light(&mut self, w: &mut World, dt: f32) {
        self.light_timer -= dt;
        if !self.light_on {
            if self.light_timer <= 0.0 {
                let at = self.spot(w, 0.2);
                self.light_goal = self.spot(w, 0.2);
                w.set_light(Some(at));
                self.light_on = true;
                self.light_timer = self.rng.range(10.0, 30.0);
            }
            return;
        }
        if self.light_timer <= 0.0 {
            w.set_light(None);
            self.light_on = false;
            self.light_timer = self.rng.range(20.0, 90.0);
            return;
        }
        let Some([x, z]) = w.light() else {
            self.light_on = false;
            return;
        };
        let (dx, dz) = (self.light_goal[0] - x, self.light_goal[1] - z);
        let d = hypot(dx, dz);
        let stride = LIGHT_SPEED * dt;
        if d <= stride {
            w.set_light(Some(self.light_goal));
            self.light_goal = self.spot(w, 0.2);
        } else {
            w.set_light(Some([x + dx * stride / d, z + dz * stride / d]));
        }
    }

    fn step_hand(&mut self, w: &mut World, dt: f32) {
        let m = w.mochi();
        let top = m.pos[1] + w.spec.radius;
        let above = [m.pos[0], top + HAND_RADIUS + 0.03, m.pos[2]];
        match self.hand_phase {
            0 => {
                self.hand_timer -= dt;
                if self.hand_timer <= 0.0 {
                    let high = w.spec.wall_height - 0.2;
                    w.set_hand(Some([m.pos[0], high, m.pos[2]]), false, Some(false));
                    if self.rng.unit() < 0.3 {
                        let (dx, dz) = heading_dir(m.heading);
                        let [fx, fz] = w.spec.floor;
                        self.hand_spot = [
                            clamp(m.pos[0] + 0.30 * dx, 0.1, fx - 0.1),
                            m.pos[1],
                            clamp(m.pos[2] + 0.30 * dz, 0.1, fz - 0.1),
                        ];
                        w.set_hand(Some(self.hand_spot), false, Some(true));
                        self.hand_phase = 3;
                        self.hand_timer = self.rng.range(6.0, 12.0);
                    } else {
                        self.hand_phase = 1;
                        self.hand_timer = 6.0;
                    }
                }
            }
            1 => {
                self.hand_timer -= dt;
                w.set_hand(Some(above), false, None);
                let near = w
                    .hand()
                    .map(|h| {
                        hypot(h.pos[0] - above[0], h.pos[2] - above[2]) < 0.05
                            && (h.pos[1] - above[1]).abs() < 0.05
                    })
                    .unwrap_or(false);
                if near {
                    self.hand_phase = 2;
                    self.hand_timer = self.rng.range(2.0, 5.0);
                    self.hand_swing = 0.0;
                } else if self.hand_timer <= 0.0 {
                    self.hand_phase = 4;
                }
            }
            2 => {
                self.hand_timer -= dt;
                self.hand_swing += 4.0 * dt;
                let (dx, dz) = heading_dir(m.heading);
                let sway = 0.05 * sin(self.hand_swing);
                w.set_hand(
                    Some([above[0] + sway * dx, above[1], above[2] + sway * dz]),
                    true,
                    None,
                );
                if self.hand_timer <= 0.0 {
                    self.hand_phase = 4;
                }
            }
            3 => {
                self.hand_timer -= dt;
                let taken = w.hand().map(|h| !h.treat).unwrap_or(true);
                if taken || self.hand_timer <= 0.0 {
                    self.hand_phase = 4;
                }
            }
            _ => {
                let Some(h) = w.hand() else {
                    self.hand_phase = 0;
                    self.hand_timer = self.rng.range(30.0, 120.0);
                    return;
                };
                let high = w.spec.wall_height - 0.2;
                if h.pos[1] >= high - 0.05 {
                    w.set_hand(None, false, None);
                    self.hand_phase = 0;
                    self.hand_timer = self.rng.range(30.0, 120.0);
                } else {
                    let p = h.pos;
                    w.set_hand(Some([p[0], high, p[2]]), false, Some(false));
                }
            }
        }
    }

    fn step_toys(&mut self, w: &mut World, dt: f32) {
        self.toy_timer -= dt;
        if self.toy_timer > 0.0 {
            return;
        }
        self.toy_timer = self.rng.range(60.0, 180.0);
        self.toys.retain(|id| w.thing(*id).is_some());
        if self.toys.len() >= 3 {
            let old = self.toys[0];
            if w.mochi().carried != Some(old) {
                w.remove(old);
                self.toys.remove(0);
            }
        }
        let kinds = [Kind::Ball, Kind::Block, Kind::Bell, Kind::Mouse, Kind::Block, Kind::Ball];
        let kind = kinds[self.rng.below(kinds.len() as u32) as usize];
        let st = stock(kind);
        if let Some([x, z]) = w.free_place(&mut self.rng, st.form.floor_radius(st.scale)) {
            let mut a = AddThing::new(kind, x, z).height(0.3).yaw(self.rng.range(-PI, PI));
            if matches!(kind, Kind::Ball | Kind::Block) {
                a = a.color(self.rng.range(0.0, 360.0), st.color[1], st.color[2]);
            }
            if let Ok(id) = w.add(a) {
                self.toys.push(id);
            }
        }
    }

    fn step_bowl(&mut self, w: &mut World, dt: f32) {
        self.bowl_timer -= dt;
        if self.bowl_timer > 0.0 {
            return;
        }
        self.bowl_timer = self.rng.range(120.0, 400.0);
        let Some(bowl) = w.things().iter().find(|t| t.kind == Kind::Bowl && !t.held) else {
            return;
        };
        let (id, radius) = (bowl.id, 0.5 * bowl.scale[0]);
        let Some((from, _)) = w.pose(id) else {
            return;
        };
        let Some([x, z]) = w.free_place(&mut self.rng, radius) else {
            return;
        };
        // The food that lies in the bowl moves with it.
        let inside: Vec<(u32, [f32; 3])> = w
            .things()
            .iter()
            .filter(|t| t.is_food() && !t.held)
            .filter_map(|t| w.pose(t.id).map(|(p, _)| (t.id, p)))
            .filter(|(_, p)| hypot(p[0] - from[0], p[2] - from[2]) < radius && p[1] < from[1] + 0.2)
            .collect();
        w.move_thing(id, [x, -1.0, z]);
        for (fid, p) in inside {
            w.move_thing(fid, [x + p[0] - from[0], p[1] + 0.01, z + p[2] - from[2]]);
        }
    }

    fn step_food(&mut self, w: &mut World, dt: f32) {
        let pieces = w.things().iter().filter(|t| t.kind == Kind::Food).count();
        if pieces >= 2 {
            return;
        }
        self.food_timer -= dt;
        if self.food_timer > 0.0 {
            return;
        }
        self.food_timer = self.rng.range(5.0, 20.0);
        let bowl = w
            .things()
            .iter()
            .find(|t| t.kind == Kind::Bowl && !t.held)
            .and_then(|t| w.pose(t.id))
            .map(|(p, _)| [p[0], p[2]]);
        let at = match bowl {
            Some(at) => Some(at),
            None => w.free_place(&mut self.rng, 0.06),
        };
        let Some([x, z]) = at else {
            return;
        };
        for k in 0..3 {
            let variety = self.rng.below(FOODS.len() as u32) as usize;
            let (dx, dz) = heading_dir(k as f32 * 2.1 + self.rng.range(0.0, 1.0));
            let _ = w.add(
                AddThing::new(Kind::Food, x + 0.04 * dx, z + 0.04 * dz)
                    .height(0.05 + 0.04 * k as f32)
                    .variety(variety),
            );
        }
    }
}
