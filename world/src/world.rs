//! The room: the physics world, Mochi's body, the things, the needs and the pay.

use crate::kinds::{look, stock, Form, Kind, FOODS, LAMP_ON_LIGHT, OTHER_DENSITY};
use crate::math::{
    atan2, clamp, clamp01, cos, floor, heading_dir, heading_of, hypot, quat_yaw, sin, sqrt,
    wrap, yaw_of, Rng, PI,
};
use crate::nursery::Script;
use crate::spec::{spec, Spec, LOOK, SLOTS};
use rapier3d::prelude::*;
use std::sync::Mutex;

/// Id of the player's hand in `seen` and in events.
pub const HAND_ID: u32 = 1;
/// Id of the light dot in `seen`.
pub const LIGHT_ID: u32 = 2;
/// Id of a treat held by the hand in `seen` and in events.
pub const HAND_TREAT_ID: u32 = 3;
/// The first id given to a thing.
pub const FIRST_ID: u32 = 10;
/// The most things a room holds.
pub const MAX_THINGS: usize = 64;

/// Drive acceleration on the ground, in m/s^2. With a mass of 1 kg this is the largest
/// push in newtons: a thing whose friction on the floor exceeds it blocks the body.
pub const TRACTION: f32 = 12.0;
/// Share of the drive acceleration that acts in the air.
pub const AIR_SHARE: f32 = 0.5;
/// Speed of driving back, as a share of the top speed.
pub const BACK_SHARE: f32 = 0.5;
/// Angular acceleration of turning, in rad/s^2.
pub const TURN_ACCEL: f32 = 40.0;
/// Rate at which the head turns to its bearing, in rad/s.
pub const HEAD_RATE: f32 = 5.0;
/// Half angle of the cone ahead of the head in which the mouth takes.
pub const MOUTH_CONE: f32 = 50.0 * PI / 180.0;
/// Physics steps between two bites.
pub const CHEW_STEPS: u32 = 30;
/// A paw reaches over a thing whose top lies this little above the body's feet: the thing the
/// body stands on is under it, and no paw reaches down.
pub const PAW_FOOT: f32 = 0.02;
/// Landing or strike speed in m/s above which a hit hurts. A hop on level ground lands
/// at about 2.4 m/s.
pub const HIT_SPEED: f32 = 2.85;
/// Slowest fall, in m/s, whose end is told as a `landed` event.
pub const LANDING_SPEED: f32 = 0.5;
/// Pain added per m/s above `HIT_SPEED`.
pub const PAIN_PER_SPEED: f32 = 0.5;
/// Radius of the hand's ball.
pub const HAND_RADIUS: f32 = 0.06;
/// Largest speed, in m/s, at which a lifted Mochi follows the place the hand gives.
pub const LIFT_SPEED: f32 = 3.0;
/// How fast a lifted Mochi closes on that place, per second of distance.
pub const LIFT_GAIN: f32 = 12.0;
/// Speed, in m/s, at which the hand sets Mochi down. It is under `LANDING_SPEED` of a fall
/// that hurts by far, so a set down Mochi lands and is not hit.
pub const SET_DOWN_SPEED: f32 = 0.8;
/// Steps a lift holds with no word from the hand (2 s). After them the hand sets Mochi down:
/// a page that went away leaves no Mochi in the air.
pub const LIFT_HOLD: u32 = 120;
/// Largest speed, in m/s, a tossed thing leaves the hand with.
pub const TOSS_SPEED: f32 = 5.0;
/// Largest speed of the hand, in m/s.
pub const HAND_SPEED: f32 = 4.0;
/// How fast the hand closes on the place the player gives, per second of distance.
pub const HAND_GAIN: f32 = 15.0;
/// Slowest and fastest hand speed, in m/s, that counts as stroking.
pub const STROKE_SPEEDS: [f32; 2] = [0.03, 1.5];
/// Seconds of slow motion on top of Mochi that make one stroke.
pub const STROKE_TIME: f32 = 0.3;
/// Seconds between two paid strokes.
pub const STROKE_GAP: f32 = 1.0;
/// Seconds a treat from the reward button stays at the mouth.
pub const TREAT_SHOW: f32 = 1.0;
/// Fall of boredom per unit of curiosity pay.
pub const BOREDOM_PER_CURIOSITY: f32 = 0.25;
/// Fall of loneliness at a heard voice.
pub const LONELY_VOICE: f32 = 0.10;
/// Fall of loneliness per second while the hand is near.
pub const LONELY_HAND_RATE: f32 = 0.02;
/// Distance in metres at which the hand counts as near.
pub const HAND_NEAR: f32 = 0.5;
/// Seconds between two food pieces from one lever.
pub const LEVER_COOL: f32 = 5.0;
/// Speed of a running wind-up mouse, in m/s.
pub const MOUSE_SPEED: f32 = 0.6;
/// Seconds between two sounds of a radio that is on.
pub const RADIO_PERIOD: f32 = 2.0;
/// Number of sound patterns a radio cycles through.
pub const RADIO_PATTERNS: u32 = 8;
/// A bell carried by the hand rings when the carry turns back after a stroke this fast, in
/// m/s over the floor. An unhurried carry moves a toy at 0.2 to 0.5 m/s; a shake of the hand
/// at 3 to 5 turns a second over 5 to 10 cm reaches 1 to 3 m/s.
pub const SHAKE_SPEED: f32 = 0.8;
/// The shortest stroke of a shake, in metres: a twitch of the pointer rings nothing.
pub const SHAKE_REACH: f32 = 0.03;
/// Speeds of a carry under this, in m/s, neither begin a stroke nor turn it.
pub const SHAKE_NOISE: f32 = 0.1;
/// Steps between two `move`s of a bell after which the carry is read as a new one (0.5 s).
pub const SHAKE_GAP: u64 = 30;
/// Length of a string, in metres from its end to the surface of the ball, when `add` gives none.
pub const STRING_LENGTH: f32 = 0.35;
/// Shortest and longest string, in metres.
pub const STRING_RANGE: [f32; 2] = [0.1, 0.8];
/// Height of the middle of a string's end that lies on the floor.
pub const STRING_REST: f32 = 0.01;
/// Steps a string holds in the hand with no word from it (2 s). After them the hand lets go:
/// a page that went away leaves no string in the air.
pub const SWING_HOLD: u32 = 120;

pub(crate) const BODY_TAG: u128 = 0xffff_ffff;
/// A thing touches the body when its surface is this near to the body's surface.
const CONTACT_GAP: f32 = 0.004;
/// Seconds of the timers of the `since` sense at the start of a life.
pub const SINCE_START: f32 = 1000.0;

/// What a moment pays, by component. Curiosity pay belongs to the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pay {
    pub meal: f32,
    pub treat: f32,
    pub stroke: f32,
    pub sleep: f32,
    pub hit: f32,
}

impl Pay {
    pub fn total(&self) -> f32 {
        self.meal + self.treat + self.stroke + self.sleep + self.hit
    }
}

/// Names of the events. The first 14 are the contract's; `sound` (a radio plays a
/// pattern), `switched` (a lamp or radio changed state), `ran` (a wind-up mouse started)
/// and `lifted` (the hand took Mochi off the floor) are added by the room.
pub const EVENT_NAMES: [&str; 18] = [
    "ate", "took", "dropped", "hopped", "landed", "hit", "rang", "pressed", "treat", "stroke",
    "slept", "woke", "said", "heard", "sound", "switched", "ran", "lifted",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EventKind {
    Ate = 0,
    Took,
    Dropped,
    Hopped,
    Landed,
    Hit,
    Rang,
    Pressed,
    Treat,
    Stroke,
    Slept,
    Woke,
    Said,
    Heard,
    Sound,
    Switched,
    Ran,
    Lifted,
}

impl EventKind {
    pub fn name(self) -> &'static str {
        EVENT_NAMES[self as usize]
    }
}

/// Something that happened: what, to which thing (0 for none), and a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub e: EventKind,
    pub id: u32,
    pub v: f32,
}

/// Indices of the five needs.
pub const HUNGER: usize = 0;
pub const TIREDNESS: usize = 1;
pub const BOREDOM: usize = 2;
pub const LONELINESS: usize = 3;
pub const PAIN: usize = 4;

/// Indices of the six timers of the `since` sense.
pub const SINCE_ATE: usize = 0;
pub const SINCE_VOICE: usize = 1;
pub const SINCE_TREAT: usize = 2;
pub const SINCE_STROKE: usize = 3;
pub const SINCE_NEW: usize = 4;
pub const SINCE_WOKE: usize = 5;

/// One thing in the room.
#[derive(Clone, Debug)]
pub struct Thing {
    pub id: u32,
    pub kind: Kind,
    pub form: Form,
    /// Full extents in metres along the thing's own axes.
    pub scale: [f32; 3],
    pub mass: f32,
    pub friction: f32,
    pub bounce: f32,
    pub upright: bool,
    /// Hue in degrees, saturation, lightness.
    pub color: [f32; 3],
    /// A look the player gave in full (kind `other`).
    pub fixed_look: Option<[f32; LOOK]>,
    /// Food: the share of a meal one bite gives.
    pub taste: f32,
    /// Food: index into the stock foods, 255 for a food the player defined.
    pub variety: u8,
    /// Lamp and radio: 1 on, 0 off. Mouse: 1 running. Lever: 1 while cooling down.
    /// Bell: 1 while ringing.
    pub state: f32,
    /// Seconds left of the current state (run, ring, cool-down, time to the next sound).
    pub timer: f32,
    /// Radio: the index of the next sound.
    pub count: u32,
    /// Mouse: the heading it runs along.
    pub course: f32,
    /// Carried in the mouth, or shown at the mouth.
    pub held: bool,
    /// Seconds left for a treat shown at the mouth; 0 for a lasting thing.
    pub shown: f32,
    /// A ball on a string: the string's end.
    pub tether: Option<Tether>,
    /// A bell: how the hand carried it of late.
    pub(crate) shake: Shake,
    pub(crate) pos: [f32; 3],
    pub(crate) quat: [f32; 4],
    pub(crate) body: Option<RigidBodyHandle>,
    pub(crate) col: Option<ColliderHandle>,
}

impl Thing {
    /// The look the eye gets of this thing.
    pub fn look(&self) -> [f32; LOOK] {
        if let Some(l) = self.fixed_look {
            return l;
        }
        let mut color = self.color;
        if self.kind == Kind::Lamp && self.state > 0.5 {
            color[2] = LAMP_ON_LIGHT;
        }
        look(self.form, self.scale, color)
    }

