//! `cadence.bound.BoundRecords`: a brain's records of its bound moments and its voice, as the
//! Python computes them, in its order. The read of a part (`_read`) is the compiled kernel
//! `crate::bound::recall`, the one `cadence.compiled.bound_recall` calls; the records live in a
//! `LongTerm` store.

use super::longterm::{row_norm, Judge, LongTerm};
use crate::np;
use crate::rng::Pcg64;
use crate::state::{refused, Array, Error, Named};
use crate::View;

const HEADS: i32 = 8;
const NEAR: f64 = 0.7;
const MOST: f64 = 0.3;
const ANSWER: f64 = 0.5;
const AGREE: f64 = 0.8;
const MATCH: f64 = 0.15;
const KNOWN: f64 = 0.5;
const PAY: f64 = 4.0;
const NAMED: f64 = 8.0;

/// Where each stream's latest said sound came from (`said_from`): None, said, heard, babble.
pub const FROM_NONE: i64 = -1;
pub const FROM_SAID: i64 = 0;
pub const FROM_HEARD: i64 = 1;
pub const FROM_BABBLE: i64 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub first: usize,
    pub last: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bound {
    pub capacity: usize,
    pub seed: i64,
    pub inputs: usize,
    pub fields: Vec<Field>,
    /// The voice's field and the heard field, by their place in `fields`.
    pub voice: Option<usize>,
    pub heard: Option<usize>,
    pub store: LongTerm,
    pub written: Vec<i64>,
    pub refused: Vec<bool>,
    pub paid: Vec<f64>,
    pub draws: i64,
    pub said_from: Vec<i64>,
}

/// `bound._unit`: a vector over its norm where the norm exceeds 1e-12.
fn unit(a: &[f64]) -> Vec<f64> {
    let norm = np::norm(a);
    if norm > 1e-12 {
        a.iter().map(|x| x / norm).collect()
    } else {
        a.to_vec()
    }
}

/// `_unit(a) @ _unit(b)`.
fn alike(a: &[f64], b: &[f64]) -> f64 {
    np::dot(&unit(a), &unit(b))
}

fn any(a: &[f64]) -> bool {
    a.iter().any(|&x| x != 0.0)
}

/// Python's `round(x, 12)`: the decimal of twelve places nearest `x`, a tie to the even digit,
/// read back as a float.
fn round12(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{x:.12}").parse().unwrap_or(x)
}

/// Python's `max` of floats: the first, or a later one greater than every one before it.
fn largest(values: impl Iterator<Item = f64>) -> Option<f64> {
    values.reduce(|m, x| if x > m { x } else { m })
}

/// Python's `min` of floats: the first, or a later one less than every one before it.
fn least(values: impl Iterator<Item = f64>) -> Option<f64> {
    values.reduce(|m, x| if x < m { x } else { m })
}

/// `_like_one`: whether `sound` lies at cosine `AGREE` or more to one of `sounds`, each of
/// them over its length (`1e-12` at least).
fn like_one(sound: &[f64], sounds: &[Vec<f64>]) -> bool {
    if sounds.is_empty() || !any(sound) {
        return false;
    }
    let one = unit(sound);
    let dots: Vec<f64> = sounds.iter().map(|row| {
        let norm = np::maximum(row_norm(row), 1e-12);
        let unit: Vec<f64> = row.iter().map(|x| x / norm).collect();
        np::dot(&unit, &one)
    }).collect();
    np::max(&dots) >= AGREE
}

/// `rows.mean(axis=0)` of rows of one width: the rows added in order to the sum's +0.0 (a
/// width of one summed pairwise), over their count.
fn mean_rows(rows: &[&[f64]]) -> Vec<f64> {
    let m = rows.len() as f64;
    if rows[0].len() == 1 {
        let column: Vec<f64> = rows.iter().map(|r| r[0]).collect();
        return vec![np::sum(&column) / m];
    }
    let mut out = vec![0.0; rows[0].len()];
    for r in rows {
        for (o, x) in out.iter_mut().zip(r.iter()) {
            *o += x;
        }
    }
    out.iter().map(|x| x / m).collect()
}

fn view<T>(data: &[T], n0: usize, n1: usize) -> View<T> {
    View { p: data.as_ptr() as *mut T, n0, n1, len: n0 * n1 }
}

impl Bound {
    pub fn import(s: &Named) -> Result<Bound, Error> {
        let mut fields = Vec::new();
        for name in &s.order {
            if let Some(field) = name.strip_prefix("field:") {
                let span = s.i64s(name)?;
                if span.len() != 2 || span[0] < 0 || span[1] < span[0] {
                    return Err(Error::Shape(name.clone()));
                }
                fields.push(Field { name: field.to_string(), first: span[0] as usize,
                                    last: span[1] as usize });
            }
        }
        let index = |name: &str| -> Result<Option<usize>, Error> {
            let at = s.i64(name)?;
            if at < -1 || at >= fields.len() as i64 {
                return Err(Error::Shape(name.to_string()));
            }
            Ok((at >= 0).then_some(at as usize))
        };
        let (voice, heard) = (index("config.voice")?, index("config.heard")?);
        let store = LongTerm::import(&s.under("store"))?;
        let capacity = s.i64("config.capacity")? as usize;
        let inputs = s.i64("config.inputs")? as usize;
        let refused = s.bools("refused")?;
        let paid = s.f64s("paid")?;
        if fields.is_empty() || capacity != store.config.capacity
            || inputs != store.config.value_width || refused.len() != capacity
            || paid.len() != capacity || fields.iter().any(|f| f.last > inputs)
        {
            return Err(Error::Shape("bound records of another shape".into()));
        }
        let written = s.i64s("written")?;
        if written.iter().any(|&w| w >= capacity as i64) {
            return Err(Error::Shape("written".into()));
        }
        Ok(Bound {
            capacity,
            seed: s.i64("config.seed")?,
            inputs,
            fields,
            voice,
            heard,
            store,
            written,
            refused,
            paid,
            draws: s.i64("draws")?,
            said_from: s.i64s("said_from")?,
        })
    }

