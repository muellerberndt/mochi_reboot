//! The round trip: an ear code said by a Mochi voice and heard again by the ear.
//!
//!     cargo run --release --example roundtrip
//!
//! Codes: 50 random smooth codes, and the codes of 30 made-up words said by the player's voice.
//! Voices: seeds 1 to 10. Each code is said by each voice, the sound is heard by the ear, and the
//! cosine between the code that went in and the code that came back is taken. Two ways of
//! hearing are measured: the whole clip as one utterance (`hear`), and the clip pushed through a
//! new streaming ear that cuts it (`Ear::push`, then `flush`). The run fails (exit status 1)
//! when the mean cosine of either way of hearing over all codes and voices is below 0.8. The
//! Cadence library's bound records take two sounds at a cosine of 0.8 or more for one sound, so
//! the count of round trips at 0.8 or above is printed beside the mean and the worst.
//!
//! `-- quick` runs a fifth of the codes and four voices, for a look while developing. `-- thin`
//! measures the same voices at thinness 1 (`Voice::thin`), and `name=value` sets one value of
//! the tuning (`dynamic`, `noise_fill`, `width`, `rounds`, `step`).

use mochi_voice::ear::{code, cosine, hear, Ear, FRAMES, WIDTH};
use mochi_voice::mel::BANDS;
use mochi_voice::rng::Rng;
use mochi_voice::speak::{speak_syllables, Speaker};
use mochi_voice::voice::{hear_own, render, Tuning, Voice, RATE};
use mochi_voice::words::word_of;

/// A random smooth code: white noise over 16 frames and 13 bands, averaged twice with its
/// neighbours along both axes, scaled to a spread of 2.5 nats, then floored, centred and scaled
/// as the ear codes an utterance.
fn smooth_code(rng: &mut Rng) -> [f32; WIDTH] {
    let mut x = [[0.0f64; BANDS]; FRAMES];
    for row in x.iter_mut() {
        for v in row.iter_mut() {
            *v = rng.noise();
        }
    }
    for _ in 0..2 {
        let old = x;
        for i in 0..FRAMES {
            for b in 0..BANDS {
                let (i0, i1) = (i.saturating_sub(1), (i + 1).min(FRAMES - 1));
                let (b0, b1) = (b.saturating_sub(1), (b + 1).min(BANDS - 1));
                x[i][b] = 0.25 * (old[i0][b] + old[i1][b] + old[i][b0] + old[i][b1]) * 0.5 + 0.5 * old[i][b];
            }
        }
    }
    let mean = x.iter().flatten().sum::<f64>() / WIDTH as f64;
    let spread = (x.iter().flatten().map(|v| (v - mean) * (v - mean)).sum::<f64>() / WIDTH as f64).sqrt();
    for v in x.iter_mut().flatten() {
        *v = (*v - mean) / spread * 2.5;
    }
    let exact = code(&x);
    let mut out = [0.0f32; WIDTH];
    for (o, v) in out.iter_mut().zip(exact) {
        *o = v as f32;
    }
    out
}

struct Tally {
    sum: f64,
    worst: f64,
    n: usize,
    one: usize,
}

impl Tally {
    fn new() -> Tally {
        Tally { sum: 0.0, worst: 1.0, n: 0, one: 0 }
    }
    fn add(&mut self, v: f64) {
        self.sum += v;
        self.worst = self.worst.min(v);
        self.n += 1;
        self.one += usize::from(v >= 0.8);
    }
    fn mean(&self) -> f64 {
        self.sum / self.n.max(1) as f64
    }
}

