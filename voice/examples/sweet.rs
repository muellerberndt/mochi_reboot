//! The sweet voice against the vocoder it replaced: how often a word a Mochi says back is heard
//! as that word, and listening samples of both.
//!
//!     cargo run --release --example sweet -- <out_dir> [voices]
//!
//! Fifteen words are said in the player's voice and heard by the ear; their codes make the
//! table. Each code is said back by the voices of seeds 1 to `voices` (12 where none is given),
//! once in the sweet voice (`Tuning::default()`, voices from `LIMITS`) and once in the vocoder
//! (`Tuning::vocoder()`, voices from `VOCODER_LIMITS`). The sound said back is heard by the
//! ear every other sound is heard with (`ear::hear`) and by the voice's own ear (`hear_own`).
//! A word said back counts as heard when the code heard is nearer, by cosine, to its own word's
//! code than to any other word's. The pulse train's share of the energy and the length of the
//! words are printed beside.
//!
//! Five of the words, and three made-up codes like a Mochi's babble, are written as 16-bit mono
//! WAV files at 24 kHz into `<out_dir>` for the voices of seeds 1 to 6 in both tunings, with an
//! `index.html` that plays them side by side.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use mochi_voice::ear::{cosine, hear, WIDTH};
use mochi_voice::rng::Rng;
use mochi_voice::speak::{speak_word, Speaker};
use mochi_voice::voice::{hear_own, render, Rendering, Tuning, Voice, RATE, VOCODER_LIMITS};

const WORDS: [&str; 15] = [
    "radio", "mochi", "booboo", "ball", "bell", "lamp", "kipo", "takiki", "sumo", "rochi", "ba", "po", "good",
    "nono", "yumyum",
];
const LISTEN: [&str; 5] = ["radio", "mochi", "booboo", "kipo", "takiki"];

