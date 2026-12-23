//! The player's messages, as JSON lines.
//!
//! A line is an object with one message name as its key and the message as its value:
//! `{"hand": {"pos": [1.0, 0.3, 1.2], "down": false}}`, `{"treat": {}}`,
//! `{"add": {"kind": "ball", "pos": [1.0, 0.0, 2.0]}}`, `{"poke": {"id": 7}}`,
//! `{"toss": {"id": 7, "vel": [1.0, 0.5, 0.0]}}`, `{"lift": {"pos": [2.0, 0.4, 1.6]}}` and
//! `{"lift": null}` to set Mochi down, `{"swing": {"id": 7, "pos": [1.0, 0.55, 2.0]}}` and
//! `{"swing": {"id": 7, "pos": null}}` to let go of a string. The form
//! `{"type": "add", "kind": "ball", "pos": [...]}` is read as well.

use crate::kinds::{food_index, Kind};
use crate::spec::LOOK;
use crate::world::{AddThing, World, STRING_LENGTH};
use serde_json::{json, Value};

fn floats(v: &Value) -> Option<Vec<f32>> {
    let list = v.as_array()?;
    let mut out = Vec::with_capacity(list.len());
    for x in list {
        let f = x.as_f64()? as f32;
        if !f.is_finite() {
            return None;
        }
        out.push(f);
    }
    Some(out)
}

fn place(v: &Value) -> Option<[f32; 3]> {
    let p = floats(v)?;
    match p.len() {
        2 => Some([p[0], -1.0, p[1]]),
        3 => Some([p[0], p[1], p[2]]),
        _ => None,
    }
}

fn id_of(v: &Value) -> Option<u32> {
    v.get("id")?.as_u64().map(|x| x as u32)
}

fn error(text: &str) -> Value {
    json!({ "error": text })
}

