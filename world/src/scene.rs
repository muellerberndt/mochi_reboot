//! What the room gives the page at every frame, the exact state hash, and the room as a
//! compact description for saving and loading.

use crate::kinds::{look, stock, Form, Kind};
use crate::math::{Fnv, Rng};
use crate::nursery::Script;
use crate::spec::LOOK;
use crate::world::{Thing, World, EVENT_NAMES};
use core::fmt::Write;
use serde::{Deserialize, Serialize};

/// Writes a number with at most four decimals.
fn num(out: &mut String, v: f32) {
    if !v.is_finite() {
        out.push('0');
        return;
    }
    let start = out.len();
    let _ = write!(out, "{:.4}", v);
    if out[start..].contains('.') {
        while out.ends_with('0') {
            out.pop();
        }
        if out.ends_with('.') {
            out.pop();
        }
    }
    if &out[start..] == "-0" {
        out.truncate(start);
        out.push('0');
    }
}

fn list(out: &mut String, vs: &[f32]) {
    out.push('[');
    for (i, v) in vs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        num(out, *v);
    }
    out.push(']');
}

fn flag(out: &mut String, b: bool) {
    out.push_str(if b { "true" } else { "false" });
}

impl World {
    /// The scene for the page, as JSON with the contract's fields. Each thing carries a
    /// `shape` name beside them. `scale` holds full extents in metres. Events cover the
    /// time since the last call.
    pub fn scene_json(&mut self) -> String {
        let (events, cursor) = self.events_after(self.scene_cursor);
        self.scene_cursor = cursor;
        self.trim_events();

        let m = self.mochi();
        let mut o = String::with_capacity(512 + 260 * self.things.len());
        o.push_str("{\"t\":");
        num(&mut o, self.time());
        o.push_str(",\"mochi\":{\"pos\":");
        list(&mut o, &m.pos);
        o.push_str(",\"quat\":");
        list(&mut o, &m.quat);
        o.push_str(",\"head\":");
        num(&mut o, m.head);
        let _ = write!(o, ",\"mouth\":{}", m.mouth);
        o.push_str(",\"lying\":");
        flag(&mut o, m.lying);
        o.push_str(",\"air\":");
        flag(&mut o, m.in_air);
        o.push_str(",\"lifted\":");
        flag(&mut o, m.lifted);
        o.push_str(",\"needs\":");
        list(&mut o, &self.needs());
        o.push_str(",\"speaking\":");
        flag(&mut o, m.speaking);
        o.push_str("},\"things\":[");
        for (i, t) in self.things.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let (pos, quat) = self.pose_of(t);
            let _ = write!(o, "{{\"id\":{},\"kind\":\"{}\",\"pos\":", t.id, t.kind.name());
            list(&mut o, &pos);
            o.push_str(",\"quat\":");
            list(&mut o, &quat);
            o.push_str(",\"scale\":");
            list(&mut o, &t.scale);
            o.push_str(",\"look\":");
            list(&mut o, &t.look());
            o.push_str(",\"held\":");
            flag(&mut o, t.held);
            o.push_str(",\"state\":");
            num(&mut o, t.state);
            if let Some(tether) = &t.tether {
                o.push_str(",\"tether\":");
                list(&mut o, &tether.pos);
                o.push_str(",\"string\":");
                num(&mut o, tether.length);
            }
            let _ = write!(o, ",\"shape\":\"{}\"}}", t.form.name());
        }
        o.push_str("],\"hand\":");
        match &self.hand {
            Some(h) => {
                o.push_str("{\"pos\":");
                list(&mut o, &h.pos);
                o.push_str(",\"down\":");
                flag(&mut o, h.down);
                o.push_str(",\"treat\":");
                flag(&mut o, h.treat);
                o.push('}');
            }
            None => o.push_str("null"),
        }
        o.push_str(",\"light\":");
        match self.light {
            Some(l) => list(&mut o, &l),
            None => o.push_str("null"),
        }
        o.push_str(",\"events\":[");
        for (i, e) in events.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "{{\"e\":\"{}\",\"id\":{},\"v\":", e.e.name(), e.id);
            num(&mut o, e.v);
            o.push('}');
        }
        o.push_str("]}");
        o
    }

    /// A hash over the exact bits of the room's state: the clock, the body, the needs,
    /// every thing, the hand and the light.
    pub fn hash(&self) -> u64 {
        let mut f = Fnv::default();
        f.u64(self.steps);
        let m = self.mochi();
        f.f32s(&m.pos);
        f.f32s(&m.vel);
        f.f32(m.heading);
        f.f32(m.turn);
        f.f32(m.head);
        f.u32(m.lying as u32);
        f.u32(m.carried.unwrap_or(0));
        for n in self.needs {
            f.u64(n.to_bits());
        }
        for s in self.since {
            f.u32(s);
        }
        f.u32(self.things.len() as u32);
        for t in &self.things {
            let (pos, quat) = self.pose_of(t);
            f.u32(t.id);
            f.u32(t.kind.index() as u32);
            f.f32s(&pos);
            f.f32s(&quat);
            f.f32(t.state);
            f.f32(t.timer);
            f.u32(t.held as u32);
            if let Some(tether) = &t.tether {
                f.f32s(&tether.pos);
                f.f32(tether.length);
                f.u32(tether.held as u32);
            }
        }
        match &self.hand {
            Some(h) => {
                f.u32(1);
                f.f32s(&h.pos);
                f.u32(h.down as u32 + 2 * h.treat as u32);
            }
            None => f.u32(0),
        }
        match self.light {
            Some(l) => {
                f.u32(1);
                f.f32s(&l);
            }
            None => f.u32(0),
        }
        f.0
    }
}