fn write_wav(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let mut out = BufWriter::new(File::create(path)?);
    let bytes = samples.len() as u32 * 2;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?;
    out.write_all(&(RATE as u32).to_le_bytes())?;
    out.write_all(&(RATE as u32 * 2).to_le_bytes())?;
    out.write_all(&2u16.to_le_bytes())?;
    out.write_all(&16u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;
    for &s in samples {
        out.write_all(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())?;
    }
    out.flush()
}

/// A made-up code: band levels that wander smoothly over the frames, centred and of unit length
/// as the ear's codes are.
fn babble(seed: u32) -> Vec<f32> {
    let mut rng = Rng::new(seed);
    let (frames, bands) = (16, 13);
    let mut level = vec![0.0f64; bands];
    let mut out = Vec::with_capacity(WIDTH);
    for _ in 0..frames {
        for v in level.iter_mut() {
            *v = 0.7 * *v + rng.noise();
        }
        out.extend(level.iter().map(|&v| v as f32));
    }
    let mean = out.iter().sum::<f32>() / out.len() as f32;
    out.iter_mut().for_each(|v| *v -= mean);
    let size = out.iter().map(|v| v * v).sum::<f32>().sqrt();
    out.iter().map(|v| v / size).collect()
}

/// Whether the code heard is nearest to word `w`'s code in the table.
fn heard_as(table: &[Vec<f32>], heard: &[f32], w: usize) -> bool {
    let best = (0..table.len())
        .max_by(|&a, &b| cosine(&table[a], heard).total_cmp(&cosine(&table[b], heard)))
        .unwrap();
    best == w
}

struct Tally {
    heard: usize,
    own_heard: usize,
    cosine: f64,
    voiced: f64,
    seconds: f64,
    n: usize,
}

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| {
        eprintln!("usage: sweet <out_dir> [voices]");
        std::process::exit(2);
    });
    let voices: u32 = args.next().and_then(|v| v.parse().ok()).unwrap_or(12);
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir)?;

    let player: Vec<Vec<f32>> = WORDS.iter().map(|w| speak_word(w, &Speaker::player())).collect();
    let table: Vec<Vec<f32>> =
        player.iter().map(|s| hear(s, RATE as f64).expect("a word has sound").code.to_vec()).collect();

    let tunings = [("sweet", Tuning::default()), ("vocoder", Tuning::vocoder())];
    let voice_of = |tag: &str, seed: u32| if tag == "sweet" { Voice::from_seed(seed) } else { Voice::from_seed_within(seed, &VOCODER_LIMITS) };
    for (tag, tuning) in &tunings {
        let mut t = Tally { heard: 0, own_heard: 0, cosine: 0.0, voiced: 0.0, seconds: 0.0, n: 0 };
        for seed in 1..=voices {
            let voice = voice_of(tag, seed);
            for (w, code) in table.iter().enumerate() {
                let back: Rendering = render(code, &voice, tuning);
                let heard = hear(&back.samples, RATE as f64).map(|u| u.code.to_vec()).unwrap_or_else(|| vec![0.0; WIDTH]);
                let own = hear_own(&back.samples, RATE as f64, &voice).map(|u| u.code.to_vec()).unwrap_or_else(|| vec![0.0; WIDTH]);
                t.heard += heard_as(&table, &heard, w) as usize;
                t.own_heard += heard_as(&table, &own, w) as usize;
                t.cosine += cosine(code, &heard);
                t.voiced += back.voiced;
                t.seconds += back.samples.len() as f64 / RATE as f64;
                t.n += 1;
            }
        }
        let n = t.n as f64;
        println!(
            "{tag:8} {} words said back by {voices} voices: heard as their word {:.1} % (by its own ear {:.1} %), cosine to the word {:.3}, pulse train {:.0} % of the energy, {:.2} s a word",
            WORDS.len(),
            100.0 * t.heard as f64 / n,
            100.0 * t.own_heard as f64 / n,
            t.cosine / n,
            100.0 * t.voiced / n,
            t.seconds / n,
        );
    }

    // listening samples
    let mut rows = String::new();
    let mut said: Vec<(String, Vec<f32>)> = LISTEN
        .iter()
        .map(|w| (w.to_string(), table[WORDS.iter().position(|x| x == w).unwrap()].clone()))
        .collect();
    for i in 1..=3u32 {
        said.push((format!("babble {i}"), babble(100 + i)));
    }
    for (name, code) in &said {
        let file = name.replace(' ', "-");
        let mut cells = String::new();
        if let Some(w) = WORDS.iter().position(|x| x == name) {
            let player_file = format!("{file}-player.wav");
            write_wav(&dir.join(&player_file), &player[w])?;
            cells.push_str(&format!("<td><audio controls src=\"{player_file}\"></audio></td>"));
        } else {
            cells.push_str("<td>made up</td>");
        }
        for seed in 1..=6u32 {
            for (tag, tuning) in &tunings {
                let back = render(code, &voice_of(tag, seed), tuning);
                let f = format!("{file}-{tag}-{seed}.wav");
                write_wav(&dir.join(&f), &back.samples)?;
                cells.push_str(&format!("<td class=\"{tag}\"><audio controls src=\"{f}\"></audio></td>"));
            }
        }
        rows.push_str(&format!("<tr><th>{name}</th>{cells}</tr>\n"));
    }
    let mut head = String::from("<tr><th>word</th><th>player</th>");
    for seed in 1..=6 {
        head.push_str(&format!("<th class=\"sweet\">Mochi {seed}<br>sweet</th><th class=\"vocoder\">Mochi {seed}<br>before</th>"));
    }
    head.push_str("</tr>");
    let page = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Mochi voices: sweet and before</title>\
         <style>body{{font-family:system-ui,sans-serif;margin:24px;background:#fdf6ef}}table{{border-collapse:collapse}}\
         td,th{{padding:4px 6px;border-bottom:1px solid #eadfd3;font-size:13px}}audio{{width:120px;height:28px}}\
         .sweet{{background:#fff1e6}}.vocoder{{background:#eef0f3}}</style></head><body>\
         <h1>Mochi voices</h1><p>Each word as the player says it, then said back by six Mochi voices: \
         the sweet voice (orange) and the voice before it (grey). The babble rows are made-up codes, \
         like the sounds a Mochi makes before it knows a word.</p><table>{head}\n{rows}</table></body></html>"
    );
    std::fs::write(dir.join("index.html"), page)?;
    println!("listening samples and index.html in {}", dir.display());
    Ok(())
}
