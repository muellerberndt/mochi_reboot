//! What the parity checks share: the reader of the record `check/record.py` wrote, a brain
//! that answers from the record, a brain that holds what the eye reports, and the numbers a
//! replay feeds the mind's chance.

#![allow(dead_code)]

use mochi_mind::brain::{Answer, BrainPort, Focus, MapThing, Observation, Report, Source};
use mochi_mind::chance::Chance;
use mochi_mind::quirk::{QuirkDid, Quirks};
use mochi_mind::recall::{Did, Recall, Row};
use mochi_mind::spec::{fnv1a, spec, READINGS, SLOTS, SPEC_JSON};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::PathBuf;

/// The folder of the record: the one the environment variable MOCHI_MIND_RECORD names, else
/// `tests/fixtures`.
pub fn fixtures() -> PathBuf {
    match std::env::var_os("MOCHI_MIND_RECORD") {
        Some(folder) => PathBuf::from(folder),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures"),
    }
}

fn bytes_of(name: &str) -> Vec<u8> {
    let path = fixtures().join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("the record {} cannot be read: {e}", path.display()))
}

/// The record's index: for each part the reference it was made on.
pub fn index() -> Value {
    serde_json::from_slice(&bytes_of("index.json")).expect("index.json parses")
}

/// Stops unless the part `part` of the record was made on the contract this crate is built
/// with. A record of another contract proves nothing of this mind: record again with
/// `check/record.py`.
pub fn of_this_contract(part: &str) {
    let index = index();
    let recorded = index[part]["reference"]["spec_fnv1a"].as_str().unwrap_or("none").to_string();
    let built = format!("{:016x}", fnv1a(SPEC_JSON.as_bytes()));
    assert_eq!(
        recorded,
        built,
        "the record `{part}` was made on another spec/interface.json than the one this crate is built with \
         (version {}): the reference moved, and check/record.py records it again",
        spec().version
    );
}

// -- inflate (RFC 1950 and 1951), for the records the recorder compressed

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    held: u32,
    count: u32,
}

impl Bits<'_> {
    /// The next `need` bits, the first one lowest; `need` is at most 16.
    fn bits(&mut self, need: u32) -> u32 {
        let mut value = self.held;
        while self.count < need {
            let byte = *self.data.get(self.at).expect("the compressed record ends early");
            self.at += 1;
            value |= (byte as u32) << self.count;
            self.count += 8;
        }
        self.held = value >> need;
        self.count -= need;
        value & ((1u32 << need) - 1)
    }
}

struct Huffman {
    count: [u16; 16],
    symbol: Vec<u16>,
}

fn huffman(lengths: &[u8]) -> Huffman {
    let mut count = [0u16; 16];
    for len in lengths {
        count[*len as usize] += 1;
    }
    count[0] = 0;
    let mut offsets = [0u16; 16];
    for len in 2..16 {
        offsets[len] = offsets[len - 1] + count[len - 1];
    }
    let mut symbol = vec![0u16; lengths.len()];
    for (sym, len) in lengths.iter().enumerate() {
        if *len != 0 {
            symbol[offsets[*len as usize] as usize] = sym as u16;
            offsets[*len as usize] += 1;
        }
    }
    Huffman { count, symbol }
}

fn decode(bits: &mut Bits, h: &Huffman) -> u16 {
    let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
    for len in 1..16 {
        code |= bits.bits(1) as i32;
        let count = h.count[len] as i32;
        if code - count < first {
            return h.symbol[(index + (code - first)) as usize];
        }
        index += count;
        first += count;
        first <<= 1;
        code <<= 1;
    }
    panic!("the compressed record holds a code of no symbol");
}

