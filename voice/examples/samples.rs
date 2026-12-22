//! Listening samples: three made-up words in the player's voice, and each said back by three
//! Mochi voices through the whole loop (the word's sound, the ear's code of it, the vocoder).
//!
//!     cargo run --release --example samples -- <out_dir>
//!
//! Writes 16-bit mono WAV files at 24 kHz into `<out_dir>` and prints what each holds. Each
//! Mochi file comes twice: in the voice of its seed, and in that voice at thinness 1
//! (`Voice::thin`, less noise below the voice's pitch) under a name that ends in `-thin`.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use mochi_voice::ear::{cosine, hear};
use mochi_voice::speak::{speak_syllables, Speaker};
use mochi_voice::voice::{render, Tuning, Voice, RATE};
use mochi_voice::words::{spell, word_of};

fn write_wav(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let mut out = BufWriter::new(File::create(path)?);
    let bytes = samples.len() as u32 * 2;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?; // PCM
    out.write_all(&1u16.to_le_bytes())?; // one channel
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

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: samples <out_dir>");
        std::process::exit(2);
    });
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir)?;
    let voices = [3u32, 6, 9];
    // three words of two, three and four syllables
    let mut words: Vec<Vec<u8>> = Vec::new();
    let mut seed = 1u32;
    while words.len() < 3 {
        let w = word_of(seed);
        seed += 1;
        if w.len() == words.len() + 2 {
            words.push(w);
        }
    }
    for (i, word) in words.iter().enumerate() {
        let text = spell(word);
        let file = text.replace('!', "q"); // the click, in a letter that a shell leaves alone
        let sound = speak_syllables(word, &Speaker::player());
        let name = format!("{}-{}-player.wav", i + 1, file);
        write_wav(&dir.join(&name), &sound)?;
        println!("{name}: \"{text}\" in the player's voice, {:.2} s", sound.len() as f64 / RATE as f64);
        let heard = hear(&sound, RATE as f64).expect("a word has sound");
        for seed in voices {
            for (tag, thin) in [("", 0.0), ("-thin", 1.0)] {
                let voice = Voice { thin, ..Voice::from_seed(seed) };
                let back = render(&heard.code, &voice, &Tuning::default());
                let again = hear(&back.samples, RATE as f64).map_or(0.0, |u| cosine(&heard.code, &u.code));
                let name = format!("{}-{}-mochi-{}{}.wav", i + 1, file, seed, tag);
                write_wav(&dir.join(&name), &back.samples)?;
                println!(
                    "{name}: said back by the voice of seed {seed} (pitch {:.0} Hz, formant {:.2}, breath {:.2}, speed {:.2}), {:.2} s, round-trip cosine {:.3}, pulse train {:.0} % of the energy",
                    voice.pitch,
                    voice.formant,
                    voice.breath,
                    voice.speed,
                    back.samples.len() as f64 / RATE as f64,
                    again,
                    100.0 * back.voiced
                );
            }
        }
    }
    Ok(())
}