    pub fn is_food(&self) -> bool {
        self.kind == Kind::Food || self.kind == Kind::Treat
    }
}

/// The string of a ball: its end, which the hand holds or which lies on the floor. The end is a
/// kinematic body with no collider. While the hand holds it, a rope joint from it to the ball's
/// middle keeps the ball within `length` of it, so the ball hangs and swings. Let go, the end
/// falls to the floor and lies there; the ball pulls it along when it goes farther than
/// `length`, and the string never holds the ball back.
#[derive(Clone, Debug)]
pub struct Tether {
    /// The middle of the string's end.
    pub pos: [f32; 3],
    /// Metres from the end to the surface of the ball.
    pub length: f32,
    /// The hand holds the end.
    pub held: bool,
    pub(crate) target: [f32; 3],
    /// Upward speed of an end that falls, in m/s.
    pub(crate) fall: f32,
    /// Steps since the hand last gave a place.
    pub(crate) quiet: u32,
    pub(crate) body: RigidBodyHandle,
    pub(crate) joint: Option<ImpulseJointHandle>,
}

/// How the hand carried a bell of late: the place and step of the last `move`, and the
/// stroke under way (its direction over the floor, its fastest speed, its length).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Shake {
    live: bool,
    step: u64,
    at: [f32; 2],
    way: [f32; 2],
    peak: f32,
    reach: f32,
}

/// What the caller asks for when adding a thing.
#[derive(Clone, Debug)]
pub struct AddThing {
    pub kind: Kind,
    /// Place. A negative y puts the thing on the floor.
    pub pos: [f32; 3],
    /// Turn about y in radians.
    pub yaw: f32,
    /// Full extents in metres; the stock extents of the kind when absent.
    pub scale: Option<[f32; 3]>,
    /// Hue in degrees, saturation, lightness.
    pub color: Option<[f32; 3]>,
    /// A look of 8 readings. Its first three readings set the colour. For kind `other`
    /// the whole look is taken as given.
    pub look: Option<[f32; LOOK]>,
    /// Index into the stock foods.
    pub variety: Option<usize>,
    pub taste: Option<f32>,
    pub mass: Option<f32>,
    /// Lamp and radio: switched on.
    pub on: bool,
    /// A ball: a string of this length in metres, its end on the floor beside the ball.
    pub string: Option<f32>,
}

impl AddThing {
    pub fn new(kind: Kind, x: f32, z: f32) -> Self {
        AddThing {
            kind,
            pos: [x, -1.0, z],
            yaw: 0.0,
            scale: None,
            color: None,
            look: None,
            variety: None,
            taste: None,
            mass: None,
            on: false,
            string: None,
        }
    }

    /// A string of `length` metres (`STRING_LENGTH` is the usual one).
    pub fn string(mut self, length: f32) -> Self {
        self.string = Some(length);
        self
    }

    pub fn height(mut self, y: f32) -> Self {
        self.pos[1] = y;
        self
    }

    pub fn yaw(mut self, yaw: f32) -> Self {
        self.yaw = yaw;
        self
    }

    pub fn scale(mut self, scale: [f32; 3]) -> Self {
        self.scale = Some(scale);
        self
    }

    pub fn color(mut self, hue_deg: f32, saturation: f32, lightness: f32) -> Self {
        self.color = Some([hue_deg, saturation, lightness]);
        self
    }

    pub fn variety(mut self, index: usize) -> Self {
        self.variety = Some(index);
        self
    }

    pub fn taste(mut self, taste: f32) -> Self {
        self.taste = Some(taste);
        self
    }

    pub fn mass(mut self, mass: f32) -> Self {
        self.mass = Some(mass);
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }
}

/// The player's hand.
#[derive(Clone, Debug)]
pub struct Hand {
    pub pos: [f32; 3],
    pub target: [f32; 3],
    pub vel: [f32; 3],
    pub down: bool,
    pub treat: bool,
    pub(crate) body: RigidBodyHandle,
    pub(crate) col: ColliderHandle,
}

/// Mochi in the hand: where its middle is carried to, and whether it is being set down.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lift {
    pub(crate) target: [f32; 3],
    pub(crate) down: bool,
    /// Steps since the hand last gave a place.
    pub(crate) quiet: u32,
}

/// A view of Mochi's body for callers and tests.
#[derive(Clone, Copy, Debug)]
pub struct Mochi {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    /// The body's turn as a quaternion [x, y, z, w]: a turn about y by the heading.
    pub quat: [f32; 4],
    /// Heading in the room: 0 faces +z, counted to the left.
    pub heading: f32,
    /// Turn rate about y, in rad/s.
    pub turn: f32,
    /// Turn of the head from the body's heading, in radians to the left.
    pub head: f32,
    pub lying: bool,
    pub on_ground: bool,
    pub in_air: bool,
    /// The hand holds it off the floor, or is setting it down.
    pub lifted: bool,
    /// Id of the thing in the mouth.
    pub carried: Option<u32>,
    /// 0 empty, 1 holding, 2 biting.
    pub mouth: u8,
    pub speaking: bool,
}

struct Bump {
    a: u32,
    b: u32,
    va: [f32; 3],
    vb: [f32; 3],
}

/// Collects the contacts that begin during a physics step.
#[derive(Default)]
struct Bumps(Mutex<Vec<Bump>>);

impl EventHandler for Bumps {
    fn handle_collision_event(
        &self,
        bodies: &RigidBodySet,
        colliders: &ColliderSet,
        event: CollisionEvent,
        _pair: Option<&ContactPair>,
    ) {
        if let CollisionEvent::Started(c1, c2, _) = event {
            let read = |c: ColliderHandle| {
                let co = colliders.get(c)?;
                let v = co
                    .parent()
                    .and_then(|h| bodies.get(h))
                    .map(|rb| rb.linvel())
                    .unwrap_or(Vector::ZERO);
                Some((co.user_data as u32, [v.x, v.y, v.z]))
            };
            if let (Some((a, va)), Some((b, vb))) = (read(c1), read(c2)) {
                if let Ok(mut list) = self.0.lock() {
                    list.push(Bump { a, b, va, vb });
                }
            }
        }
    }

    fn handle_contact_force_event(
        &self,
        _dt: Real,
        _bodies: &RigidBodySet,
        _colliders: &ColliderSet,
        _pair: &ContactPair,
        _total_force_magnitude: Real,
    ) {
    }

    fn handle_soft_body_tear_event(&self, _soft_bodies: &SoftBodySet, _event: &SoftBodyTearEvent) {
    }
}

/// Mochi's room.
pub struct World {
    pub(crate) spec: &'static Spec,
    pub(crate) phys: PhysicsWorld,
    bumps: Bumps,
    pub(crate) rng: Rng,
    pub(crate) seed: u64,
    pub(crate) steps: u64,
    pub(crate) day: f32,
    pub(crate) dt: f32,

    pub(crate) body: RigidBodyHandle,
    pub(crate) body_col: ColliderHandle,
    pub(crate) answers: [u8; SLOTS],
    pub(crate) head: f32,
    pub(crate) head_target: f32,
    pub(crate) lying: bool,
    pub(crate) grounded: bool,
    pub(crate) air_steps: u32,
    hop_wait: u32,
    hop_speed: f32,
    /// The thing the last hop pawed (0 for none), until the body's feet are down again.
    pawed: u32,
    fall_peak: f32,
    land_quiet: u32,
    pub(crate) carried: Option<u32>,
    bite_wait: u32,
    pub(crate) speaking: bool,

    /// The five needs, kept in double precision: one step moves a need by a few
    /// millionths.
    pub(crate) needs: [f64; 5],
    /// Physics steps since each of the six events of the `since` sense.
    pub(crate) since: [u32; 6],
    pub(crate) known: Vec<u32>,

    pub(crate) things: Vec<Thing>,
    pub(crate) next_id: u32,
    pub(crate) hand: Option<Hand>,
    pub(crate) lift: Option<Lift>,
    pub(crate) light: Option<[f32; 2]>,

    pub(crate) pay: Pay,
    /// The fall of tiredness while lying since the last senses, for the sleep pay.
    pub(crate) sleep_fall: f64,
    pub(crate) sectors: [bool; 8],
    pub(crate) stroke_touch: bool,
    pub(crate) hit_touch: bool,
    stroke_time: f32,
    stroke_wait: f32,
    pub(crate) events: Vec<Event>,
    pub(crate) events_base: u64,
    pub(crate) scene_cursor: u64,
    pub(crate) sense_cursor: u64,

    pub(crate) script: Option<Script>,
}

fn v3(a: [f32; 3]) -> Vector {
    Vector::new(a[0], a[1], a[2])
}

fn a3(v: Vector) -> [f32; 3] {
    [v.x, v.y, v.z]
}

fn rot(q: [f32; 4]) -> Rotation {
    Rotation::from_xyzw(q[0], q[1], q[2], q[3])
}

fn a4(q: &Rotation) -> [f32; 4] {
    [q.x, q.y, q.z, q.w]
}