const LENGTH_BASE: [u16; 29] =
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LENGTH_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DISTANCE_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145,
    8193, 12289, 16385, 24577,
];
const DISTANCE_EXTRA: [u8; 30] =
    [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

/// The bytes a zlib stream holds.
pub fn inflate(data: &[u8]) -> Vec<u8> {
    assert!(data.len() > 6 && data[0] & 0x0f == 8 && data[1] & 0x20 == 0, "the record is no zlib stream");
    let mut bits = Bits { data: &data[2..], at: 0, held: 0, count: 0 };
    let mut out: Vec<u8> = Vec::new();
    loop {
        let last = bits.bits(1) == 1;
        match bits.bits(2) {
            0 => {
                bits.held = 0;
                bits.count = 0;
                let len = bits.data[bits.at] as usize | (bits.data[bits.at + 1] as usize) << 8;
                bits.at += 4;
                out.extend_from_slice(&bits.data[bits.at..bits.at + len]);
                bits.at += len;
            }
            kind @ (1 | 2) => {
                let (lengths, distances) = if kind == 1 {
                    let mut l = [8u8; 288];
                    l[144..256].fill(9);
                    l[256..280].fill(7);
                    (huffman(&l), huffman(&[5u8; 30]))
                } else {
                    let (nlen, ndist, ncode) =
                        (bits.bits(5) as usize + 257, bits.bits(5) as usize + 1, bits.bits(4) as usize + 4);
                    let mut of_codes = [0u8; 19];
                    for place in ORDER.iter().take(ncode) {
                        of_codes[*place] = bits.bits(3) as u8;
                    }
                    let codes = huffman(&of_codes);
                    let mut all = vec![0u8; nlen + ndist];
                    let mut k = 0;
                    while k < nlen + ndist {
                        let symbol = decode(&mut bits, &codes);
                        let (value, times) = match symbol {
                            0..=15 => (symbol as u8, 1),
                            16 => (all[k - 1], 3 + bits.bits(2) as usize),
                            17 => (0, 3 + bits.bits(3) as usize),
                            _ => (0, 11 + bits.bits(7) as usize),
                        };
                        all[k..k + times].fill(value);
                        k += times;
                    }
                    (huffman(&all[..nlen]), huffman(&all[nlen..]))
                };
                loop {
                    let symbol = decode(&mut bits, &lengths) as usize;
                    if symbol < 256 {
                        out.push(symbol as u8);
                    } else if symbol == 256 {
                        break;
                    } else {
                        let s = symbol - 257;
                        let len = LENGTH_BASE[s] as usize + bits.bits(LENGTH_EXTRA[s] as u32) as usize;
                        let d = decode(&mut bits, &distances) as usize;
                        let far = DISTANCE_BASE[d] as usize + bits.bits(DISTANCE_EXTRA[d] as u32) as usize;
                        let from = out.len() - far;
                        for k in 0..len {
                            out.push(out[from + k]);
                        }
                    }
                }
            }
            _ => panic!("the compressed record holds a block of no kind"),
        }
        if last {
            break;
        }
    }
    // the stream ends with the Adler-32 sum of what it held
    let (mut a, mut b) = (1u32, 0u32);
    for byte in &out {
        a = (a + *byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    let tail = &bits.data[bits.at..bits.at + 4];
    assert_eq!(u32::from_be_bytes([tail[0], tail[1], tail[2], tail[3]]), (b << 16) | a, "the record's sum");
    out
}

/// A compressed JSON record.
pub fn json_record(name: &str) -> Value {
    serde_json::from_slice(&inflate(&bytes_of(name))).expect("the record parses")
}

/// The numbers of a list of the record. Numbers that single precision holds are written as the
/// hex digits of their bytes, four a number, the least significant first.
pub fn numbers(v: &Value) -> Vec<f64> {
    if let Some(hex) = v.as_str() {
        assert!(hex.len() % 8 == 0, "hex digits of whole numbers");
        let digit = |c: u8| (c as char).to_digit(16).expect("a hex digit") as u8;
        let bytes: Vec<u8> = hex.as_bytes().chunks_exact(2).map(|pair| digit(pair[0]) << 4 | digit(pair[1])).collect();
        return bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64).collect();
    }
    v.as_array()
        .unwrap_or_else(|| panic!("a list, not {v}"))
        .iter()
        .map(|x| x.as_f64().unwrap_or_else(|| panic!("a number, not {x}")))
        .collect()
}

// -- a life: named columns of numbers, read one after the other

struct Column {
    values: Vec<f64>,
    at: usize,
}

/// One recorded life (`check/record.py`): what it says about itself, and its columns.
pub struct Life {
    pub about: Value,
    columns: HashMap<String, Column>,
}

impl Life {
    pub fn open(name: &str) -> Life {
        let data = bytes_of(&format!("{name}.life"));
        let magic = b"MOCHI-LIFE\x01";
        assert!(data.starts_with(magic), "{name}.life is no recorded life");
        let body = inflate(&data[magic.len()..]);
        let mut at = 0;
        let mut take = |n: usize| {
            let part = &body[at..at + n];
            at += n;
            part
        };
        let whole = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
        let text = whole(take(4));
        let about: Value = serde_json::from_slice(take(text)).expect("the life's own account parses");
        let count = whole(take(4));
        let mut columns = HashMap::new();
        for _ in 0..count {
            let name_len = take(1)[0] as usize;
            let column = String::from_utf8(take(name_len).to_vec()).expect("a column's name");
            let kind = take(1)[0];
            let n = whole(take(4));
            let size = [1, 1, 2, 4, 4, 8][kind as usize];
            let planes = take(n * size);
            let mut values = Vec::with_capacity(n);
            for i in 0..n {
                let mut le = [0u8; 8];
                for p in 0..size {
                    le[p] = planes[p * n + i];
                }
                values.push(match kind {
                    0 => le[0] as f64,
                    1 => le[0] as i8 as f64,
                    2 => u16::from_le_bytes([le[0], le[1]]) as f64,
                    3 => i32::from_le_bytes([le[0], le[1], le[2], le[3]]) as f64,
                    4 => f32::from_le_bytes([le[0], le[1], le[2], le[3]]) as f64,
                    _ => f64::from_le_bytes(le),
                });
            }
            columns.insert(column, Column { values, at: 0 });
        }
        Life { about, columns }
    }

    /// Whether the life holds a column.
    pub fn holds(&self, name: &str) -> bool {
        self.columns.contains_key(name)
    }

    /// The next `n` numbers of a column.
    pub fn take(&mut self, name: &str, n: usize) -> Vec<f64> {
        if n == 0 {
            return Vec::new();
        }
        let column = self.columns.get_mut(name).unwrap_or_else(|| panic!("the life holds no column {name}"));
        assert!(column.at + n <= column.values.len(), "the column {name} ends early");
        column.at += n;
        column.values[column.at - n..column.at].to_vec()
    }

    pub fn one(&mut self, name: &str) -> f64 {
        self.take(name, 1)[0]
    }

    pub fn int(&mut self, name: &str) -> i64 {
        self.one(name) as i64
    }

    pub fn flag(&mut self, name: &str) -> bool {
        self.one(name) != 0.0
    }

    /// The columns with numbers no one read.
    pub fn unread(&self) -> Vec<String> {
        let mut left: Vec<String> = self
            .columns
            .iter()
            .filter(|(_, c)| c.at != c.values.len())
            .map(|(name, c)| format!("{name}: {} of {}", c.at, c.values.len()))
            .collect();
        left.sort();
        left
    }
}

// -- comparing

/// The weighted sum of a row that both sides compute: weight k is 1 plus the fraction of k
/// times the golden ratio's fraction.
pub fn weighted(row: &[f64]) -> f64 {
    const GOLDEN: f64 = 0.6180339887498949;
    // a sum that keeps what each addition rounds away
    let (mut sum, mut lost) = (0.0f64, 0.0f64);
    for (k, x) in row.iter().enumerate() {
        let p = k as f64 * GOLDEN;
        let term = (1.0 + (p - p.floor())) * x;
        let next = sum + term;
        lost += if sum.abs() >= term.abs() { (sum - next) + term } else { (term - next) + sum };
        sum = next;
    }
    sum + lost
}

/// The largest difference seen for each compared quantity, and how many numbers were compared.
#[derive(Default)]
pub struct Worst {
    seen: BTreeMap<String, (f64, usize)>,
}

impl Worst {
    pub fn one(&mut self, what: &str, got: f64, want: f64) {
        let entry = self.seen.entry(what.to_string()).or_insert((0.0, 0));
        let off = (got - want).abs();
        assert!(off.is_finite(), "{what}: {got} against {want}");
        entry.0 = entry.0.max(off);
        entry.1 += 1;
    }

    pub fn all(&mut self, what: &str, got: &[f64], want: &[f64]) {
        assert_eq!(got.len(), want.len(), "{what}: the lengths differ");
        for (g, w) in got.iter().zip(want) {
            self.one(what, *g, *w);
        }
    }

    pub fn of(&self, what: &str) -> f64 {
        self.seen.get(what).map_or(0.0, |e| e.0)
    }

    pub fn most(&self) -> f64 {
        self.seen.values().fold(0.0, |m, e| m.max(e.0))
    }

    /// One line a quantity: its name, the largest difference and the count.
    pub fn table(&self, title: &str) -> String {
        let mut out = format!("{title}\n");
        for (what, (off, count)) in &self.seen {
            out += &format!("  {what:<28} {off:>10.3e}   ({count} numbers)\n");
        }
        out
    }

    /// Stops where a quantity differs by more than `bound`.
    pub fn within(&self, bound: f64) {
        for (what, (off, _)) in &self.seen {
            assert!(*off <= bound, "{what} differs by {off:e}, more than {bound:e}");
        }
    }

    /// Stops where one of these quantities differs at all, or was not compared.
    pub fn exact(&self, names: &[&str]) {
        for what in names {
            let (off, _) = self.seen.get(*what).unwrap_or_else(|| panic!("{what} was not compared"));
            assert!(*off == 0.0, "{what} differs by {off:e}, and is to be the same number");
        }
    }
}

// -- the memory of heard words, as the record holds it

/// What the memory did, as the record numbers it.
pub fn did_number(event: Option<Did>) -> i64 {
    match event {
        None => 0,
        Some(Did::Bound) => 1,
        Some(Did::Faded) => 2,
        Some(Did::Named) => 3,
        Some(Did::Stopped) => 4,
    }
}

/// One number of the answers and the marked acts of some moments, as `check/record.py` makes
/// it.
pub fn marks_of(rows: &[Row]) -> i64 {
    let mut total = 0;
    for (i, row) in rows.iter().enumerate() {
        for s in 0..SLOTS {
            total += (i as i64 + 1) * (s as i64 + 2) * (3 * (row.answers[s] + 1) + 11 * (row.marks[s] + 1));
        }
    }
    total
}

/// Everything the memory keeps, side by side: the tapes, the holds, the paid windows, the
/// names.
pub fn kept_of(memory: &Recall) -> Vec<f64> {
    let mut all: Vec<f64> = memory.tape.concat();
    all.extend(&memory.hold);
    all.extend(memory.paid.iter().map(|paid| *paid as f64));
    all.extend(memory.name.concat());
    all
}

// -- the memory of quirks, as the record holds it

/// What the memory of quirks did, as the record numbers it.
pub fn quirk_did_number(event: Option<QuirkDid>) -> i64 {
    match event {
        None => 0,
        Some(QuirkDid::Bound) => 1,
        Some(QuirkDid::Own) => 2,
        Some(QuirkDid::Stopped) => 3,
        Some(QuirkDid::Faded) => 4,
    }
}

/// Everything the memory of quirks keeps, side by side: the tapes, the holds, the paid windows.
pub fn quirks_of(memory: &Quirks) -> Vec<f64> {
    let mut all: Vec<f64> = memory.tape.concat();
    all.extend(&memory.hold);
    all.extend(memory.paid.iter().map(|paid| *paid as f64));
    all
}

// -- chance fed from a record

/// Numbers the reference drew, given back in their order. A draw past the last one stops the
/// replay: the mind drew where the reference did not.
#[derive(Debug, Default, Clone)]
pub struct Fed {
    pub uniforms: VecDeque<f64>,
    pub normals: VecDeque<f64>,
}

impl Fed {
    pub fn feed(&mut self, draws: &[f64]) {
        self.uniforms.extend(draws.iter().copied());
    }

    pub fn with_normals(normals: &[f64]) -> Fed {
        Fed { uniforms: VecDeque::new(), normals: normals.iter().copied().collect() }
    }

    pub fn spent(&self) -> bool {
        self.uniforms.is_empty() && self.normals.is_empty()
    }
}

impl Chance for Fed {
    fn uniform(&mut self) -> f64 {
        self.uniforms.pop_front().expect("the mind drew an even number the reference did not draw")
    }

    fn normal(&mut self) -> f64 {
        self.normals.pop_front().expect("the mind drew a normal number the reference did not draw")
    }
}

// -- a brain that answers from a record

/// A brain behind `BrainPort` whose every answer is set by the test, and which keeps what the
/// mind handed it.
#[derive(Default)]
pub struct RecordedBrain {
    pub ring: usize,
    /// The senses it was composed on.
    pub senses: Vec<String>,
    pub temperature: f64,
    pub pending: bool,
    pub records: bool,
    pub has_surprise: bool,
    // what the brain answers at this moment
    pub things: Vec<MapThing>,
    pub surprise: Vec<f64>,
    pub focus_sensing: Option<Focus>,
    /// Whether the focus of the moment is one the map turned to at this moment.
    pub turned: bool,
    pub focus_after: Option<Focus>,
    pub gains: Option<Vec<f64>>,
    pub arousal: Option<f64>,
    pub answers: Vec<i64>,
    pub say: Option<(Vec<f64>, Option<Source>)>,
    /// The consolidation of its recall memory; none for a brain with no recall memory.
    pub consolidation: Option<f64>,
    // what the mind did
    pub reports: Option<(Vec<Report>, Vec<bool>)>,
    pub resets: usize,
    pub retunes: Vec<f64>,
    /// Each consolidation the mind set, in order.
    pub consolidated: Vec<f64>,
    pub lived: Option<(Option<f64>, bool, Observation)>,
    pub say_asked: usize,
    pub gains_asked: RefCell<Vec<Vec<[f64; 2]>>>,
}

impl RecordedBrain {
    /// Clears what the mind did, before a moment.
    pub fn begin(&mut self) {
        self.reports = None;
        self.retunes.clear();
        self.lived = None;
        self.say_asked = 0;
        self.gains_asked.borrow_mut().clear();
    }
}

impl BrainPort for RecordedBrain {
    fn ring_width(&self) -> usize {
        self.ring
    }

    fn has_sense(&self, name: &str) -> bool {
        self.senses.iter().any(|sense| sense == name)
    }

    fn temperature(&self) -> f64 {
        self.temperature
    }

    fn pending(&self) -> bool {
        self.pending
    }

    fn has_records(&self) -> bool {
        self.records
    }

    fn map_centers(&self) -> Vec<[f64; 2]> {
        spec().map_centers()
    }

    fn map_moment(&mut self, seen: &[Report], lit: &[bool]) -> Answer<()> {
        if self.reports.is_some() {
            return Err("the map was given two moments".to_string());
        }
        self.reports = Some((seen.to_vec(), lit.to_vec()));
        Ok(())
    }

    fn map_things(&self) -> Answer<Vec<MapThing>> {
        if self.reports.is_none() {
            return Err("the map was read before its moment".to_string());
        }
        Ok(self.things.clone())
    }

    fn map_reset(&mut self) -> Answer<()> {
        self.resets += 1;
        Ok(())
    }

    fn map_surprise(&self) -> Option<&[f64]> {
        if self.has_surprise {
            Some(&self.surprise)
        } else {
            None
        }
    }

    fn focus(&self) -> Option<Focus> {
        if self.lived.is_some() {
            self.focus_after.clone()
        } else {
            self.focus_sensing.clone()
        }
    }

    fn focus_turned(&self) -> bool {
        self.lived.is_none() && self.turned
    }

    fn gains(&self, places: &[[f64; 2]]) -> Answer<Vec<f64>> {
        self.gains_asked.borrow_mut().push(places.to_vec());
        self.gains.clone().ok_or_else(|| "the mind asked gains where the reference asked none".to_string())
    }

    fn arousal(&self) -> Option<f64> {
        self.arousal
    }

    fn set_arousal(&mut self, level: f64) {
        if self.arousal.is_some() {
            self.arousal = Some(level);
        }
    }

    fn retune(&mut self, temperature: f64) -> Answer<()> {
        self.retunes.push(temperature);
        Ok(())
    }

    fn consolidation(&self) -> Option<f64> {
        self.consolidation
    }

    fn retune_consolidation(&mut self, consolidation: f64) -> Answer<()> {
        if self.consolidation.is_none() {
            return Err("the mind set the consolidation of a brain with no recall memory".to_string());
        }
        self.consolidated.push(consolidation);
        self.consolidation = Some(consolidation);
        Ok(())
    }

    fn live(&mut self, observation: &Observation, reward: Option<f64>, rest: bool) -> Answer<Vec<i64>> {
        if self.lived.is_some() {
            return Err("the brain lived one moment twice".to_string());
        }
        self.lived = Some((reward, rest, observation.clone()));
        Ok(self.answers.clone())
    }

    fn say(&mut self, _observation: &Observation) -> Answer<(Vec<f64>, Option<Source>)> {
        self.say_asked += 1;
        self.say.clone().ok_or_else(|| "the mind asked the records where the reference asked none".to_string())
    }

    fn save(&self) -> Answer<Vec<u8>> {
        Err("a recorded brain has no bytes".to_string())
    }

    fn load(_bytes: &[u8]) -> Option<Self> {
        None
    }
}

// -- the physical room, through the calls the page makes on its module

/// The four buffers of one moment of the room.
pub struct Taken {
    pub senses: Vec<f32>,
    pub seen: Vec<f32>,
    pub lit: Vec<u8>,
    pub events: Vec<f32>,
}

impl Taken {
    pub fn buffers(&self) -> mochi_mind::room::Buffers<'_> {
        mochi_mind::room::Buffers { senses: &self.senses, seen: &self.seen, lit: &self.lit, events: &self.events }
    }

    /// Things in view.
    pub fn things(&self) -> usize {
        self.seen.len() / mochi_world::abi::SEEN_FLOATS
    }

    /// The row of the thing of a kind in view: id, kind, x, z, the look, distance, bearing.
    pub fn row(&self, kind: usize) -> &[f32] {
        self.seen
            .chunks_exact(mochi_world::abi::SEEN_FLOATS)
            .find(|row| row[1] == kind as f32)
            .unwrap_or_else(|| panic!("no thing of the kind {kind} is in view"))
    }

    /// The names of the events of the moment.
    pub fn events(&self) -> Vec<&'static str> {
        self.events.chunks_exact(mochi_world::abi::EVENT_FLOATS).map(|e| mochi_world::EVENT_NAMES[e[0] as usize]).collect()
    }
}

