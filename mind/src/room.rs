//! The physical room as the mind takes it.
//!
//! The room (`world/`) gives four buffers at a moment: the sense floats, the things in view,
//! the mask of the map cells in view and the events. `sensed` turns them into what the mind
//! consumes, and `view_json` gives the page the mind's view in the room's own coordinates.
//! Both follow the adapter of the reference mind for this room, `nursery/bridge.py`.
//!
//! The frame. The reference mind reads a place as two numbers of a plane in which a heading h
//! points along (cos h, sin h) and a bearing and a left turn count toward growing h, as in
//! `nursery/flat.py`. In the room a heading h points along (sin h, cos h) in (x, z): 0 faces
//! +z, counted to the left. A mirror of x carries the one onto the other:
//!
//! ```text
//! x' = floor - x      z' = z      heading' = heading + pi/2
//! ```
//!
//! Under it a bearing to the left is the same number in both, and so are the order of the 16
//! rays and of the 8 touch sectors, the turn rate, the speed to the left, the head's turn and
//! the six answers: `handed` is 1 and they pass as they are. Three things change: the body
//! sense's heading (its sine and cosine) and its x, the places of the things seen, and the map
//! cell a flag of the mask is read for. A place in the mind's view goes back to the page
//! through the same mirror.
//!
//! Two readings. Beside the frame the room differs from the flat room in two readings, and
//! `sensed` gives both as the flat room does: a ray's nearness is counted from the body's
//! surface (the room counts from the body's middle), and a timer of `since` under one second
//! reads as one second.
//!
//! The clock. The room never waits for the mind: where a moment of the mind took long, the
//! room ran more than one of its moments before the next it gives. `sensed` tells how many, by
//! the room's clock at this moment and at the last one given.

use crate::brain::{Answer, BrainPort};
use crate::chance::Chance;
use crate::coding::{sounded, wrap};
use crate::mind::{Event, Mind, RoomPay, Seen, Sensed};
use crate::num::{exp, floor, round_half_even, PI};
use crate::spec::{spec, BODY, NEEDS, RAW_NEEDS, RAYS, READINGS, SINCE, TOUCH};
use serde_json::{json, Value};

/// The sign a bearing is counted with in the mind's plane of this room.
pub const HANDED: f64 = 1.0;

/// Where each field begins in the room's sense floats (`world_senses`).
pub const AT_RAYS: usize = 0;
pub const AT_TOUCH: usize = AT_RAYS + RAYS;
pub const AT_BODY: usize = AT_TOUCH + TOUCH;
pub const AT_NEEDS: usize = AT_BODY + BODY;
pub const AT_SINCE: usize = AT_NEEDS + NEEDS;
/// The pay since the last moment: meal, treat, stroke, sleep, hit.
pub const AT_PAY: usize = AT_SINCE + SINCE;
pub const PAY_PARTS: usize = 5;
pub const AT_RAW_NEEDS: usize = AT_PAY + PAY_PARTS;
pub const AT_TIME: usize = AT_RAW_NEEDS + RAW_NEEDS;
pub const AT_HEADING: usize = AT_TIME + 1;
pub const AT_HEAD: usize = AT_HEADING + 1;
pub const AT_SEEN_COUNT: usize = AT_HEAD + 1;
pub const AT_EVENT_COUNT: usize = AT_SEEN_COUNT + 1;
pub const AT_PLACE: usize = AT_EVENT_COUNT + 1;
/// Floats the room writes for its senses.
pub const SENSE_FLOATS: usize = AT_PLACE + 3;

/// Floats of one thing in view: id, kind, x, z, the look, distance, bearing.
pub const SEEN_FLOATS: usize = 4 + READINGS + 2;
pub const SEEN_KIND: usize = 1;
pub const SEEN_X: usize = 2;
pub const SEEN_Z: usize = 3;
pub const SEEN_LOOK: usize = 4;

/// Floats of one event: the place of its name among the room's event names, an id, a value.
pub const EVENT_FLOATS: usize = 3;
/// The names of the room's events, in the room's order.
pub const EVENT_NAMES: [&str; 18] = [
    "ate", "took", "dropped", "hopped", "landed", "hit", "rang", "pressed", "treat", "stroke", "slept", "woke", "said", "heard", "sound",
    "switched", "ran", "lifted",
];

/// Bits of one row of the mask of the map cells in view: cell (i, j) is bit `i + 32 * j`.
pub const LIT_ROW: usize = 32;