    pub fn export(&self, out: &mut Named) {
        out.put("config.capacity", Array::scalar_i64(self.capacity as i64));
        out.put("config.seed", Array::scalar_i64(self.seed));
        out.put("config.inputs", Array::scalar_i64(self.inputs as i64));
        out.put("config.voice", Array::scalar_i64(self.voice.map_or(-1, |v| v as i64)));
        out.put("config.heard", Array::scalar_i64(self.heard.map_or(-1, |v| v as i64)));
        for f in &self.fields {
            out.put(&format!("field:{}", f.name),
                    Array::from_i64(&[2], &[f.first as i64, f.last as i64]));
        }
        let mut store = Named::new();
        self.store.export(&mut store);
        out.put_under("store", &store);
        out.put("written", Array::from_i64(&[self.written.len()], &self.written));
        out.put("refused", Array::from_bool(&[self.capacity], &self.refused));
        out.put("paid", Array::from_f64(&[self.capacity], &self.paid));
        out.put("draws", Array::scalar_i64(self.draws));
        out.put("said_from", Array::from_i64(&[self.said_from.len()], &self.said_from));
    }

    fn span(&self, f: usize) -> (usize, usize) {
        (self.fields[f].first, self.fields[f].last)
    }

    /// `holds`: whether a row holds something in a field the records keep.
    fn holds(&self, row: &[f64]) -> bool {
        self.fields.iter().any(|f| any(&row[f.first..f.last]))
    }

    fn voice_field(&self) -> Result<usize, Error> {
        self.voice.ok_or_else(|| Error::Shape("the records have no voice".into()))
    }

    /// `_known_slots` of one slot: at depth `KNOWN` or kept; a record of something said once
    /// paid or refused; none forgotten.
    fn known(&self, s: usize) -> bool {
        let store = &self.store;
        let mut known = store.deep[s] >= KNOWN;
        if store.config.keep != 0.0 {
            known |= store.kept[s];
        }
        if let Some(v) = self.voice {
            let (a, b) = self.span(v);
            if any(&store.value(s)[a..b]) {
                known = self.paid[s] > 0.0 || self.refused[s];
            }
        }
        if store.config.forget != 0.0 {
            known &= !store.gone[s];
        }
        known
    }

    /// `_taking`: the known records among the store's candidates whose keys lie at cosine
    /// `MATCH` or more to the cue, with their cosines.
    fn taking(&self, code: &[f64]) -> Vec<(usize, f64)> {
        let store = &self.store;
        if store.count == 0 || !any(code) {
            return Vec::new();
        }
        let length = np::norm(code);
        let mut out = Vec::new();
        for s in store.candidates() {
            if !self.known(s) {
                continue;
            }
            let key = store.key(s);
            let norm = row_norm(key) * length;
            let cosine = if norm > 0.0 { np::dot(key, code) / np::maximum(norm, 1e-12) }
                         else { 0.0 };
            if cosine >= MATCH {
                out.push((s, cosine));
            }
        }
        out
    }

    /// `_read`: each field the records a read of `code` reaches hold alike, as its mean, by the
    /// compiled kernel (`cadence.compiled.bound_recall`).
    fn read(&self, code: &[f64]) -> Result<Vec<(usize, Vec<f64>)>, Error> {
        let store = &self.store;
        if store.count == 0 || !any(code) {
            return Ok(Vec::new());
        }
        if code.len() != store.config.width {
            return Err(refused("a code of the store's width"));
        }
        let slots: Vec<i64> = store.candidates().into_iter().map(|s| s as i64).collect();
        if slots.is_empty() {
            return Ok(Vec::new());
        }
        let (cap, kw, inputs, nf) = (self.capacity, store.config.width, self.inputs,
                                     self.fields.len());
        let spans: Vec<i64> = self.fields.iter()
            .flat_map(|f| [f.first as i64, f.last as i64]).collect();
        let (v0, v1) = self.voice.map_or((0, 0), |v| self.span(v));
        let out = vec![0.0f64; inputs];
        let present = vec![0i64; nf];
        let kept: Vec<u8> = store.kept.iter().map(|&b| b as u8).collect();
        let gone: Vec<u8> = store.gone.iter().map(|&b| b as u8).collect();
        let refusals: Vec<u8> = self.refused.iter().map(|&b| b as u8).collect();
        let back = unsafe {
            crate::bound::recall(
                view(&slots, slots.len(), 1), view(&store.keys, cap, kw), view(code, kw, 1),
                view(&store.deep, cap, 1), view(&kept, kept.len(), 1),
                (store.config.keep != 0.0) as i32, view(&gone, gone.len(), 1),
                (store.config.forget != 0.0) as i32, view(&store.values, cap, inputs),
                self.voice.is_some() as i32, v0 as i32, v1 as i32, view(&self.paid, cap, 1),
                view(&refusals, cap, 1), view(&spans, nf, 2),
                self.voice.map_or(-1, |v| v as i32), KNOWN, MATCH, HEADS, NEAR, AGREE, MOST,
                view(&out, inputs, 1), view(&present, nf, 1),
            )
        };
        if back < 0 {
            return Err(refused(&format!("the bound records' kernel refused ({back})")));
        }
        Ok((0..nf).filter(|&f| present[f] != 0)
            .map(|f| (f, out[self.fields[f].first..self.fields[f].last].to_vec()))
            .collect())
    }