/// A room of `world/`, held as the page holds its module.
pub struct Lab(pub *mut mochi_world::abi::Room);

impl Lab {
    /// An empty room.
    pub fn new(seed: u32) -> Lab {
        Lab(mochi_world::abi::world_new(seed))
    }

    /// Mochi at a place on the floor with a heading, at rest.
    pub fn place(&self, x: f64, z: f64, heading: f64) {
        mochi_world::abi::world_place(self.0, x as f32, z as f32, heading as f32);
    }

    /// One message of the player, and the room's answer.
    pub fn tell(&self, message: &str) -> Value {
        // SAFETY: the message is `len` readable bytes, and the answer is a buffer of the room.
        unsafe {
            let answer = mochi_world::abi::world_message(self.0, message.as_ptr(), message.len());
            let text = std::slice::from_raw_parts(answer, mochi_world::abi::world_buffer_len(answer)).to_vec();
            mochi_world::abi::world_release(answer);
            serde_json::from_slice(&text).expect("the room answers in JSON")
        }
    }

    /// A thing of a kind on the floor.
    pub fn add(&self, kind: &str, x: f64, z: f64) -> u64 {
        let answer = self.tell(&format!("{{\"add\": {{\"kind\": \"{kind}\", \"pos\": [{x}, {z}]}}}}"));
        answer["id"].as_u64().unwrap_or_else(|| panic!("the room added no {kind}: {answer}"))
    }

