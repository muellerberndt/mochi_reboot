//! A word heard in a room against the same word heard clean.
//!
//! Five words in the player voice are put into white noise at three levels and pushed through a
//! streaming ear in chunks of 128 samples. The table gives the cosine between the code the ear
//! cut in the room and the code of the clean clip, with the frames of both. The last column gives
//! the same cosine for the word's frames with 8 frames of the room kept before them and 6 after,
//! which is what the parrot's cutter kept. The check passes when every word is heard as one
//! utterance in every room and its code is nearer to its own clean code than to the clean code of
//! any other of the five words.
//!
//! `cargo run --release --example room`

use mochi_voice::ear::{code, cosine, hear, Ear, WIDTH};
use mochi_voice::mel::{log_mel, HOP};
use mochi_voice::resample::resample;
use mochi_voice::rng::Rng;
use mochi_voice::speak::{speak_word, Speaker, RATE};

const WORDS: [&str; 5] = ["bamiso", "tolu", "shikesa", "fu", "!irro"];
/// The room's noise as the standard deviation of its samples; the word's peak is 0.4.
const ROOMS: [f32; 3] = [0.0002, 0.002, 0.01];

fn main() {
    let lead = 5 * RATE as usize;
    let words: Vec<Vec<f32>> = WORDS.iter().map(|text| speak_word(text, &Speaker::player())).collect();
    let clean: Vec<_> = words.iter().map(|w| hear(w, RATE).expect("a spoken word holds sound")).collect();
    let (mut lowest, mut other, mut nearest, mut cut) = (1.0f64, 0.0f64, 0, 0);
    println!("word      room 0.0002      room 0.002       room 0.01        room 0.002 with 14 room frames kept");
    for (w, text) in WORDS.iter().enumerate() {
        print!("{text:<9}");
        let mut padded = 0.0;
        for (r, &size) in ROOMS.iter().enumerate() {
            let mut rng = Rng::new(3);
            let mut stream: Vec<f32> = (0..lead + words[w].len() + RATE as usize).map(|_| size * rng.noise() as f32).collect();
            for (i, &s) in words[w].iter().enumerate() {
                stream[lead + i] += 0.5 * s;
            }
            let mut ear = Ear::new(RATE);
            let mut heard = Vec::new();
            for chunk in stream.chunks(128) {
                heard.extend(ear.push(chunk));
            }
            if heard.len() == 1 {
                cut += 1;
                let own = cosine(&heard[0].code, &clean[w].code);
                let others = (0..WORDS.len()).filter(|&o| o != w).map(|o| cosine(&heard[0].code, &clean[o].code)).fold(0.0, f64::max);
                lowest = lowest.min(own);
                other = other.max(others);
                nearest += (own > others) as usize;
                print!(" {own:.3} ({:>2} of {:>2})", heard[0].frames, clean[w].frames);
            } else {
                print!(" {} utterances    ", heard.len());
            }
            if r == 1 {
                let frames = log_mel(&resample(&stream, RATE, 16000.0));
                let first = lead * 2 / 3 / HOP;
                let kept = code(&frames[first - 8..first + clean[w].frames + 6]);
                let kept: [f32; WIDTH] = std::array::from_fn(|i| kept[i] as f32);
                padded = cosine(&kept, &clean[w].code);
            }
        }
        println!("  {padded:.3}");
    }
    let all = WORDS.len() * ROOMS.len();
    println!("heard as one utterance: {cut} of {all}");
    println!("lowest cosine to the word's own clean code: {lowest:.3}");
    println!("highest cosine to another word's clean code: {other:.3}");
    println!("nearest clean code is the word's own: {nearest} of {all}");
    if cut < all || nearest < all {
        println!("FAIL");
        std::process::exit(1);
    }
    println!("PASS");
}
