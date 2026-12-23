//! The contract file `spec/interface.json`, read once at first use.
//!
//! Every number the contract names comes from the file: the widths and the order of the
//! senses, the kinds, the readings of a look, the action slots, the rules of the ear, the
//! voice, the repertoire, curiosity, sleep, the heart, the memory of heard words, the memory
//! of quirks, the liking and the fancy, and the table of the born traits. The sizes
//! that shape arrays of this crate are constants here, and `spec()` checks them against the
//! file: a changed size in the file stops the mind at start.

use serde_json::Value;
use std::sync::OnceLock;

/// The text of the contract, compiled into the library.
pub const SPEC_JSON: &str = include_str!("../../spec/interface.json");

/// Width of the room's `rays` sense.
pub const RAYS: usize = 16;
/// Width of the room's `touch` sense.
pub const TOUCH: usize = 12;
/// Width of the room's `body` sense.
pub const BODY: usize = 16;
/// Width of the room's `needs` sense.
pub const NEEDS: usize = 20;
/// Width of the room's `since` sense.
pub const SINCE: usize = 24;
/// Readings of one look.
pub const READINGS: usize = 8;
/// Action slots.
pub const SLOTS: usize = 6;
/// The needs as plain values: hunger, tiredness, boredom, loneliness, pain.
pub const RAW_NEEDS: usize = 5;
/// The born traits of one number, in the order of the contract's table (`mind.traits`). The
/// taste, one number a kind of toy, follows them. A draw takes one number a trait in this
/// order, so the order is part of the contract.
pub const TRAITS: [&str; 6] = ["bold", "warm", "touchy", "jumpy", "sunny", "keen"];
/// The place of boredom among the plain needs.
pub const BOREDOM: usize = 2;

/// The senses of one coding, in the contract's order, each with its width.
#[derive(Debug, Clone)]
pub struct Table {
    pub order: Vec<String>,
    pub widths: Vec<usize>,
}

impl Table {
    /// The width of the sense `name`, None where the table holds no such sense.
    pub fn width(&self, name: &str) -> Option<usize> {
        self.order.iter().position(|n| n == name).map(|k| self.widths[k])
    }

    /// The width of every sense together.
    pub fn total(&self) -> usize {
        self.widths.iter().sum()
    }
}

/// The rules of the ear (`mind.ear`).
#[derive(Debug, Clone)]
pub struct EarRules {
    /// Frames of an utterance's code.
    pub frames: usize,
    /// Bands of a frame.
    pub bands: usize,
    /// Moments an utterance stays on the ear.
    pub hold: i64,
    /// Moments its echo fades over after that.
    pub echo: i64,
    /// A level a band, laid on a sounded code.
    pub tilt: Vec<f64>,
    /// The length of a word's own part in a sounded code.
    pub depth: f64,
    /// The length of a heard code as the brain takes it.
    pub gain: f64,
    /// Times the choice's temperature while a word is on the ear.
    pub heat: f64,
    /// The arousal a word on the ear holds the brain at.
    pub rouse: f64,
}

/// The rules of the repertoire (`mind.repertoire`).
#[derive(Debug, Clone, Copy)]
pub struct RepertoireRules {
    pub agree: f64,
    pub fade: f64,
    pub take: f64,
    pub most: usize,
    pub traces: usize,
    /// Spoken takes a trace keeps, and the warped likeness at which a spoken take is like a
    /// kept one (`mind.repertoire.spoken`).
    pub kept: usize,
    pub spoken_agree: f64,
}

/// The rules of a fright (`mind.heart.fright`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrightRules {
    /// The hand nears the body faster than this, in metres a second.
    pub speed: f64,
    /// Its later place lies within this many metres of the body.
    pub range: f64,
    /// At most one fright in this many moments.
    pub every: i64,
    /// What a fright pays.
    pub pay: f64,
    /// The hand taking the body off the floor is a fright at a trust under this.
    pub lift_trust: f64,
    /// Moments a fright stops the body for.
    pub startle: i64,
}