    /// The six answers, the bearing the head turns to and the curiosity pay, as the page tells
    /// its room after a moment of the mind.
    pub fn act(&self, answers: &[i64], head: f64, curiosity: f64) {
        let a: Vec<u32> = answers.iter().map(|v| *v as u32).collect();
        mochi_world::abi::world_act(self.0, a[0], a[1], a[2], a[3], a[4], a[5]);
        mochi_world::abi::world_set_head(self.0, head as f32);
        mochi_world::abi::world_curiosity(self.0, curiosity as f32);
    }

    pub fn needs(&self, needs: [f32; 5]) {
        mochi_world::abi::world_set_needs(self.0, needs[0], needs[1], needs[2], needs[3], needs[4]);
    }

    fn read(&self) -> Taken {
        use mochi_world::abi::{world_events, world_lit, world_seen, world_senses, EVENT_FLOATS, LIT_BYTES, SEEN_FLOATS, SENSE_FLOATS};
        let mut senses = vec![0f32; SENSE_FLOATS];
        let mut seen = vec![0f32; 64 * SEEN_FLOATS];
        let mut lit = vec![0u8; LIT_BYTES];
        let mut events = vec![0f32; 64 * EVENT_FLOATS];
        // SAFETY: each buffer holds as many values as the count passed with it.
        unsafe {
            assert_eq!(world_senses(self.0, senses.as_mut_ptr(), senses.len()), SENSE_FLOATS);
            let things = world_seen(self.0, seen.as_mut_ptr(), seen.len());
            seen.truncate(things * SEEN_FLOATS);
            assert_eq!(world_lit(self.0, lit.as_mut_ptr(), lit.len()), LIT_BYTES);
            let count = world_events(self.0, events.as_mut_ptr(), events.len());
            events.truncate(count * EVENT_FLOATS);
        }
        Taken { senses, seen, lit, events }
    }