/// Where the body sense holds the frame: the sine and the cosine of the heading, and x over
/// the floor's size.
const BODY_SIN: usize = 9;
const BODY_COS: usize = 10;
const BODY_X: usize = 11;

/// Fields of one timer of `since`: bells over log10 of the seconds, centred at 0, 1, 2 and 3,
/// one wide.
const SINCE_FIELDS: usize = 4;

/// The room's four buffers of one moment, as `world_senses`, `world_seen`, `world_lit` and
/// `world_events` wrote them.
#[derive(Debug, Clone, Copy)]
pub struct Buffers<'a> {
    pub senses: &'a [f32],
    /// `SEEN_FLOATS` floats a thing in view.
    pub seen: &'a [f32],
    /// The mask of the map cells in view: cell (i, j) is bit `i + 32 * j`.
    pub lit: &'a [u8],
    /// `EVENT_FLOATS` floats an event.
    pub events: &'a [f32],
}

/// A place of the room's floor (x, z) in the mind's plane.
pub fn to_mind(place: [f64; 2]) -> [f64; 2] {
    [spec().floor[0] - place[0], place[1]]
}

/// A place of the mind's plane on the room's floor (x, z). The mirror is its own way back.
pub fn to_room(place: [f64; 2]) -> [f64; 2] {
    [spec().floor[0] - place[0], place[1]]
}

/// A heading of the mind's plane as the room counts it: 0 faces +z, counted to the left.
pub fn heading_to_room(heading: f64) -> f64 {
    wrap(heading - PI / 2.0)
}

/// The place in the mind's `lit` of the room's map cell (i, j): the mirrored cell, in the
/// order of the map's centres.
pub fn lit_index(i: usize, j: usize) -> usize {
    let [cells_x, cells_z] = spec().map_cells;
    (cells_x - 1 - i) * cells_z + j
}

fn floats<const N: usize>(from: &[f32]) -> [f64; N] {
    let mut out = [0.0; N];
    for (o, v) in out.iter_mut().zip(from) {
        *o = *v as f64;
    }
    out
}

/// The room's clock at a moment, in seconds: what `sensed` takes as `last` at the next one.
pub fn clock(buffers: &Buffers) -> Option<f64> {
    buffers.senses.get(AT_TIME).map(|time| *time as f64)
}

