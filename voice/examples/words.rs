//! How the ear tells made-up words apart.
//!
//!     cargo run --release --example words
//!
//! Thirty words from `word_of` are each said twice by the player's voice with a small random
//! variation of pitch, speed and accent, and heard by the ear. The cosine between the two codes
//! of one word is compared with the cosines between the codes of different words. The run fails
//! (exit status 1) when a word said twice falls to 0.9 or below, or when the different words do
//! not lie clearly lower (their 95th percentile at or above the lowest same-word cosine).

use mochi_voice::ear::{cosine, hear};
use mochi_voice::speak::{speak_syllables, Speaker};
use mochi_voice::voice::RATE;
use mochi_voice::words::{spell, word_of};

fn quantile(sorted: &[f64], q: f64) -> f64 {
    let rank = q * (sorted.len() - 1) as f64;
    let low = rank.floor() as usize;
    let high = (low + 1).min(sorted.len() - 1);
    sorted[low] + (rank - low as f64) * (sorted[high] - sorted[low])
}

fn line(name: &str, values: &mut Vec<f64>) {
    values.sort_by(|a, b| a.total_cmp(b));
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    println!(
        "{:22} n {:4}  min {:.3}  5% {:.3}  median {:.3}  mean {:.3}  95% {:.3}  max {:.3}",
        name,
        values.len(),
        values[0],
        quantile(values, 0.05),
        quantile(values, 0.5),
        mean,
        quantile(values, 0.95),
        values[values.len() - 1]
    );
}

fn main() {
    let mut words: Vec<Vec<u8>> = Vec::new();
    let mut seed = 1000u32;
    while words.len() < 30 {
        let w = word_of(seed);
        seed += 1;
        if !words.contains(&w) {
            words.push(w);
        }
    }
    let said = |w: &[u8], variation: u32| hear(&speak_syllables(w, &Speaker::varied(variation)), RATE as f64).expect("a word has sound").code;
    let first: Vec<_> = words.iter().enumerate().map(|(i, w)| said(w, 2 * i as u32 + 1)).collect();
    let second: Vec<_> = words.iter().enumerate().map(|(i, w)| said(w, 2 * i as u32 + 2)).collect();

    let mut same: Vec<f64> = (0..words.len()).map(|i| cosine(&first[i], &second[i])).collect();
    let mut different = Vec::new();
    let mut closest: Vec<(f64, usize, usize)> = Vec::new();
    for i in 0..words.len() {
        for j in 0..words.len() {
            if i != j {
                let c = cosine(&first[i], &second[j]);
                if i < j {
                    closest.push((c, i, j));
                }
                different.push(c);
            }
        }
    }
    println!("words: {}", words.iter().map(|w| spell(w)).collect::<Vec<_>>().join(" "));
    line("one word, said twice", &mut same);
    line("two different words", &mut different);
    let at = |level: f64| different.iter().filter(|&&c| c >= level).count();
    println!("two different words at 0.8 or above: {} of {}, at 0.9 or above: {}", at(0.8), different.len(), at(0.9));
    closest.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("the closest pairs of different words:");
    for (c, i, j) in closest.iter().take(5) {
        println!("  {:.3}  {} / {}", c, spell(&words[*i]), spell(&words[*j]));
    }
    // each word's own second saying against the nearest other word
    let mut right = 0;
    for i in 0..words.len() {
        let best = (0..words.len()).max_by(|&a, &b| cosine(&first[i], &second[a]).total_cmp(&cosine(&first[i], &second[b]))).unwrap();
        if best == i {
            right += 1;
        }
    }
    println!("a word's second saying is the nearest of the thirty to its first: {right} of {}", words.len());
    let high = quantile(&different, 0.95);
    if same[0] <= 0.9 {
        println!("FAIL: a word said twice gives a cosine of {:.3}", same[0]);
        std::process::exit(1);
    }
    if high >= same[0] {
        println!("FAIL: different words reach {:.3} at their 95th percentile, a word said twice falls to {:.3}", high, same[0]);
        std::process::exit(1);
    }
    println!("PASS");
}