    /// The senses of this instant, with no step of the physics.
    pub fn sense(&self) -> Taken {
        mochi_world::abi::world_sense(self.0);
        self.read()
    }

    /// One moment of the room.
    pub fn moment(&self) -> Taken {
        mochi_world::abi::world_moment(self.0);
        self.read()
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        // SAFETY: the handle is the room's own and is given back once.
        unsafe { mochi_world::abi::world_drop(self.0) }
    }
}

// -- a brain that holds what the eye reports

/// A stand-in whose map holds each thing the eye reported at this moment, at the place
/// reported, and whose focus the test sets. It answers `answers` and learns nothing.
pub struct EchoBrain {
    pub ring: usize,
    pub held: Vec<MapThing>,
    pub focus: Option<Focus>,
    pub answers: Vec<i64>,
    pub lit: Vec<bool>,
    pub surprise: Option<f64>,
    /// The consolidation of its recall memory; none for a brain with no recall memory.
    pub consolidation: Option<f64>,
    /// Its arousal threshold, none for a brain with no arousal; the thresholds the mind set.
    pub threshold: Option<f64>,
    pub thresholds: Vec<f64>,
}

impl EchoBrain {
    pub fn new(tuned: bool) -> EchoBrain {
        let s = spec();
        let table = if tuned { &s.tuned } else { &s.plain };
        EchoBrain {
            ring: table.width("ring").unwrap(),
            held: Vec::new(),
            focus: None,
            answers: mochi_mind::PlaceholderBrain::at_rest(),
            lit: Vec::new(),
            surprise: None,
            consolidation: None,
            threshold: None,
            thresholds: Vec::new(),
        }
    }

