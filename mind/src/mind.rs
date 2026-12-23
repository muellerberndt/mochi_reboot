//! The mind: what stands between the room and the brain at every moment.
//!
//! The reference is `nursery/mind.py`. One moment:
//!
//! 1. the eye's reports go to the brain's map;
//! 2. the map's things, read in the body's frame, fill the sense `ring`;
//! 3. the brain's focus fills `eyes` and `gaze` and turns the head;
//! 4. the moment's pay is the room's (meal, treat, stroke, sleep, hit), the curiosity pay
//!    (boredom falls with the surprise on the map, and that fall is paid as a meal is by
//!    hunger) and a fright where the hand comes at the body fast, lifts a Mochi that trusts
//!    it little, or a sharp sound reached it; the brain learns from the whole of it, or with
//!    the gene `taught_by` at `Player` from what its player did to it alone (treat, stroke,
//!    fright, hit);
//! 5. its mood and its trust move with what the moment brought, and fill the sense `heart`;
//! 6. the memory of heard words fills the sense `recall` (see `recall`);
//! 7. the brain lives the moment and answers its six slots; for the `startle` moments from a
//!    fright the body stays, does not hop and lets go of what it holds, whatever the brain
//!    answered.
//!
//! The heart. Mood is how it is with itself: it follows its ease (1 less its heaviest need) and
//! is lifted or lowered by every pay. Trust is what the hand and the treats of its player were
//! to it: strokes, treats and a calm hand near it raise it; a hand that comes at it fast, a
//! hand that picks it up while it trusts little, and a hit with the hand close lower it. Both
//! are born rules (the contract's `mind.heart`) on what was lived, and the brain takes them as
//! a sense: what a happy, a sad, a trusting or a shy Mochi does is learned.
//!
//! A fright. The hand in view at two moments one after the other, nearing the body fast and
//! ending near it, is one. The hand taking the body off the floor at little trust is one. A
//! sharp sound, as a shout is (`scold`), is one with no hand in it, at the moment after it
//! reached the mind. The first and the last come at most once in `every` moments. A fright
//! pays, lowers the trust, and stops the body for `startle` moments (the fright's own moment
//! is the first of them): the start is a born reflex of the body and no answer of the brain.
//! A fright within the pay window of a word on the ear binds a stop to the word (see `recall`).
//!
//! Quirks. A treat with no word on the ear, a moment of its own delight (a curiosity pay of the
//! contract's `delight` or more) and a fright with no word on the ear bind to the kind of the
//! toy the eyes rest on within the quirk's `range`, or rested on within the last `name_before`
//! moments (see `quirk`). The quirk of the toy the eyes come to rest on shows through the sense
//! `recall` where no word is on the ear.
//!
//! Liking. A treat for a toy moves the taste for its kind toward `most` by `treat` of the gap,
//! a delight by `delight`, and a fright moves it toward `least` by `fright`; at every moment
//! each taste moves back toward the one it was born with by `back` of the gap (the contract's
//! `mind.liking`). A bored Mochi, awake, with nothing in its mouth, no word on the ear and
//! nothing wanted, `every` moments or more after its last fancy, wants the kind of toy it likes
//! best among those it knows a thing of and has none of within reach, as a word wants a named
//! kind (`mind.fancy`). While a kind is wanted and a thing of it is known, the eyes rest on the
//! nearest thing of that kind, ahead of the brain's focus, and the head turns to it (`search`).
//!
//! The ear holds an utterance for `ear_hold` moments and its fading echo for `ear_echo` more.
//! A word excites it: while the word or the louder half of its echo is on the ear, the answers
//! are drawn at `word_heat` times the choice's temperature, and the arousal is held at `rouse`
//! or more.
//!
//! A spoken answer begins an utterance of `voice_hold` moments, and `voice_gap` moments of
//! silence follow it. What is said: a sound the brain was paid for at moments like this one;
//! else a word of its repertoire, where the records bring one back for the moment or, with the
//! chance `recite`, one drawn by how often it was heard; else its own call, a sound it is born
//! with.
//!
//! While it sleeps, one moment in `rest_every` is a rest of the brain, in which the brain's
//! recall memory teaches its cortex. A mind sets the brain's recall consolidation to its gene
//! `consolidation` when it takes the brain, and a life holds no rest with that gene at 0 or
//! with `rest_every` at 0. A mind is born with both at 0.
//!
//! A Mochi is born with traits (see `traits`), given to its mind at its making. Each moves one
//! rule for this Mochi: the trust a life begins at, what the hand adds to its trust and what
//! a fright and a hit take from it, the speed of a hand that frightens it and the length of
//! its start, the ease its mood follows, the chance that a heard sound becomes a word of its
//! own, and the curiosity a thing of each kind of toy gives. A mind given none has every
//! factor at 1.
//!
//! Nothing here chooses an action. The ring is a fixed read of the map in the body's frame. A
//! brain composed with the tuned coding takes every reading on tuned cells and the ring by
//! kind; one composed with the plain coding takes the room's readings side by side and the
//! ring by bearing.

use crate::brain::{Answer, BrainPort, Focus, MapThing, Observation, Report, Source};
use crate::chance::{Chance, Seeded, STREAM_CALL, STREAM_MIND, STREAM_WORDS};
use crate::coding::{
    adapted, along, around, bells, body_tuned, ear_code, look_read, look_rows, made_up, made_up_draws, near, rays_tuned, wrap, UNIT_CENTRES,
    UNIT_WIDTH,
};
use crate::num::{atan2, clip, cos, distance, dot, exp, norm, py_sum, round_half_even, sin, TAU};
use crate::quirk::{is_toy, QuirkDid};
use crate::recall::{layout, Answers, Did, Recall, Shown, Wanted};
use crate::repertoire::Repertoire;
use crate::spec::{spec, Table, BODY, BOREDOM, NEEDS, RAW_NEEDS, RAYS, READINGS, SINCE, SLOTS, TOUCH};
use crate::traits::Traits;
use serde_json::Value;
use std::collections::BTreeMap;

/// Fields of the tuned gaze: the bearing of the thing the eyes rest on, its distance, the
/// head's turn, then whether the focus chose the thing and whether it is in view.
pub const GAZE_BEARING: usize = 12;
pub const GAZE_NEAR: usize = 8;
pub const GAZE_HEAD: usize = 3;
/// The head's turn lies on its fields from minus this to this, in radians.
pub const GAZE_HEAD_RANGE: f64 = 1.31;
/// A thing nearer than this to a report of the eye, in metres, is the thing reported.
pub const SAME_THING: f64 = 0.2;
/// A thing's surprise on the map is cut at this and counted as a share of it.
pub const FULL_SURPRISE: f64 = 3.0;
/// The plain gaze holds a focus as held in full after this many moments.
pub const HELD_FULL: f64 = 20.0;
/// The plain gaze tells the head on the thing within this many radians.
pub const HEAD_ON: f64 = 0.15;
/// Moments since the last fright that a mind begins with.
pub const LONG_SINCE: i64 = 1000;

/// The pay the brain learns from (the gene `taught_by`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaughtBy {
    /// Every part of a moment's pay.
    All,
    /// What its player did to it alone: treat, stroke, fright, hit.
    Player,
}

impl TaughtBy {
    /// The gene by the reference's word for it: "all" or "player". Another word names no
    /// value of the gene.
    pub fn named(name: &str) -> Option<TaughtBy> {
        match name {
            "all" => Some(TaughtBy::All),
            "player" => Some(TaughtBy::Player),
            _ => None,
        }
    }
}

