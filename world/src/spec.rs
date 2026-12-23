//! The contract file `spec/interface.json`, read once at load time.
//!
//! Physical numbers (room, body, needs, pay) come from the file. The widths of the five
//! sense arrays the room owns are constants of this crate, and `spec()` checks them against
//! the file: a changed width in the file stops the room at start.

use serde_json::Value;
use std::sync::OnceLock;

/// The text of the contract, compiled into the library.
pub const SPEC_JSON: &str = include_str!("../../spec/interface.json");

/// Width of the `rays` sense.
pub const RAYS: usize = 16;
/// Width of the `touch` sense.
pub const TOUCH: usize = 12;
/// Width of the `body` sense.
pub const BODY: usize = 16;
/// Width of the `needs` sense.
pub const NEEDS: usize = 20;
/// Width of the `since` sense.
pub const SINCE: usize = 24;
/// Readings of one look.
pub const LOOK: usize = 8;
/// Map cells along x.
pub const CELLS_X: usize = 32;
/// Map cells along z.
pub const CELLS_Z: usize = 26;
/// Action slots.
pub const SLOTS: usize = 6;
/// Number of kinds of things.
pub const KINDS: usize = 16;

/// The numbers of the contract the room uses.
#[derive(Debug, Clone)]
pub struct Spec {
    pub floor: [f32; 2],
    pub wall_height: f32,
    pub map_plane: [f32; 4],
    pub gravity: f32,
    pub physics_hz: u32,
    pub moment_hz: u32,
    pub radius: f32,
    pub mass: f32,
    pub top_speed: f32,
    pub turn_rate: f32,
    pub hop_height: f32,
    pub reach: f32,
    pub carry_mass: f32,
    /// Speed a paw gives a thing of at most `paw_mass`, in m/s.
    pub paw_speed: f32,
    /// Mass up to which a paw gives the full `paw_speed`, in kg; a heavier thing gets
    /// `paw_speed * paw_mass / mass`.
    pub paw_mass: f32,
    /// Half angle about the body's heading in which a paw reaches, in radians.
    pub paw_cone: f32,
    pub eye_height: f32,
    pub field_of_view: f32,
    pub sight_range: f32,
    pub head_turn: f32,
    pub kinds: Vec<String>,
    pub action_widths: [u8; SLOTS],
    pub hunger_rise: f32,
    pub meal: f32,
    pub tiredness_rise: f32,
    pub sleep_fall: f32,
    pub boredom_rise: f32,
    pub loneliness_rise: f32,
    pub pain_decay: f32,
    pub pay_treat: f32,
    pub pay_stroke_gain: f32,
    pub lonely_stroke: f32,
    pub pay_meal_gain: f32,
    pub pay_sleep_gain: f32,
    pub pay_hit_gain: f32,
}

fn num(v: &Value, path: &[&str]) -> f32 {
    let mut at = v;
    for key in path {
        at = &at[*key];
    }
    at.as_f64()
        .unwrap_or_else(|| panic!("interface.json: number missing at {}", path.join(".")))
        as f32
}

fn pair(v: &Value, path: &[&str]) -> Vec<f32> {
    let mut at = v;
    for key in path {
        at = &at[*key];
    }
    at.as_array()
        .unwrap_or_else(|| panic!("interface.json: list missing at {}", path.join(".")))
        .iter()
        .map(|x| x.as_f64().expect("interface.json: number in list") as f32)
        .collect()
}

/// The leading number of a pay rule written as a sentence ("4 times the fall ...").
fn leading(v: &Value, key: &str, fallback: f32) -> f32 {
    v["pay"][key]
        .as_str()
        .and_then(|s| s.split_whitespace().next())
        .and_then(|w| w.parse::<f32>().ok())
        .unwrap_or(fallback)
}