/// The rules of the mood (`mind.heart.mood`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoodRules {
    pub start: f64,
    /// The share of the gap to its ease the mood moves by at a moment.
    pub follow: f64,
    /// What a unit of pay lifts the mood by.
    pub lift: f64,
    /// The weight of each need in the ease: hunger, tiredness, boredom, loneliness, pain.
    pub weights: [f64; RAW_NEEDS],
}

/// The rules of the trust (`mind.heart.trust`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrustRules {
    pub start: f64,
    pub stroke: f64,
    pub treat: f64,
    pub company: f64,
    pub company_range: f64,
    pub slow: f64,
    pub calm_after: i64,
    pub fright: f64,
    pub hurt: f64,
    pub hurt_range: f64,
}

/// The rules of the memory of heard words (`mind.recall`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecallRules {
    /// Stretches of a tape, and moments of a stretch.
    pub bins: usize,
    pub bin: usize,
    /// Moments after a word within which a treat binds.
    pub pay_window: usize,
    /// Moments ahead of a word its window may begin at.
    pub before: usize,
    pub gain: f64,
    pub rate: f64,
    pub fade: f64,
    pub floor_per_paid: f64,
    pub floor_most: f64,
    /// A slot of the tape counts as shown at this or more.
    pub show: f64,
    pub name_rate: f64,
    pub name_show: f64,
    /// Metres within which the hand is at the thing the eyes rest on.
    pub show_range: f64,
    /// Moments a word may come after the hand showed a thing and name it.
    pub name_before: i64,
    /// Moments a word wants its thing for.
    pub want: i64,
    /// Metres within which a thing is reached.
    pub arrive: f64,
    pub familiar: f64,
    /// While a kind is wanted, the eyes rest on the nearest known thing of it.
    pub search: bool,
}

/// The rules of the memory of quirks (`mind.quirk`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuirkRules {
    /// Metres within which a toy the eyes rest on holds a quirk.
    pub range: f64,
    /// Moments between two showings of a quirk, and between two bindings of its own delight.
    pub again: i64,
    /// The gain of a binding by its own delight.
    pub own_gain: f64,
    /// The curiosity pay of a moment of its own delight, at least.
    pub delight: f64,
}

/// The rules of what a Mochi comes to like (`mind.liking`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LikingRules {
    /// The share of the gap a treat, a delight and a fright move a taste by.
    pub treat: f64,
    pub delight: f64,
    pub fright: f64,
    /// Where a fright moves a taste to, and where a treat and a delight move it to.
    pub least: f64,
    pub most: f64,
    /// The share of the gap to the born taste a taste moves back by at every moment.
    pub back: f64,
}

/// The rules of the fancy of a bored Mochi (`mind.fancy`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FancyRules {
    /// The boredom at which it wants a toy, at least.
    pub bored: f64,
    /// Moments between two fancies, at least.
    pub every: i64,
    /// The taste a kind is wanted at, at least.
    pub least: f64,
}

/// The rules of the orienting reflex (`mind.orient`): something sudden takes the head and the
/// eyes.
#[derive(Debug, Clone, PartialEq)]
pub struct OrientRules {
    /// The room's events that orient, from a thing the eyes have seen.
    pub events: Vec<String>,
    /// Moments the head turns to the source.
    pub hold: i64,
    /// Metres within which a sound is the body's own doing.
    pub own: f64,
    /// The share of its habit a source keeps a moment.
    pub fade: f64,
    /// A source orients where 1 / (1 + habit) is this or more.
    pub least: f64,
}

/// The bounds a born trait is drawn between.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub low: f64,
    pub high: f64,
}

