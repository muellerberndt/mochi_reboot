//! The crate's parts against each other: the streaming front end against the whole-clip one, the
//! cutter on a noisy room, on a clean clip and at a microphone's sample rates, the voice's round
//! trip, the words, the C functions.

use mochi_voice::abi;
use mochi_voice::ear::{self, cosine, hear, Ear, WIDTH};
use mochi_voice::mel::{log_mel, Stream};
use mochi_voice::resample::resample;
use mochi_voice::rng::Rng;
use mochi_voice::speak::{speak_syllables, speak_word, Speaker};
use mochi_voice::voice::{hear_own, say, Voice, LIMITS, RATE};
use mochi_voice::words::{spell, syllables_of, word_of};

fn noise(seconds: f64, rate: f64, size: f32, rng: &mut Rng) -> Vec<f32> {
    (0..(seconds * rate) as usize).map(|_| size * rng.noise() as f32).collect()
}

#[test]
fn the_stream_gives_the_whole_clips_frames() {
    let mut rng = Rng::new(1);
    let audio: Vec<f64> = (0..5000).map(|_| 0.1 * rng.noise()).collect();
    let whole = log_mel(&audio);
    let mut stream = Stream::new();
    let streamed: Vec<_> = audio.iter().filter_map(|&s| stream.push(s)).collect();
    assert_eq!(whole.len(), streamed.len());
    assert_eq!(whole.len(), 1 + (5000 - 400) / 160);
    for (a, b) in whole.iter().zip(&streamed) {
        for (x, y) in a.iter().zip(b) {
            assert!((x - y).abs() < 1e-12);
        }
    }
}