    /// `recall(row, code)`: what the records bring back for one moment, each field held alike
    /// as its mean (`_read`; the row chooses nothing).
    pub fn recall(&self, code: &[f64]) -> Result<Vec<(usize, Vec<f64>)>, Error> {
        self.read(code)
    }

    /// `_agreed(taking, row)` of one field: of the reached records `taking` (each with its
    /// cosine to the cue) that hold the field, the `HEADS` nearest, those within `NEAR` of the
    /// nearest's cosine, fall into groups that hold it alike (cosine `AGREE` to a group's
    /// first), each weighed by its records' cosines; the heaviest group's mean where it weighs
    /// more than `MOST` of them, None where none does or no record holds the field.
    fn agreed(&self, taking: &[(usize, f64)], f: usize) -> Option<Vec<f64>> {
        let (a, b) = self.span(f);
        let store = &self.store;
        let part = |k: usize| &store.value(taking[k].0)[a..b];
        let holding: Vec<usize> = (0..taking.len()).filter(|&k| any(part(k))).collect();
        if holding.is_empty() {
            return None;
        }
        // the nearest first (a stable sort by falling cosine), HEADS of them
        let falling: Vec<f64> = holding.iter().map(|&k| -taking[k].1).collect();
        let mut holding: Vec<usize> = np::argsort_stable(&falling).into_iter()
            .map(|i| holding[i]).take(HEADS as usize).collect();
        let near = NEAR * taking[holding[0]].1;
        holding.retain(|&k| taking[k].1 >= near);
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for &k in &holding {
            match groups.iter_mut().find(|g| alike(part(k), part(g[0])) >= AGREE) {
                Some(g) => g.push(k),
                None => groups.push(vec![k]),
            }
        }
        let weigh = |of: &[usize]| -> f64 {
            let weights: Vec<f64> = of.iter().map(|&k| taking[k].1).collect();
            np::sum(&weights)
        };
        let mass: Vec<f64> = groups.iter().map(|g| weigh(g)).collect();
        let best = np::argmax(&mass);
        if !(mass[best] > MOST * weigh(&holding)) {
            return None;
        }
        let parts: Vec<&[f64]> = groups[best].iter().map(|&k| part(k)).collect();
        Some(mean_rows(&parts))
    }

    /// `_heard_back`: the heard sound the rest of the records `_agreed` reads it from bring
    /// back. Of the `HEADS` nearest reached records that hold it, those within `NEAR` of the
    /// nearest's cosine, the ones whose heard sound is like none in `avoid` are read by
    /// `_agreed`'s rule; None where none comes back or what comes back is like one in `avoid`.
    fn heard_back(&self, taking: &[(usize, f64)], heard: usize, avoid: &[Vec<f64>])
                  -> Option<Vec<f64>> {
        let (h0, h1) = self.span(heard);
        let sound = |k: usize| &self.store.value(taking[k].0)[h0..h1];
        let holding: Vec<usize> = (0..taking.len()).filter(|&k| any(sound(k))).collect();
        let falling: Vec<f64> = holding.iter().map(|&k| -taking[k].1).collect();
        let holding: Vec<usize> = np::argsort_stable(&falling).into_iter()
            .map(|i| holding[i]).take(HEADS as usize).collect();
        let near = NEAR * taking[*holding.first()?].1;
        let kept: Vec<(usize, f64)> = holding.iter()
            .filter(|&&k| taking[k].1 >= near && !like_one(sound(k), avoid))
            .map(|&k| taking[k]).collect();
        let back = self.agreed(&kept, heard)?;
        (!like_one(&back, avoid)).then_some(back)
    }

    /// `complete(rows, codes)`: each field a row leaves silent given what the records bring
    /// back for its code.
    pub fn complete(&self, rows: &[f64], codes: &[f64], batch: usize) -> Result<Vec<f64>, Error> {
        let mut out = rows.to_vec();
        let kw = self.store.config.width;
        for i in 0..batch {
            let row = &out[i * self.inputs..(i + 1) * self.inputs];
            if !self.holds(row) {
                continue;
            }
            for (f, part) in self.read(&codes[i * kw..(i + 1) * kw])? {
                let (a, b) = self.span(f);
                let at = i * self.inputs;
                if !any(&out[at + a..at + b]) {
                    out[at + a..at + b].copy_from_slice(&part);
                }
            }
        }
        Ok(out)
    }