/// What the mind consumes of one moment of the room. `last` is the room's clock at the last
/// moment the mind was given, None at its first.
pub fn sensed(buffers: &Buffers, last: Option<f64>) -> Answer<Sensed> {
    let s = spec();
    let f = buffers.senses;
    if f.len() < SENSE_FLOATS {
        return Err(format!("the room's senses hold {} floats, the mind reads {SENSE_FLOATS}", f.len()));
    }
    if f.iter().take(SENSE_FLOATS).any(|v| !v.is_finite()) {
        return Err("the room's senses hold a value that is no number".to_string());
    }
    let [cells_x, cells_z] = s.map_cells;
    if cells_x > LIT_ROW || buffers.lit.len() * 8 < LIT_ROW * cells_z {
        return Err(format!(
            "the mask of the map cells holds {} bytes, the map has {cells_x} by {cells_z} cells",
            buffers.lit.len()
        ));
    }
    if buffers.seen.len() % SEEN_FLOATS != 0 || buffers.events.len() % EVENT_FLOATS != 0 {
        return Err("the things in view or the events are no whole rows".to_string());
    }
    if (s.floor[0] - (s.map_plane[0] + s.map_plane[1])).abs() > 1e-9 {
        return Err("the mirror of x does not carry the map's plane onto itself".to_string());
    }

    // heading' = heading + pi/2: its sine is the cosine, its cosine the sine turned over
    let mut body: [f64; BODY] = floats(&f[AT_BODY..AT_BODY + BODY]);
    let (sine, cosine) = (body[BODY_SIN], body[BODY_COS]);
    body[BODY_SIN] = cosine;
    body[BODY_COS] = 1.0 - sine;
    body[BODY_X] = 1.0 - body[BODY_X];

    // a ray's nearness counted from the body's surface, over the one counted from its middle
    let surface = exp(s.body_radius);
    let mut rays: [f64; RAYS] = floats(&f[AT_RAYS..AT_RAYS + RAYS]);
    for ray in rays.iter_mut() {
        *ray = (*ray * surface).min(1.0);
    }

    // a timer under one second reads as one second: under one second its first field is more
    // than exp(1/2) times its second
    let mut since: [f64; SINCE] = floats(&f[AT_SINCE..AT_SINCE + SINCE]);
    let under_one = exp(0.5);
    for timer in since.chunks_exact_mut(SINCE_FIELDS) {
        if timer[0] > under_one * timer[1] {
            for (k, field) in timer.iter_mut().enumerate() {
                *field = exp(-0.5 * (k * k) as f64);
            }
        }
    }

    let mut seen = Vec::with_capacity(buffers.seen.len() / SEEN_FLOATS);
    for row in buffers.seen.chunks_exact(SEEN_FLOATS) {
        let kind = row[SEEN_KIND];
        if !(kind >= 0.0 && (kind as usize) < s.kinds.len()) || row.iter().any(|v| !v.is_finite()) {
            return Err("a thing in view has no kind of the contract or a value that is no number".to_string());
        }
        seen.push(Seen {
            id: row[0] as i64,
            kind: kind as usize,
            place: to_mind([row[SEEN_X] as f64, row[SEEN_Z] as f64]),
            look: floats(&row[SEEN_LOOK..SEEN_LOOK + READINGS]),
        });
    }

    // the map cells in view, in the order of the map's centres in the mind's plane
    let mut lit = vec![false; cells_x * cells_z];
    for j in 0..cells_z {
        for i in 0..cells_x {
            let bit = i + LIT_ROW * j;
            if buffers.lit[bit >> 3] & (1 << (bit & 7)) != 0 {
                lit[lit_index(i, j)] = true;
            }
        }
    }

    if buffers.events.iter().any(|v| !v.is_finite()) {
        return Err("an event holds a value that is no number".to_string());
    }
    let (mut events, mut sounds) = (Vec::new(), Vec::new());
    for event in buffers.events.chunks_exact(EVENT_FLOATS) {
        if !(event[0] >= 0.0 && (event[0] as usize) < EVENT_NAMES.len()) {
            return Err("a moment names an event the room has none of".to_string());
        }
        let name = EVENT_NAMES[event[0] as usize];
        events.extend(Event::named(name));
        if s.orient.events.iter().any(|sudden| sudden == name) {
            sounds.push((name.to_string(), event[1] as i64));
        }
    }

    // the room's moments since the last one it gave: more than one where the mind was slow
    let passed = match last {
        None => 1,
        Some(last) => (round_half_even((f[AT_TIME] as f64 - last) / s.moment) as i64).max(1),
    };
    let pay = &f[AT_PAY..AT_PAY + PAY_PARTS];
    Ok(Sensed {
        rays,
        touch: floats(&f[AT_TOUCH..AT_TOUCH + TOUCH]),
        body,
        needs: floats(&f[AT_NEEDS..AT_NEEDS + NEEDS]),
        since,
        seen,
        lit,
        pay: RoomPay {
            meal: pay[0] as f64,
            treat: pay[1] as f64,
            stroke: pay[2] as f64,
            sleep: pay[3] as f64,
            hit: pay[4] as f64,
        },
        events,
        sounds,
        head: f[AT_HEAD] as f64,
        raw_needs: floats(&f[AT_RAW_NEEDS..AT_RAW_NEEDS + RAW_NEEDS]),
        passed,
    })
}

/// Whether the map cell that holds a place of the mind's plane is in view: `lit` as `sensed`
/// gave it.
pub fn in_sight(lit: &[bool], place: [f64; 2]) -> bool {
    let s = spec();
    let [cells_x, cells_z] = s.map_cells;
    let [x_low, x_high, z_low, z_high] = s.map_plane;
    let cell = |at: f64, low: f64, high: f64, cells: usize| {
        let k = floor((at - low) / ((high - low) / cells as f64));
        if k < 0.0 {
            0
        } else {
            (k as usize).min(cells - 1)
        }
    };
    let index = cell(place[0], x_low, x_high, cells_x) * cells_z + cell(place[1], z_low, z_high, cells_z);
    lit.get(index).copied().unwrap_or(false)
}

/// A number at `places` decimal places.
fn rounded(value: f64, places: i32) -> f64 {
    let scale = libm::pow(10.0, places as f64);
    libm::round(value * scale) / scale
}

fn place_json(place: [f64; 2]) -> Value {
    let [x, z] = to_room(place);
    json!([rounded(x, 4), rounded(z, 4)])
}