impl World {
    /// Takes one message of the player and answers in JSON: `{"id": n}` for `add` and
    /// `treat`, `{"ok": true}` for the others, `{"error": "..."}` for a message the room
    /// cannot read.
    pub fn message(&mut self, line: &str) -> String {
        let v: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => return error(&format!("the message does not parse: {e}")).to_string(),
        };
        let Some(map) = v.as_object() else {
            return error("a message is a JSON object").to_string();
        };
        if let Some(name) = map.get("type").and_then(|t| t.as_str()) {
            return self.one_message(name, &v).to_string();
        }
        let mut answer = error("the message names nothing");
        for (name, payload) in map {
            answer = self.one_message(name, payload);
        }
        answer.to_string()
    }

    fn one_message(&mut self, name: &str, p: &Value) -> Value {
        let ok = json!({ "ok": true });
        match name {
            "hand" => {
                if p.is_null() || p.get("pos").map(|x| x.is_null()).unwrap_or(false) {
                    self.set_hand(None, false, None);
                    return ok;
                }
                let Some(pos) = p.get("pos").and_then(place) else {
                    return error("hand needs pos [x, y, z]");
                };
                let pos = if pos[1] < 0.0 { [pos[0], 0.3, pos[2]] } else { pos };
                let down = p.get("down").and_then(|d| d.as_bool()).unwrap_or(false);
                let treat = p.get("treat").and_then(|d| d.as_bool());
                self.set_hand(Some(pos), down, treat);
                ok
            }
            "treat" => json!({ "id": self.reward() }),
            "stroke" => {
                self.stroke();
                ok
            }
            "light" => {
                let at = p.get("at").and_then(floats);
                match at {
                    Some(a) if a.len() == 2 => self.set_light(Some([a[0], a[1]])),
                    _ => self.set_light(None),
                }
                ok
            }
            "add" => match self.read_add(p) {
                Ok(a) => match self.add(a) {
                    Ok(id) => json!({ "id": id }),
                    Err(e) => error(&e),
                },
                Err(e) => error(&e),
            },
            "move" => {
                let (Some(id), Some(pos)) = (id_of(p), p.get("pos").and_then(place)) else {
                    return error("move needs id and pos");
                };
                if self.move_thing(id, pos) {
                    ok
                } else {
                    error("no thing has this id")
                }
            }
            "lift" => {
                if p.is_null() || p.get("pos").map(|x| x.is_null()).unwrap_or(true) {
                    self.lift_mochi(None);
                    return ok;
                }
                let Some(pos) = p.get("pos").and_then(place) else {
                    return error("lift needs pos [x, y, z], or null to set Mochi down");
                };
                let pos = if pos[1] < 0.0 { [pos[0], 0.4, pos[2]] } else { pos };
                self.lift_mochi(Some(pos));
                ok
            }
            "swing" => {
                let Some(id) = id_of(p) else {
                    return error("swing needs id");
                };
                let pos = match p.get("pos") {
                    None | Some(Value::Null) => None,
                    Some(v) => match floats(v) {
                        Some(f) if f.len() == 3 => Some([f[0], f[1], f[2]]),
                        _ => return error("swing needs pos [x, y, z], or null to let go"),
                    },
                };
                if self.swing(id, pos) {
                    ok
                } else {
                    error("no ball on a string with this id is free to be swung")
                }
            }
            "toss" => {
                let (Some(id), Some(vel)) = (id_of(p), p.get("vel").and_then(floats)) else {
                    return error("toss needs id and vel [x, y, z]");
                };
                if vel.len() != 3 {
                    return error("toss needs vel [x, y, z]");
                }
                if self.toss(id, [vel[0], vel[1], vel[2]]) {
                    ok
                } else {
                    error("no thing with this id is light enough and free to be tossed")
                }
            }
            "poke" => {
                let Some(id) = id_of(p) else {
                    return error("poke needs id");
                };
                if self.poke(id) {
                    ok
                } else {
                    error("no thing has this id")
                }
            }
            "remove" => {
                let Some(id) = id_of(p) else {
                    return error("remove needs id");
                };
                if self.remove(id) {
                    ok
                } else {
                    error("no thing has this id")
                }
            }
            "heard" => {
                self.heard();
                ok
            }
            "switch" => {
                let Some(id) = id_of(p) else {
                    return error("switch needs id");
                };
                let on = p.get("on").and_then(|x| x.as_bool());
                if self.switch(id, on) {
                    ok
                } else {
                    error("no lamp or radio has this id")
                }
            }
            "day" => {
                match p.get("scale").and_then(|x| x.as_f64()) {
                    Some(s) => self.set_day(s as f32),
                    None => return error("day needs scale"),
                }
                ok
            }
            _ => error(&format!("message {name} is not known")),
        }
    }

    fn read_add(&self, p: &Value) -> Result<AddThing, String> {
        let kind = match p.get("kind") {
            Some(Value::String(s)) => Kind::from_name(s),
            Some(Value::Number(n)) => n.as_u64().and_then(|i| Kind::from_index(i as usize)),
            _ => None,
        }
        .ok_or("add needs a kind of the contract")?;
        let pos = p
            .get("pos")
            .and_then(place)
            .ok_or("add needs pos [x, y, z] or [x, z]")?;
        let mut a = AddThing::new(kind, pos[0], pos[2]).height(pos[1]);
        if let Some(s) = p.get("scale") {
            let s = match s.as_f64() {
                Some(one) => vec![one as f32; 3],
                None => floats(s).ok_or("scale is [x, y, z] in metres")?,
            };
            if s.len() != 3 {
                return Err("scale is [x, y, z] in metres".into());
            }
            a.scale = Some([s[0], s[1], s[2]]);
        }
        if let Some(l) = p.get("look") {
            let l = floats(l).ok_or("look is 8 readings")?;
            if l.len() != LOOK {
                return Err("look is 8 readings".into());
            }
            let mut l8 = [0.0; LOOK];
            l8.copy_from_slice(&l);
            a.look = Some(l8);
        }
        if let Some(c) = p.get("color").and_then(floats) {
            if c.len() == 3 {
                a.color = Some([c[0], c[1], c[2]]);
            }
        }
        match p.get("variety") {
            Some(Value::String(s)) => a.variety = Some(food_index(s).ok_or("no food has this name")?),
            Some(Value::Number(n)) => a.variety = n.as_u64().map(|i| i as usize),
            _ => {}
        }
        if let Some(t) = p.get("taste").and_then(|x| x.as_f64()) {
            a.taste = Some(t as f32);
        }
        if let Some(m) = p.get("mass").and_then(|x| x.as_f64()) {
            a.mass = Some(m as f32);
        }
        if let Some(y) = p.get("yaw").and_then(|x| x.as_f64()) {
            a.yaw = y as f32;
        }
        if let Some(on) = p.get("on").and_then(|x| x.as_bool()) {
            a.on = on;
        }
        match p.get("string") {
            None | Some(Value::Null) | Some(Value::Bool(false)) => {}
            Some(Value::Bool(true)) => {
                let length = match p.get("length") {
                    None | Some(Value::Null) => STRING_LENGTH,
                    Some(l) => l.as_f64().ok_or("length is metres")? as f32,
                };
                a.string = Some(length);
            }
            Some(_) => return Err("string is true or false".into()),
        }
        Ok(a)
    }
}