    /// `_likeness`: the cosine of a record's `value` to the moment `row` on each of `fields`.
    fn likeness(&self, value: &[f64], row: &[f64], fields: &[usize]) -> Vec<f64> {
        fields.iter().map(|&f| {
            let (a, b) = self.span(f);
            alike(&value[a..b], &row[a..b])
        }).collect()
    }

    /// `_answer`: the said and paid sound whose moments share fields nearest the moment's. A
    /// refused record of a group's sound that holds each of the group's shared fields as the
    /// moment does (cosine `AGREE`) refuses the group where the moment lies at least as near
    /// it as the nearest of the group's paid records (the cosines of those fields summed, to
    /// twelve places). Without a question every field weighs one.
    fn answer(&self, taking: &[(usize, f64)], row: &[f64]) -> Result<Option<Vec<f64>>, Error> {
        let vf = self.voice_field()?;
        let (v0, v1) = self.span(vf);
        let held: Vec<usize> = (0..self.fields.len())
            .filter(|&f| f != vf && any(&row[self.fields[f].first..self.fields[f].last]))
            .collect();
        if taking.is_empty() || held.is_empty() {
            return Ok(None);
        }
        let store = &self.store;
        let value = |k: usize| store.value(taking[k].0);
        let sound = |k: usize| &value(k)[v0..v1];
        let mut paid = Vec::new();
        let mut refused = Vec::new();
        for (k, &(s, _)) in taking.iter().enumerate() {
            if any(sound(k)) {
                if self.paid[s] > 0.0 && !self.refused[s] {
                    paid.push(k);
                }
                if self.refused[s] {
                    refused.push(k);
                }
            }
        }
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for &k in &paid {
            match groups.iter_mut().find(|g| alike(sound(k), sound(g[0])) >= AGREE) {
                Some(g) => g.push(k),
                None => groups.push(vec![k]),
            }
        }
        let (mut best, mut best_match, mut second): (Option<usize>, f64, f64) = (None, -1.0, -1.0);
        for (g, group) in groups.iter().enumerate() {
            let mut shared = Vec::new();
            let mut near = Vec::new();
            for &f in &held {
                let (a, b) = self.span(f);
                let parts: Vec<&[f64]> = group.iter().map(|&k| &value(k)[a..b]).collect();
                if !parts.iter().all(|p| any(p)) {
                    continue;
                }
                let lead = unit(parts[0]);
                if parts[1..].iter().all(|q| np::dot(&unit(q), &lead) >= AGREE) {
                    shared.push(f);
                    near.push(np::dot(&unit(&row[a..b]), &unit(&mean_rows(&parts))));
                }
            }
            if shared.is_empty() {
                continue;
            }
            let mut matched = np::mean(&near);
            // `np.dot(weight, same)` to twelve places, each field's weight one
            let weight = vec![1.0; shared.len()];
            let weighed = |k: usize| round12(np::dot(&weight, &self.likeness(value(k), row,
                                                                          &shared)));
            // how near the group's paid records come to the moment, on what they share
            let nearest = largest(group.iter().map(|&k| weighed(k))).unwrap_or(-1.0);
            for &k in &refused {
                if alike(sound(k), sound(group[0])) < AGREE {
                    continue;
                }
                let same = self.likeness(value(k), row, &shared);
                let lowest = least(same.iter().copied()).unwrap_or(-1.0);
                if lowest >= AGREE && round12(np::dot(&weight, &same)) >= nearest {
                    matched = -1.0; // said here and not paid
                    break;
                }
            }
            if matched > best_match {
                second = best_match;
                best = Some(g);
                best_match = matched;
            } else if matched > second {
                second = matched;
            }
        }
        match best {
            Some(g) if best_match >= ANSWER && best_match > second => {
                let sounds: Vec<&[f64]> = groups[g].iter().map(|&k| sound(k)).collect();
                Ok(Some(mean_rows(&sounds)))
            }
            _ => Ok(None),
        }
    }

    /// `_like`: of the fields the moment holds (the voice apart), more than half held alike.
    fn like(&self, value: &[f64], row: &[f64], vf: usize) -> bool {
        let held: Vec<usize> = (0..self.fields.len())
            .filter(|&f| f != vf && any(&row[self.fields[f].first..self.fields[f].last]))
            .collect();
        if held.is_empty() {
            return false;
        }
        let near = held.iter().filter(|&&f| {
            let (a, b) = self.span(f);
            alike(&value[a..b], &row[a..b]) >= AGREE
        }).count();
        near as f64 / held.len() as f64 > 0.5
    }

    /// `_refused_sounds`: the sounds said and not paid at moments like `row`, of the refused
    /// records the read of `code` reaches (`taking`, where given, is that read).
    fn refused_sounds(&self, code: &[f64], row: &[f64], taking: Option<&[(usize, f64)]>)
                      -> Result<Vec<Vec<f64>>, Error> {
        let vf = self.voice_field()?;
        let (a, b) = self.span(vf);
        let read;
        let taking = match taking {
            Some(taking) => taking,
            None => {
                read = self.taking(code);
                &read
            }
        };
        Ok(taking.iter()
            .filter(|&&(s, _)| self.refused[s] && self.like(self.store.value(s), row, vf))
            .map(|&(s, _)| self.store.value(s)[a..b].to_vec())
            .collect())
    }