// ---------------------------------------------------------------------------- saving

#[derive(Serialize, Deserialize)]
struct SavedThing {
    id: u32,
    kind: String,
    form: String,
    scale: [f32; 3],
    mass: f32,
    friction: f32,
    bounce: f32,
    upright: bool,
    color: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    look: Option<[f32; LOOK]>,
    #[serde(default)]
    taste: f32,
    #[serde(default)]
    variety: u8,
    #[serde(default)]
    state: f32,
    #[serde(default)]
    timer: f32,
    #[serde(default)]
    count: u32,
    #[serde(default)]
    course: f32,
    #[serde(default)]
    held: bool,
    #[serde(default)]
    shown: f32,
    pos: [f32; 3],
    quat: [f32; 4],
    #[serde(default)]
    vel: [f32; 3],
    #[serde(default)]
    spin: [f32; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    string: Option<SavedString>,
}

/// The string of a ball: its end and its length. A save holds no hand on it.
#[derive(Serialize, Deserialize)]
struct SavedString {
    end: [f32; 3],
    length: f32,
}

#[derive(Serialize, Deserialize)]
struct SavedMochi {
    pos: [f32; 3],
    quat: [f32; 4],
    vel: [f32; 3],
    turn: f32,
    head: f32,
    head_target: f32,
    lying: bool,
    carried: Option<u32>,
    answers: [u8; 6],
}

#[derive(Serialize, Deserialize)]
struct SavedHand {
    pos: [f32; 3],
    target: [f32; 3],
    down: bool,
    treat: bool,
}

#[derive(Serialize, Deserialize)]
struct Saved {
    version: u32,
    seed: Rng,
    rng: Rng,
    steps: u64,
    day: f32,
    next_id: u32,
    mochi: SavedMochi,
    needs: [f64; 5],
    since: [u32; 6],
    known: Vec<u32>,
    things: Vec<SavedThing>,
    hand: Option<SavedHand>,
    light: Option<[f32; 2]>,
    #[serde(default)]
    script: Option<Script>,
}

fn finite(vs: &[f32]) -> bool {
    vs.iter().all(|v| v.is_finite())
}

impl World {
    /// The room as a compact description in JSON: the things with kind, pose, look and
    /// state, the body's pose, the needs and the clocks. Nothing of the physics engine's
    /// own state is in it.
    pub fn save(&mut self) -> String {
        self.prune_known();
        let m = self.mochi();
        let things = self
            .things
            .iter()
            .map(|t| {
                let (pos, quat) = self.pose_of(t);
                let (vel, spin) = self.velocity_of(t);
                SavedThing {
                    id: t.id,
                    kind: t.kind.name().to_string(),
                    form: t.form.name().to_string(),
                    scale: t.scale,
                    mass: t.mass,
                    friction: t.friction,
                    bounce: t.bounce,
                    upright: t.upright,
                    color: t.color,
                    look: t.fixed_look,
                    taste: t.taste,
                    variety: t.variety,
                    state: t.state,
                    timer: t.timer,
                    count: t.count,
                    course: t.course,
                    held: t.held,
                    shown: t.shown,
                    pos,
                    quat,
                    vel,
                    spin,
                    string: t.tether.as_ref().map(|s| SavedString { end: s.pos, length: s.length }),
                }
            })
            .collect();
        let saved = Saved {
            version: 1,
            seed: Rng(self.seed),
            rng: self.rng.clone(),
            steps: self.steps,
            day: self.day,
            next_id: self.next_id,
            mochi: SavedMochi {
                pos: m.pos,
                quat: m.quat,
                vel: m.vel,
                turn: m.turn,
                head: self.head,
                head_target: self.head_target,
                lying: self.lying,
                carried: self.carried,
                answers: self.answers,
            },
            needs: self.needs,
            since: self.since,
            known: self.known.clone(),
            things,
            hand: self.hand.as_ref().map(|h| SavedHand {
                pos: h.pos,
                target: h.target,
                down: h.down,
                treat: h.treat,
            }),
            light: self.light,
            script: self.script.clone(),
        };
        serde_json::to_string(&saved).unwrap_or_else(|_| "{}".to_string())
    }