impl World {
    /// An empty room with Mochi in the middle, facing the viewer.
    pub fn new(seed: u64) -> World {
        let spec = spec();
        let mut phys = PhysicsWorld::new();
        phys.gravity = Vector::new(0.0, spec.gravity, 0.0);
        phys.integration_parameters.dt = spec.dt();

        let [fx, fz] = spec.floor;
        let wh = spec.wall_height;
        let t = 0.25;
        let slab = |x: f32, y: f32, z: f32, hx: f32, hy: f32, hz: f32, friction: f32| {
            ColliderBuilder::cuboid(hx, hy, hz)
                .translation(Vector::new(x, y, z))
                .friction(friction)
                .restitution(0.0)
                .user_data(0)
        };
        let (cx, cz) = (0.5 * fx, 0.5 * fz);
        phys.insert_collider(slab(cx, -t, cz, cx + 2.0 * t, t, cz + 2.0 * t, 0.8), None);
        phys.insert_collider(slab(cx, wh + t, cz, cx + 2.0 * t, t, cz + 2.0 * t, 0.3), None);
        phys.insert_collider(slab(-t, 0.5 * wh, cz, t, 0.5 * wh + t, cz + 2.0 * t, 0.3), None);
        phys.insert_collider(slab(fx + t, 0.5 * wh, cz, t, 0.5 * wh + t, cz + 2.0 * t, 0.3), None);
        phys.insert_collider(slab(cx, 0.5 * wh, -t, cx + 2.0 * t, 0.5 * wh + t, t, 0.3), None);
        phys.insert_collider(slab(cx, 0.5 * wh, fz + t, cx + 2.0 * t, 0.5 * wh + t, t, 0.3), None);

        let rb = RigidBodyBuilder::dynamic()
            .translation(Vector::new(cx, spec.radius, cz))
            .enabled_rotations(false, true, false)
            .can_sleep(false);
        let col = ColliderBuilder::ball(spec.radius)
            .mass(spec.mass)
            .friction(0.0)
            .friction_combine_rule(CoefficientCombineRule::Min)
            .restitution(0.0)
            .restitution_combine_rule(CoefficientCombineRule::Min)
            .active_events(ActiveEvents::COLLISION_EVENTS)
            .user_data(BODY_TAG);
        let (body, body_col) = phys.insert(rb, col);

        // The launch speed whose discrete flight peaks at hop_height. The engine applies
        // gravity in substeps: velocity first, then place.
        let g = -spec.gravity;
        let dt = spec.dt();
        let sub = dt / phys.integration_parameters.num_solver_iterations.max(1) as f32;
        let hop_speed = 0.5 * g * sub + sqrt(0.25 * g * g * sub * sub + 2.0 * g * spec.hop_height);

        let mut since = [(SINCE_START * spec.physics_hz as f32) as u32; 6];
        since[SINCE_WOKE] = 0;

        World {
            spec,
            phys,
            bumps: Bumps::default(),
            rng: Rng::new(seed),
            seed,
            steps: 0,
            day: 1.0,
            dt,
            body,
            body_col,
            answers: [1, 1, 0, 1, 0, 0],
            head: 0.0,
            head_target: 0.0,
            lying: false,
            grounded: true,
            air_steps: 0,
            hop_wait: 0,
            hop_speed,
            pawed: 0,
            fall_peak: 0.0,
            land_quiet: 0,
            carried: None,
            bite_wait: 0,
            speaking: false,
            needs: [0.3f32, 0.1, 0.2, 0.2, 0.0].map(|n| n as f64),
            since,
            known: Vec::new(),
            things: Vec::new(),
            next_id: FIRST_ID,
            hand: None,
            lift: None,
            light: None,
            pay: Pay::default(),
            sleep_fall: 0.0,
            sectors: [false; 8],
            stroke_touch: false,
            hit_touch: false,
            stroke_time: 0.0,
            stroke_wait: 0.0,
            events: Vec::new(),
            events_base: 0,
            scene_cursor: 0,
            sense_cursor: 0,
            script: None,
        }
    }

    // ----------------------------------------------------------------- reading