/// The mind's genes. The born values are the contract's `mind` rules and the reference's own.
#[derive(Debug, Clone, PartialEq)]
pub struct Genes {
    /// The map read in the body's frame.
    pub ring: bool,
    /// Curiosity for a thing's full surprise on the map.
    pub curiosity: f64,
    /// The most curiosity of a moment.
    pub curiosity_cap: f64,
    /// The boredom a unit of curiosity takes away.
    pub curiosity_relief: f64,
    /// Moments an utterance stays on the ear.
    pub ear_hold: i64,
    /// Moments its echo fades over after that.
    pub ear_echo: i64,
    /// The length of a heard code as the brain takes it.
    pub ear_gain: f64,
    /// Times the choice's temperature while a word is on the ear.
    pub word_heat: f64,
    /// Times the choice's temperature for the lie slot where the brain draws its answers.
    pub lie_heat: f64,
    /// The arousal a word on the ear holds the brain at.
    pub rouse: f64,
    /// Moments an utterance of its own lasts.
    pub voice_hold: i64,
    /// Moments of silence after it.
    pub voice_gap: i64,
    /// Words are the few heard sounds it took up.
    pub repertoire: bool,
    /// Mood and trust move with what is lived.
    pub heart: bool,
    /// The memory of heard words shows what was paid after a word.
    pub recall: bool,
    /// The memory of quirks shows what was paid at a kind of toy (with the gene `recall`).
    pub quirks: bool,
    /// The tastes move with what a toy brought.
    pub liking: bool,
    /// A bored Mochi wants the toy it likes best.
    pub fancy: bool,
    /// A kind a word or a fancy wants draws the eyes to the nearest known thing of it.
    pub search: bool,
    /// Something sudden takes the head and the eyes (`mind.orient`).
    pub orient: bool,
    /// The chance an utterance with no word for the moment is a word.
    pub recite: f64,
    /// The arousal threshold the brain lives at while the body lies; 0 for its own.
    pub sleep_calm: f64,
    /// Moments between two rests while asleep; 0 for no rest.
    pub rest_every: i64,
    /// The brain's recall consolidation in this life (lessons of paid acts at paid moments and
    /// in a rest); None leaves the brain's own.
    pub consolidation: Option<f64>,
    /// Moments a fright stops the body for; 0 for none.
    pub startle: i64,
    /// The pay the brain learns from.
    pub taught_by: TaughtBy,
    /// Metres within which a thing is the focus's thing.
    pub near: f64,
    /// Radians around the head's direction the eyes rest on with no focus.
    pub ahead: f64,
}

impl Genes {
    /// The genes a Mochi is born with.
    pub fn born() -> Genes {
        let s = spec();
        Genes {
            ring: true,
            curiosity: s.curiosity_gain,
            curiosity_cap: s.curiosity_cap,
            curiosity_relief: s.curiosity_relief,
            ear_hold: s.ear.hold,
            ear_echo: s.ear.echo,
            ear_gain: s.ear.gain,
            word_heat: s.ear.heat,
            lie_heat: s.lie_heat,
            rouse: s.ear.rouse,
            voice_hold: s.voice_hold,
            voice_gap: s.voice_gap,
            repertoire: true,
            heart: true,
            recall: true,
            quirks: true,
            liking: true,
            fancy: true,
            search: s.recall.search,
            orient: true,
            recite: s.recite,
            sleep_calm: s.sleep_calm,
            rest_every: s.rest_every,
            consolidation: Some(s.consolidation),
            startle: s.fright.startle,
            taught_by: TaughtBy::All,
            near: 0.3,
            ahead: 0.26,
        }
    }

    /// These genes with those the JSON object `given` names put in their place, as the
    /// reference takes genes by name: yes or no for `ring`, `repertoire`, `heart`, `recall`,
    /// `quirks`, `liking`, `fancy` and `search`, a whole number for a count of moments, "all" or "player" for `taught_by`, a
    /// number or null for `consolidation`, a number for every other gene. A name that is no
    /// gene is refused, as the reference refuses it, and so is a value of another kind.
    pub fn given(&self, given: &Value) -> Answer<Genes> {
        let named = given.as_object().ok_or_else(|| "genes are an object of names and values".to_string())?;
        let mut gene = self.clone();
        for (name, value) in named {
            let number = || value.as_f64().ok_or_else(|| format!("the gene {name} is a number"));
            let whole = || value.as_i64().ok_or_else(|| format!("the gene {name} is a whole number"));
            let flag = || value.as_bool().ok_or_else(|| format!("the gene {name} is yes or no"));
            match name.as_str() {
                "ring" => gene.ring = flag()?,
                "curiosity" => gene.curiosity = number()?,
                "curiosity_cap" => gene.curiosity_cap = number()?,
                "curiosity_relief" => gene.curiosity_relief = number()?,
                "ear_hold" => gene.ear_hold = whole()?,
                "ear_echo" => gene.ear_echo = whole()?,
                "ear_gain" => gene.ear_gain = number()?,
                "word_heat" => gene.word_heat = number()?,
                "lie_heat" => gene.lie_heat = number()?,
                "rouse" => gene.rouse = number()?,
                "voice_hold" => gene.voice_hold = whole()?,
                "voice_gap" => gene.voice_gap = whole()?,
                "repertoire" => gene.repertoire = flag()?,
                "heart" => gene.heart = flag()?,
                "recall" => gene.recall = flag()?,
                "quirks" => gene.quirks = flag()?,
                "liking" => gene.liking = flag()?,
                "fancy" => gene.fancy = flag()?,
                "search" => gene.search = flag()?,
                "orient" => gene.orient = flag()?,
                "recite" => gene.recite = number()?,
                "sleep_calm" => gene.sleep_calm = number()?,
                "rest_every" => gene.rest_every = whole()?,
                "consolidation" => gene.consolidation = if value.is_null() { None } else { Some(number()?) },
                "startle" => gene.startle = whole()?,
                "taught_by" => {
                    let word = value.as_str().ok_or_else(|| format!("the gene {name} is a word"))?;
                    gene.taught_by =
                        TaughtBy::named(word).ok_or_else(|| format!("the gene {name} is \"all\" or \"player\", not {word}"))?;
                }
                "near" => gene.near = number()?,
                "ahead" => gene.ahead = number()?,
                other => return Err(format!("the mind has no gene {other}")),
            }
        }
        Ok(gene)
    }
}

/// One thing in view, as the room's eye reports it.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    /// The room's id of the thing.
    pub id: i64,
    pub kind: usize,
    /// The place in the map's plane.
    pub place: [f64; 2],
    pub look: [f64; READINGS],
}

/// What the room pays at a moment, by part.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RoomPay {
    pub meal: f64,
    pub treat: f64,
    pub stroke: f64,
    pub sleep: f64,
    pub hit: f64,
}

/// An event of the room that the mind reads. The room tells of more; the others pass the mind
/// by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The body left the floor in a hop.
    Hopped,
    /// The mouth took a thing that is carried.
    Took,
    /// The mouth let a carried thing go.
    Dropped,
    /// The player gave a treat.
    Treat,
    /// The hand stroked the body.
    Stroke,
    /// The body was hit.
    Hit,
    /// The body fell asleep.
    Slept,
    /// The hand took the body off the floor.
    Lifted,
}

impl Event {
    /// The event of the name the room gives it, None for an event the mind does not read.
    pub fn named(name: &str) -> Option<Event> {
        Some(match name {
            "hopped" => Event::Hopped,
            "took" => Event::Took,
            "dropped" => Event::Dropped,
            "treat" => Event::Treat,
            "stroke" => Event::Stroke,
            "hit" => Event::Hit,
            "slept" => Event::Slept,
            "lifted" => Event::Lifted,
            _ => return None,
        })
    }
}

/// What holds the head after something sudden (`mind.orient`).
#[derive(Debug, Clone, PartialEq)]
pub struct Orient {
    /// Where it was, in the map's plane.
    pub place: [f64; 2],
    /// Moments left.
    pub left: i64,
    /// What it was: a room event's name, `word` or `knock`.
    pub why: String,
}

/// What reached the mind between two moments that the orienting reflex reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Called {
    /// An utterance on the ear.
    Word,
    /// The player's hand knocked on the floor at a place of the map's plane.
    Knock([f64; 2]),
}

/// What the room gives the mind at one moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Sensed {
    pub rays: [f64; RAYS],
    pub touch: [f64; TOUCH],
    pub body: [f64; BODY],
    pub needs: [f64; NEEDS],
    pub since: [f64; SINCE],
    /// The things in view.
    pub seen: Vec<Seen>,
    /// For each cell of the brain's map, in the order of the map's centres, whether its
    /// centre is in view.
    pub lit: Vec<bool>,
    pub pay: RoomPay,
    /// The room's events since the last moment that the mind reads, in the room's order.
    pub events: Vec<Event>,
    /// The room's events since the last moment that the orienting reflex reads
    /// (`mind.orient.events`), in the room's order: the event's name and the id of the thing
    /// it came from.
    pub sounds: Vec<(String, i64)>,
    /// The head's turn from the body's heading, in radians, positive as a bearing is.
    pub head: f64,
    /// The five needs as plain values from 0 to 1.
    pub raw_needs: [f64; RAW_NEEDS],
    /// Moments of the room since the last one the mind was given: 1 where it was given each.
    pub passed: i64,
}