/// The mind's view of the last moment for the page (the contract's `mind_view`), as JSON.
/// Places are the room's: x and z on the floor. `lit` is the mask of that moment as `sensed`
/// gave it, and `surprise` the brain's own surprise at the moment with the usual one.
///
/// `focus.seen` tells whether the thing the focus chose is in view; with no such thing,
/// whether the map cell that holds the focus's place is. Beside the contract's fields the view
/// holds the pose the mind read (`at`, `heading`), the kind of the thing the eyes rest on
/// (`attended`), `mode`, and what the mind tells of its heart and of its memory of heard words:
/// `mood`, `trust`, `fright` and `recall` with `acts` (the answer the tape shows, by the slot's
/// number), `wanted` (a kind), `word` (whether a word is on) and `event` (`bound`, `stopped`,
/// `faded` or `named` at the moment the memory did so), `quirk` (null with the genes off, else
/// `kind`, the kind whose quirk shows, `event`, `bound`, `own`, `stopped` or `faded` at the
/// moment the memory of quirks did so, and `at`, the kind it did it to), `shown`, the kind the
/// hand shows at this moment, and `fancied`, the kind its liking made it want at this moment.
/// With `born` it tells what this Mochi was born with (`Traits::told`) and `likes`, the taste
/// for each kind of toy as it stands, at 4 decimals.
pub fn view_json<B: BrainPort, C: Chance>(mind: &Mind<B, C>, lit: &[bool], surprise: [f64; 2], born: bool) -> String {
    let view = &mind.view;
    let (thing, focused) = mind.attended;
    let focus = match &view.focus {
        None => Value::Null,
        Some(focus) => {
            let seen = match (focused, thing) {
                (true, Some(k)) => mind.things[k].seen,
                _ => in_sight(lit, focus.place),
            };
            json!({
                "place": place_json(focus.place),
                "held": focus.held,
                "seen": seen,
                "salience": focus.salience,
            })
        }
    };
    let believed: Vec<Value> = mind
        .things
        .iter()
        .map(|t| {
            let look: Vec<f64> = t.look.iter().map(|v| rounded(*v, 4)).collect();
            json!({ "kind": t.kind, "place": place_json(t.place), "look": look, "seen": t.seen, "age": t.since })
        })
        .collect();
    let mut acts = serde_json::Map::new();
    for (slot, answer) in view.recall.acts.iter().enumerate() {
        if let Some(answer) = answer {
            acts.insert(slot.to_string(), json!(answer));
        }
    }
    let mut out = json!({
        "focus": focus,
        "believed": believed,
        "surprise": [rounded(surprise[0], 4), rounded(surprise[1], 4)],
        "pay": {
            "meal": view.pay.meal,
            "treat": view.pay.treat,
            "stroke": view.pay.stroke,
            "sleep": view.pay.sleep,
            "hit": view.pay.hit,
            "curiosity": view.pay.curiosity,
            "total": view.total,
        },
        "answers": view.answers,
        "resting": view.resting,
        "attended": view.attended,
        "mode": "alone",
        "at": place_json(view.at),
        "heading": heading_to_room(view.heading),
        "mood": rounded(view.mood, 5),
        "trust": rounded(view.trust, 5),
        "fright": view.fright,
        "recall": {
            "acts": acts,
            "wanted": view.recall.wanted,
            "word": view.recall.word,
            "event": view.event.map(|did| did.name()),
        },
        "quirk": match view.quirk {
            None => Value::Null,
            Some(quirk) => json!({
                "kind": quirk.kind,
                "event": quirk.event.map(|did| did.name()),
                "at": quirk.at,
            }),
        },
        "shown": view.shown,
        "fancied": view.fancied,
        "orient": view.orient,
    });
    if let Some(fright) = view.pay.fright {
        out["pay"]["fright"] = json!(fright);
    }
    if born {
        out["born"] = mind.traits.told();
        let mut likes = serde_json::Map::new();
        let s = spec();
        for (name, kind) in s.traits.tasted_names.iter().zip(&s.traits.tasted) {
            likes.insert(name.clone(), json!(rounded(mind.taste[*kind], 4)));
        }
        out["likes"] = Value::Object(likes);
    }
    if let (Some(what), Some(code)) = (view.said, &mind.saying) {
        // the sound in the brain's form, turned into the form the voice takes
        let code: Vec<f64> = sounded(code).iter().map(|v| rounded(*v, 5)).collect();
        out["said"] = json!({ "code": code, "what": what.name() });
    }
    out.to_string()
}
