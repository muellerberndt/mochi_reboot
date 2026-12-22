// The WebAssembly build, end to end, in Node: a made-up word is spoken by the player's voice,
// pushed through the ear, the ear's code is said back by a Mochi voice, and that sound is pushed
// through the ear again. Prints the cosine between the two codes. The word's key is read with
// its code, and compared with the key of a second take of the word and with the key of
// another word.
//
//   node check/wasm_smoke.mjs [mochi_voice.wasm] [word seed] [voice seed]
//
// The run fails (exit status 1) when the ear gives no utterance, when the cosine is below 0.8,
// when a key has no whole frames or more than 50, when a key's likeness to itself is not 1, or
// when the keys of two takes of the word are less alike than the keys of the word and of the
// other word.
import { readFile } from 'node:fs/promises';

const file = process.argv[2] ?? new URL('../target/wasm32-unknown-unknown/release/mochi_voice.wasm', import.meta.url);
const wordSeed = Number(process.argv[3] ?? 21) >>> 0;
const voiceSeed = Number(process.argv[4] ?? 3) >>> 0;

const bytes = await readFile(file);
const { instance } = await WebAssembly.instantiate(bytes, {});
const x = instance.exports;
// views are made anew after every call: the memory may have grown
const u8 = (ptr, n) => new Uint8Array(x.memory.buffer, ptr, n);
const u32 = (ptr) => new Uint32Array(x.memory.buffer, ptr, 1)[0];
const f32 = (ptr, n) => new Float32Array(x.memory.buffer, ptr, n);

const WIDTH = x.ear_width(), RATE = x.voice_rate(), KEY = x.key_width();
const out = x.buf_alloc(8); // room for an address and a length

/** Calls a function that hands out a buffer of samples; returns [address, samples]. */
function handed(call) {
  call(out, out + 4);
  return [u32(out), u32(out + 4)];
}

/** Pushes samples through an ear, ends the utterance and returns its code and duration. */
function through(ear, ptr, len) {
  x.ear_push(ear, ptr, len);
  if (x.ear_flush(ear) < 1) return null;
  const code = x.buf_alloc(WIDTH * 4);
  const ms = x.ear_take(ear, code);
  return { code, ms, values: Float32Array.from(f32(code, WIDTH)) };
}

/** The key of the utterance last taken from an ear: its address, its values and its frames. */
function keyOf(ear) {
  const n = x.ear_key_len(ear);
  const ptr = x.buf_alloc(Math.max(n, 1) * 4);
  x.ear_key(ear, ptr);
  return { ptr, n, frames: n / KEY };
}

function cosine(a, b) {
  let ab = 0, aa = 0, bb = 0;
  for (let i = 0; i < a.length; i++) { ab += a[i] * b[i]; aa += a[i] * a[i]; bb += b[i] * b[i]; }
  return ab / Math.sqrt(aa * bb);
}

// a made-up word and its sound
const text = x.buf_alloc(16);
const letters = x.word_of(wordSeed, text, 16);
const word = new TextDecoder().decode(u8(text, letters));
let t0 = performance.now();
const [spoken, spokenLen] = handed((p, n) => x.word_speak(text, letters, 0, p, n));
const speakMs = performance.now() - t0;

// through the ear
const ear = x.ear_new(RATE);
const heard = through(ear, spoken, spokenLen);
if (!heard) { console.log('FAIL: the ear gave no utterance for the word'); process.exit(1); }
const key = keyOf(ear);

// a second take of the word and another word, for their keys
const [second, secondLen] = handed((p, n) => x.word_speak(text, letters, 1, p, n));
const heardSecond = through(ear, second, secondLen);
const keySecond = keyOf(ear);
const otherText = x.buf_alloc(16);
const otherLetters = x.word_of((wordSeed + 1) >>> 0, otherText, 16);
const otherWord = new TextDecoder().decode(u8(otherText, otherLetters));
const [other, otherLen] = handed((p, n) => x.word_speak(otherText, otherLetters, 0, p, n));
const heardOther = through(ear, other, otherLen);
const keyOther = keyOf(ear);
if (!heardSecond || !heardOther) { console.log('FAIL: the ear gave no utterance for the second take or the other word'); process.exit(1); }
const toItself = x.key_likeness(key.ptr, key.n, key.ptr, key.n);
const toSecond = x.key_likeness(key.ptr, key.n, keySecond.ptr, keySecond.n);
const toOther = x.key_likeness(key.ptr, key.n, keyOther.ptr, keyOther.n);
t0 = performance.now();
for (let i = 0; i < 2000; i++) x.key_likeness(key.ptr, key.n, keySecond.ptr, keySecond.n);
const likenessUs = (performance.now() - t0) / 2;