/// The table of the born traits (`mind.traits`).
#[derive(Debug, Clone, PartialEq)]
pub struct TraitRules {
    /// The bounds of each trait of one number, in the order of `TRAITS`.
    pub bounds: [Bounds; TRAITS.len()],
    /// The bounds of a taste.
    pub taste: Bounds,
    /// The kinds a taste is drawn for, in the order of the table's `kinds`: their places among
    /// the contract's kinds, and their names.
    pub tasted: Vec<usize>,
    pub tasted_names: Vec<String>,
    /// The stream of a seed the traits are drawn on.
    pub stream: u64,
}

/// The numbers of the contract the mind uses.
#[derive(Debug, Clone)]
pub struct Spec {
    pub version: u64,
    /// Seconds of one moment of the brain.
    pub moment: f64,
    /// The floor's size along x and z, in metres.
    pub floor: [f64; 2],
    /// The map's plane: x from `[0]` to `[1]`, z from `[2]` to `[3]`.
    pub map_plane: [f64; 4],
    /// Map cells along x and z.
    pub map_cells: [usize; 2],
    /// The body's radius, in metres.
    pub body_radius: f64,
    pub kinds: Vec<String>,
    /// The names of the readings of a look.
    pub readings: Vec<String>,
    /// Tuned cells of one reading of a look.
    pub look_cells: usize,
    /// The plain coding (`senses`): the room's readings side by side, the ring by bearing.
    pub plain: Table,
    /// The tuned coding (`brain_senses`): every reading on tuned cells, the ring by kind.
    pub tuned: Table,
    /// Width of the sense `voice`, Mochi's own utterance in the ear's format.
    pub voice: usize,
    /// The plain ring: bearings around the body and values a bearing.
    pub ring_bearings: usize,
    pub ring_per_bearing: usize,
    /// The ring by kind: fields of a bearing and fields of a distance (one more value tells
    /// whether the thing is in view).
    pub ring_bearing: usize,
    pub ring_distance: usize,
    /// The widths of the action slots.
    pub slots: Vec<usize>,
    /// The names of the action slots and of each slot's answers.
    pub slot_names: Vec<String>,
    pub answers: Vec<Vec<String>>,
    /// The slot of the voice and its answer `speak`.
    pub voice_slot: usize,
    pub speak: i64,
    /// The slots a fright stops: the drive with its answer `stay`, the hop, and the mouth with
    /// its answer `let go`.
    pub drive_slot: usize,
    pub stay: i64,
    pub hop_slot: usize,
    pub mouth_slot: usize,
    pub let_go: i64,
    pub ear: EarRules,
    /// Moments an utterance of its own lasts, and moments of silence after it.
    pub voice_hold: i64,
    pub voice_gap: i64,
    /// The chance an utterance with no word for the moment is a word of the repertoire.
    pub recite: f64,
    pub repertoire: RepertoireRules,
    /// Curiosity for a thing's full surprise on the map, the most of a moment, and the
    /// boredom a unit of curiosity takes away.
    pub curiosity_gain: f64,
    pub curiosity_cap: f64,
    pub curiosity_relief: f64,
    /// The lie slot, and the factor on its temperature where the brain draws its answers
    /// (`mind.posture.lie_heat`).
    pub lie_slot: usize,
    pub lie_heat: f64,
    /// The arousal threshold a brain lives at while the body lies (`mind.sleep.calm`); 0 for
    /// the brain's own.
    pub sleep_calm: f64,
    /// Moments between two rests while asleep; 0 for no rest.
    pub rest_every: i64,
    /// The brain's recall consolidation in a life: what its recall memory teaches its cortex
    /// of paid acts, at paid moments and in a rest.
    pub consolidation: f64,
    pub fright: FrightRules,
    pub mood: MoodRules,
    pub trust: TrustRules,
    pub recall: RecallRules,
    pub quirk: QuirkRules,
    pub liking: LikingRules,
    pub fancy: FancyRules,
    pub orient: OrientRules,
    pub traits: TraitRules,
}

fn at<'a>(v: &'a Value, path: &[&str]) -> &'a Value {
    let mut here = v;
    for key in path {
        here = &here[*key];
    }
    here
}

