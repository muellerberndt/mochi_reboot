// The ear and the voice: wasm/mochi_voice.wasm, plugged into the page's hooks.
//
// The file is optional. With it, a word chip is said aloud by a synthesizer inside the module and
// heard by the module's ear, an utterance from the microphone is heard by the same ear, and a sound
// Mochi says (mind_view.said) is turned into audio in the voice of Mochi's seed. Without it the page
// keeps the stand-ins of hooks.js and says so beside the microphone.
//
// All of it happens in the browser: samples go into the module's memory and come back as numbers.
//
// The names the module exports, in one place:

import { EAR_CODE } from './contract.js';

export const VOICE_FILE = 'wasm/mochi_voice.wasm';

export const VOICE_EXPORTS = {
  memory: 'memory',
  alloc: 'buf_alloc',            // (bytes) -> address of a buffer, aligned to 8
  release: 'buf_release',        // (address, bytes)
  width: 'ear_width',            // () -> values of an ear code: 208
  rate: 'voice_rate',            // () -> samples a second of the sound the module makes
  hear: 'ear_hear',              // (samples f32*, count, sample rate, out code f32*) -> milliseconds, 0 for no sound
  voiceOf: 'voice_from_seed',    // (seed, out 7 f32*): the voice of a seed
  say: 'voice_say',              // (code f32*, voice f32*, out address u32*, out count u32*): an ear code as sound
  speak: 'word_speak',           // (text u8*, bytes, variation seed, out address u32*, out count u32*): a word as sound
};

const VOICE_VALUES = 7;

/**
 * Loads the module. Resolves to null when the file is missing; throws when it is there and unusable.
 * The result: { rate, hear(pcm, sampleRate), speak(text, variation), voiceOf(seed), say(code, voice) }.
 */
export async function loadVoice(url = new URL(`../${VOICE_FILE}`, import.meta.url)) {
  let response;
  try { response = await fetch(url); } catch { return null; }
  if (!response.ok) return null;
  const bytes = new Uint8Array(await response.arrayBuffer());
  if (bytes.length < 8 || bytes[0] !== 0x00 || bytes[1] !== 0x61 || bytes[2] !== 0x73 || bytes[3] !== 0x6D) return null;   // a host's "not found" page
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const x = {};
  for (const [role, name] of Object.entries(VOICE_EXPORTS)) {
    if (!(name in instance.exports)) throw new Error(`${VOICE_FILE} has no export named ${name}`);
    x[role] = instance.exports[name];
  }
  if (x.width() !== EAR_CODE) throw new Error(`${VOICE_FILE} makes ear codes of ${x.width()} values, the page sends ${EAR_CODE}`);

  // views are made anew at every use: the memory may have grown
  const f32 = (at, count) => new Float32Array(x.memory.buffer, at, count);
  const u32 = at => new Uint32Array(x.memory.buffer, at, 2);
  const rate = x.rate();
  const pair = x.alloc(8), codeAt = x.alloc(EAR_CODE * 4), voiceAt = x.alloc(VOICE_VALUES * 4);

  function put(values) {
    const at = x.alloc(values.length * 4);
    if (!at) throw new Error('the voice module has no room');
    f32(at, values.length).set(values);
    return at;
  }
  /** Takes the samples a call handed out and releases the module's buffer. */
  function handed() {
    const [at, count] = u32(pair);
    if (!at || !count) return new Float32Array(0);
    const samples = Float32Array.from(f32(at, count));
    x.release(at, count * 4);
    return samples;
  }

  return {
    rate,
    /** Mono samples at sampleRate, heard as one utterance: 208 numbers, or null for no sound. */
    hear(pcm, sampleRate) {
      if (!pcm || !pcm.length) return null;
      const at = put(pcm);
      const ms = x.hear(at, pcm.length, sampleRate, codeAt);
      x.release(at, pcm.length * 4);
      return ms ? Float32Array.from(f32(codeAt, EAR_CODE)) : null;
    },
    /** A word in letters as sound at `rate`. Empty for a text with no syllable. */
    speak(text, variation = 0) {
      const letters = new TextEncoder().encode(String(text));
      if (!letters.length) return new Float32Array(0);
      const at = x.alloc(letters.length);
      new Uint8Array(x.memory.buffer, at, letters.length).set(letters);
      x.speak(at, letters.length, variation >>> 0, pair, pair + 4);
      x.release(at, letters.length);
      return handed();
    },
    /** The voice of a seed: 7 numbers. */
    voiceOf(seed) {
      x.voiceOf(seed >>> 0, voiceAt);
      return Float32Array.from(f32(voiceAt, VOICE_VALUES));
    },
    /** An ear code said in a voice, as sound at `rate`. Empty for a code that cannot be said. */
    say(code, voice) {
      if (!code || code.length !== EAR_CODE) return new Float32Array(0);
      const codeIn = put(code), voiceIn = put(voice);
      x.say(codeIn, voiceIn, pair, pair + 4);
      x.release(codeIn, EAR_CODE * 4); x.release(voiceIn, VOICE_VALUES * 4);
      return handed();
    },
  };
}