fn parse() -> Spec {
    let v: Value = serde_json::from_str(SPEC_JSON).expect("interface.json parses");
    let floor = pair(&v, &["room", "floor"]);
    let plane = pair(&v, &["room", "map_plane"]);
    let cells = pair(&v, &["room", "map_cells"]);
    assert_eq!(cells[0] as usize, CELLS_X, "map cells along x");
    assert_eq!(cells[1] as usize, CELLS_Z, "map cells along z");
    for (name, width) in [
        ("rays", RAYS),
        ("touch", TOUCH),
        ("body", BODY),
        ("needs", NEEDS),
        ("since", SINCE),
    ] {
        assert_eq!(
            num(&v, &["senses", name, "width"]) as usize,
            width,
            "width of sense {name}"
        );
    }
    assert_eq!(num(&v, &["look", "width"]) as usize, LOOK, "width of a look");
    let kinds: Vec<String> = v["kinds"]
        .as_array()
        .expect("interface.json: kinds")
        .iter()
        .map(|k| k.as_str().expect("kind name").to_string())
        .collect();
    assert_eq!(kinds.len(), KINDS, "number of kinds");
    let widths = pair(&v, &["actions", "widths"]);
    assert_eq!(widths.len(), SLOTS, "number of action slots");
    let mut action_widths = [0u8; SLOTS];
    for (i, w) in widths.iter().enumerate() {
        action_widths[i] = *w as u8;
    }
    let deg = core::f32::consts::PI / 180.0;
    Spec {
        floor: [floor[0], floor[1]],
        wall_height: num(&v, &["room", "wall_height"]),
        map_plane: [plane[0], plane[1], plane[2], plane[3]],
        gravity: num(&v, &["room", "gravity"]),
        physics_hz: num(&v, &["clock", "physics_hz"]) as u32,
        moment_hz: num(&v, &["clock", "moment_hz"]) as u32,
        radius: num(&v, &["body", "radius"]),
        mass: num(&v, &["body", "mass"]),
        top_speed: num(&v, &["body", "top_speed"]),
        turn_rate: num(&v, &["body", "turn_rate"]),
        hop_height: num(&v, &["body", "hop_height"]),
        reach: num(&v, &["body", "reach"]),
        carry_mass: num(&v, &["body", "carry_mass"]),
        paw_speed: num(&v, &["body", "paw_speed"]),
        paw_mass: num(&v, &["body", "paw_mass"]),
        paw_cone: num(&v, &["body", "paw_cone_deg"]) * deg,
        eye_height: num(&v, &["body", "eye_height"]),
        field_of_view: num(&v, &["body", "field_of_view_deg"]) * deg,
        sight_range: num(&v, &["body", "sight_range"]),
        head_turn: num(&v, &["body", "head_turn_deg"]) * deg,
        kinds,
        action_widths,
        hunger_rise: num(&v, &["needs", "hunger", "rise_per_hour"]),
        meal: -num(&v, &["needs", "hunger", "meal"]),
        tiredness_rise: num(&v, &["needs", "tiredness", "rise_per_hour"]),
        sleep_fall: -num(&v, &["needs", "tiredness", "sleep_per_hour"]),
        boredom_rise: num(&v, &["needs", "boredom", "rise_per_hour"]),
        loneliness_rise: num(&v, &["needs", "loneliness", "rise_per_hour"]),
        pain_decay: num(&v, &["needs", "pain", "decay_per_minute"]),
        pay_treat: num(&v, &["pay", "treat"]),
        pay_stroke_gain: leading(&v, "stroke", 4.0),
        lonely_stroke: -num(&v, &["needs", "loneliness", "stroke"]),
        pay_meal_gain: leading(&v, "meal", 4.0),
        pay_sleep_gain: leading(&v, "sleep", 4.0),
        pay_hit_gain: -leading(&v, "hit", -2.0),
    }
}

/// The contract, parsed on first use.
pub fn spec() -> &'static Spec {
    static SPEC: OnceLock<Spec> = OnceLock::new();
    SPEC.get_or_init(parse)
}

impl Spec {
    /// Physics steps in one moment of the brain.
    pub fn steps_per_moment(&self) -> u32 {
        self.physics_hz / self.moment_hz
    }

    /// Seconds of one physics step.
    pub fn dt(&self) -> f32 {
        1.0 / self.physics_hz as f32
    }
}