fn num(v: &Value, path: &[&str]) -> f64 {
    at(v, path)
        .as_f64()
        .unwrap_or_else(|| panic!("interface.json: number missing at {}", path.join(".")))
}

fn whole(v: &Value, path: &[&str]) -> usize {
    at(v, path)
        .as_u64()
        .unwrap_or_else(|| panic!("interface.json: whole number missing at {}", path.join(".")))
        as usize
}

fn yes(v: &Value, path: &[&str]) -> bool {
    at(v, path)
        .as_bool()
        .unwrap_or_else(|| panic!("interface.json: true or false missing at {}", path.join(".")))
}

fn nums(v: &Value, path: &[&str]) -> Vec<f64> {
    at(v, path)
        .as_array()
        .unwrap_or_else(|| panic!("interface.json: list missing at {}", path.join(".")))
        .iter()
        .map(|x| x.as_f64().expect("interface.json: number in list"))
        .collect()
}

fn names(v: &Value, path: &[&str]) -> Vec<String> {
    at(v, path)
        .as_array()
        .unwrap_or_else(|| panic!("interface.json: list missing at {}", path.join(".")))
        .iter()
        .map(|x| x.as_str().expect("interface.json: name in list").to_string())
        .collect()
}

/// The senses of one coding: the names in `order`, each with the width under `widths`.
fn table(v: &Value, order: &[&str], widths: &str) -> Table {
    let order = names(v, order);
    let widths = order.iter().map(|name| whole(v, &[widths, name, "width"])).collect();
    Table { order, widths }
}