    /// `_babble`: a sound the records hold, each distinct sound one chance, the sounds like
    /// one in `avoid` passed over while another is held; drawn from `default_rng((seed,
    /// draws))`.
    fn babble(&mut self, avoid: &[Vec<f64>]) -> Result<Option<Vec<f64>>, Error> {
        let n = self.store.count;
        if n == 0 {
            return Ok(None);
        }
        let (v0, v1) = self.span(self.voice_field()?);
        let heard = self.heard.ok_or_else(|| Error::Shape("the records hear nothing".into()))?;
        let (h0, h1) = self.span(heard);
        if v1 - v0 != h1 - h0 {
            return Err(refused("the voice and the heard sense have other widths"));
        }
        let store = &self.store;
        let mut sounds: Vec<Vec<f64>> = Vec::new();
        for s in 0..n {
            let value = store.value(s);
            let (said, heard) = (any(&value[v0..v1]), any(&value[h0..h1]));
            let alive = store.config.forget == 0.0 || !store.gone[s];
            if (said || heard) && alive {
                sounds.push(if said { value[v0..v1].to_vec() } else { value[h0..h1].to_vec() });
            }
        }
        if sounds.is_empty() {
            return Ok(None);
        }
        let units_of = |rows: &[Vec<f64>]| -> Vec<Vec<f64>> {
            rows.iter().map(|r| {
                let norm = np::maximum(row_norm(r), 1e-12);
                r.iter().map(|x| x / norm).collect()
            }).collect()
        };
        let units = units_of(&sounds);
        let mut distinct: Vec<usize> = Vec::new();
        for k in 0..units.len() {
            let dots: Vec<f64> = distinct.iter().map(|&d| np::dot(&units[d], &units[k])).collect();
            if distinct.is_empty() || np::max(&dots) < AGREE {
                distinct.push(k);
            }
        }
        let mut choices = distinct;
        if !avoid.is_empty() {
            let shunned = units_of(avoid);
            let fresh: Vec<usize> = choices.iter().copied().filter(|&c| {
                let dots: Vec<f64> = shunned.iter().map(|a| np::dot(&units[c], a)).collect();
                np::max(&dots) < AGREE
            }).collect();
            if !fresh.is_empty() {
                choices = fresh;
            }
        }
        if self.seed < 0 || self.draws < 0 {
            return Err(refused("expected non-negative integer"));
        }
        let mut rng = Pcg64::from_entropy(&[self.seed as u64, self.draws as u64]);
        self.draws += 1;
        let pick = rng.integers(0, choices.len() as i64) as usize;
        Ok(Some(sounds[choices[pick]].clone()))
    }

    /// `say(rows, codes)`: what the brain says at each row, in the voice's format, and where
    /// each came from (`said_from`): the paid sound that stands for the moment (`_answer`),
    /// else the heard sound the records bring back where the moment holds none (`_agreed`; one
    /// said at moments like this and not paid gives way to the others', `_heard_back`), else a
    /// sound drawn from the distinct sounds the records hold, passing over the same
    /// (`_babble`); zeros where the records hold no sound.
    pub fn say(&mut self, rows: &[f64], codes: &[f64], batch: usize) -> Result<Vec<f64>, Error> {
        let vf = self.voice_field()?;
        let heard = self.heard.ok_or_else(|| Error::Shape("the records hear nothing".into()))?;
        let (v0, v1) = self.span(vf);
        let (h0, h1) = self.span(heard);
        let width = v1 - v0;
        let kw = self.store.config.width;
        let mut out = vec![0.0; batch * width];
        let mut from = Vec::with_capacity(batch);
        for i in 0..batch {
            let row = &rows[i * self.inputs..(i + 1) * self.inputs];
            let code = &codes[i * kw..(i + 1) * kw];
            let taking = if self.holds(row) { self.taking(code) } else { Vec::new() };
            let into = i * width..(i + 1) * width;
            if let Some(answer) = self.answer(&taking, row)? {
                out[into].copy_from_slice(&answer);
                from.push(FROM_SAID);
                continue;
            }
            let mut avoid: Option<Vec<Vec<f64>>> = None;
            let mut sound: Option<Vec<f64>> = None;
            if !any(&row[h0..h1]) {
                if let Some(back) = self.agreed(&taking, heard) {
                    let refused = self.refused_sounds(code, row, Some(&taking))?;
                    // refused here: the others' sound
                    sound = if like_one(&back, &refused) {
                        self.heard_back(&taking, heard, &refused)
                    } else {
                        Some(back)
                    };
                    avoid = Some(refused);
                }
            }
            if let Some(sound) = sound {
                if sound.len() != width {
                    return Err(refused("the voice and the heard sense have other widths"));
                }
                out[into].copy_from_slice(&sound);
                from.push(FROM_HEARD);
                continue;
            }
            let avoid = match avoid {
                Some(refused) => refused,
                None => self.refused_sounds(code, row, None)?,
            };
            match self.babble(&avoid)? {
                Some(drawn) => {
                    out[into].copy_from_slice(&drawn);
                    from.push(FROM_BABBLE);
                }
                None => from.push(FROM_NONE),
            }
        }
        self.said_from = from;
        Ok(out)
    }