/// One thing of the map in the body's frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    pub kind: usize,
    /// The place in the map's plane.
    pub place: [f64; 2],
    pub distance: f64,
    /// The bearing from the body's heading, in radians.
    pub bearing: f64,
    /// Its look: the eye's own reading where it is in view, else as the map holds it.
    pub look: [f64; READINGS],
    /// Whether the eye wrote it at this moment.
    pub seen: bool,
    /// Moments since a sense wrote it.
    pub since: i64,
    /// The map cells that hold it.
    pub cells: Vec<usize>,
}

/// The pay of a moment, by part.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pay {
    pub meal: f64,
    pub treat: f64,
    pub stroke: f64,
    pub sleep: f64,
    pub hit: f64,
    pub curiosity: f64,
    /// What a fright pays, at a moment that held one.
    pub fright: Option<f64>,
}

impl Pay {
    /// The parts summed in the reference's order and the reference's way (`num::py_sum`).
    pub fn total(&self) -> f64 {
        let mut parts = vec![self.meal, self.treat, self.stroke, self.sleep, self.hit, self.curiosity];
        parts.extend(self.fright);
        py_sum(&parts)
    }

    /// The pay a player's hand and button give (treat, stroke, fright, hit), summed in the
    /// reference's order and the reference's way.
    pub fn players(&self) -> f64 {
        py_sum(&[self.treat, self.stroke, self.fright.unwrap_or(0.0), self.hit])
    }
}

/// What `sense` made of a moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Moment {
    /// The senses by name, as the brain is given them.
    pub observation: Observation,
    pub pay: Pay,
    pub total: f64,
    /// The pay the brain learns from at this moment: the total, or the player's parts of it.
    pub taught: f64,
    /// Whether the moment is a rest of the brain.
    pub rest: bool,
    /// The thing the eyes rest on, as a place in `Mind::things`.
    pub thing: Option<usize>,
    /// Whether the focus chose it.
    pub focused: bool,
    /// The body's place in the map's plane and its heading there.
    pub at: [f64; 2],
    pub heading: f64,
    /// The bearing the head is told to turn to.
    pub head_to: f64,
}

/// What an utterance is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// A sound the brain was paid for at moments like this one.
    Paid,
    /// A word of the repertoire.
    Word,
    /// Its own call.
    Call,
    /// With the gene `repertoire` off: what the brain's records give, by its source.
    Records(Source),
}

impl What {
    pub fn name(self) -> &'static str {
        match self {
            What::Paid => "paid",
            What::Word => "word",
            What::Call => "call",
            What::Records(source) => source.name(),
        }
    }
}

/// What the memory of quirks shows of the last moment: the kind whose quirk shows, what the
/// memory did since the last moment, and the kind it did it to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QuirkView {
    pub kind: Option<usize>,
    pub event: Option<QuirkDid>,
    pub at: Option<usize>,
}

/// What the mind shows of the last moment.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    pub focus: Option<Focus>,
    /// The kind of the thing the eyes rest on.
    pub attended: Option<usize>,
    pub pay: Pay,
    pub total: f64,
    pub answers: Vec<i64>,
    /// What the utterance begun at this moment is.
    pub said: Option<What>,
    pub mood: f64,
    pub trust: f64,
    /// Whether the moment held a fright.
    pub fright: bool,
    /// What the sense `recall` shows, and what the memory of heard words did since the last
    /// moment.
    pub recall: Shown,
    pub event: Option<Did>,
    /// The memory of quirks, None with the gene `quirks` or `recall` off.
    pub quirk: Option<QuirkView>,
    /// The kind the hand shows at this moment.
    pub shown: Option<usize>,
    /// The kind its liking made it want at this moment.
    pub fancied: Option<usize>,
    /// What took the head at this moment (`mind.orient`): a room event's name, `word`,
    /// `knock` or `new`.
    pub orient: Option<String>,
    pub resting: bool,
    pub at: [f64; 2],
    pub heading: f64,
}

/// What the fill of a sense reads beside the room's senses: the thing the eyes rest on,
/// whether the focus chose it, and the head's turn.
struct Glance {
    thing: Option<usize>,
    focused: bool,
    head: f64,
}

pub struct Mind<B: BrainPort, C: Chance> {
    pub gene: Genes,
    /// What this Mochi was born with.
    pub traits: Traits,
    /// Times the curiosity a thing of each kind gives, by the kind's number: the born taste,
    /// moved by what it came to like.
    pub taste: Vec<f64>,
    pub brain: B,
    /// The seed its call and its draws came from; 0 for a mind made on given draws.
    pub seed: u64,
    /// The sign a bearing is counted with in the room's plane (`room.handed`): 1 where a
    /// bearing grows as the angle from the plane's first axis to its second does.
    pub handed: f64,
    /// Where the mind's own draws come from.
    pub chance: C,
    /// Its own call, as the brain takes a code of the ear.
    pub call: Vec<f64>,
    pub repertoire: Repertoire<C>,
    /// The memory of heard words, kept trace by trace with the repertoire.
    pub recall: Recall,
    /// How it is with itself, and what the hand and the treats of its player were to it: each
    /// from 0 to 1.
    pub mood: f64,
    pub trust: f64,
    /// Where the eyes saw the hand a moment ago.
    pub hand_at: Option<[f64; 2]>,
    /// Moments since the last fright.
    pub since_fright: i64,
    /// A sharp sound reached it since the last moment.
    pub scolded: bool,
    /// Moments the body is stopped for after a fright.
    pub startled: i64,
    /// A thing of the wanted kind lies within reach.
    pub reached: bool,
    /// Moments left of its utterance, and of the silence after it.
    pub uttering: i64,
    pub quiet: i64,
    /// What the utterance begun at this moment is.
    pub said: Option<What>,
    /// How this brain takes its senses.
    pub tuned: bool,
    /// An utterance on the ear and its age in moments.
    pub heard: Option<(Vec<f64>, i64)>,
    /// The choice's own temperature.
    pub cool: f64,
    pub hot: bool,
    /// The code of its own utterance while it sounds.
    pub saying: Option<Vec<f64>>,
    /// A sampled action awaits its outcome.
    pub pending: bool,
    /// The body lies, as the moment's senses report it.
    pub lying: bool,
    /// The brain lives at the threshold `sleep_calm` while the body lies.
    pub calmed: bool,
    /// The brain's own arousal threshold, read when it is first changed.
    pub threshold: Option<f64>,
    pub asleep_for: i64,
    /// The map's things in the body's frame.
    pub things: Vec<Thing>,
    /// The brain's own answers of the last moment, which a body stopped by a fright does not
    /// take in three of its slots.
    pub own: Vec<i64>,
    /// The thing the eyes rest on (a place in `things`); whether the focus chose it.
    pub attended: (Option<usize>, bool),
    /// Whether a wanted kind drew the eyes to the thing they rest on.
    pub sought: bool,
    /// The toy (or the hand) the eyes last rested on within the quirk's range: its kind, how
    /// far it lay, and the moments since.
    pub toy: Option<(usize, f64, i64)>,
    /// Moments since its liking last made it want a toy, and the kind it made it want at this
    /// moment.
    pub since_fancy: i64,
    pub fancied: Option<usize>,
    /// The room's id of each thing the eyes saw, and where they saw it last.
    pub seen_at: BTreeMap<i64, [f64; 2]>,
    /// How much each source of a sudden thing has worn off, by the source's name.
    pub habit: BTreeMap<String, f64>,
    /// What holds the head (`mind.orient`): where, the moments left, and what it was.
    pub orient: Option<Orient>,
    /// What took the head at this moment, for the view.
    pub oriented: Option<String>,
    /// What the ear and the hand brought since the last moment.
    pub called: Vec<Called>,
    /// The kind the hand last showed, and the moments since.
    pub pointed: Option<(usize, i64)>,
    pub view: View,
    pub moments: u64,
    /// What `sense` made of the moment, for `decide`.
    pub now: Option<Moment>,
    table: &'static Table,
}

type Fill<B, C> = fn(&Mind<B, C>, &Sensed, &Glance) -> Answer<Vec<f64>>;

impl<B: BrainPort> Mind<B, Seeded> {
    /// A mind around `brain` with the genes it is born with and the traits of the Mochi the
    /// nursery schools. Its call and its draws come from `seed`.
    pub fn new(brain: B, handed: f64, seed: u64) -> Answer<Self> {
        Mind::with_traits(brain, handed, seed, Traits::standard())
    }

