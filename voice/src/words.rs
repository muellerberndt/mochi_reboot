//! Made-up words: a word is one to four syllables, a syllable one of 17 consonants (one of them
//! none) with one of 5 vowels, 85 syllables in all. `word_of` draws a word from a seed, `spell`
//! writes it in letters and `syllables_of` reads letters back into syllables.

use crate::rng::Rng;

pub const CONSONANTS: [&str; 17] = ["", "b", "d", "g", "p", "t", "k", "m", "n", "s", "sh", "f", "l", "w", "y", "!", "rr"];
pub const VOWELS: [&str; 5] = ["a", "e", "i", "o", "u"];
/// The number of syllables: 85.
pub const SYLLABLES: usize = CONSONANTS.len() * VOWELS.len();
/// The syllable counts a word is drawn from, each as likely as the others.
pub const LENGTHS: [usize; 6] = [1, 2, 2, 3, 3, 4];

/// A syllable's consonant and vowel.
pub fn syllable(index: u8) -> (&'static str, &'static str) {
    let i = index as usize % SYLLABLES;
    (CONSONANTS[i / VOWELS.len()], VOWELS[i % VOWELS.len()])
}

/// A word from a seed. The draws, from `Rng::new(seed)`: the syllable count
/// `LENGTHS[floor(unit() * 6)]`, then each syllable `floor(unit() * 85)`.
pub fn word_of(seed: u32) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    let n = LENGTHS[rng.below(LENGTHS.len())];
    (0..n).map(|_| rng.below(SYLLABLES) as u8).collect()
}

/// A word in letters: `[7, 49]` is "bisu".
pub fn spell(word: &[u8]) -> String {
    let mut out = String::new();
    for &index in word {
        let (consonant, vowel) = syllable(index);
        out.push_str(consonant);
        out.push_str(vowel);
    }
    out
}

/// Letters read as syllables. Each syllable is a consonant of the table (or none) and a vowel.
/// Letters outside the table are folded onto it: "ch" reads as "sh", c, q and x as k, v as f,
/// z as s, j as y, a single r as rr. Upper case reads as lower case. A consonant with no vowel
/// after it, and any other character, is left out.
pub fn syllables_of(text: &str) -> Vec<u8> {
    let lower = text.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let vowel = |c: char| VOWELS.iter().position(|v| v.starts_with(c));
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if let Some(v) = vowel(chars[i]) {
            out.push(v as u8);
            i += 1;
            continue;
        }
        let two: String = chars[i..chars.len().min(i + 2)].iter().collect();
        let (consonant, length) = match two.as_str() {
            "sh" | "ch" => ("sh", 2),
            "rr" => ("rr", 2),
            _ => (
                match chars[i] {
                    'c' | 'q' | 'x' => "k",
                    'v' => "f",
                    'z' => "s",
                    'j' => "y",
                    'r' => "rr",
                    'b' => "b",
                    'd' => "d",
                    'g' => "g",
                    'p' => "p",
                    't' => "t",
                    'k' => "k",
                    'm' => "m",
                    'n' => "n",
                    's' => "s",
                    'f' => "f",
                    'l' => "l",
                    'w' => "w",
                    'y' => "y",
                    '!' => "!",
                    _ => "",
                },
                1,
            ),
        };
        let c = CONSONANTS.iter().position(|&k| k == consonant).unwrap_or(0);
        match chars.get(i + length).and_then(|&ch| vowel(ch)) {
            Some(v) if c > 0 => {
                out.push((c * VOWELS.len() + v) as u8);
                i += length + 1;
            }
            _ => i += 1,
        }
    }
    out
}