    /// The map cell that holds a place.
    pub fn cell(place: [f64; 2]) -> usize {
        let s = spec();
        let [nx, nz] = s.map_cells;
        let [x_low, x_high, z_low, z_high] = s.map_plane;
        let i = (((place[0] - x_low) / (x_high - x_low) * nx as f64).floor().max(0.0) as usize).min(nx - 1);
        let j = (((place[1] - z_low) / (z_high - z_low) * nz as f64).floor().max(0.0) as usize).min(nz - 1);
        i * nz + j
    }
}

impl BrainPort for EchoBrain {
    fn ring_width(&self) -> usize {
        self.ring
    }

    fn has_sense(&self, _name: &str) -> bool {
        true
    }

    fn temperature(&self) -> f64 {
        1.0
    }

    fn pending(&self) -> bool {
        false
    }

    fn has_records(&self) -> bool {
        false
    }

    fn map_centers(&self) -> Vec<[f64; 2]> {
        spec().map_centers()
    }

    fn map_moment(&mut self, seen: &[Report], lit: &[bool]) -> Answer<()> {
        self.lit = lit.to_vec();
        self.held = seen
            .iter()
            .map(|report| {
                let mut values = [None; READINGS];
                for (value, row) in values.iter_mut().zip(&report.look) {
                    let mut most = 0;
                    for (k, v) in row.iter().enumerate() {
                        if *v > row[most] {
                            most = k;
                        }
                    }
                    *value = Some(most);
                }
                MapThing {
                    kind: report.kind,
                    place: Some(report.place),
                    cells: vec![Self::cell(report.place)],
                    since: Some(0),
                    seen: true,
                    values,
                }
            })
            .collect();
        Ok(())
    }