    /// `_same_event`'s judge on `slots`: with a voice (its columns) the records whose said sound
    /// is `value`'s (both silent, or alike at cosine `AGREE`), and of the `awaited` records
    /// those that hold `value` exactly.
    fn same_event(store: &LongTerm, slots: &[usize], value: &[f64],
                  voice: Option<(usize, usize)>, awaited: &[i64]) -> Vec<bool> {
        slots.iter().map(|&s| {
            let held = store.value(s);
            let mut same = true;
            if let Some((a, b)) = voice {
                let (sounds, sound) = (&held[a..b], &value[a..b]);
                let silent = !any(sounds);
                if !any(sound) {
                    same &= silent;
                } else {
                    let norms = row_norm(sounds) * np::norm(sound);
                    same &= !silent && np::dot(sounds, sound) >= AGREE * norms;
                }
            }
            if awaited.contains(&(s as i64)) {
                same &= held == value;
            }
            same
        }).collect()
    }

    /// `hear(rows, codes, surprise=, acted=)`: each row that holds something written under its
    /// code, with the moment's surprise in tellings; then the records fade by one moment. A
    /// moment told again is the same event (`same_event`); a record a reward is awaited for
    /// (a moment only sensed, `acted` false) is neither replaced nor forgotten, and the
    /// streams of one moment do not replace the slots the earlier ones took. Returns the slot
    /// each row was written in, -1 where none. The records key on a fixed code: no record is
    /// keyed again (`code_of` is None).
    pub fn hear(&mut self, rows: &[f64], codes: &[f64], batch: usize, surprise: Option<&[f64]>,
                acted: bool) -> Result<Vec<i64>, Error> {
        let kw = self.store.config.width;
        let mut written = vec![-1i64; batch];
        let awaited: Vec<i64> = if acted { Vec::new() }
                                else { self.written.iter().copied().filter(|&s| s >= 0).collect() };
        let voice = match self.voice {
            None => None,
            Some(_) => Some(self.span(self.voice_field()?)),
        };
        for i in 0..batch {
            let row = &rows[i * self.inputs..(i + 1) * self.inputs];
            let code = &codes[i * kw..(i + 1) * kw];
            if !self.holds(row) || !any(code) {
                continue;
            }
            let mut value = vec![0.0; self.inputs];
            for f in &self.fields {
                value[f.first..f.last].copy_from_slice(&row[f.first..f.last]);
            }
            let told = match surprise {
                None => None,
                Some(s) => {
                    let x = *s.get(i).ok_or_else(|| Error::Shape("surprise".into()))?;
                    Some(if 0.0 > x { 0.0 } else { x }) // Python's max(x, 0.0)
                }
            };
            let judge = |store: &LongTerm, slots: &[usize]| {
                Bound::same_event(store, slots, &value, voice, &awaited)
            };
            let revisable: Option<Judge> = if voice.is_some() || !awaited.is_empty() {
                Some(&judge)
            } else {
                None
            };
            let earlier: Vec<i64>;
            let spare: &[i64] = if acted {
                earlier = written[..i].iter().copied().filter(|&s| s >= 0).collect();
                &earlier
            } else {
                &awaited
            };
            let (slot, revised) = self.store.write_sparing(code, &value, None, told,
                                                           Some(spare), revisable)?;
            let slot = match slot {
                Some(slot) => slot,
                None => continue, // every record awaits a reward
            };
            written[i] = slot as i64;
            if !revised {
                self.refused[slot] = false;
                self.paid[slot] = 0.0;
            }
        }
        if acted {
            self.written = written.clone();
        }
        self.store.moment_awaiting(if acted { None } else { Some(&awaited) });
        Ok(written)
    }

    /// `pay(reward)`: each stream's record of the moment it acted at deepens by `PAY`
    /// tellings a unit of reward (a record forgotten while it awaited the reward is held
    /// again); a reward of zero or less refuses a record of something said. Where the streams
    /// of one moment share a record, a reward any of them is paid pays it and lifts the
    /// refusal of the others.
    pub fn pay(&mut self, reward: &[f64]) {
        let said = self.voice.map(|v| self.span(v));
        let (mut paid, mut refused): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
        for (i, &slot) in self.written.clone().iter().enumerate() {
            if slot < 0 || i >= reward.len() || !reward[i].is_finite() {
                continue;
            }
            let s = slot as usize;
            if reward[i] > 0.0 {
                let tellings = PAY * reward[i];
                let store = &mut self.store;
                store.deep[s] += tellings;
                if store.config.keep != 0.0 && store.deep[s] >= store.config.keep {
                    store.kept[s] = true;
                }
                store.faded[s] = 0.0;
                if store.config.forget != 0.0 {
                    store.gone[s] = false;
                }
                self.paid[s] += tellings;
                self.refused[s] = false;
                paid.push(s);
            } else if let Some((a, b)) = said {
                if any(&self.store.value(s)[a..b]) {
                    refused.push(s);
                }
            }
        }
        for s in refused {
            if !paid.contains(&s) {
                self.refused[s] = true;
            }
        }
    }