fn parse() -> Spec {
    let v: Value = serde_json::from_str(SPEC_JSON).expect("interface.json parses");
    let floor = nums(&v, &["room", "floor"]);
    let plane = nums(&v, &["room", "map_plane"]);
    let cells = nums(&v, &["room", "map_cells"]);
    let plain = table(&v, &["sense_order"], "senses");
    let tuned = table(&v, &["brain_senses", "order"], "brain_senses");
    for (name, width) in [("rays", RAYS), ("touch", TOUCH), ("body", BODY), ("needs", NEEDS), ("since", SINCE)] {
        assert_eq!(plain.width(name), Some(width), "width of the room's sense {name}");
    }
    assert_eq!(plain.total(), whole(&v, &["own_inputs"]), "the plain senses sum to own_inputs");
    assert_eq!(tuned.total(), whole(&v, &["brain_senses", "own_inputs"]), "the tuned senses sum to own_inputs");
    let readings = names(&v, &["look", "readings"]);
    assert_eq!(readings.len(), READINGS, "readings of a look");
    assert_eq!(whole(&v, &["look", "width"]), READINGS, "width of a look");
    let look_cells = whole(&v, &["look", "cells"]);
    let kinds = names(&v, &["kinds"]);
    let slots: Vec<usize> = nums(&v, &["actions", "widths"]).iter().map(|w| *w as usize).collect();
    assert_eq!(slots.len(), SLOTS, "number of action slots");
    let slot_list = at(&v, &["actions", "slots"]).as_array().expect("interface.json: actions.slots");
    let slot_names: Vec<String> = slot_list
        .iter()
        .map(|s| s["name"].as_str().expect("interface.json: a slot's name").to_string())
        .collect();
    let answers: Vec<Vec<String>> = slot_list
        .iter()
        .map(|s| {
            s["answers"]
                .as_array()
                .expect("interface.json: a slot's answers")
                .iter()
                .map(|a| a.as_str().expect("interface.json: an answer's name").to_string())
                .collect()
        })
        .collect();
    for (width, named) in slots.iter().zip(&answers) {
        assert_eq!(*width, named.len(), "a slot is as wide as its answers");
    }
    let voice_slot = slot_names
        .iter()
        .position(|name| name == "voice")
        .expect("interface.json: a slot named voice");
    let speak = answers[voice_slot]
        .iter()
        .position(|name| name == "speak")
        .expect("interface.json: the voice answers speak") as i64;
    let slot_of = |name: &str| {
        slot_names
            .iter()
            .position(|slot| slot == name)
            .unwrap_or_else(|| panic!("interface.json: no slot named {name}"))
    };
    let answer_of = |slot: usize, name: &str| {
        answers[slot]
            .iter()
            .position(|answer| answer == name)
            .unwrap_or_else(|| panic!("interface.json: the slot {} has no answer {name}", slot_names[slot])) as i64
    };
    let (drive_slot, hop_slot, mouth_slot) = (slot_of("drive"), slot_of("hop"), slot_of("mouth"));
    let lie_slot = slot_of("lie");
    let (stay, let_go) = (answer_of(drive_slot, "stay"), answer_of(mouth_slot, "let go"));
    let tilt = nums(&v, &["mind", "ear", "tilt"]);
    let ear_width = tuned.width("ear").expect("interface.json: a sense named ear");
    let bands = tilt.len();
    assert!(bands > 0 && ear_width % bands == 0, "the ear's width is whole frames of its bands");
    let ring_bearings = whole(&v, &["senses", "ring", "bearings"]);
    let ring_per_bearing = whole(&v, &["senses", "ring", "per_bearing"]);
    assert_eq!(plain.width("ring"), Some(ring_bearings * ring_per_bearing), "width of the plain ring");
    assert_eq!(ring_per_bearing, READINGS + 3, "a bearing of the plain ring holds a look and three values");
    let ring_bearing = whole(&v, &["brain_senses", "ring", "bearing"]);
    let ring_distance = whole(&v, &["brain_senses", "ring", "distance"]);
    assert_eq!(
        tuned.width("ring"),
        Some(kinds.len() * (ring_bearing + ring_distance + 1)),
        "width of the ring by kind"
    );
    assert_eq!(plain.width("eyes"), Some(READINGS * look_cells), "width of the eyes");
    assert_eq!(tuned.width("eyes"), Some(READINGS * look_cells), "width of the eyes");
    let weights = nums(&v, &["mind", "heart", "mood", "weights"]);
    assert_eq!(weights.len(), RAW_NEEDS, "the mood weighs each need");
    let table_of_traits = at(&v, &["mind", "traits"]).as_object().expect("interface.json: mind.traits");
    for name in table_of_traits.keys() {
        assert!(
            TRAITS.contains(&name.as_str()) || ["taste", "draw", "about"].contains(&name.as_str()),
            "interface.json: the mind holds no rule for the trait {name}"
        );
    }
    let bounds = |name: &str| Bounds { low: num(&v, &["mind", "traits", name, "low"]), high: num(&v, &["mind", "traits", name, "high"]) };
    let tasted_names = names(&v, &["mind", "traits", "taste", "kinds"]);
    let tasted: Vec<usize> = tasted_names
        .iter()
        .map(|name| kinds.iter().position(|kind| kind == name).unwrap_or_else(|| panic!("interface.json: no kind named {name}")))
        .collect();
    let traits = TraitRules {
        bounds: TRAITS.map(bounds),
        taste: bounds("taste"),
        tasted,
        tasted_names,
        stream: whole(&v, &["mind", "traits", "draw", "stream"]) as u64,
    };
    let heart = |part: &str, name: &str| num(&v, &["mind", "heart", part, name]);
    let recall = |name: &str| num(&v, &["mind", "recall", name]);
    let recall_whole = |name: &str| whole(&v, &["mind", "recall", name]);
    Spec {
        version: whole(&v, &["version"]) as u64,
        moment: 1.0 / num(&v, &["clock", "moment_hz"]),
        floor: [floor[0], floor[1]],
        map_plane: [plane[0], plane[1], plane[2], plane[3]],
        map_cells: [cells[0] as usize, cells[1] as usize],
        body_radius: num(&v, &["body", "radius"]),
        kinds,
        readings,
        look_cells,
        plain,
        tuned,
        voice: whole(&v, &["brain_senses", "voice", "width"]),
        ring_bearings,
        ring_per_bearing,
        ring_bearing,
        ring_distance,
        slots,
        slot_names,
        answers,
        voice_slot,
        speak,
        drive_slot,
        stay,
        hop_slot,
        mouth_slot,
        let_go,
        ear: EarRules {
            frames: ear_width / bands,
            bands,
            hold: whole(&v, &["mind", "ear", "hold"]) as i64,
            echo: whole(&v, &["mind", "ear", "echo"]) as i64,
            tilt,
            depth: num(&v, &["mind", "ear", "depth"]),
            gain: num(&v, &["mind", "ear", "gain"]),
            heat: num(&v, &["mind", "ear", "heat"]),
            rouse: num(&v, &["mind", "ear", "rouse"]),
        },
        voice_hold: whole(&v, &["mind", "voice", "hold"]) as i64,
        voice_gap: whole(&v, &["mind", "voice", "gap"]) as i64,
        recite: num(&v, &["mind", "said", "recite"]),
        repertoire: RepertoireRules {
            agree: num(&v, &["mind", "repertoire", "agree"]),
            fade: num(&v, &["mind", "repertoire", "fade"]),
            take: num(&v, &["mind", "repertoire", "take"]),
            most: whole(&v, &["mind", "repertoire", "most"]),
            traces: whole(&v, &["mind", "repertoire", "traces"]),
            kept: whole(&v, &["mind", "repertoire", "spoken", "kept"]),
            spoken_agree: num(&v, &["mind", "repertoire", "spoken", "agree"]),
        },
        curiosity_gain: num(&v, &["mind", "curiosity", "gain"]),
        curiosity_cap: num(&v, &["mind", "curiosity", "cap"]),
        curiosity_relief: num(&v, &["mind", "curiosity", "relief"]),
        lie_slot,
        lie_heat: num(&v, &["mind", "posture", "lie_heat"]),
        sleep_calm: num(&v, &["mind", "sleep", "calm"]),
        rest_every: whole(&v, &["mind", "sleep", "rest_every"]) as i64,
        consolidation: num(&v, &["mind", "sleep", "consolidation"]),
        fright: FrightRules {
            speed: heart("fright", "speed"),
            range: heart("fright", "range"),
            every: whole(&v, &["mind", "heart", "fright", "every"]) as i64,
            pay: heart("fright", "pay"),
            lift_trust: heart("fright", "lift_trust"),
            startle: whole(&v, &["mind", "heart", "fright", "startle"]) as i64,
        },
        mood: MoodRules {
            start: heart("mood", "start"),
            follow: heart("mood", "follow"),
            lift: heart("mood", "lift"),
            weights: [weights[0], weights[1], weights[2], weights[3], weights[4]],
        },
        trust: TrustRules {
            start: heart("trust", "start"),
            stroke: heart("trust", "stroke"),
            treat: heart("trust", "treat"),
            company: heart("trust", "company"),
            company_range: heart("trust", "company_range"),
            slow: heart("trust", "slow"),
            calm_after: whole(&v, &["mind", "heart", "trust", "calm_after"]) as i64,
            fright: heart("trust", "fright"),
            hurt: heart("trust", "hurt"),
            hurt_range: heart("trust", "hurt_range"),
        },
        recall: RecallRules {
            bins: recall_whole("bins"),
            bin: recall_whole("bin"),
            pay_window: recall_whole("pay_window"),
            before: recall_whole("before"),
            gain: recall("gain"),
            rate: recall("rate"),
            fade: recall("fade"),
            floor_per_paid: recall("floor_per_paid"),
            floor_most: recall("floor_most"),
            show: recall("show"),
            name_rate: recall("name_rate"),
            name_show: recall("name_show"),
            show_range: recall("show_range"),
            name_before: recall_whole("name_before") as i64,
            want: recall_whole("want") as i64,
            arrive: recall("arrive"),
            familiar: recall("familiar"),
            search: yes(&v, &["mind", "recall", "search"]),
        },
        quirk: QuirkRules {
            range: num(&v, &["mind", "quirk", "range"]),
            again: whole(&v, &["mind", "quirk", "again"]) as i64,
            own_gain: num(&v, &["mind", "quirk", "own_gain"]),
            delight: num(&v, &["mind", "quirk", "delight"]),
        },
        liking: LikingRules {
            treat: num(&v, &["mind", "liking", "treat"]),
            delight: num(&v, &["mind", "liking", "delight"]),
            fright: num(&v, &["mind", "liking", "fright"]),
            least: num(&v, &["mind", "liking", "least"]),
            most: num(&v, &["mind", "liking", "most"]),
            back: num(&v, &["mind", "liking", "back"]),
        },
        fancy: FancyRules {
            bored: num(&v, &["mind", "fancy", "bored"]),
            every: whole(&v, &["mind", "fancy", "every"]) as i64,
            least: num(&v, &["mind", "fancy", "least"]),
        },
        orient: OrientRules {
            events: names(&v, &["mind", "orient", "events"]),
            hold: whole(&v, &["mind", "orient", "hold"]) as i64,
            own: num(&v, &["mind", "orient", "own"]),
            fade: num(&v, &["mind", "orient", "fade"]),
            least: num(&v, &["mind", "orient", "least"]),
        },
        traits,
    }
}