    /// The contract the room was built from.
    pub fn spec(&self) -> &'static Spec {
        self.spec
    }

    /// Seconds of this life, in physics time.
    pub fn time(&self) -> f32 {
        (self.steps as f64 * self.dt as f64) as f32
    }

    /// Physics steps of this life.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Hunger, tiredness, boredom, loneliness, pain, each from 0 to 1.
    pub fn needs(&self) -> [f32; 5] {
        self.needs.map(|n| n as f32)
    }

    pub fn set_needs(&mut self, needs: [f32; 5]) {
        for (i, n) in needs.iter().enumerate() {
            if n.is_finite() {
                self.needs[i] = clamp01(*n) as f64;
            }
        }
    }

    /// Seconds since it ate, heard a voice, got a treat, was stroked, saw a new thing, woke.
    pub fn since(&self) -> [f32; 6] {
        self.since.map(|steps| steps as f32 * self.dt)
    }

    fn lower(&mut self, need: usize, by: f32) -> f32 {
        let before = self.needs[need];
        let after = (before - by as f64).clamp(0.0, 1.0);
        self.needs[need] = after;
        (before - after) as f32
    }

    /// How fast the needs' clock runs against physics time.
    pub fn day(&self) -> f32 {
        self.day
    }

    /// Sets how fast the needs' clock runs against physics time (1 is real time).
    pub fn set_day(&mut self, scale: f32) {
        if scale.is_finite() {
            self.day = clamp(scale, 0.0, 100_000.0);
        }
    }

    pub fn things(&self) -> &[Thing] {
        &self.things
    }

    pub fn thing(&self, id: u32) -> Option<&Thing> {
        self.things.iter().find(|t| t.id == id)
    }

    pub(crate) fn index_of(&self, id: u32) -> Option<usize> {
        self.things.iter().position(|t| t.id == id)
    }

    pub fn hand(&self) -> Option<&Hand> {
        self.hand.as_ref()
    }

    /// Bodies and joints in the physics engine. Mochi, each thing out of the mouth, the hand
    /// and the end of each string have a body; a string in the hand has a joint.
    pub fn physics_counts(&self) -> (usize, usize) {
        (self.phys.bodies.len(), self.phys.impulse_joints.len())
    }

    pub fn light(&self) -> Option<[f32; 2]> {
        self.light
    }

    /// Place and turn of a thing: position and quaternion [x, y, z, w].
    pub fn pose(&self, id: u32) -> Option<([f32; 3], [f32; 4])> {
        self.thing(id).map(|t| self.pose_of(t))
    }

    pub(crate) fn pose_of(&self, t: &Thing) -> ([f32; 3], [f32; 4]) {
        match t.body.and_then(|h| self.phys.bodies.get(h)) {
            Some(rb) => (a3(rb.translation()), a4(rb.rotation())),
            None => (t.pos, t.quat),
        }
    }

    /// Velocity of a thing in m/s.
    pub fn velocity(&self, id: u32) -> Option<[f32; 3]> {
        self.thing(id).map(|t| self.velocity_of(t).0)
    }

    pub(crate) fn velocity_of(&self, t: &Thing) -> ([f32; 3], [f32; 3]) {
        match t.body.and_then(|h| self.phys.bodies.get(h)) {
            Some(rb) => (a3(rb.linvel()), a3(rb.angvel())),
            None => ([0.0; 3], [0.0; 3]),
        }
    }

    /// Mochi's body.
    pub fn mochi(&self) -> Mochi {
        let rb = &self.phys.bodies[self.body];
        let mouth = if self.carried.is_some() {
            1
        } else if self.answers[3] == 2 {
            2
        } else {
            0
        };
        Mochi {
            pos: a3(rb.translation()),
            vel: a3(rb.linvel()),
            quat: a4(rb.rotation()),
            heading: yaw_of(a4(rb.rotation())),
            turn: rb.angvel().y,
            head: self.head,
            lying: self.lying,
            on_ground: self.grounded,
            in_air: self.air_steps >= 3,
            lifted: self.lift.is_some(),
            carried: self.carried,
            mouth,
            speaking: self.speaking,
        }
    }

    /// The six answers that hold.
    pub fn answers(&self) -> [u8; SLOTS] {
        self.answers
    }

    /// Where the mouth is: a point ahead of the head, at the height of the body's middle.
    pub(crate) fn mouth_place(&self, ahead: f32) -> ([f32; 3], f32) {
        let m = self.mochi();
        let dir = m.heading + m.head;
        let (dx, dz) = heading_dir(dir);
        let d = self.spec.radius + ahead;
        let [fx, fz] = self.spec.floor;
        let margin = ahead.max(0.01);
        (
            [
                clamp(m.pos[0] + dx * d, margin, fx - margin),
                m.pos[1],
                clamp(m.pos[2] + dz * d, margin, fz - margin),
            ],
            dir,
        )
    }

    // ----------------------------------------------------------------- acting

    /// Sets the six answers: drive (back, stay, ahead), turn (right, none, left),
    /// hop (no, hop), mouth (let go, hold, take), voice (quiet, speak), lie (up, down).
    /// Each holds until the next call. An answer outside its slot is cut to the slot.
    pub fn act(&mut self, answers: [u8; SLOTS]) {
        let mut a = answers;
        for (i, w) in self.spec.action_widths.iter().enumerate() {
            if a[i] >= *w {
                a[i] = *w - 1;
            }
        }
        if a[4] == 1 && self.answers[4] == 0 {
            self.push(EventKind::Said, 0, 0.0);
        }
        self.speaking = a[4] == 1;
        self.answers = a;
    }

    /// Sets the bearing the head turns to, in radians to the left of the body's heading.
    /// It is cut to the head's range and reached at a limited rate.
    pub fn set_head(&mut self, bearing: f32) {
        if bearing.is_finite() {
            let lim = self.spec.head_turn;
            self.head_target = clamp(wrap(bearing), -lim, lim);
        }
    }

    /// Reports the curiosity pay of a moment: boredom falls with it.
    pub fn curiosity(&mut self, amount: f32) {
        if amount.is_finite() && amount > 0.0 {
            self.lower(BOREDOM, BOREDOM_PER_CURIOSITY * amount);
        }
    }

    /// Puts Mochi at a place on the floor with a heading, at rest.
    pub fn place_mochi(&mut self, x: f32, z: f32, heading: f32) {
        let y = self.spec.radius;
        self.place_mochi_at([x, y, z], heading);
    }

    /// Puts Mochi at a place in the room with a heading, at rest.
    pub fn place_mochi_at(&mut self, pos: [f32; 3], heading: f32) {
        self.place_mochi_pose(pos, quat_yaw(heading));
    }

    pub(crate) fn place_mochi_pose(&mut self, pos: [f32; 3], quat: [f32; 4]) {
        let rb = &mut self.phys.bodies[self.body];
        rb.set_position(Pose::from_parts(v3(pos), rot(quat)), true);
        rb.set_linvel(Vector::ZERO, true);
        rb.set_angvel(Vector::ZERO, true);
        self.fall_peak = 0.0;
        self.air_steps = 0;
    }

    pub(crate) fn push(&mut self, e: EventKind, id: u32, v: f32) {
        if self.events.len() >= 512 {
            let cut = self.events.len() - 256;
            self.events.drain(..cut);
            self.events_base += cut as u64;
            let base = self.events_base;
            self.scene_cursor = self.scene_cursor.max(base);
            self.sense_cursor = self.sense_cursor.max(base);
        }
        self.events.push(Event { e, id, v });
    }

    /// The events after a cursor, and the cursor after them.
    pub(crate) fn events_after(&self, cursor: u64) -> (Vec<Event>, u64) {
        let from = cursor.saturating_sub(self.events_base) as usize;
        let from = from.min(self.events.len());
        (
            self.events[from..].to_vec(),
            self.events_base + self.events.len() as u64,
        )
    }

    pub(crate) fn trim_events(&mut self) {
        let keep = self.scene_cursor.min(self.sense_cursor);
        let cut = keep.saturating_sub(self.events_base) as usize;
        let cut = cut.min(self.events.len());
        if cut > 0 {
            self.events.drain(..cut);
            self.events_base += cut as u64;
        }
    }

    // ----------------------------------------------------------------- things

    /// Adds a thing and gives its id.
    pub fn add(&mut self, a: AddThing) -> Result<u32, String> {
        match a.kind {
            Kind::Hand => {
                let y = if a.pos[1] < 0.0 { 0.3 } else { a.pos[1] };
                self.set_hand(Some([a.pos[0], y, a.pos[2]]), false, None);
                return Ok(HAND_ID);
            }
            Kind::Light => {
                self.set_light(Some([a.pos[0], a.pos[2]]));
                return Ok(LIGHT_ID);
            }
            _ => {}
        }
        if self.things.len() >= MAX_THINGS {
            return Err(format!("the room holds at most {MAX_THINGS} things"));
        }
        if !(a.pos[0].is_finite() && a.pos[1].is_finite() && a.pos[2].is_finite()) {
            return Err("pos is not finite".into());
        }
        let st = stock(a.kind);
        let mut form = st.form;
        let mut scale = st.scale;
        let mut color = st.color;
        let mut taste = 0.0;
        let mut variety = 255u8;
        if a.kind == Kind::Food {
            let i = a.variety.unwrap_or(0).min(FOODS.len() - 1);
            form = FOODS[i].form;
            scale = FOODS[i].scale;
            color = FOODS[i].color;
            taste = FOODS[i].taste;
            variety = i as u8;
        }
        if let Some(s) = a.scale {
            if !(s[0].is_finite() && s[1].is_finite() && s[2].is_finite()) {
                return Err("scale is not finite".into());
            }
            let lim = |x: f32| clamp(x, 0.01, 2.0);
            scale = [lim(s[0]), lim(s[1]), lim(s[2])];
        }
        scale = form.fit(scale);
        let stock_volume = st.scale[0] * st.scale[1] * st.scale[2];
        let volume = scale[0] * scale[1] * scale[2];
        let mut mass = if a.kind == Kind::Other {
            clamp(volume * OTHER_DENSITY, 0.02, 20.0)
        } else if a.scale.is_some() && a.kind != Kind::Food {
            clamp(st.mass * volume / stock_volume, 0.005, 50.0)
        } else {
            st.mass
        };
        if let Some(m) = a.mass {
            if m.is_finite() {
                mass = clamp(m, 0.005, 50.0);
            }
        }
        let mut fixed_look = None;
        if let Some(l) = a.look {
            let mut l8 = [0.0; LOOK];
            for i in 0..LOOK {
                l8[i] = if l[i].is_finite() { clamp01(l[i]) } else { 0.0 };
            }
            color = crate::kinds::color_of_look(&l8);
            if a.kind == Kind::Other {
                fixed_look = Some(l8);
            }
        }
        if let Some(c) = a.color {
            if c[0].is_finite() && c[1].is_finite() && c[2].is_finite() {
                color = [c[0], clamp01(c[1]), clamp01(c[2])];
            }
        }
        if let Some(t) = a.taste {
            if t.is_finite() {
                taste = clamp(t, -4.0, 4.0);
                if a.variety.is_none() {
                    variety = 255;
                }
            }
        }
        let on = a.on && matches!(a.kind, Kind::Lamp | Kind::Radio);
        let string = match a.string {
            Some(_) if a.kind != Kind::Ball => return Err("a string is tied to a ball".into()),
            Some(l) if !l.is_finite() => return Err("string length is not finite".into()),
            Some(l) => Some(clamp(l, STRING_RANGE[0], STRING_RANGE[1])),
            None => None,
        };
        let id = self.next_id;
        self.next_id += 1;
        let course = if a.yaw.is_finite() { a.yaw } else { 0.0 };
        let thing = Thing {
            id,
            kind: a.kind,
            form,
            scale,
            mass,
            friction: st.friction,
            bounce: st.bounce,
            upright: st.upright,
            color,
            fixed_look,
            taste,
            variety,
            state: if on { 1.0 } else { 0.0 },
            timer: 0.0,
            count: (id * 3) % RADIO_PATTERNS,
            course,
            held: false,
            shown: 0.0,
            tether: None,
            shake: Shake::default(),
            pos: [0.0; 3],
            quat: [0.0, 0.0, 0.0, 1.0],
            body: None,
            col: None,
        };
        let pos = self.resting_place(&thing, a.pos);
        self.things.push(thing);
        let idx = self.things.len() - 1;
        self.make_body(idx, pos, quat_yaw(course), [0.0; 3], [0.0; 3]);
        if let Some(length) = string {
            // The end lies on the floor toward the viewer, four fifths of the string away.
            let [fx, fz] = self.spec.floor;
            let end = [
                clamp(pos[0], 0.02, fx - 0.02),
                STRING_REST,
                clamp(pos[2] + 0.8 * length, 0.02, fz - 0.02),
            ];
            self.make_tether(idx, end, length);
        }
        Ok(id)
    }

    /// Gives thing `idx` a string whose end lies at `end`, not held.
    pub(crate) fn make_tether(&mut self, idx: usize, end: [f32; 3], length: f32) {
        let rb = RigidBodyBuilder::kinematic_position_based().translation(v3(end));
        let body = self.phys.insert_body(rb);
        self.things[idx].tether = Some(Tether {
            pos: end,
            length,
            held: false,
            target: end,
            fall: 0.0,
            quiet: 0,
            body,
            joint: None,
        });
    }

    /// The rope from a held string's end to the ball's middle, when the ball has a body.
    fn tie(&mut self, idx: usize) {
        let t = &self.things[idx];
        let (Some(ball), Some(tether)) = (t.body, t.tether.as_ref()) else {
            return;
        };
        if !tether.held || tether.joint.is_some() {
            return;
        }
        let reach = tether.length + 0.5 * t.scale[0];
        let rope = RopeJointBuilder::new(reach).contacts_enabled(false);
        let end = tether.body;
        let joint = self.phys.insert_impulse_joint(end, ball, rope);
        if let Some(tether) = self.things[idx].tether.as_mut() {
            tether.joint = Some(joint);
        }
    }

    /// The hand lets go of a string: the rope goes and the end falls to the floor.
    fn let_go_string(&mut self, idx: usize) {
        let Some(tether) = self.things[idx].tether.as_mut() else {
            return;
        };
        tether.held = false;
        tether.fall = 0.0;
        tether.quiet = 0;
        if let Some(joint) = tether.joint.take() {
            self.phys.remove_impulse_joint(joint);
        }
    }

    /// The hand holds a ball's string at `pos`, or with `None` lets go of it. The end follows
    /// the place given at `HAND_SPEED` at most, inside the room; the ball hangs from it on the
    /// rope and swings as it moves. A ball in Mochi's mouth cannot be swung: the answer is
    /// false. A hand that gives no place for `SWING_HOLD` steps lets go.
    pub fn swing(&mut self, id: u32, pos: Option<[f32; 3]>) -> bool {
        let Some(idx) = self.index_of(id) else {
            return false;
        };
        if self.things[idx].tether.is_none() {
            return false;
        }
        let Some(p) = pos else {
            self.let_go_string(idx);
            return true;
        };
        if !(p[0].is_finite() && p[1].is_finite() && p[2].is_finite()) || self.things[idx].held {
            return false;
        }
        let [fx, fz] = self.spec.floor;
        let target = [
            clamp(p[0], 0.02, fx - 0.02),
            clamp(p[1], STRING_REST, self.spec.wall_height - 0.02),
            clamp(p[2], 0.02, fz - 0.02),
        ];
        if let Some(tether) = self.things[idx].tether.as_mut() {
            tether.target = target;
            tether.quiet = 0;
            tether.fall = 0.0;
            tether.held = true;
        }
        self.tie(idx);
        true
    }

    /// The end of a ball's string and whether the hand holds it.
    pub fn string_end(&self, id: u32) -> Option<([f32; 3], bool)> {
        let t = self.thing(id)?.tether.as_ref()?;
        Some((t.pos, t.held))
    }

    /// Adds a stock thing on the floor and gives its id (0 when the room is full).
    pub fn put(&mut self, kind: Kind, x: f32, z: f32) -> u32 {
        self.add(AddThing::new(kind, x, z)).unwrap_or(0)
    }

    /// A place inside the room for a thing: a negative height means resting on the floor.
    fn resting_place(&self, t: &Thing, pos: [f32; 3]) -> [f32; 3] {
        let [fx, fz] = self.spec.floor;
        let half = 0.5 * t.scale[1];
        let margin = (0.5 * t.scale[0].min(t.scale[2])).min(0.4 * fx.min(fz));
        let y = if pos[1] < half { half + 0.001 } else { pos[1].min(self.spec.wall_height - half) };
        [
            clamp(pos[0], margin, fx - margin),
            y,
            clamp(pos[2], margin, fz - margin),
        ]
    }

    pub(crate) fn make_body(
        &mut self,
        idx: usize,
        pos: [f32; 3],
        quat: [f32; 4],
        linvel: [f32; 3],
        angvel: [f32; 3],
    ) {
        let t = &self.things[idx];
        let (lin, ang) = match t.kind {
            Kind::Ball => (0.6, 0.6),
            _ => (0.2, 1.0),
        };
        let mut rb = RigidBodyBuilder::dynamic()
            .pose(Pose::from_parts(v3(pos), rot(quat)))
            .linvel(v3(linvel))
            .angvel(v3(angvel))
            .linear_damping(lin)
            .angular_damping(ang);
        if t.upright {
            rb = rb.enabled_rotations(false, true, false);
        }
        if t.kind == Kind::Ball {
            rb = rb.ccd_enabled(true);
        }
        let mut col = t
            .form
            .collider(t.scale)
            .mass(t.mass)
            .friction(t.friction)
            .restitution(t.bounce)
            .user_data(t.id as u128);
        if t.bounce > 0.3 {
            col = col.restitution_combine_rule(CoefficientCombineRule::Max);
        }
        if matches!(t.kind, Kind::Bell | Kind::Mouse | Kind::Lamp | Kind::Lever) {
            col = col.active_events(ActiveEvents::COLLISION_EVENTS);
        }
        let mut rb = rb.build();
        rb.activation_mut().normalized_linear_threshold = 0.05;
        rb.activation_mut().angular_threshold = 0.1;
        let (b, c) = self.phys.insert(rb, col);
        let t = &mut self.things[idx];
        t.body = Some(b);
        t.col = Some(c);
        t.pos = pos;
        t.quat = quat;
    }

    fn drop_body(&mut self, idx: usize) {
        // A ball that leaves the physics (into the mouth, or out of the room) leaves the hand's
        // string as well: the hand lets go of it.
        self.let_go_string(idx);
        let (p, q) = self.pose_of(&self.things[idx]);
        if let Some(h) = self.things[idx].body.take() {
            self.phys.remove_body(h);
        }
        let t = &mut self.things[idx];
        t.col = None;
        t.pos = p;
        t.quat = q;
    }

    /// Removes a thing. Gives false when no thing has the id.
    pub fn remove(&mut self, id: u32) -> bool {
        if id == HAND_ID {
            let had = self.hand.is_some();
            self.set_hand(None, false, None);
            return had;
        }
        if id == LIGHT_ID {
            let had = self.light.is_some();
            self.light = None;
            return had;
        }
        let Some(idx) = self.index_of(id) else {
            return false;
        };
        if self.carried == Some(id) {
            self.carried = None;
        }
        self.drop_body(idx);
        if let Some(tether) = self.things[idx].tether.take() {
            self.phys.remove_body(tether.body);
        }
        self.things.remove(idx);
        true
    }

    /// Moves a thing to a place, at rest. A negative height puts it on the floor.
    pub fn move_thing(&mut self, id: u32, pos: [f32; 3]) -> bool {
        if !(pos[0].is_finite() && pos[1].is_finite() && pos[2].is_finite()) {
            return false;
        }
        if id == HAND_ID {
            let down = self.hand.as_ref().map(|h| h.down).unwrap_or(false);
            let y = if pos[1] < 0.0 { 0.3 } else { pos[1] };
            self.set_hand(Some([pos[0], y, pos[2]]), down, None);
            return true;
        }
        if id == LIGHT_ID {
            self.set_light(Some([pos[0], pos[2]]));
            return true;
        }
        let Some(idx) = self.index_of(id) else {
            return false;
        };
        if self.things[idx].shown > 0.0 {
            return false;
        }
        if self.carried == Some(id) {
            self.release(false);
        }
        // The hand that carries a ball on a string holds the ball and lets go of the string.
        self.let_go_string(idx);
        let place = self.resting_place(&self.things[idx], pos);
        let Some(h) = self.things[idx].body else {
            return false;
        };
        let rb = &mut self.phys.bodies[h];
        rb.set_translation(v3(place), true);
        rb.set_linvel(Vector::ZERO, true);
        rb.set_angvel(Vector::ZERO, true);
        if self.things[idx].kind == Kind::Bell {
            if let Some(speed) = self.shaken(idx, place) {
                self.bumped(id, HAND_ID, speed);
            }
        }
        true
    }

    /// Reads a shake from the successive `move`s of a bell. The velocity over the floor between
    /// two moves is measured by the room's steps. A stroke runs while the carry keeps its
    /// direction; a carry that turns back by more than a right angle ends it. A stroke that
    /// reached `SHAKE_SPEED` over `SHAKE_REACH` or more gives its fastest speed: the bell rings
    /// as the hand turns it back. Speeds under `SHAKE_NOISE` are rests and turn nothing, and a
    /// pause of `SHAKE_GAP` steps begins a new carry.
    fn shaken(&mut self, idx: usize, place: [f32; 3]) -> Option<f32> {
        let steps = self.steps;
        let dt = self.dt;
        let s = &mut self.things[idx].shake;
        let at = [place[0], place[2]];
        if !s.live || steps > s.step + SHAKE_GAP {
            *s = Shake { live: true, step: steps, at, ..Shake::default() };
            return None;
        }
        let d = [at[0] - s.at[0], at[1] - s.at[1]];
        if steps == s.step {
            // Two moves within one step: the later place stands for the step.
            s.at = at;
            return None;
        }
        let moved = hypot(d[0], d[1]);
        let speed = moved / ((steps - s.step) as f32 * dt);
        s.step = steps;
        s.at = at;
        if speed < SHAKE_NOISE {
            return None;
        }
        let unit = [d[0] / moved, d[1] / moved];
        let along = unit[0] * s.way[0] + unit[1] * s.way[1];
        if s.peak > 0.0 && along < 0.0 {
            let (peak, reach) = (s.peak, s.reach);
            s.way = unit;
            s.peak = speed;
            s.reach = moved;
            return (peak >= SHAKE_SPEED && reach >= SHAKE_REACH).then_some(peak);
        }
        s.way = unit;
        s.peak = s.peak.max(speed);
        s.reach += moved;
        None
    }

    /// The hand takes Mochi off the floor and carries it to `pos`, the place of its middle,
    /// or with `None` sets it down where it is. A lifted Mochi follows the place given at
    /// `LIFT_SPEED` at most; it neither walks nor hops, and it can turn. A Mochi that lay
    /// gets up as it is lifted. The first call of a lift tells the event `lifted`. A hand
    /// that gives no place for `LIFT_HOLD` steps sets it down.
    pub fn lift_mochi(&mut self, pos: Option<[f32; 3]>) {
        let Some(p) = pos else {
            if let Some(lift) = self.lift.as_mut() {
                lift.down = true;
            }
            return;
        };
        if !(p[0].is_finite() && p[1].is_finite() && p[2].is_finite()) {
            return;
        }
        let r = self.spec.radius;
        let [fx, fz] = self.spec.floor;
        let target = [
            clamp(p[0], r, fx - r),
            clamp(p[1], r, self.spec.wall_height - r),
            clamp(p[2], r, fz - r),
        ];
        if self.lift.is_none() {
            if self.lying {
                self.lying = false;
                self.since[SINCE_WOKE] = 0;
                self.push(EventKind::Woke, 0, 0.0);
            }
            self.push(EventKind::Lifted, HAND_ID, target[1]);
        }
        self.lift = Some(Lift { target, down: false, quiet: 0 });
    }

    /// Whether the hand holds Mochi off the floor or is setting it down.
    pub fn lifted(&self) -> bool {
        self.lift.is_some()
    }

    /// A thing leaves the hand at a velocity, `TOSS_SPEED` at most. The hand throws what the
    /// mouth can carry: a thing heavier than the body's `carry_mass` stays where it is, and
    /// so do a thing in Mochi's mouth and a treat at its mouth. A thing this light at this
    /// speed is no hit where it strikes the body.
    pub fn toss(&mut self, id: u32, vel: [f32; 3]) -> bool {
        if !(vel[0].is_finite() && vel[1].is_finite() && vel[2].is_finite()) {
            return false;
        }
        let Some(idx) = self.index_of(id) else {
            return false;
        };
        let t = &self.things[idx];
        if t.shown > 0.0 || self.carried == Some(id) || t.mass > self.spec.carry_mass {
            return false;
        }
        let Some(h) = self.things[idx].body else {
            return false;
        };
        // A ball on a string flies free of the hand: its string trails behind it.
        self.let_go_string(idx);
        let speed = sqrt(vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]);
        let k = if speed > TOSS_SPEED { TOSS_SPEED / speed } else { 1.0 };
        let rb = &mut self.phys.bodies[h];
        rb.set_linvel(Vector::new(vel[0] * k, vel[1] * k, vel[2] * k), true);
        true
    }

    /// A touch of the hand's finger on a thing: a radio and a lamp switch, a lever gives
    /// food, a bell rings, a wind-up mouse starts. Other things take no notice.
    pub fn poke(&mut self, id: u32) -> bool {
        let Some(idx) = self.index_of(id) else {
            return false;
        };
        if self.things[idx].kind == Kind::Radio {
            return self.switch(id, None);
        }
        self.bumped(id, HAND_ID, 1.0);
        true
    }

    /// Switches a lamp or a radio. `on` absent toggles it.
    pub fn switch(&mut self, id: u32, on: Option<bool>) -> bool {
        let Some(idx) = self.index_of(id) else {
            return false;
        };
        if !matches!(self.things[idx].kind, Kind::Lamp | Kind::Radio) {
            return false;
        }
        let was = self.things[idx].state > 0.5;
        let to = on.unwrap_or(!was);
        if to != was {
            let t = &mut self.things[idx];
            t.state = if to { 1.0 } else { 0.0 };
            t.timer = 0.5;
            self.push(EventKind::Switched, id, if to { 1.0 } else { 0.0 });
        }
        true
    }

    /// Sets the light dot on the floor, or takes it away.
    pub fn set_light(&mut self, at: Option<[f32; 2]>) {
        let [fx, fz] = self.spec.floor;
        self.light = match at {
            Some([x, z]) if x.is_finite() && z.is_finite() => {
                Some([clamp(x, 0.0, fx), clamp(z, 0.0, fz)])
            }
            _ => None,
        };
    }

    /// Moves the hand toward a place, or takes it away. `treat` sets whether it holds
    /// a treat; `None` leaves that as it is. With `down` the hand is a solid ball; held up
    /// it touches nothing.
    pub fn set_hand(&mut self, pos: Option<[f32; 3]>, down: bool, treat: Option<bool>) {
        let Some(p) = pos else {
            if let Some(h) = self.hand.take() {
                self.phys.remove_body(h.body);
            }
            return;
        };
        if !(p[0].is_finite() && p[1].is_finite() && p[2].is_finite()) {
            return;
        }
        let [fx, fz] = self.spec.floor;
        let r = HAND_RADIUS;
        let target = [
            clamp(p[0], r, fx - r),
            clamp(p[1], r, self.spec.wall_height - r),
            clamp(p[2], r, fz - r),
        ];
        match self.hand.as_mut() {
            Some(h) => {
                h.target = target;
                h.down = down;
                if let Some(t) = treat {
                    h.treat = t;
                }
            }
            None => {
                let rb = RigidBodyBuilder::kinematic_position_based().translation(v3(target));
                let col = ColliderBuilder::ball(r)
                    .friction(0.6)
                    .restitution(0.0)
                    .user_data(HAND_ID as u128);
                let (body, col) = self.phys.insert(rb, col);
                self.hand = Some(Hand {
                    pos: target,
                    target,
                    vel: [0.0; 3],
                    down,
                    treat: treat.unwrap_or(false),
                    body,
                    col,
                });
            }
        }
        // A hand held up touches nothing: it shows, strokes and keeps company. Pressed down
        // it is a solid ball that pushes toys and can strike.
        if let Some(h) = &self.hand {
            if let Some(col) = self.phys.colliders.get_mut(h.col) {
                col.set_enabled(down);
            }
        }
    }

    /// A stroke: from the page's stroke message, or from the hand moving slowly on top
    /// of Mochi. It is felt at once and paid at most once per `STROKE_GAP`.
    pub fn stroke(&mut self) {
        self.stroke_touch = true;
        if self.stroke_wait <= 0.0 {
            self.stroke_wait = STROKE_GAP;
            // A stroke is paid by the loneliness it takes away, as a meal is by hunger.
            let fall = self.lower(LONELINESS, self.spec.lonely_stroke);
            let pay = self.spec.pay_stroke_gain * fall;
            self.pay.stroke += pay;
            self.since[SINCE_STROKE] = 0;
            self.push(EventKind::Stroke, HAND_ID, pay);
        }
    }

    /// The reward button: pays at once and shows a treat at the mouth.
    pub fn reward(&mut self) -> u32 {
        // A treat that is shown from an earlier press goes first.
        if let Some(i) = self.things.iter().position(|t| t.shown > 0.0) {
            self.things.remove(i);
        }
        let st = stock(Kind::Treat);
        let id = self.next_id;
        self.next_id += 1;
        let (pos, dir) = self.mouth_place(0.5 * st.scale[0]);
        self.things.push(Thing {
            id,
            kind: Kind::Treat,
            form: st.form,
            scale: st.scale,
            mass: st.mass,
            friction: st.friction,
            bounce: st.bounce,
            upright: st.upright,
            color: st.color,
            fixed_look: None,
            taste: 0.0,
            variety: 255,
            state: 0.0,
            timer: 0.0,
            count: 0,
            course: 0.0,
            held: true,
            shown: TREAT_SHOW,
            tether: None,
            shake: Shake::default(),
            pos,
            quat: quat_yaw(dir),
            body: None,
            col: None,
        });
        self.give_treat(id);
        id
    }

    fn give_treat(&mut self, id: u32) {
        self.pay.treat += self.spec.pay_treat;
        self.since[SINCE_TREAT] = 0;
        self.push(EventKind::Treat, id, self.spec.pay_treat);
    }

    /// A voice was heard (the code of the utterance is the caller's).
    pub fn heard(&mut self) {
        self.since[SINCE_VOICE] = 0;
        self.lower(LONELINESS, LONELY_VOICE);
        self.push(EventKind::Heard, 0, 0.0);
    }

    // ----------------------------------------------------------------- mouth

    fn try_take(&mut self) {
        let sp = self.spec;
        let m = self.mochi();
        let dir = m.heading + m.head;
        let p = v3(m.pos);
        let in_reach = |v: Vector, inside: bool| -> Option<f32> {
            let h = hypot(v.x, v.z);
            if inside {
                return Some(0.0);
            }
            if h > sp.reach || v.y.abs() > sp.radius + 0.08 {
                return None;
            }
            if h > 0.02 && wrap(heading_of(v.x, v.z) - dir).abs() > MOUTH_CONE {
                return None;
            }
            Some(h)
        };
        // (distance, index, edible)
        let mut best_food: Option<(f32, usize)> = None;
        let mut best_carry: Option<(f32, usize)> = None;
        for (i, t) in self.things.iter().enumerate() {
            let Some(c) = t.col.and_then(|c| self.phys.colliders.get(c)) else {
                continue;
            };
            let proj = c.shape().project_point(c.position(), p, true);
            let Some(d) = in_reach(proj.point - p, proj.is_inside) else {
                continue;
            };
            if t.is_food() {
                if best_food.map(|(bd, _)| d < bd).unwrap_or(true) {
                    best_food = Some((d, i));
                }
            } else if t.mass <= sp.carry_mass && best_carry.map(|(bd, _)| d < bd).unwrap_or(true) {
                best_carry = Some((d, i));
            }
        }
        let hand_treat = self.hand.as_ref().and_then(|h| {
            if !h.treat {
                return None;
            }
            let v = v3(h.pos) - p;
            let len = v.length();
            let gap = (len - HAND_RADIUS).max(0.0);
            let near = if len > 1e-4 { v * (gap / len) } else { v };
            in_reach(near, false)
        });
        if let Some(d) = hand_treat {
            if best_food.map(|(bd, _)| d <= bd).unwrap_or(true) {
                if let Some(h) = self.hand.as_mut() {
                    h.treat = false;
                }
                self.give_treat(HAND_TREAT_ID);
                self.bite_wait = CHEW_STEPS;
                return;
            }
        }
        if let Some((_, i)) = best_food {
            let id = self.things[i].id;
            let kind = self.things[i].kind;
            let taste = self.things[i].taste;
            self.drop_body(i);
            self.things.remove(i);
            self.bite_wait = CHEW_STEPS;
            if kind == Kind::Treat {
                self.give_treat(id);
            } else {
                let fall = self.lower(HUNGER, sp.meal * taste);
                self.pay.meal += sp.pay_meal_gain * fall;
                self.since[SINCE_ATE] = 0;
                self.push(EventKind::Ate, id, fall);
            }
            return;
        }
        if let Some((_, i)) = best_carry {
            let id = self.things[i].id;
            let mass = self.things[i].mass;
            self.drop_body(i);
            let t = &mut self.things[i];
            t.held = true;
            if t.kind == Kind::Mouse {
                t.state = 0.0;
                t.timer = 0.0;
            }
            self.carried = Some(id);
            self.push(EventKind::Took, id, mass);
            self.hold_carried();
        }
    }

    /// Keeps the carried thing and a shown treat at the mouth.
    fn hold_carried(&mut self) {
        for i in 0..self.things.len() {
            if !self.things[i].held {
                continue;
            }
            let t = &self.things[i];
            let ahead = t.form.floor_radius(t.scale).min(0.12);
            let (pos, dir) = self.mouth_place(ahead);
            let t = &mut self.things[i];
            t.pos = pos;
            t.quat = quat_yaw(dir);
        }
    }

    /// Lets go of the carried thing. `event` tells whether a `dropped` event is written.
    fn release(&mut self, event: bool) {
        let Some(id) = self.carried.take() else {
            return;
        };
        let Some(idx) = self.index_of(id) else {
            return;
        };
        self.hold_carried();
        self.things[idx].held = false;
        let (pos, quat) = (self.things[idx].pos, self.things[idx].quat);
        let vel = self.mochi().vel;
        self.make_body(idx, pos, quat, vel, [0.0; 3]);
        if event {
            self.push(EventKind::Dropped, id, 0.0);
        }
    }

    // ----------------------------------------------------------------- paw

    /// Whether a paw moves a thing: a loose kind no heavier than the body.
    fn kicked(&self, t: &Thing) -> bool {
        matches!(
            t.kind,
            Kind::Ball | Kind::Block | Kind::Bell | Kind::Mouse | Kind::Box | Kind::Ramp | Kind::Other
        ) && t.mass <= self.spec.mass
    }

    /// A hop at a thing within reach is a paw. As the hop leaves the floor, the nearest thing in
    /// front that a paw works or moves takes it: over the floor its middle lies nearer to the
    /// body's middle than the body's radius plus its footprint's radius plus `reach`, within
    /// `paw_cone` of the body's heading, and its height overlaps the body's (the thing the body
    /// stands on lies under it). A radio and a lamp switch, a lever is pressed and a bell rings,
    /// as a bump of the body works them; a wind-up mouse runs along the heading. A thing that
    /// `kicked` holds leaves along the heading at `paw_speed` times the smaller of 1 and
    /// `paw_mass` over its mass, and a ball rolls from the start. The way comes from the
    /// heading alone. The body's touch of the pawed thing works nothing more until its feet are
    /// down again (`bumped`), so a hop works a thing once.
    fn paw(&mut self, heading: f32) {
        self.pawed = 0;
        let sp = self.spec;
        let p = self.phys.bodies[self.body].translation();
        let (feet, top) = (p.y - sp.radius, p.y + sp.radius);
        let mut best: Option<(f32, usize)> = None;
        for (i, t) in self.things.iter().enumerate() {
            let worked = matches!(t.kind, Kind::Radio | Kind::Lamp | Kind::Lever | Kind::Bell | Kind::Mouse);
            if t.held || t.shown > 0.0 || !(worked || self.kicked(t)) {
                continue;
            }
            let (Some(rb), Some(co)) = (
                t.body.and_then(|h| self.phys.bodies.get(h)),
                t.col.and_then(|c| self.phys.colliders.get(c)),
            ) else {
                continue;
            };
            let bounds = co.compute_aabb();
            if bounds.maxs.y < feet + PAW_FOOT || bounds.mins.y > top {
                continue;
            }
            let c = rb.translation();
            let (dx, dz) = (c.x - p.x, c.z - p.z);
            let d = hypot(dx, dz);
            let r = t.form.floor_radius(t.scale);
            if d >= sp.radius + r + sp.reach {
                continue;
            }
            if d > 0.02 && wrap(heading_of(dx, dz) - heading).abs() > sp.paw_cone {
                continue;
            }
            if best.map(|(near, _)| d - r < near).unwrap_or(true) {
                best = Some((d - r, i));
            }
        }
        let Some((_, i)) = best else {
            return;
        };
        let (id, kind) = (self.things[i].id, self.things[i].kind);
        let speed = sp.paw_speed * (sp.paw_mass / self.things[i].mass).min(1.0);
        if self.kicked(&self.things[i]) {
            let (dx, dz) = heading_dir(heading);
            let round = (self.things[i].form == Form::Ball).then(|| 0.5 * self.things[i].scale[0]);
            if let Some(rb) = self.things[i].body.and_then(|h| self.phys.bodies.get_mut(h)) {
                let up = rb.linvel().y;
                rb.set_linvel(Vector::new(dx * speed, up, dz * speed), true);
                if let Some(r) = round {
                    // Rolling from the start: the point on the floor stands still.
                    rb.set_angvel(Vector::new(dz * speed / r, 0.0, -dx * speed / r), true);
                }
            }
        }
        match kind {
            Kind::Radio => {
                self.switch(id, None);
            }
            Kind::Lamp | Kind::Lever | Kind::Bell => self.bumped(id, BODY_TAG as u32, speed),
            Kind::Mouse => {
                let running = self.things[i].state > 0.5;
                self.things[i].course = heading;
                if !running {
                    let time = self.rng.range(2.5, 4.0);
                    let t = &mut self.things[i];
                    t.state = 1.0;
                    t.timer = time;
                    self.push(EventKind::Ran, id, time);
                }
            }
            _ => {}
        }
        self.pawed = id;
    }

    // ----------------------------------------------------------------- stepping

    /// Advances one physics step.
    pub fn step(&mut self) {
        let dt = self.dt;
        if let Some(mut script) = self.script.take() {
            script.step(self, dt);
            self.script = Some(script);
        }
        self.step_hand(dt);
        self.control_body(dt);
        self.step_mouth();
        self.step_things(dt);
        self.step_strings(dt);
        let before = self.phys.bodies[self.body].linvel();
        self.phys.step_with_events(&(), &self.bumps);
        self.after_step(before, dt);
        self.steps += 1;
    }

    fn step_hand(&mut self, dt: f32) {
        if let Some(h) = self.hand.as_mut() {
            let d = [
                h.target[0] - h.pos[0],
                h.target[1] - h.pos[1],
                h.target[2] - h.pos[2],
            ];
            // The hand closes on its target smoothly, whatever the rate of the messages.
            let len = sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
            let k = if len < 5.0e-4 {
                1.0
            } else {
                (HAND_GAIN * dt).min(HAND_SPEED * dt / len).min(1.0)
            };
            let np = [
                h.pos[0] + d[0] * k,
                h.pos[1] + d[1] * k,
                h.pos[2] + d[2] * k,
            ];
            h.vel = [
                (np[0] - h.pos[0]) / dt,
                (np[1] - h.pos[1]) / dt,
                (np[2] - h.pos[2]) / dt,
            ];
            h.pos = np;
            if let Some(rb) = self.phys.bodies.get_mut(h.body) {
                rb.set_next_kinematic_translation(v3(np));
            }
        }
    }

    /// The ends of the strings. A held end closes on the place the hand gives as the hand
    /// does; a free end falls to the floor and is pulled along by its ball.
    fn step_strings(&mut self, dt: f32) {
        let g = self.spec.gravity;
        for i in 0..self.things.len() {
            let Some(tether) = self.things[i].tether.as_ref() else {
                continue;
            };
            if tether.held && tether.quiet >= SWING_HOLD {
                self.let_go_string(i);
            }
            let ball = self.pose_of(&self.things[i]).0;
            let reach = self.things[i].tether.as_ref().map(|t| t.length).unwrap_or(0.0)
                + 0.5 * self.things[i].scale[0];
            let Some(t) = self.things[i].tether.as_mut() else {
                continue;
            };
            let mut np = t.pos;
            if t.held {
                t.quiet += 1;
                let d = [t.target[0] - np[0], t.target[1] - np[1], t.target[2] - np[2]];
                let len = sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
                let k = if len < 5.0e-4 {
                    1.0
                } else {
                    (HAND_GAIN * dt).min(HAND_SPEED * dt / len).min(1.0)
                };
                np = [np[0] + d[0] * k, np[1] + d[1] * k, np[2] + d[2] * k];
            } else {
                if np[1] > STRING_REST {
                    t.fall += g * dt;
                    np[1] += t.fall * dt;
                }
                if np[1] <= STRING_REST {
                    np[1] = STRING_REST;
                    t.fall = 0.0;
                }
                // The ball drags the end over the floor when it goes farther than the string.
                let dy = ball[1] - np[1];
                let most = sqrt((reach * reach - dy * dy).max(0.0));
                let (hx, hz) = (ball[0] - np[0], ball[2] - np[2]);
                let h = hypot(hx, hz);
                if h > most && h > 1.0e-6 {
                    let k = (h - most) / h;
                    np[0] += hx * k;
                    np[2] += hz * k;
                }
            }
            t.pos = np;
            if let Some(rb) = self.phys.bodies.get_mut(t.body) {
                rb.set_next_kinematic_translation(v3(np));
            }
        }
    }

    fn control_body(&mut self, dt: f32) {
        let sp = self.spec;
        // The head.
        let dh = clamp(self.head_target - self.head, -HEAD_RATE * dt, HEAD_RATE * dt);
        self.head = clamp(self.head + dh, -sp.head_turn, sp.head_turn);

        // Lying down and getting up.
        let want = self.answers[5] == 1 && self.lift.is_none();    // no one lies in the hand
        if want && !self.lying && self.grounded {
            self.lying = true;
            self.push(EventKind::Slept, 0, 0.0);
        } else if !want && self.lying {
            self.lying = false;
            self.since[SINCE_WOKE] = 0;
            self.push(EventKind::Woke, 0, 0.0);
        }

        let (v, w, h) = {
            let rb = &self.phys.bodies[self.body];
            (rb.linvel(), rb.angvel(), yaw_of(a4(rb.rotation())))
        };
        if let Some(lift) = self.lift.as_mut() {
            lift.quiet += 1;
            if lift.quiet > LIFT_HOLD {
                lift.down = true;
            }
        }
        if let Some(lift) = self.lift {
            // In the hand: the body goes where the hand carries it, or straight down to
            // the floor while it is set down. It turns as it answers.
            if lift.down && self.grounded {
                self.lift = None;
            } else {
                let p = self.phys.bodies[self.body].translation();
                let (target, most) = if lift.down {
                    ([p.x, sp.radius, p.z], SET_DOWN_SPEED)
                } else {
                    (lift.target, LIFT_SPEED)
                };
                let d = Vector::new(target[0] - p.x, target[1] - p.y, target[2] - p.z);
                let len = d.length();
                let k = if len < 1.0e-4 { 0.0 } else { LIFT_GAIN.min(most / len) };
                let turn = self.answers[1] as f32 - 1.0;
                let dw = clamp(turn * sp.turn_rate - w.y, -TURN_ACCEL * dt, TURN_ACCEL * dt);
                let rb = &mut self.phys.bodies[self.body];
                rb.set_linvel(d * k, true);
                rb.set_angvel(Vector::new(0.0, w.y + dw, 0.0), true);
                return;
            }
        }
        let drive = if self.lying {
            0.0
        } else {
            match self.answers[0] {
                0 => -BACK_SHARE,
                2 => 1.0,
                _ => 0.0,
            }
        };
        let (fx, fz) = heading_dir(h);
        let (tx, tz) = (fx * drive * sp.top_speed, fz * drive * sp.top_speed);
        let accel = if self.grounded { TRACTION } else { TRACTION * AIR_SHARE };
        let (dx, dz) = (tx - v.x, tz - v.z);
        let d = hypot(dx, dz);
        let max = accel * dt;
        let k = if d > max { max / d } else { 1.0 };
        let mut nv = Vector::new(v.x + dx * k, v.y, v.z + dz * k);

        if self.hop_wait > 0 {
            self.hop_wait -= 1;
        }
        let launch = self.answers[2] == 1 && self.grounded && !self.lying && self.hop_wait == 0;
        if launch {
            nv.y = self.hop_speed;
            self.hop_wait = 12;
            self.push(EventKind::Hopped, 0, self.hop_speed);
        }

        let turn = if self.lying { 0.0 } else { self.answers[1] as f32 - 1.0 };
        let dw = clamp(turn * sp.turn_rate - w.y, -TURN_ACCEL * dt, TURN_ACCEL * dt);
        let rb = &mut self.phys.bodies[self.body];
        rb.set_linvel(nv, true);
        rb.set_angvel(Vector::new(0.0, w.y + dw, 0.0), true);
        if launch {
            self.paw(h);
        }
    }

    fn step_mouth(&mut self) {
        if self.bite_wait > 0 {
            self.bite_wait -= 1;
        }
        match self.answers[3] {
            0 => {
                if self.carried.is_some() {
                    self.release(true);
                }
            }
            2 => {
                if self.carried.is_none() && self.bite_wait == 0 {
                    self.try_take();
                }
            }
            _ => {}
        }
        self.hold_carried();
    }

    fn step_things(&mut self, dt: f32) {
        let mut gone: Option<usize> = None;
        for i in 0..self.things.len() {
            let kind = self.things[i].kind;
            if self.things[i].shown > 0.0 {
                self.things[i].shown -= dt;
                if self.things[i].shown <= 0.0 {
                    gone = Some(i);
                }
                continue;
            }
            match kind {
                Kind::Mouse => {
                    if self.things[i].state > 0.5 {
                        let wobble = 2.5 * sin(9.0 * self.things[i].timer)
                            + 2.0 * (self.rng.unit() - 0.5);
                        let t = &mut self.things[i];
                        t.timer -= dt;
                        t.course = wrap(t.course + wobble * dt);
                        if t.timer <= 0.0 {
                            t.state = 0.0;
                            t.timer = 0.0;
                        }
                        let course = t.course;
                        if let Some(rb) = t.body.and_then(|h| self.phys.bodies.get_mut(h)) {
                            let (dx, dz) = heading_dir(course);
                            let v = rb.linvel();
                            let yaw = yaw_of(a4(rb.rotation()));
                            rb.set_linvel(
                                Vector::new(dx * MOUSE_SPEED, v.y, dz * MOUSE_SPEED),
                                true,
                            );
                            rb.set_angvel(Vector::new(0.0, 10.0 * wrap(course - yaw), 0.0), true);
                        }
                    }
                }
                Kind::Radio => {
                    if self.things[i].state > 0.5 {
                        self.things[i].timer -= dt;
                        if self.things[i].timer <= 0.0 {
                            let t = &mut self.things[i];
                            t.timer += RADIO_PERIOD;
                            let pattern = t.count % RADIO_PATTERNS;
                            t.count = (t.count + 1) % RADIO_PATTERNS;
                            let id = t.id;
                            self.push(EventKind::Sound, id, pattern as f32);
                        }
                    }
                }
                Kind::Lever | Kind::Bell | Kind::Lamp => {
                    let t = &mut self.things[i];
                    if t.timer > 0.0 {
                        t.timer -= dt;
                        if t.timer <= 0.0 {
                            t.timer = 0.0;
                            if kind != Kind::Lamp {
                                t.state = 0.0;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if let Some(i) = gone {
            self.things.remove(i);
        }
    }

    fn after_step(&mut self, before: Vector, dt: f32) {
        let sp = self.spec;
        let (p, v, h) = {
            let rb = &self.phys.bodies[self.body];
            (rb.translation(), rb.linvel(), yaw_of(a4(rb.rotation())))
        };

        // Contacts of the body: support from below, and touch in 8 sectors. Each collider
        // near the body is measured from the body's middle.
        let mut grounded = false;
        for pair in self.phys.narrow_phase.contact_pairs_with(self.body_col) {
            let other = if pair.collider1 == self.body_col { pair.collider2 } else { pair.collider1 };
            let Some(co) = self.phys.colliders.get(other) else {
                continue;
            };
            let proj = co.shape().project_point(co.position(), p, true);
            let d = proj.point - p;
            let len = d.length();
            if proj.is_inside || len < 1.0e-5 || len > sp.radius + CONTACT_GAP {
                continue;
            }
            let n = d / len;
            if n.y < -0.6 {
                grounded = true;
                continue;
            }
            if hypot(n.x, n.z) < 0.3 {
                continue;
            }
            let bearing = wrap(heading_of(n.x, n.z) - h);
            let k = floor(bearing / (PI / 4.0) + 0.5) as i32;
            self.sectors[k.rem_euclid(8) as usize] = true;
        }

        // Hits: a landing counts by the fastest fall of the flight, a strike by the
        // change of velocity within the step.
        let landing = grounded && self.air_steps >= 2;
        let mut speed = 0.0;
        if landing {
            speed = self.fall_peak;
            self.land_quiet = 3;
            if self.air_steps >= 6 && speed >= LANDING_SPEED {
                self.push(EventKind::Landed, 0, speed);
            }
        } else if self.land_quiet > 0 {
            self.land_quiet -= 1;
        } else {
            speed = (v - before).length();
        }
        if grounded {
            self.fall_peak = 0.0;
            self.air_steps = 0;
        } else {
            self.fall_peak = self.fall_peak.max(-v.y);
            self.air_steps += 1;
        }
        self.grounded = grounded;
        if speed > HIT_SPEED {
            let add = -self.lower(PAIN, -PAIN_PER_SPEED * (speed - HIT_SPEED));
            self.pay.hit -= sp.pay_hit_gain * add;
            self.hit_touch = true;
            self.land_quiet = 6;
            self.push(EventKind::Hit, 0, speed);
        }

        // The hand: near, and stroking.
        let mut hand_near = false;
        let mut stroking = false;
        let mut on_top = false;
        if let Some(hd) = &self.hand {
            let dxz = hypot(hd.pos[0] - p.x, hd.pos[2] - p.z);
            hand_near = dxz <= HAND_NEAR;
            let top = p.y + sp.radius;
            let under = hd.pos[1] - HAND_RADIUS;
            let speed = sqrt(hd.vel[0] * hd.vel[0] + hd.vel[1] * hd.vel[1] + hd.vel[2] * hd.vel[2]);
            on_top = dxz <= sp.radius + 0.03 && under >= top - 0.05 && under <= top + 0.12;
            stroking = on_top
                && self.lift.is_none()
                && speed >= STROKE_SPEEDS[0]
                && speed <= STROKE_SPEEDS[1];
        }
        // Slow motion on top adds up to a stroke; leaving the top starts the count again.
        if stroking {
            self.stroke_time += dt;
            if self.stroke_time >= STROKE_TIME {
                self.stroke_time = 0.0;
                self.stroke();
            }
        } else if !on_top {
            self.stroke_time = 0.0;
        }
        if self.stroke_wait > 0.0 {
            self.stroke_wait -= dt;
        }

        self.handle_bumps();
        if self.grounded && self.hop_wait == 0 {
            self.pawed = 0;
        }

        // Needs. Hunger, tiredness, boredom and loneliness run on the needs' clock;
        // pain and the hand's company run on physics time.
        let hours = dt as f64 * self.day as f64 / 3600.0;
        let rise = |need: &mut f64, per_hour: f32| {
            *need = (*need + per_hour as f64 * hours).clamp(0.0, 1.0);
        };
        rise(&mut self.needs[HUNGER], sp.hunger_rise);
        if self.lying {
            let rate = if self.on_bed(p) { sp.sleep_fall } else { 0.5 * sp.sleep_fall };
            let before = self.needs[TIREDNESS];
            let after = (before - rate as f64 * hours).max(0.0);
            self.needs[TIREDNESS] = after;
            self.sleep_fall += before - after;
        } else {
            rise(&mut self.needs[TIREDNESS], sp.tiredness_rise);
        }
        rise(&mut self.needs[BOREDOM], sp.boredom_rise);
        rise(&mut self.needs[LONELINESS], sp.loneliness_rise);
        if hand_near {
            self.needs[LONELINESS] =
                (self.needs[LONELINESS] - (LONELY_HAND_RATE * dt) as f64).max(0.0);
        }
        self.needs[PAIN] *= libm::exp(-(sp.pain_decay as f64) * dt as f64 / 60.0);

        for s in self.since.iter_mut() {
            *s = s.saturating_add(1);
        }

        if self.steps % 10 == 9 {
            self.keep_inside();
        }
    }

    /// Whether a point of the body's middle lies over a bed.
    fn on_bed(&self, p: Vector) -> bool {
        let r = self.spec.radius;
        self.things.iter().any(|t| {
            if t.kind != Kind::Bed || t.held {
                return false;
            }
            let Some(rb) = t.body.and_then(|h| self.phys.bodies.get(h)) else {
                return false;
            };
            let l = rb.position().inverse_transform_point(p);
            let up = l.y - 0.5 * t.scale[1] - r;
            l.x.abs() <= 0.5 * t.scale[0] + 0.02
                && l.z.abs() <= 0.5 * t.scale[2] + 0.02
                && (-0.05..=0.08).contains(&up)
        })
    }

    fn handle_bumps(&mut self) {
        let bumps: Vec<Bump> = match self.bumps.0.lock() {
            Ok(mut list) => std::mem::take(&mut *list),
            Err(_) => Vec::new(),
        };
        let hand_vel = self.hand.as_ref().map(|h| h.vel).unwrap_or([0.0; 3]);
        for b in bumps {
            let va = if b.a == HAND_ID { hand_vel } else { b.va };
            let vb = if b.b == HAND_ID { hand_vel } else { b.vb };
            let d = [va[0] - vb[0], va[1] - vb[1], va[2] - vb[2]];
            let speed = sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
            self.bumped(b.a, b.b, speed);
            self.bumped(b.b, b.a, speed);
        }
    }

    /// A contact of thing `id` with `other` began at relative speed `speed`.
    fn bumped(&mut self, id: u32, other: u32, speed: f32) {
        if id < FIRST_ID || id as u128 == BODY_TAG {
            return;
        }
        let Some(i) = self.index_of(id) else {
            return;
        };
        let by_mochi = other as u128 == BODY_TAG;
        if by_mochi && id == self.pawed {
            return; // the hop that pawed it worked it once
        }
        let by_hand = other == HAND_ID;
        let by_room = other == 0;
        match self.things[i].kind {
            Kind::Bell => {
                let enough = if by_room { speed >= 0.5 } else { speed >= 0.15 };
                if enough && self.things[i].timer <= 0.0 {
                    self.things[i].timer = 0.3;
                    self.things[i].state = 1.0;
                    self.push(EventKind::Rang, id, speed);
                }
            }
            Kind::Lamp => {
                let enough = by_mochi || by_hand || (!by_room && speed >= 0.3);
                if enough && self.things[i].timer <= 0.0 {
                    let on = self.things[i].state <= 0.5;
                    self.things[i].state = if on { 1.0 } else { 0.0 };
                    self.things[i].timer = 0.5;
                    self.push(EventKind::Switched, id, if on { 1.0 } else { 0.0 });
                }
            }
            Kind::Lever => {
                if (by_mochi || by_hand) && self.things[i].timer <= 0.0 {
                    self.things[i].timer = LEVER_COOL;
                    self.things[i].state = 1.0;
                    let (lp, lq) = self.pose_of(&self.things[i]);
                    let yaw = yaw_of(lq);
                    // The dispenser stands beside the lever, on its own +x side.
                    let side = 0.5 * self.things[i].scale[0] + 0.10;
                    let x = lp[0] + cos(yaw) * side;
                    let z = lp[2] - sin(yaw) * side;
                    let dropped = self
                        .add(AddThing::new(Kind::Food, x, z).height(0.25))
                        .is_ok();
                    self.push(EventKind::Pressed, id, if dropped { 1.0 } else { 0.0 });
                }
            }
            Kind::Mouse => {
                let running = self.things[i].state > 0.5;
                if running {
                    if by_room || speed >= 0.2 {
                        let turn = PI * (0.5 + self.rng.unit());
                        self.things[i].course = wrap(self.things[i].course + turn);
                    }
                } else if !by_room && (by_mochi || by_hand || speed >= 0.1) {
                    let (mp, _) = self.pose_of(&self.things[i]);
                    let from = if by_mochi {
                        Some(self.mochi().pos)
                    } else if by_hand {
                        self.hand.as_ref().map(|h| h.pos)
                    } else {
                        self.thing(other).map(|t| self.pose_of(t).0)
                    };
                    let away = match from {
                        Some(f) if hypot(mp[0] - f[0], mp[2] - f[2]) > 1e-4 => {
                            atan2(mp[0] - f[0], mp[2] - f[2])
                        }
                        _ => self.rng.range(-PI, PI),
                    };
                    let jitter = self.rng.range(-0.5, 0.5);
                    let time = self.rng.range(2.5, 4.0);
                    let t = &mut self.things[i];
                    t.course = wrap(away + jitter);
                    t.state = 1.0;
                    t.timer = time;
                    self.push(EventKind::Ran, id, time);
                }
            }
            _ => {}
        }
    }

    /// Brings back whatever left the room or lost a finite place.
    fn keep_inside(&mut self) {
        let [fx, fz] = self.spec.floor;
        let top = self.spec.wall_height + 0.5;
        let home = Vector::new(0.5 * fx, 0.4, 0.5 * fz);
        let mut handles: Vec<RigidBodyHandle> = self.things.iter().filter_map(|t| t.body).collect();
        handles.push(self.body);
        for h in handles {
            let Some(rb) = self.phys.bodies.get_mut(h) else {
                continue;
            };
            let p = rb.translation();
            let v = rb.linvel();
            let fine = p.is_finite()
                && v.is_finite()
                && rb.rotation().is_finite()
                && p.x > -0.5
                && p.x < fx + 0.5
                && p.z > -0.5
                && p.z < fz + 0.5
                && p.y > -0.5
                && p.y < top;
            if !fine {
                rb.set_position(Pose::from_translation(home), true);
                rb.set_linvel(Vector::ZERO, true);
                rb.set_angvel(Vector::ZERO, true);
            }
        }
    }

    /// Six physics steps and then the senses.
    pub fn moment(&mut self) -> crate::senses::Senses {
        for _ in 0..self.spec.steps_per_moment() {
            self.step();
        }
        self.senses()
    }
}