fn main() {
    let quick = std::env::args().any(|a| a == "quick");
    let thin = if std::env::args().any(|a| a == "thin") { 1.0 } else { 0.0 };
    let mut tuning = Tuning::default();
    for arg in std::env::args() {
        if let Some((name, value)) = arg.split_once('=') {
            let v: f64 = value.parse().expect("a number after =");
            match name {
                "dynamic" => tuning.dynamic = v,
                "noise_fill" => tuning.noise_fill = v,
                "width" => tuning.width = v,
                "rounds" => tuning.rounds = v as usize,
                "step" => tuning.step = v,
                _ => panic!("no tuning value named {name}"),
            }
        }
    }
    let (randoms, spoken, seeds) = if quick { (10, 6u32, 4u32) } else { (50, 30, 10) };
    let mut rng = Rng::new(2024);
    let random: Vec<[f32; WIDTH]> = (0..randoms).map(|_| smooth_code(&mut rng)).collect();
    let words: Vec<[f32; WIDTH]> = (0..spoken)
        .map(|i| {
            let sound = speak_syllables(&word_of(1000 + i), &Speaker::player());
            hear(&sound, RATE as f64).expect("a word has sound").code
        })
        .collect();
    let voices: Vec<Voice> = (1..=seeds).map(|seed| Voice { thin, ..Voice::from_seed(seed) }).collect();

    println!("voice  pitch range breath vib-rate vib-depth formant speed |  random: whole  cut  |  words: whole  cut");
    let mut all = [Tally::new(), Tally::new(), Tally::new(), Tally::new()];
    let mut lost = 0usize;
    let mut pulse = [0.0f64; 2];
    let mut own_ear = [Tally::new(), Tally::new()];
    let mut own = 0usize;
    for (v, voice) in voices.iter().enumerate() {
        let mut here = [Tally::new(), Tally::new(), Tally::new(), Tally::new()];
        for (set, codes) in [&random, &words].iter().enumerate() {
            for c in codes.iter() {
                let rendering = render(c, voice, &tuning);
                pulse[set] += rendering.voiced;
                let sound = rendering.samples;
                let back = hear(&sound, RATE as f64);
                let whole = back.as_ref().map_or(0.0, |u| cosine(c, &u.code));
                own_ear[set].add(hear_own(&sound, RATE as f64, voice).map_or(0.0, |u| cosine(c, &u.code)));
                if set == 1 {
                    // is the word it said the nearest of the words to what it heard?
                    if let Some(u) = &back {
                        let near = |k: &[f32; WIDTH]| cosine(k, &u.code);
                        let best = words.iter().max_by(|a, b| near(a).total_cmp(&near(b))).unwrap();
                        own += usize::from(std::ptr::eq(best, c));
                    }
                }
                let mut ear = Ear::new(RATE as f64);
                let mut heard = ear.push(&sound);
                heard.extend(ear.flush());
                if heard.len() != 1 {
                    lost += 1;
                }
                // the longest utterance the cutter gave
                let cut = heard.iter().max_by_key(|u| u.frames).map_or(0.0, |u| cosine(c, &u.code));
                for (k, value) in [(2 * set, whole), (2 * set + 1, cut)] {
                    here[k].add(value);
                    all[k].add(value);
                }
            }
        }
        let p = voice.params();
        println!(
            "{:5}  {:5.0} {:5.2} {:6.2} {:8.2} {:9.2} {:7.3} {:5.2} |  {:.3}/{:.3}  {:.3}/{:.3}  |  {:.3}/{:.3}  {:.3}/{:.3}",
            v + 1, p[0], p[1], p[2], p[3], p[4], p[5], p[6],
            here[0].mean(), here[0].worst, here[1].mean(), here[1].worst,
            here[2].mean(), here[2].worst, here[3].mean(), here[3].worst
        );
    }
    println!("(each cell: mean/worst cosine)");

    // the formant shift from end to end, the other parameters in the middle of their ranges
    for formant in [0.9f32, 1.0, 1.1, 1.15, 1.2, 1.25] {
        let voice = Voice { thin, ..Voice::from_params(&[380.0, 3.5, 0.2, 7.0, 0.3, formant, 1.0]) };
        let mut ends = [Tally::new(), Tally::new()];
        for (set, codes) in [&random, &words].iter().enumerate() {
            for c in codes.iter() {
                let sound = render(c, &voice, &tuning).samples;
                ends[set].add(hear(&sound, RATE as f64).map_or(0.0, |u| cosine(c, &u.code)));
            }
        }
        println!(
            "a voice with formant {:.2}: random codes {:.3}/{:.3}, word codes {:.3}/{:.3}",
            formant, ends[0].mean(), ends[0].worst, ends[1].mean(), ends[1].worst
        );
    }
    let names = ["random codes, whole clip", "random codes, cut by the ear", "word codes, whole clip", "word codes, cut by the ear"];
    for (name, t) in names.iter().zip(&all) {
        println!("{:30} mean {:.3}  worst {:.3}  at 0.8 or above: {} of {}", name, t.mean(), t.worst, t.one, t.n);
    }
    let whole = (all[0].sum + all[2].sum) / (all[0].n + all[2].n) as f64;
    let cut = (all[1].sum + all[3].sum) / (all[1].n + all[3].n) as f64;
    println!("all codes, whole clip: mean {:.3}  worst {:.3}", whole, all[0].worst.min(all[2].worst));
    println!("all codes, cut by the ear: mean {:.3}  worst {:.3}", cut, all[1].worst.min(all[3].worst));
    println!("clips the cutter did not give back as exactly one utterance: {lost}");
    for (name, t) in ["random codes", "word codes"].iter().zip(&own_ear) {
        println!("{name}, heard by the voice's own ear (hear_own): mean {:.3}  worst {:.3}  at 0.8 or above: {} of {}", t.mean(), t.worst, t.one, t.n);
    }
    println!("a word said by a Mochi voice is heard nearest to its own code among the {} words: {own} of {}", words.len(), all[2].n);
    println!(
        "the pulse train's share of the sound's energy (the rest is noise): random codes {:.2}, word codes {:.2}",
        pulse[0] / all[0].n as f64,
        pulse[1] / all[2].n as f64
    );
    if whole < 0.8 || cut < 0.8 {
        println!("FAIL: the mean round-trip cosine is below 0.8");
        std::process::exit(1);
    }
    println!("PASS");
}