/// The contract, parsed on first use.
pub fn spec() -> &'static Spec {
    static SPEC: OnceLock<Spec> = OnceLock::new();
    SPEC.get_or_init(parse)
}

impl Spec {
    /// Width of a code of the ear: frames times bands.
    pub fn ear_width(&self) -> usize {
        self.ear.frames * self.ear.bands
    }

    /// The place of the kind `name` among the contract's kinds.
    pub fn kind(&self, name: &str) -> usize {
        self.kinds
            .iter()
            .position(|kind| kind == name)
            .unwrap_or_else(|| panic!("interface.json: no kind named {name}"))
    }

    /// The place of the slot `name` among the action slots.
    pub fn slot(&self, name: &str) -> usize {
        self.slot_names
            .iter()
            .position(|slot| slot == name)
            .unwrap_or_else(|| panic!("interface.json: no slot named {name}"))
    }

    /// The answer `answer` of the slot `slot`, as its place among the slot's answers.
    pub fn answer(&self, slot: &str, answer: &str) -> i64 {
        self.answers[self.slot(slot)]
            .iter()
            .position(|name| name == answer)
            .unwrap_or_else(|| panic!("interface.json: the slot {slot} has no answer {answer}")) as i64
    }

    /// The answers of every slot together.
    pub fn answers_width(&self) -> usize {
        self.slots.iter().sum()
    }

    /// Cells of the map: the cells along x times the cells along z.
    pub fn map_count(&self) -> usize {
        self.map_cells[0] * self.map_cells[1]
    }

    /// The centre of every map cell in the plane, in the order the brain's map holds them:
    /// cell `i * cells_z + j` lies at column `i` along x and row `j` along z.
    pub fn map_centers(&self) -> Vec<[f64; 2]> {
        let [nx, nz] = self.map_cells;
        let [x_low, x_high, z_low, z_high] = self.map_plane;
        let size = [(x_high - x_low) / nx as f64, (z_high - z_low) / nz as f64];
        let mut out = Vec::with_capacity(nx * nz);
        for i in 0..nx {
            for j in 0..nz {
                out.push([x_low + (i as f64 + 0.5) * size[0], z_low + (j as f64 + 0.5) * size[1]]);
            }
        }
        out
    }
}

/// The FNV-1a hash of a text over 64 bits. The parity record names the contract it was made
/// on by this hash.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