    fn map_things(&self) -> Answer<Vec<MapThing>> {
        Ok(self.held.clone())
    }

    fn map_reset(&mut self) -> Answer<()> {
        self.held.clear();
        Ok(())
    }

    fn map_surprise(&self) -> Option<&[f64]> {
        None
    }

    fn focus(&self) -> Option<Focus> {
        self.focus.clone()
    }

    fn gains(&self, places: &[[f64; 2]]) -> Answer<Vec<f64>> {
        Ok(vec![1.0; places.len()])
    }

    fn arousal(&self) -> Option<f64> {
        None
    }

    fn set_arousal(&mut self, _level: f64) {}

    fn threshold(&self) -> Option<f64> {
        self.threshold
    }

    fn set_threshold(&mut self, threshold: f64) -> Answer<()> {
        self.threshold = Some(threshold);
        self.thresholds.push(threshold);
        Ok(())
    }

    fn retune(&mut self, _temperature: f64) -> Answer<()> {
        Ok(())
    }

    fn consolidation(&self) -> Option<f64> {
        self.consolidation
    }

    fn retune_consolidation(&mut self, consolidation: f64) -> Answer<()> {
        if self.consolidation.is_some() {
            self.consolidation = Some(consolidation);
        }
        Ok(())
    }

    fn live(&mut self, _observation: &Observation, _reward: Option<f64>, _rest: bool) -> Answer<Vec<i64>> {
        assert_eq!(self.answers.len(), SLOTS);
        Ok(self.answers.clone())
    }

    fn say(&mut self, _observation: &Observation) -> Answer<(Vec<f64>, Option<Source>)> {
        Ok((vec![0.0; spec().ear_width()], None))
    }

    fn save(&self) -> Answer<Vec<u8>> {
        Ok(Vec::new())
    }

    fn load(_bytes: &[u8]) -> Option<Self> {
        None
    }

    fn view_surprise(&self) -> Option<f64> {
        self.surprise
    }
}