    /// `named(row, code_of)`, with `code` the code of the row's heard sense alone: the fields a
    /// heard sound alone brings back, the heard and the voice left out.
    pub fn named(&self, row: &[f64], code: Option<&[f64]>)
                 -> Result<Vec<(usize, Vec<f64>)>, Error> {
        let heard = match self.heard {
            None => return Ok(Vec::new()),
            Some(h) => h,
        };
        let (a, b) = self.span(heard);
        if !any(&row[a..b]) {
            return Ok(Vec::new());
        }
        let code = code.ok_or_else(|| Error::Missing("code".into()))?;
        Ok(self.read(code)?.into_iter()
            .filter(|(f, _)| *f != heard && Some(*f) != self.voice)
            .collect())
    }

    /// `salience(template, things)`: each thing's salience in the focus's competition.
    pub fn salience(template: &[(String, Vec<f64>)], things: &[Vec<(String, Vec<f64>)>])
                    -> Vec<f64> {
        let mut out = vec![0.0; things.len()];
        for (k, values) in things.iter().enumerate() {
            let mut near = Vec::new();
            for (field, part) in template {
                let name = field.rsplit('/').next().unwrap_or(field);
                if let Some((_, held)) = values.iter().find(|(n, _)| n == name) {
                    if held.len() == part.len() {
                        near.push(alike(held, part));
                    }
                }
            }
            if !near.is_empty() {
                let share = near.iter().filter(|&&x| x >= AGREE).count() as f64
                    / near.len() as f64;
                if share > 0.5 {
                    out[k] = NAMED * np::mean(&near);
                }
            }
        }
        out
    }

    fn put_fields(&self, out: &mut Named, back: Vec<(usize, Vec<f64>)>) {
        for (f, part) in back {
            out.put(&self.fields[f].name, Array::from_f64(&[part.len()], &part));
        }
    }