    /// Rebuilds a room from a description that `save` gave.
    pub fn load(json: &str) -> Result<World, String> {
        let s: Saved = serde_json::from_str(json).map_err(|e| format!("save does not parse: {e}"))?;
        if s.version != 1 {
            return Err(format!("save version {} is not known", s.version));
        }
        let ok = finite(&s.mochi.pos)
            && finite(&s.mochi.vel)
            && finite(&s.mochi.quat)
            && finite(&[s.mochi.turn, s.mochi.head, s.mochi.head_target, s.day])
            && s.needs.iter().all(|n| n.is_finite());
        if !ok {
            return Err("save holds a number that is not finite".into());
        }
        let mut w = World::new(s.seed.0);
        w.rng = s.rng;
        w.steps = s.steps;
        w.set_day(s.day);
        w.needs = s.needs.map(|n| n.clamp(0.0, 1.0));
        w.since = s.since;
        w.known = s.known;
        w.known.sort_unstable();
        w.known.dedup();
        let q = s.mochi.quat;
        let norm = (q[1] * q[1] + q[3] * q[3]).sqrt();
        if norm < 0.5 {
            return Err("the body's turn in the save is not a turn".into());
        }
        w.place_mochi_pose(s.mochi.pos, [0.0, q[1], 0.0, q[3]]);
        {
            let rb = &mut w.phys.bodies[w.body];
            let v = s.mochi.vel;
            rb.set_linvel(rapier3d::prelude::Vector::new(v[0], v[1], v[2]), true);
            rb.set_angvel(rapier3d::prelude::Vector::new(0.0, s.mochi.turn, 0.0), true);
        }
        w.head = s.mochi.head.clamp(-w.spec.head_turn, w.spec.head_turn);
        w.head_target = s.mochi.head_target.clamp(-w.spec.head_turn, w.spec.head_turn);
        w.lying = s.mochi.lying;
        w.act(s.mochi.answers);
        w.events.clear();
        let mut top_id = crate::world::FIRST_ID;
        for t in s.things {
            let kind = Kind::from_name(&t.kind).ok_or_else(|| format!("kind {} is not known", t.kind))?;
            let form = Form::from_name(&t.form).ok_or_else(|| format!("shape {} is not known", t.form))?;
            if !(finite(&t.pos) && finite(&t.quat) && finite(&t.scale) && finite(&t.vel) && finite(&t.spin))
                || !t.mass.is_finite()
                || t.mass <= 0.0
                || matches!(kind, Kind::Hand | Kind::Light)
                || w.things.iter().any(|o| o.id == t.id)
            {
                return Err(format!("thing {} of the save cannot be built", t.id));
            }
            top_id = top_id.max(t.id + 1);
            let held = t.held && (t.shown > 0.0 || s.mochi.carried == Some(t.id));
            w.things.push(Thing {
                id: t.id,
                kind,
                form,
                scale: form.fit(t.scale),
                mass: t.mass,
                friction: t.friction,
                bounce: t.bounce,
                upright: t.upright,
                color: t.color,
                fixed_look: t.look,
                taste: t.taste,
                variety: t.variety,
                state: t.state,
                timer: t.timer,
                count: t.count,
                course: t.course,
                held,
                shown: if held { t.shown } else { 0.0 },
                tether: None,
                shake: Default::default(),
                pos: t.pos,
                quat: t.quat,
                body: None,
                col: None,
            });
            let idx = w.things.len() - 1;
            if !held {
                w.make_body(idx, t.pos, t.quat, t.vel, t.spin);
            }
            if let Some(string) = t.string {
                if kind != Kind::Ball || !finite(&string.end) || !string.length.is_finite() {
                    return Err(format!("the string of thing {} cannot be built", t.id));
                }
                let [lo, hi] = crate::world::STRING_RANGE;
                w.make_tether(idx, string.end, string.length.clamp(lo, hi));
            }
        }
        w.next_id = s.next_id.max(top_id);
        w.carried = s
            .mochi
            .carried
            .filter(|id| w.things.iter().any(|t| t.id == *id && t.held));
        if let Some(h) = s.hand {
            if finite(&h.pos) && finite(&h.target) {
                w.set_hand(Some(h.pos), false, Some(h.treat));
                w.set_hand(Some(h.target), false, None);
                if let Some(hand) = w.hand.as_mut() {
                    hand.down = h.down;
                }
            }
        }
        w.set_light(s.light);
        w.script = s.script;
        Ok(w)
    }
}

/// The stock look of a kind, for the layout description.
pub(crate) fn stock_look(kind: Kind) -> [f32; LOOK] {
    let st = stock(kind);
    look(st.form, st.scale, st.color)
}

/// The names of the events, for the layout description.
pub(crate) fn event_names() -> &'static [&'static str] {
    &EVENT_NAMES
}