// said back by a Mochi voice
const params = x.buf_alloc(7 * 4);
x.voice_from_seed(voiceSeed, params);
const voice = Array.from(f32(params, 7), (v) => +v.toFixed(3));
t0 = performance.now();
const [said, saidLen] = handed((p, n) => x.voice_say(heard.code, params, p, n));
const sayMs = performance.now() - t0;
if (!saidLen) { console.log('FAIL: the voice gave no sound'); process.exit(1); }

// and through the ear again, both ways of hearing
const again = through(ear, said, saidLen);
const whole = x.buf_alloc(WIDTH * 4);
const wholeMs = x.ear_hear(said, saidLen, RATE, whole);
if (!again || !wholeMs) { console.log('FAIL: the ear gave no utterance for the voice'); process.exit(1); }
const cut = cosine(heard.values, again.values);
const direct = cosine(heard.values, f32(whole, WIDTH));

// the same word at thinness 1
const [thin, thinLen] = handed((p, n) => x.voice_say_thin(heard.code, params, 1, p, n));
const thinMs = x.ear_hear(thin, thinLen, RATE, whole);
if (!thinLen || !thinMs) { console.log('FAIL: the voice at thinness 1 gave no sound'); process.exit(1); }
const thinned = cosine(heard.values, f32(whole, WIDTH));

console.log(`wasm: ${bytes.length} bytes`);
console.log(`word (seed ${wordSeed}): "${word}", ${(spokenLen / RATE).toFixed(2)} s, spoken in ${speakMs.toFixed(1)} ms, heard as ${heard.ms} ms`);
console.log(`voice (seed ${voiceSeed}): pitch ${voice[0]} Hz, range ${voice[1]} st, breath ${voice[2]}, vibrato ${voice[3]} Hz / ${voice[4]} st, formant ${voice[5]}, speed ${voice[6]}`);
console.log(`said back: ${(saidLen / RATE).toFixed(2)} s, rendered in ${sayMs.toFixed(1)} ms, heard as ${again.ms} ms`);
console.log(`round-trip cosine: ${cut.toFixed(3)} pushed through the ear, ${direct.toFixed(3)} heard as one clip`);
console.log(`round-trip cosine at thinness 1: ${thinned.toFixed(3)}`);
console.log(`key: ${key.frames} frames of ${KEY} values; likeness to itself ${toItself.toFixed(6)}, to a second take (${keySecond.frames} frames) ${toSecond.toFixed(3)}, to "${otherWord}" (${keyOther.frames} frames) ${toOther.toFixed(3)}; one comparison takes ${likenessUs.toFixed(1)} microseconds`);

x.buf_release(spoken, spokenLen * 4);
x.buf_release(said, saidLen * 4);
x.buf_release(thin, thinLen * 4);
x.buf_release(second, secondLen * 4);
x.buf_release(other, otherLen * 4);
x.ear_drop(ear);
if (!(cut >= 0.8)) { console.log('FAIL: the round-trip cosine is below 0.8'); process.exit(1); }
for (const k of [key, keySecond, keyOther]) {
  if (!(Number.isInteger(k.frames) && k.frames >= 1 && k.frames <= 50)) { console.log('FAIL: a key has no whole frames or more than 50'); process.exit(1); }
}
if (!(Math.abs(toItself - 1) < 1e-6)) { console.log('FAIL: the likeness of a key to itself is not 1'); process.exit(1); }
if (!(toSecond > toOther)) { console.log('FAIL: two takes of the word are less alike than the word and another word'); process.exit(1); }
console.log('PASS');