    pub fn call(&mut self, method: &str, args: &Named, out: &mut Named) -> Result<(), Error> {
        let rows_of = |name: &str, width: usize| -> Result<(Vec<f64>, usize), Error> {
            let shape = args.shape(name)?;
            if shape.len() != 2 || shape[1] != width {
                return Err(Error::Shape(name.to_string()));
            }
            Ok((args.f64s(name)?, shape[0]))
        };
        let kw = self.store.config.width;
        match method {
            "hear" => {
                let (rows, batch) = rows_of("rows", self.inputs)?;
                let (codes, n) = rows_of("codes", kw)?;
                if n < batch {
                    return Err(Error::Shape("codes".into()));
                }
                let surprise = if args.has("surprise") { Some(args.f64s("surprise")?) }
                               else { None };
                let acted = args.bools("acted")?.first().copied().unwrap_or(true);
                let written = self.hear(&rows, &codes, batch, surprise.as_deref(), acted)?;
                out.put("written", Array::from_i64(&[batch], &written));
            }
            "pay" => self.pay(&args.f64s("reward")?),
            "complete" => {
                let (rows, batch) = rows_of("rows", self.inputs)?;
                let (codes, n) = rows_of("codes", kw)?;
                if n < batch {
                    return Err(Error::Shape("codes".into()));
                }
                let done = self.complete(&rows, &codes, batch)?;
                out.put("rows", Array::from_f64(&[batch, self.inputs], &done));
            }
            "recall" => {
                let back = self.recall(&args.f64s("code")?)?;
                self.put_fields(out, back);
            }
            "say" => {
                let (rows, batch) = rows_of("rows", self.inputs)?;
                let (codes, n) = rows_of("codes", kw)?;
                if n < batch {
                    return Err(Error::Shape("codes".into()));
                }
                let said = self.say(&rows, &codes, batch)?;
                let (v0, v1) = self.span(self.voice_field()?);
                out.put("said", Array::from_f64(&[batch, v1 - v0], &said));
            }
            "named" => {
                let row = args.f64s("row")?;
                if row.len() != self.inputs {
                    return Err(Error::Shape("row".into()));
                }
                let code = if args.has("code") { Some(args.f64s("code")?) } else { None };
                let back = self.named(&row, code.as_deref())?;
                self.put_fields(out, back);
            }
            "state" => {}  // the state as the core holds it: a round trip
            "salience" => {
                let mut template = Vec::new();
                let count = args.i64("things")?.max(0) as usize;
                let mut things: Vec<Vec<(String, Vec<f64>)>> = vec![Vec::new(); count];
                for name in &args.order {
                    if let Some(field) = name.strip_prefix("template:") {
                        template.push((field.to_string(), args.f64s(name)?));
                    } else if let Some(rest) = name.strip_prefix("thing:") {
                        let (k, value) = rest.split_once(':')
                            .ok_or_else(|| Error::Shape(name.clone()))?;
                        let k: usize = k.parse().map_err(|_| Error::Shape(name.clone()))?;
                        things.get_mut(k).ok_or_else(|| Error::Shape(name.clone()))?
                            .push((value.to_string(), args.f64s(name)?));
                    }
                }
                let s = Bound::salience(&template, &things);
                out.put("salience", Array::from_f64(&[s.len()], &s));
            }
            _ => return Err(Error::Missing(method.to_string())),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round12_is_pythons_round_to_twelve_places() {
        // (x, round(x, 12)) as CPython gives them, as bits: ties to the even digit among them
        let pairs: [(u64, u64); 30] = [
            (0x0000000000000000, 0x0000000000000000), // 0.0
            (0x8000000000000000, 0x8000000000000000), // -0.0
            (0x4020000000000000, 0x4020000000000000), // 8.0
            (0x3fd3333333333334, 0x3fd3333333333333), // 0.30000000000000004 -> 0.3
            (0x3f20000000000000, 0x3f1ffffffdcd0cd0), // 0.0001220703125 -> 0.000122070312
            (0x3f38000000000000, 0x3f380000008cbccc), // 0.0003662109375 -> 0.000366210938
            (0x3f44000000000000, 0x3f43ffffffb9a19a), // 0.0006103515625 -> 0.000610351562
            (0x3f4c000000000000, 0x3f4c000000465e66), // 0.0008544921875 -> 0.000854492188
            (0x3ff0008000000000, 0x3ff0007ffffff734), // 1.0001220703125 -> 1.000122070312
            (0x3ff0018000000000, 0x3ff00180000008cc), // 1.0003662109375 -> 1.000366210938
            (0xbf20000000000000, 0xbf1ffffffdcd0cd0), // -0.0001220703125 -> -0.000122070312
            (0xbf38000000000000, 0xbf380000008cbccc), // -0.0003662109375 -> -0.000366210938
            (0x3d3c25c268497682, 0x0000000000000000), // 1e-13 -> 0.0
            (0xbd3c25c268497682, 0x8000000000000000), // -1e-13 -> -0.0
            (0x3d619799812dea11, 0x0000000000000000), // 5e-13 -> 0.0
            (0x3d619799812dea74, 0x3d719799812dea11), // 5.0000000000001e-13 -> 1e-12
            (0x402e3f35ba6e8dec, 0x402e3f35ba6e8d2a), // 15.123456789012344 -> 15.123456789012
            (0x401ffffffffffffe, 0x4020000000000000), // 7.999999999999998 -> 8.0
            (0x4029fffffffffee7, 0x402a000000000000), // 12.9999999999995 -> 13.0
            (0x4029fffffffffee1, 0x4029fffffffffdcd), // 12.99999999999949 -> 12.999999999999
            (0x3fe9999999998802, 0x3fe999999999766a), // 0.7999999999995 -> 0.799999999999
            (0x3fe999999999ab31, 0x3fe999999999999a), // 0.8000000000005 -> 0.8
            (0x430c6bf526340002, 0x430c6bf526340002), // 1000000000000000.2
            (0x3d85fd7fe1796495, 0x3d819799812dea11), // 2.5e-12 -> 2e-12
            (0x3d8ec94ca210599e, 0x3d919799812dea11), // 3.5e-12 -> 4e-12
            (0x4006f3055c1988c0, 0x4006f3055c198b33), // 2.8686625666897214 -> 2.86866256669
            (0xbfe9295946220df8, 0xbfe9295946221edb), // -0.7862974519525201 -> -0.786297451953
            (0x40108fb49d8dfb21, 0x40108fb49d8dfd54), // 4.1403374307545 -> 4.140337430755
            (0x402574d261b611c3, 0x402574d261b610aa), // 10.7281675848725 -> 10.728167584872
            (0x402d87aaac4d92cc, 0x402d87aaac4d91b3), // 14.764974007100498 -> 14.7649740071
        ];
        for (x, rounded) in pairs {
            assert_eq!(round12(f64::from_bits(x)).to_bits(), rounded, "{}", f64::from_bits(x));
        }
        assert!(round12(f64::NAN).is_nan());
        assert_eq!(round12(f64::INFINITY), f64::INFINITY);
    }

    #[test]
    fn pythons_max_and_min_keep_the_first_of_equals() {
        assert_eq!(largest([1.0, 3.0, 2.0].into_iter()), Some(3.0));
        assert_eq!(least([1.0, -3.0, 2.0].into_iter()), Some(-3.0));
        // -0.0 and 0.0 compare equal: the first stays
        assert!(largest([-0.0, 0.0].into_iter()).unwrap().is_sign_negative());
        assert!(least([0.0, -0.0].into_iter()).unwrap().is_sign_positive());
        assert_eq!(largest(std::iter::empty()), None);
    }

    #[test]
    fn a_sound_is_like_one_of_the_sounds_at_agree() {
        let sounds = vec![vec![1.0, 0.0, 0.0], vec![0.0, 2.0, 0.0]];
        assert!(like_one(&[0.0, 5.0, 0.1], &sounds));
        assert!(!like_one(&[1.0, 1.0, 1.0], &sounds));
        assert!(!like_one(&[0.0, 0.0, 0.0], &sounds)); // a silent sound is like none
        assert!(!like_one(&[1.0, 0.0, 0.0], &[])); // and none is like nothing
    }
}