    /// A mind around `brain` with the genes it is born with and the traits given. Its call
    /// and its draws come from `seed`.
    pub fn with_traits(brain: B, handed: f64, seed: u64, traits: Traits) -> Answer<Self> {
        let mut mind = Mind::with_chance(
            brain,
            handed,
            Genes::born(),
            traits,
            Seeded::new(seed, STREAM_MIND),
            Seeded::new(seed, STREAM_WORDS),
            &mut Seeded::new(seed, STREAM_CALL),
        )?;
        mind.seed = seed;
        Ok(mind)
    }
}

impl<B: BrainPort, C: Chance> Mind<B, C> {
    /// The senses the mind fills, each with its fill. A sense of the contract's order with no
    /// entry here stops the mind when it is made.
    const FILLS: [(&'static str, Fill<B, C>); 11] = [
        ("ring", Self::fill_ring),
        ("eyes", Self::fill_eyes),
        ("gaze", Self::fill_gaze),
        ("rays", Self::fill_rays),
        ("touch", Self::fill_touch),
        ("body", Self::fill_body),
        ("needs", Self::fill_needs),
        ("since", Self::fill_since),
        ("ear", Self::fill_ear),
        ("heart", Self::fill_heart),
        ("recall", Self::fill_recall),
    ];

    /// A mind around `brain`: `own` gives the mind's draws, `words` the repertoire's, and the
    /// call is drawn on `call`. The trait `keen` moves the chance that a heard sound becomes
    /// a word, and `bold` the trust the life begins at.
    pub fn with_chance(
        mut brain: B,
        handed: f64,
        gene: Genes,
        traits: Traits,
        own: C,
        words: C,
        call: &mut dyn Chance,
    ) -> Answer<Self> {
        let s = spec();
        if traits.taste.len() != s.traits.tasted.len() {
            return Err(format!("a taste holds {} numbers, one for each kind of toy", s.traits.tasted.len()));
        }
        let taste = traits.by_kind();
        Self::consolidate(&mut brain, &gene)?;
        let normals: Vec<f64> = (0..made_up_draws()).map(|_| call.normal()).collect();
        let call = adapted(&ear_code(&made_up(&normals)));
        let mut rules = s.repertoire;
        rules.take = s.repertoire.take * traits.keen;
        let repertoire = Repertoire::new(s.ear_width(), rules, words);
        let ring = brain.ring_width();
        let tuned = Some(ring) == s.tuned.width("ring");
        let table = if tuned { &s.tuned } else { &s.plain };
        if table.width("ring") != Some(ring) {
            return Err(format!("the brain takes a ring of {ring} values, which is neither coding of the contract"));
        }
        for name in &table.order {
            if !Self::FILLS.iter().any(|(filled, _)| *filled == name.as_str()) {
                return Err(format!("the mind fills no sense named {name}"));
            }
        }
        let cool = brain.temperature();
        let pending = brain.pending();
        Self::posture(&mut brain, &gene)?;
        let trust = (s.trust.start * traits.bold).min(1.0);
        let mut recall = Recall::new(0);
        recall.quirk_on = gene.quirks && gene.recall;
        Ok(Mind {
            gene,
            traits,
            taste,
            brain,
            seed: 0,
            handed,
            chance: own,
            call,
            repertoire,
            recall,
            mood: s.mood.start,
            trust,
            hand_at: None,
            since_fright: LONG_SINCE,
            scolded: false,
            startled: 0,
            reached: false,
            uttering: 0,
            quiet: 0,
            said: None,
            tuned,
            heard: None,
            cool,
            hot: false,
            saying: None,
            pending,
            lying: false,
            calmed: false,
            threshold: None,
            asleep_for: 0,
            things: Vec::new(),
            own: vec![0; SLOTS],
            attended: (None, false),
            sought: false,
            toy: None,
            since_fancy: s.fancy.every,
            fancied: None,
            seen_at: BTreeMap::new(),
            habit: BTreeMap::new(),
            orient: None,
            oriented: None,
            called: Vec::new(),
            pointed: None,
            view: View::default(),
            moments: 0,
            now: None,
            table,
        })
    }

    /// The brain's recall consolidation in a life with these genes: where the gene
    /// `consolidation` names one and the brain holds a recall memory of another, the brain is
    /// retuned to the gene's.
    fn consolidate(brain: &mut B, gene: &Genes) -> Answer<()> {
        match (gene.consolidation, brain.consolidation()) {
            (Some(wanted), Some(held)) if held != wanted => brain.retune_consolidation(wanted),
            _ => Ok(()),
        }
    }

    /// The lie slot drawn at `lie_heat` times the temperature of the other slots where the
    /// brain draws its answers (`mind.posture`); at 1 the brain's own temperatures.
    fn posture(brain: &mut B, gene: &Genes) -> Answer<()> {
        let s = spec();
        let factors = (gene.lie_heat != 1.0).then(|| {
            let mut each = vec![1.0; s.slots.len()];
            each[s.lie_slot] = gene.lie_heat;
            each
        });
        brain.set_slot_heat(factors).map_err(|e| format!("lie_heat: {e}"))
    }

    /// Gives the mind other genes, as a mind made with them has them: the brain's recall
    /// consolidation and the lie slot's temperature are set as at the mind's making.
    pub fn set_genes(&mut self, gene: Genes) -> Answer<()> {
        Self::consolidate(&mut self.brain, &gene)?;
        Self::posture(&mut self.brain, &gene)?;
        // a memory of quirks the genes turn off keeps what it holds and shows nothing
        let quirks = gene.quirks && gene.recall;
        if !quirks {
            self.recall.quirk.window = None;
        }
        self.recall.quirk_on = quirks;
        self.gene = gene;
        Ok(())
    }

    /// The places `Sensed::lit` answers for: the centres of the map's cells.
    pub fn watched(&self) -> Vec<[f64; 2]> {
        self.brain.map_centers()
    }

    /// An utterance reaches the ear: the code the ear gives. Gives whether it was taken up as
    /// a word at this hearing. The room is told of the voice by the caller.
    pub fn hear(&mut self, code: &[f64]) -> bool {
        self.hear_take(code, None)
    }

    /// An utterance reaches the ear with the key of the spoken take where the ear gives one
    /// (`voice/KEYS.md`): the repertoire compares a spoken take by its key first.
    pub fn hear_take(&mut self, code: &[f64], key: Option<&[f32]>) -> bool {
        let heard = adapted(code);
        self.heard = Some((heard.clone(), 0));
        self.called.push(Called::Word);
        let taken = self.gene.repertoire && self.repertoire.hear_take(&heard, key, &mut self.recall);
        if self.gene.repertoire && self.gene.recall {
            let arrive = spec().recall.arrive;
            let near: Vec<usize> = self.things.iter().filter(|t| t.distance <= arrive).map(|t| t.kind).collect();
            let shown = self.pointed.map(|(kind, _)| kind);
            self.recall.heard(self.repertoire.last, shown, &near);
        }
        taken
    }

    /// A sharp sound reaches it, as a shout is: a fright with no hand in it, at the next moment.
    pub fn scold(&mut self) {
        self.scolded = true;
    }

    /// The kind of the thing the hand shows: the thing the eyes rest on where the hand, in
    /// view, is at it, or the thing nearest the hand where the eyes rest on the hand itself (of
    /// two things as near, the one of the earlier kind). A word names what was shown within
    /// `name_before` moments before it reached the ear: a spoken word arrives after it was
    /// begun, and the eyes move on.
    fn shown(&self) -> Option<usize> {
        let lay = layout();
        let thing = self.attended.0.and_then(|k| self.things.get(k))?;
        let at = spec().recall.show_range;
        if thing.kind == lay.hand {
            if !thing.seen {
                return None;
            }
            let mut nearest: Option<(f64, usize)> = None;
            for other in &self.things {
                if lay.nameless.contains(&other.kind) {
                    continue;
                }
                let far = distance(other.place, thing.place);
                if far > at {
                    continue;
                }
                let nearer = match nearest {
                    Some((least, kind)) => far < least || (far == least && other.kind < kind),
                    None => true,
                };
                if nearer {
                    nearest = Some((far, other.kind));
                }
            }
            return nearest.map(|(_, kind)| kind);
        }
        if lay.nameless.contains(&thing.kind) {
            return None;
        }
        let pointed = self.things.iter().any(|t| t.kind == lay.hand && t.seen && distance(t.place, thing.place) <= at);
        pointed.then_some(thing.kind)
    }

    /// Mood and trust after this moment. Gives whether the moment held a fright. `at` is the
    /// body's place and `total` the moment's pay with no fright in it.
    fn heart(&mut self, sensed: &Sensed, at: [f64; 2], total: f64) -> bool {
        let s = spec();
        let has = |event: Event| sensed.events.contains(&event);
        self.recall.happened(&sensed.events);
        // a word on the ear takes the treat or the fright
        let worded = self.recall.window.is_some();
        let (toy, far) = self.toy_now();
        if has(Event::Treat) && self.gene.recall {
            self.recall.treat();
            if self.recall.quirk_on && !worded {
                self.recall.quirk.treat(toy, far, &self.recall.past, &self.recall.rule);
            }
        }
        if has(Event::Treat) {
            self.like(s.liking.treat, s.liking.most);
        }
        let hand = sensed.seen.iter().find(|seen| seen.kind == layout().hand);
        self.since_fright += 1;
        let (mut fright, mut company, mut close) = (false, false, false);
        if let Some(hand) = hand {
            let place = hand.place;
            let far = distance(place, at);
            if let Some(was) = self.hand_at {
                // over the time the room ran since it saw the hand last
                let over = s.moment * sensed.passed.max(1) as f64;
                let step = [place[0] - was[0], place[1] - was[1]];
                let to = [at[0] - was[0], at[1] - was[1]];
                let speed = norm(&step) / over;
                let nearing = dot(&step, &to) / norm(&to).max(1e-9) / over;
                fright = nearing > s.fright.speed / self.traits.jumpy && far < s.fright.range && self.since_fright >= s.fright.every;
                company = speed < s.trust.slow && far < s.trust.company_range && self.since_fright >= s.trust.calm_after;
            }
            close = far < s.trust.hurt_range;
            self.hand_at = Some(place);
        } else {
            self.hand_at = None;
        }
        if has(Event::Lifted) && self.trust < s.fright.lift_trust {
            // taken off the floor by a hand it does not trust
            fright = true;
        }
        if self.scolded {
            // a sharp sound: a fright with no hand in it, at most one in `every` moments
            fright = fright || self.since_fright >= s.fright.every;
            self.scolded = false;
        }
        let mut total = total;
        if fright {
            self.like(s.liking.fright, s.liking.least);
            self.since_fright = 0;
            self.startled = round_half_even(self.gene.startle as f64 * self.traits.jumpy) as i64;
            total += s.fright.pay;
            if self.gene.recall {
                // the word on the ear holds a stop from here on
                self.recall.fright();
                if self.recall.quirk_on && !worded {
                    self.recall.quirk.fright(toy, far, &self.recall.past, &self.recall.rule);
                }
            }
        }
        if !self.gene.heart {
            return fright;
        }
        let (warm, touchy) = (self.traits.warm, self.traits.touchy);
        if has(Event::Stroke) {
            self.trust += (s.trust.stroke * warm).min(1.0) * (1.0 - self.trust);
        }
        if has(Event::Treat) {
            self.trust += (s.trust.treat * warm).min(1.0) * (1.0 - self.trust);
        }
        if company {
            self.trust += (s.trust.company * warm).min(1.0) * (1.0 - self.trust);
        }
        if fright {
            self.trust -= (s.trust.fright * touchy).min(1.0) * self.trust;
        }
        if has(Event::Hit) && close {
            self.trust -= (s.trust.hurt * touchy).min(1.0) * self.trust;
        }
        let mut heaviest = f64::NEG_INFINITY;
        for (weight, need) in s.mood.weights.iter().zip(&sensed.raw_needs) {
            heaviest = heaviest.max(weight * need);
        }
        let ease = 1.0 - heaviest + self.traits.sunny;
        self.mood = clip(self.mood + s.mood.follow * (ease - self.mood) + s.mood.lift * total, 0.0, 1.0);
        fright
    }

    /// Whether an utterance is on the ear (its echo apart).
    pub fn listening(&self) -> bool {
        matches!(&self.heard, Some((_, age)) if *age < self.gene.ear_hold)
    }

    fn ear(&self) -> Vec<f64> {
        let Some((code, age)) = &self.heard else {
            return vec![0.0; spec().ear_width()];
        };
        let over = age - self.gene.ear_hold + 1;
        let gain = self.gene.ear_gain;
        if over <= 0 {
            code.iter().map(|v| gain * v).collect()
        } else {
            let left = 1.0 - over as f64 / (self.gene.ear_echo as f64 + 1.0);
            code.iter().map(|v| gain * v * left).collect()
        }
    }

    /// A word on the ear excites it: while the word or the louder half of its echo is on the
    /// ear, the brain draws its answers at `word_heat` times its temperature, and its arousal
    /// is held at `rouse` or more.
    fn heat(&mut self) -> Answer<()> {
        let (heat, rouse) = (self.gene.word_heat, self.gene.rouse);
        let on = matches!(&self.heard, Some((_, age)) if *age < self.gene.ear_hold + self.gene.ear_echo.div_euclid(2));
        if on && rouse > 0.0 {
            if let Some(level) = self.brain.arousal() {
                self.brain.set_arousal(level.max(rouse));
            }
        }
        let hot = on && heat != 1.0;
        if hot != self.hot {
            self.brain.retune(self.cool * if hot { heat } else { 1.0 })?;
            self.hot = hot;
        }
        Ok(())
    }

    /// While the body lies the brain lives at the arousal threshold `sleep_calm`, and at its
    /// own threshold again when the body is up (`Mind._sleep_calm`): above the arousal it
    /// reaches, each moment is calm in its routine, answered greedily with nothing learned, so
    /// a lying its answers keep is kept. 0 leaves the brain's own threshold at every moment.
    fn sleep_calm(&mut self, lying: bool) -> Answer<()> {
        let calm = self.gene.sleep_calm;
        if calm <= 0.0 || lying == self.calmed {
            return Ok(());
        }
        let Some(own) = self.threshold.or_else(|| self.brain.threshold()) else {
            return Ok(());  // a brain with no arousal
        };
        self.threshold = Some(own);
        self.brain.set_threshold(if lying { calm } else { own })?;
        self.calmed = lying;
        Ok(())
    }

    /// The choice back at its own temperature and the arousal at its own threshold (before the
    /// brain is saved).
    pub fn calm(&mut self) -> Answer<()> {
        if self.hot {
            self.brain.retune(self.cool)?;
            self.hot = false;
        }
        self.sleep_calm(false)
    }

    /// What a spoken answer says at this moment, and what it is: `paid`, `word`, `call`, or
    /// with the gene `repertoire` off what the brain's records give.
    fn utter(&mut self, observation: &Observation) -> Answer<(Option<Vec<f64>>, Option<What>)> {
        let mut sound = vec![0.0; spec().ear_width()];
        let mut source = None;
        if self.brain.has_records() {
            (sound, source) = self.brain.say(observation)?;
        }
        let any = sound.iter().any(|v| *v != 0.0);
        if !self.gene.repertoire {
            return Ok(if any { (Some(sound), source.map(What::Records)) } else { (None, None) });
        }
        if source == Some(Source::Said) && any {
            return Ok((Some(sound), Some(What::Paid)));
        }
        let mut word = if source == Some(Source::Heard) { self.repertoire.of(&sound) } else { None };
        if word.is_none() && self.chance.uniform() < self.gene.recite {
            word = self.repertoire.draw();
        }
        if let Some(word) = word {
            return Ok((Some(word), Some(What::Word)));
        }
        Ok((Some(self.call.clone()), Some(What::Call)))
    }

    // -- the toy, the liking and the fancy

    /// The kind of the thing the eyes rest on and how far it lies, (None, 0) for none.
    pub fn rested(&self) -> (Option<usize>, f64) {
        match self.attended.0.and_then(|k| self.things.get(k)) {
            Some(thing) => (Some(thing.kind), thing.distance),
            None => (None, 0.0),
        }
    }

    /// The toy (or the hand) the eyes rest on within reach of a quirk, or rested on within the
    /// last `name_before` moments, and how far it lay; (None, 0) for none. A treat is a thing
    /// that draws the eyes, so what it is for is the toy they were on before it.
    pub fn toy_now(&self) -> (Option<usize>, f64) {
        match self.toy {
            Some((kind, far, _)) => (Some(kind), far),
            None => (None, 0.0),
        }
    }

    fn watch_toy(&mut self) {
        let s = spec();
        match self.rested() {
            (Some(kind), far) if is_toy(kind) && far <= s.quirk.range => self.toy = Some((kind, far, 0)),
            _ => {
                if let Some((_, _, since)) = &mut self.toy {
                    *since += 1;
                    if *since > s.recall.name_before {
                        self.toy = None;
                    }
                }
            }
        }
    }

    /// The taste for the kind of the toy `toy_now` gives moves toward `goal` by `rate` of the
    /// gap.
    fn like(&mut self, rate: f64, goal: f64) {
        if let (true, (Some(kind), _)) = (self.gene.liking, self.toy_now()) {
            if spec().traits.tasted.contains(&kind) {
                self.taste[kind] += rate * (goal - self.taste[kind]);
            }
        }
    }

    /// A bored Mochi wants the toy it likes best (the contract's `mind.fancy`): of the kinds of
    /// toys it knows a thing of and has none of within reach, the one of the highest taste,
    /// where that taste is `least` or more; of two kinds of one taste the earlier kind.
    fn fancy(&mut self, sensed: &Sensed) {
        let s = spec();
        let rule = s.fancy;
        self.fancied = None;
        self.since_fancy += 1;
        if !self.gene.fancy
            || self.since_fancy < rule.every
            || self.recall.wanted.is_some()
            || self.recall.window.is_some()
            || sensed.raw_needs[BOREDOM] < rule.bored
            || sensed.body[5] > 0.5
            || sensed.body[7] > 0.5
        {
            return;
        }
        let arrive = s.recall.arrive;
        let mut kinds = s.traits.tasted.clone();
        kinds.sort_unstable();
        let mut best: Option<usize> = None;
        for kind in kinds {
            let known = self.things.iter().any(|t| t.kind == kind);
            let at_it = self.things.iter().any(|t| t.kind == kind && t.distance <= arrive);
            if known && !at_it && self.taste[kind] >= rule.least && best.map_or(true, |b| self.taste[kind] > self.taste[b]) {
                best = Some(kind);
            }
        }
        if let Some(kind) = best {
            self.recall.wanted = Some(Wanted { kind, left: s.recall.want, tally: 1.0 });
            self.since_fancy = 0;
            self.fancied = Some(kind);
        }
    }

    // -- the senses the mind fills

    /// The body's place in the map's plane and its heading there.
    fn pose(body: &[f64; BODY]) -> ([f64; 2], f64) {
        let heading = atan2(body[9] - 0.5, body[10] - 0.5);
        let floor = spec().floor;
        ([body[11] * floor[0], body[12] * floor[1]], heading)
    }

    fn read_map(&self, at: [f64; 2], heading: f64, seen: &[Seen]) -> Answer<Vec<Thing>> {
        let mut out = Vec::new();
        for thing in self.brain.map_things()? {
            let MapThing { kind, place: Some(place), cells, since, seen: in_view, values } = thing else {
                continue;
            };
            if cells.is_empty() {
                continue;
            }
            let to = [place[0] - at[0], place[1] - at[1]];
            let far = distance(place, at);
            let bearing = if far < 1e-9 { 0.0 } else { self.handed * wrap(atan2(to[1], to[0]) - heading) };
            let mut look = look_read(&values);
            if in_view && !seen.is_empty() {
                // the eye's own reading where the thing is in view
                let mut nearest = &seen[0];
                for report in seen {
                    if distance(report.place, place) < distance(nearest.place, place) {
                        nearest = report;
                    }
                }
                if nearest.kind == kind && distance(nearest.place, place) < SAME_THING {
                    look = nearest.look;
                }
            }
            let since = since.ok_or_else(|| "the map holds a thing at a place with no age".to_string())?;
            out.push(Thing { kind, place, distance: far, bearing, look, seen: in_view, since, cells });
        }
        Ok(out)
    }

    /// The map by bearing in the body's frame: at each of the ring's bearings the nearest
    /// thing's look as the map holds it, its nearness, whether it is in view, and the gain of
    /// the brain's focus on it.
    fn ring_by_bearing(&self) -> Answer<Vec<f64>> {
        let s = spec();
        let (bearings, per) = (s.ring_bearings, s.ring_per_bearing);
        let mut ring = vec![0.0; bearings * per];
        if !self.gene.ring || self.things.is_empty() {
            return Ok(ring);
        }
        let places: Vec<[f64; 2]> = self.things.iter().map(|t| t.place).collect();
        let gains = self.brain.gains(&places)?;
        if gains.len() != self.things.len() {
            return Err("the orienting gives one gain a place".to_string());
        }
        let mut nearest = vec![f64::INFINITY; bearings];
        for (thing, gain) in self.things.iter().zip(gains) {
            let step = round_half_even(thing.bearing / (TAU / bearings as f64)) as i64;
            let k = step.rem_euclid(bearings as i64) as usize;
            if thing.distance < nearest[k] {
                nearest[k] = thing.distance;
                let cells = &mut ring[k * per..(k + 1) * per];
                cells[..READINGS].copy_from_slice(&thing.look);
                cells[READINGS] = exp(-thing.distance);
                cells[READINGS + 1] = if thing.seen { 1.0 } else { 0.0 };
                cells[READINGS + 2] = clip(gain - 1.0, 0.0, 1.0);
            }
        }
        Ok(ring)
    }

    /// The map by kind in the body's frame: for each kind the nearest thing's bearing on
    /// fields around the body, its nearness, and whether it is in view.
    fn ring_by_kind(&self) -> Vec<f64> {
        let s = spec();
        let per = s.ring_bearing + s.ring_distance + 1;
        let mut ring = vec![0.0; s.kinds.len() * per];
        if !self.gene.ring {
            return ring;
        }
        let mut nearest = vec![f64::INFINITY; s.kinds.len()];
        for thing in &self.things {
            let k = thing.kind;
            if thing.distance < nearest[k] {
                nearest[k] = thing.distance;
                let cells = &mut ring[k * per..(k + 1) * per];
                cells[..s.ring_bearing].copy_from_slice(&around(thing.bearing, s.ring_bearing));
                cells[s.ring_bearing..s.ring_bearing + s.ring_distance].copy_from_slice(&near(thing.distance, s.ring_distance));
                cells[per - 1] = if thing.seen { 1.0 } else { 0.0 };
            }
        }
        ring
    }

    fn gaze_tuned(&self, glance: &Glance) -> Vec<f64> {
        let mut gaze = vec![0.0; GAZE_BEARING + GAZE_NEAR + GAZE_HEAD + 2];
        let head_at = GAZE_BEARING + GAZE_NEAR;
        gaze[head_at..head_at + GAZE_HEAD].copy_from_slice(&along(glance.head, GAZE_HEAD, -GAZE_HEAD_RANGE, GAZE_HEAD_RANGE));
        if let Some(thing) = glance.thing.map(|k| &self.things[k]) {
            gaze[..GAZE_BEARING].copy_from_slice(&around(thing.bearing, GAZE_BEARING));
            gaze[GAZE_BEARING..head_at].copy_from_slice(&near(thing.distance, GAZE_NEAR));
            gaze[head_at + GAZE_HEAD] = if glance.focused { 1.0 } else { 0.0 };
            gaze[head_at + GAZE_HEAD + 1] = if thing.seen { 1.0 } else { 0.0 };
        }
        gaze
    }

    /// Where the head points in the body's frame, as the room's readings stand side by side:
    /// sine and cosine of the head's turn, sine and cosine of the thing's bearing, the focus
    /// held, the head on the thing, the thing in view, its nearness.
    fn gaze_plain(&self, glance: &Glance) -> Vec<f64> {
        let head = glance.head;
        let mut gaze = vec![0.0; 8];
        gaze[0] = 0.5 + 0.5 * sin(head);
        gaze[1] = 0.5 + 0.5 * cos(head);
        if let Some(thing) = glance.thing.map(|k| &self.things[k]) {
            gaze[2] = 0.5 + 0.5 * sin(thing.bearing);
            gaze[3] = 0.5 + 0.5 * cos(thing.bearing);
            // a thing a wanted kind drew the eyes to is held in full
            gaze[4] = match (self.sought, glance.focused, self.brain.focus()) {
                (true, _, _) => 1.0,
                (false, true, Some(focus)) => (focus.held as f64 / HELD_FULL).min(1.0),
                _ => 0.0,
            };
            gaze[5] = if wrap(thing.bearing - head).abs() < HEAD_ON { 1.0 } else { 0.0 };
            gaze[6] = if thing.seen { 1.0 } else { 0.0 };
            gaze[7] = exp(-thing.distance);
        }
        gaze
    }

    /// The thing the eyes rest on: the nearest known thing of the kind a word or a fancy
    /// wants (with the gene `search`), else the focus's thing, else the nearest thing in view
    /// straight ahead of the head. Gives the thing, whether it is the focus's or the sought one,
    /// and whether a wanted kind drew the eyes to it.
    fn attend(&self, head: f64) -> (Option<usize>, bool, bool) {
        let things = &self.things;
        if let (Some(orient), false) = (&self.orient, things.is_empty()) {
            // something sudden holds the eyes
            let near = Self::nearest(things, orient.place);
            if distance(things[near].place, orient.place) <= self.gene.near {
                return (Some(near), true, true);
            }
        }
        if let (true, Some(wanted)) = (self.gene.search, &self.recall.wanted) {
            let mut sought: Option<usize> = None;
            for (k, thing) in things.iter().enumerate() {
                if thing.kind == wanted.kind && sought.map_or(true, |s| thing.distance < things[s].distance) {
                    sought = Some(k);
                }
            }
            if sought.is_some() {
                return (sought, true, true);
            }
        }
        let (thing, focused) = self.attend_focus(head);
        (thing, focused, false)
    }

    /// The first of the things nearest a place.
    fn nearest(things: &[Thing], place: [f64; 2]) -> usize {
        let mut best = 0;
        for k in 1..things.len() {
            if distance(things[k].place, place) < distance(things[best].place, place) {
                best = k;
            }
        }
        best
    }

    /// A player's hand knocks on the floor at `place` (the map's plane, metres).
    pub fn knock(&mut self, place: [f64; 2]) {
        self.called.push(Called::Knock(place));
    }

    /// The orienting reflex (`mind.orient`): what is sudden at this moment, and the head's
    /// turn to it. The habits wear off and what holds the head counts down whatever the gene.
    fn sudden(&mut self, sensed: &Sensed, at: [f64; 2]) {
        let called = std::mem::take(&mut self.called);
        self.oriented = None;
        for seen in &sensed.seen {
            self.seen_at.insert(seen.id, seen.place);
        }
        let rule = &spec().orient;
        self.habit.retain(|_, habit| {
            *habit *= rule.fade;
            *habit >= 0.01
        });
        if let Some(orient) = &mut self.orient {
            orient.left -= 1;
            if orient.left <= 0 {
                self.orient = None;
            }
        }
        if !self.gene.orient {
            return;
        }
        let mut sources: Vec<(String, String, Option<[f64; 2]>)> = Vec::new();
        for (name, id) in &sensed.sounds {
            if let (true, Some(place)) = (rule.events.contains(name), self.seen_at.get(id)) {
                if distance(*place, at) > rule.own {
                    sources.push((format!("{name}:{id}"), name.clone(), Some(*place)));
                }
            }
        }
        let hand = spec().kind("hand");
        for call in called {
            match call {
                Called::Word => {
                    let mut nearest: Option<usize> = None;
                    for (k, thing) in self.things.iter().enumerate() {
                        if thing.kind == hand && nearest.map_or(true, |n| thing.distance < self.things[n].distance) {
                            nearest = Some(k);
                        }
                    }
                    if let Some(k) = nearest {
                        sources.push(("word".to_string(), "word".to_string(), Some(self.things[k].place)));
                    }
                }
                Called::Knock(place) => sources.push(("knock".to_string(), "knock".to_string(), Some(place))),
            }
        }
        if let (Some(focus), true, false) = (self.brain.focus(), self.brain.focus_turned(), self.things.is_empty()) {
            let new = Self::nearest(&self.things, focus.place);
            if distance(self.things[new].place, focus.place) <= self.gene.near {
                sources.push((format!("new:{}", self.things[new].kind), "new".to_string(), None));
            }
        }
        for (key, why, place) in sources {
            let habit = self.habit.get(&key).copied().unwrap_or(0.0);
            self.habit.insert(key, habit + 1.0);
            if 1.0 / (1.0 + habit) < rule.least {
                continue;
            }
            self.oriented = Some(why.clone());
            if let Some(place) = place {
                self.orient = Some(Orient { place, left: rule.hold, why });
            }
        }
    }

    /// The bearing of a place from the body, as the map's things have it.
    fn bearing(&self, place: [f64; 2], at: [f64; 2], heading: f64) -> f64 {
        let to = [place[0] - at[0], place[1] - at[1]];
        if distance(place, at) < 1e-9 {
            return 0.0;
        }
        self.handed * wrap(atan2(to[1], to[0]) - heading)
    }

    /// The thing the eyes rest on with no kind wanted: the focus's thing, else the nearest
    /// thing in view straight ahead of the head.
    pub fn attend_focus(&self, head: f64) -> (Option<usize>, bool) {
        let things = &self.things;
        if let (Some(focus), false) = (self.brain.focus(), things.is_empty()) {
            let mut best = 0;
            for k in 1..things.len() {
                if distance(things[k].place, focus.place) < distance(things[best].place, focus.place) {
                    best = k;
                }
            }
            if distance(things[best].place, focus.place) <= self.gene.near {
                return (Some(best), true);
            }
        }
        let mut ahead: Option<usize> = None;
        for (k, thing) in things.iter().enumerate() {
            if thing.seen
                && wrap(thing.bearing - head).abs() <= self.gene.ahead
                && ahead.map_or(true, |a| thing.distance < things[a].distance)
            {
                ahead = Some(k);
            }
        }
        (ahead, false)
    }

    /// The curiosity of a moment: for each thing the map holds, the map's surprise at its
    /// cells (cut at `FULL_SURPRISE`, as a share of it) times the taste for its kind, summed,
    /// times the gene `curiosity`, at most `curiosity_cap`.
    fn curiosity(&self) -> f64 {
        let Some(last) = self.brain.map_surprise() else {
            return 0.0;
        };
        if self.things.is_empty() {
            return 0.0;
        }
        let mut shares = Vec::with_capacity(self.things.len());
        for thing in &self.things {
            let mut most = f64::NEG_INFINITY;
            for cell in &thing.cells {
                most = most.max(last[*cell]);
            }
            shares.push(most.min(FULL_SURPRISE) / FULL_SURPRISE * self.taste[thing.kind]);
        }
        self.gene.curiosity_cap.min(self.gene.curiosity * py_sum(&shares))
    }

    fn fill_ring(&self, _: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        if self.tuned {
            Ok(self.ring_by_kind())
        } else {
            self.ring_by_bearing()
        }
    }

    fn fill_eyes(&self, _: &Sensed, glance: &Glance) -> Answer<Vec<f64>> {
        Ok(match glance.thing {
            None => vec![0.0; READINGS * spec().look_cells],
            Some(k) => look_rows(&self.things[k].look).concat(),
        })
    }

    fn fill_gaze(&self, _: &Sensed, glance: &Glance) -> Answer<Vec<f64>> {
        Ok(if self.tuned { self.gaze_tuned(glance) } else { self.gaze_plain(glance) })
    }

    fn fill_rays(&self, sensed: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        Ok(if self.tuned { rays_tuned(&sensed.rays) } else { sensed.rays.to_vec() })
    }

    fn fill_touch(&self, sensed: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        Ok(sensed.touch.to_vec())
    }

    fn fill_body(&self, sensed: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        Ok(if self.tuned { body_tuned(&sensed.body) } else { sensed.body.to_vec() })
    }

    fn fill_needs(&self, sensed: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        Ok(sensed.needs.to_vec())
    }

    fn fill_since(&self, sensed: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        Ok(sensed.since.to_vec())
    }

    fn fill_ear(&self, _: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        Ok(self.ear())
    }

    /// Mood and trust, each on its bell-shaped fields.
    fn fill_heart(&self, _: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        let mut heart = bells(self.mood, &UNIT_CENTRES, UNIT_WIDTH);
        heart.extend(bells(self.trust, &UNIT_CENTRES, UNIT_WIDTH));
        Ok(heart)
    }

    fn fill_recall(&self, _: &Sensed, _: &Glance) -> Answer<Vec<f64>> {
        Ok(self.recall.read(&self.repertoire.depth))
    }

    // -- one moment

    /// One moment of the life: `sense`, then `decide`.
    pub fn moment(&mut self, sensed: &Sensed) -> Answer<Vec<i64>> {
        self.sense(sensed)?;
        self.decide()
    }

    /// Another room: the map is emptied and keeps what it learned. `handed` is the new room's.
    pub fn move_room(&mut self, handed: f64) -> Answer<()> {
        self.handed = handed;
        self.brain.map_reset()?;
        self.heard = None;
        self.things = Vec::new();
        self.recall.forget();
        if self.recall.quirk_on {
            self.recall.quirk.forget(&self.recall.rule);
        }
        self.hand_at = None;
        self.pointed = None;
        self.toy = None;
        self.seen_at.clear();
        self.habit.clear();
        self.orient = None;
        self.called.clear();
        Ok(())
    }

    /// The first half of a moment: the eye's reports reach the map, and the moment's
    /// observation and pay are made. `now` holds them, with the bearing the head is told to
    /// turn to and the curiosity pay the room is told of.
    pub fn sense(&mut self, sensed: &Sensed) -> Answer<()> {
        let (at, heading) = Self::pose(&sensed.body);
        let reports: Vec<Report> = sensed
            .seen
            .iter()
            .map(|s| Report { kind: s.kind, place: s.place, look: look_rows(&s.look) })
            .collect();
        self.brain.map_moment(&reports, &sensed.lit)?;
        self.things = self.read_map(at, heading, &sensed.seen)?;
        self.sudden(sensed, at);
        let (thing, focused, sought) = self.attend(sensed.head);
        self.attended = (thing, focused);
        self.sought = sought;
        self.watch_toy();
        // what the hand showed is kept for the words that come a little after it
        match (self.shown(), self.pointed) {
            (Some(shown), _) => self.pointed = Some((shown, 0)),
            (None, Some((kind, since))) => {
                let since = since + 1;
                self.pointed = (since <= spec().recall.name_before).then_some((kind, since));
            }
            (None, None) => {}
        }
        let head_to = match (&self.orient, focused, thing) {
            (Some(orient), _, _) => self.bearing(orient.place, at, heading),
            (None, true, Some(k)) => self.things[k].bearing,
            _ => 0.0,
        };
        // what is new takes boredom away, and that fall is paid as a meal is by hunger
        let fall = sensed.raw_needs[BOREDOM].min(self.gene.curiosity_relief * self.curiosity());
        let mut pay = Pay {
            meal: sensed.pay.meal,
            treat: sensed.pay.treat,
            stroke: sensed.pay.stroke,
            sleep: sensed.pay.sleep,
            hit: sensed.pay.hit,
            curiosity: 4.0 * fall,
            fright: None,
        };
        if self.heart(sensed, at, pay.total()) {
            pay.fright = Some(spec().fright.pay);
        }
        let s = spec();
        let delight = pay.curiosity >= s.quirk.delight;
        if delight {
            self.like(s.liking.delight, s.liking.most);
        }
        if self.gene.liking {
            // a liking that is not kept up passes
            for (born, kind) in self.traits.taste.iter().zip(&s.traits.tasted) {
                self.taste[*kind] += s.liking.back * (born - self.taste[*kind]);
            }
        }
        if self.recall.quirk_on {
            let worded = self.recall.window.is_some();
            if delight && !worded {
                let (toy, far) = self.toy_now();
                self.recall.quirk.delight(toy, far, &self.recall.past, &self.recall.rule);
            }
            let (kind, far) = self.rested();
            self.recall.quirk.see(kind, far, worded, &self.recall.rule);
        }
        self.fancy(sensed);
        let total = pay.total();
        let taught = match self.gene.taught_by {
            TaughtBy::All => total,
            TaughtBy::Player => pay.players(),
        };
        let arrive = spec().recall.arrive;
        self.reached = match &self.recall.wanted {
            Some(wanted) => self.things.iter().any(|t| t.kind == wanted.kind && t.distance <= arrive),
            None => false,
        };
        let glance = Glance { thing, focused, head: sensed.head };
        let mut observation = Observation::new();
        for (name, width) in self.table.order.iter().zip(&self.table.widths) {
            let fill = Self::FILLS
                .iter()
                .find(|(filled, _)| *filled == name.as_str())
                .map(|(_, fill)| fill)
                .ok_or_else(|| format!("the mind fills no sense named {name}"))?;
            let row = fill(self, sensed, &glance)?;
            if row.len() != *width {
                return Err(format!("the sense {name} is {} values wide, the contract says {width}", row.len()));
            }
            // a brain takes the senses it was composed on
            if self.brain.has_sense(name) {
                observation.set(name.as_str(), row);
            }
        }
        if let Some(saying) = &self.saying {
            observation.set("voice", saying.clone());
        }
        let asleep = sensed.events.contains(&Event::Slept) || (self.asleep_for > 0 && sensed.body[5] > 0.5);
        self.asleep_for = if asleep { self.asleep_for + 1 } else { 0 };
        self.lying = sensed.body[5] > 0.5;
        // a rest teaches through the consolidation: with none of it a life holds no rest
        let every = match self.gene.consolidation {
            Some(consolidation) if consolidation > 0.0 => self.gene.rest_every,
            None => self.gene.rest_every,
            Some(_) => 0,
        };
        let rest = every > 0 && asleep && self.asleep_for % every == 1;
        self.now = Some(Moment { observation, pay, total, taught, rest, thing, focused, at, heading, head_to });
        Ok(())
    }

    /// The bearing the head is told to turn to at this moment (`room.set_head`).
    pub fn head_to(&self) -> f64 {
        self.now.as_ref().map_or(0.0, |now| now.head_to)
    }

    /// The curiosity pay of this moment, which the room is told of (`room.curiosity`): the
    /// room takes a quarter of it from boredom.
    pub fn curiosity_pay(&self) -> f64 {
        self.now.as_ref().map_or(0.0, |now| now.pay.curiosity)
    }

    /// The second half: the brain lives the moment, acts and learns from its pay. Gives the
    /// six answers for the body. `own` holds the brain's own answers, which a body stopped by
    /// a fright does not take in its drive, its hop and its mouth.
    pub fn decide(&mut self) -> Answer<Vec<i64>> {
        let now = self.now.clone().ok_or_else(|| "decide follows sense".to_string())?;
        self.heat()?;
        self.sleep_calm(self.lying)?;
        let own = self.brain.live(&now.observation, if self.pending { Some(now.taught) } else { None }, now.rest)?;
        if own.len() != SLOTS {
            return Err(format!("the brain gave {} answers for {SLOTS} slots", own.len()));
        }
        for (slot, (answer, width)) in own.iter().zip(&spec().slots).enumerate() {
            if *answer < 0 || *answer >= *width as i64 {
                return Err(format!("the brain gave the answer {answer} for the slot {slot}, which has {width} answers"));
            }
        }
        self.pending = true;
        self.own = own.clone();
        let mut answers = own;
        if self.startled > 0 {
            // a fright stops the body: it stays and lets go of what it holds
            let s = spec();
            self.startled -= 1;
            answers[s.drive_slot] = s.stay;
            answers[s.hop_slot] = 0;
            answers[s.mouth_slot] = s.let_go;
        }
        self.said = None;
        if self.uttering > 0 {
            self.uttering -= 1;
            if self.uttering == 0 {
                self.saying = None;
                self.quiet = self.gene.voice_gap;
            }
        } else if self.quiet > 0 {
            self.quiet -= 1;
        } else if answers[spec().voice_slot] == spec().speak {
            let (code, what) = self.utter(&now.observation)?;
            if let Some(code) = code {
                self.saying = Some(code);
                self.uttering = self.gene.voice_hold;
                self.said = what;
            }
        }
        if let Some((_, age)) = &mut self.heard {
            *age += 1;
            if *age >= self.gene.ear_hold + self.gene.ear_echo {
                self.heard = None;
            }
        }
        let mut given: Answers = [0; SLOTS];
        given.copy_from_slice(&answers);
        self.recall.moment(&given, self.reached, self.said.is_some());
        if self.recall.quirk_on {
            if let Some(row) = self.recall.past.last().copied() {
                self.recall.quirk.moment(row, &self.recall.rule);
            }
        }
        let quirk = self.recall.quirk_on.then(|| {
            let held = &self.recall.quirk;
            QuirkView { kind: held.shown(self.recall.rule.show).0, event: held.event, at: held.event.and(held.at) }
        });
        self.view = View {
            focus: self.brain.focus(),
            attended: now.thing.map(|k| self.things[k].kind),
            pay: now.pay,
            total: now.total,
            answers: answers.clone(),
            said: self.said,
            mood: self.mood,
            trust: self.trust,
            fright: now.pay.fright.is_some(),
            recall: self.recall.shown(),
            event: self.recall.event,
            quirk,
            shown: match self.pointed {
                Some((kind, 0)) => Some(kind),
                _ => None,
            },
            fancied: self.fancied,
            orient: self.oriented.clone(),
            resting: now.rest,
            at: now.at,
            heading: now.heading,
        };
        self.recall.event = None;
        self.recall.quirk.event = None;
        self.moments += 1;
        Ok(answers)
    }
}