#[test]
fn a_code_is_centred_and_of_unit_length() {
    let mut rng = Rng::new(2);
    let frames: Vec<[f64; 13]> = (0..40).map(|_| std::array::from_fn(|_| 3.0 * rng.noise())).collect();
    let c = ear::code(&frames);
    assert!((c.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-12);
    assert!(c.iter().sum::<f64>().abs() < 1e-12);
    assert!(ear::code(&[[-2.0; 13]; 7]).iter().all(|&v| v == 0.0));
    assert!(ear::code(&[]).iter().all(|&v| v == 0.0));
}

#[test]
fn a_word_in_a_noisy_room_is_one_utterance() {
    let mut rng = Rng::new(3);
    let rate = RATE as f64;
    let word = speak_word("bamiso", &Speaker::player());
    let mut stream = noise(5.0, rate, 0.002, &mut rng);
    let at = stream.len();
    stream.extend(noise(word.len() as f64 / rate, rate, 0.002, &mut rng));
    for (i, &s) in word.iter().enumerate() {
        stream[at + i] += 0.5 * s;
    }
    stream.extend(noise(1.0, rate, 0.002, &mut rng));
    let mut ear = Ear::new(rate);
    let mut heard = Vec::new();
    for chunk in stream.chunks(128) {
        heard.extend(ear.push(chunk));
    }
    assert_eq!(heard.len(), 1, "the room's own sound is dropped and the word is kept");
    let seconds = word.len() as f32 / RATE as f32;
    assert!((heard[0].duration - seconds).abs() < 0.2, "{} s against the word's {} s", heard[0].duration, seconds);
    let clean = hear(&word, rate).unwrap();
    assert!(cosine(&heard[0].code, &clean.code) > 0.8);

    // the same stream with the ear gated over the word
    let mut ear = Ear::new(rate);
    let mut heard = Vec::new();
    for (i, chunk) in stream.chunks(128).enumerate() {
        if i * 128 <= at && at < (i + 1) * 128 {
            ear.mute(seconds as f64 + 0.3);
        }
        heard.extend(ear.push(chunk));
    }
    assert!(heard.is_empty(), "a gated ear hears nothing");
}

#[test]
fn a_room_alone_is_no_utterance() {
    let mut rng = Rng::new(4);
    let mut ear = Ear::new(48000.0);
    let mut heard = Vec::new();
    for _ in 0..80 {
        heard.extend(ear.push(&noise(0.1, 48000.0, 0.01, &mut rng)));
    }
    assert!(heard.is_empty());
    assert!(!ear.hearing());
}

#[test]
fn a_clean_clip_is_heard_whole() {
    let word = speak_word("tolu", &Speaker::player());
    let whole = hear(&word, RATE as f64).unwrap();
    let mut ear = Ear::new(RATE as f64);
    for round in 0..3 {
        let mut heard = ear.push(&word);
        heard.extend(ear.flush());
        assert_eq!(heard.len(), 1, "round {round}");
        assert!(cosine(&heard[0].code, &whole.code) > 0.97, "round {round}");
    }
}

#[test]
fn an_ear_at_a_microphones_rate_hears_the_same_word() {
    let word = speak_word("bamiso", &Speaker::player());
    let at_24 = hear(&word, RATE as f64).unwrap();
    for rate in [44100.0, 48000.0, 22050.0] {
        let moved: Vec<f32> = resample(&word, RATE as f64, rate).iter().map(|&v| v as f32).collect();
        let whole = hear(&moved, rate).unwrap();
        assert!(cosine(&whole.code, &at_24.code) > 0.99, "{rate}: {}", cosine(&whole.code, &at_24.code));
        let mut ear = Ear::new(rate);
        let mut heard = Vec::new();
        for chunk in moved.chunks(128) {
            heard.extend(ear.push(chunk));
        }
        heard.extend(ear.flush());
        assert_eq!(heard.len(), 1, "{rate}");
        assert!(cosine(&heard[0].code, &whole.code) > 0.999, "{rate}: {}", cosine(&heard[0].code, &whole.code));
        assert_eq!(heard[0].frames, whole.frames, "{rate}");
    }
}

#[test]
fn a_long_sound_is_capped_at_three_seconds() {
    let mut rng = Rng::new(5);
    let mut ear = Ear::new(16000.0);
    // four seconds of a room, then five seconds of bursts a quarter second long with a tenth of
    // a second of the room between them, then the room again
    let mut stream = noise(4.0, 16000.0, 0.002, &mut rng);
    for t in 0..80000 {
        let burst = t % 5600 < 4000;
        stream.push(if burst { 0.2 } else { 0.002 } * rng.noise() as f32);
    }
    stream.extend(noise(1.0, 16000.0, 0.002, &mut rng));
    let heard = ear.push(&stream);
    assert!(heard.len() >= 2, "the first three seconds, then what follows");
    assert_eq!(heard[0].frames, 300);
    assert!(heard.iter().all(|u| u.frames <= 300));
}

#[test]
fn a_word_while_the_ear_learns_the_room_is_lost() {
    let mut rng = Rng::new(6);
    let rate = RATE as f64;
    let word = speak_word("bamiso", &Speaker::player());
    // the microphone opens on a room and the word comes after one second
    let mut stream = noise(8.0, rate, 0.002, &mut rng);
    for (i, &s) in word.iter().enumerate() {
        stream[RATE + i] += 0.5 * s;
        stream[6 * RATE + i] += 0.5 * s;
    }
    let mut ear = Ear::new(rate);
    let mut heard = Vec::new();
    for chunk in stream.chunks(128) {
        heard.extend(ear.push(chunk));
    }
    assert_eq!(heard.len(), 1, "the word at one second is lost with the room, the word at six seconds is heard");
    assert!(cosine(&heard[0].code, &hear(&word, rate).unwrap().code) > 0.8);
}

#[test]
fn a_voice_is_its_seeds() {
    for seed in 0..200 {
        let v = Voice::from_seed(seed);
        assert_eq!(v, Voice::from_seed(seed));
        for (p, (low, high)) in v.params().iter().zip(LIMITS) {
            assert!(*p >= low && *p <= high);
        }
    }
    assert_ne!(Voice::from_seed(1), Voice::from_seed(2));
}

#[test]
fn a_word_said_back_is_heard_as_that_word() {
    let word = speak_word("bamiso", &Speaker::player());
    let code = hear(&word, RATE as f64).unwrap().code;
    for seed in [1u32, 5, 9] {
        let voice = Voice::from_seed(seed);
        let back = say(&code, &voice);
        let seconds = back.len() as f64 / RATE as f64;
        assert!((0.5..=0.95).contains(&seconds), "{seconds} s");
        assert!(back.iter().all(|v| v.abs() <= 1.0));
        assert_eq!(back, say(&code, &voice), "the same code and voice give the same samples");
        let again = hear(&back, RATE as f64).unwrap().code;
        assert!(cosine(&code, &again) > 0.8, "seed {seed}: {}", cosine(&code, &again));
    }
    // the same voice at thinness 1, heard by the ear and by its own ear
    let thin = Voice { thin: 1.0, ..Voice::from_seed(5) };
    let back = say(&code, &thin);
    assert_ne!(back, say(&code, &Voice::from_seed(5)));
    assert!(cosine(&code, &hear(&back, RATE as f64).unwrap().code) > 0.8);
    assert!(cosine(&code, &hear_own(&back, RATE as f64, &thin).unwrap().code) > 0.9);
    assert!(say(&[0.0; WIDTH], &Voice::from_seed(1)).is_empty());
    assert!(say(&[0.1; 5], &Voice::from_seed(1)).is_empty());
}

#[test]
fn words_spell_and_read_back() {
    for seed in 0..500 {
        let word = word_of(seed);
        assert!((1..=4).contains(&word.len()));
        assert!(word.iter().all(|&s| s < 85));
        assert_eq!(syllables_of(&spell(&word)), word, "{}", spell(&word));
    }
    assert_eq!(spell(&[7, 49]), "bisu");
    assert_eq!(spell(&syllables_of("Mochi")), "moshi");
    assert_eq!(spell(&syllables_of("ball")), "ba");
    assert!(syllables_of("xyz?").is_empty() || !spell(&syllables_of("xyz?")).is_empty());
    assert!(speak_word("", &Speaker::player()).is_empty());
    assert_eq!(speak_syllables(&word_of(3), &Speaker::varied(7)), speak_syllables(&word_of(3), &Speaker::varied(7)));
}

#[test]
fn the_c_functions_run_the_loop() {
    unsafe {
        let mut text = [0u8; 16];
        let n = abi::word_of(11, text.as_mut_ptr(), 16);
        assert!(n >= 1);
        let (mut sound, mut len) = (std::ptr::null_mut::<f32>(), 0u32);
        abi::word_speak(text.as_ptr(), n, 0, &mut sound, &mut len);
        assert!(len > 2400);

        let handle = abi::ear_new(abi::voice_rate() as f32);
        assert_eq!(abi::ear_push(handle, sound, len), 0, "the word has no end before quiet follows");
        assert_eq!(abi::ear_flush(handle), 1);
        let mut code = [0.0f32; WIDTH];
        let ms = abi::ear_take(handle, code.as_mut_ptr());
        assert!(ms > 100);
        assert_eq!(abi::ear_take(handle, code.as_mut_ptr()), 0);
        assert!(abi::ear_level(handle).is_finite());

        let mut params = [0.0f32; Voice::PARAMS];
        abi::voice_from_seed(4, params.as_mut_ptr());
        let (mut said, mut said_len) = (std::ptr::null_mut::<f32>(), 0u32);
        abi::voice_say(code.as_ptr(), params.as_ptr(), &mut said, &mut said_len);
        assert!(said_len > 12000);
        let mut again = [0.0f32; WIDTH];
        assert!(abi::ear_hear(said, said_len, abi::voice_rate() as f32, again.as_mut_ptr()) > 400);
        assert!(cosine(&code, &again) > 0.8);
        let mut own = [0.0f32; WIDTH];
        assert!(abi::ear_hear_own(said, said_len, abi::voice_rate() as f32, params.as_ptr(), own.as_mut_ptr()) > 400);
        assert!(cosine(&code, &own) > 0.9);

        let (mut thin, mut thin_len) = (std::ptr::null_mut::<f32>(), 0u32);
        abi::voice_say_thin(code.as_ptr(), params.as_ptr(), 1.0, &mut thin, &mut thin_len);
        assert_eq!(thin_len, said_len);
        assert_ne!(std::slice::from_raw_parts(thin, thin_len as usize), std::slice::from_raw_parts(said, said_len as usize));
        assert!(abi::ear_hear(thin, thin_len, abi::voice_rate() as f32, again.as_mut_ptr()) > 400);
        assert!(cosine(&code, &again) > 0.8);
        abi::buf_release(thin as *mut u8, thin_len as usize * 4);

        abi::ear_mute(handle, 1.0);
        assert_eq!(abi::ear_push(handle, said, said_len), 0);
        abi::buf_release(sound as *mut u8, len as usize * 4);
        abi::buf_release(said as *mut u8, said_len as usize * 4);
        abi::ear_drop(handle);
        assert_eq!(abi::ear_width(), 208);
    }
}
