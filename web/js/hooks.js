// The places where a module plugs into the page later. Each is a plain function the page calls;
// replace it (for example from the glue of a WebAssembly ear) and nothing else has to change.
//
//   hooks.wordCode(text)                 the 208 numbers of a word chip's ear code
//   hooks.utteranceCode(pcm, sampleRate) the 208 numbers of an utterance the microphone caught, or null
//   hooks.utteranceKey(pcm, sampleRate)  the key of that take (voice/KEYS.md), KEY_WIDTH values a frame, or null
//   hooks.wordKey(text)                  the key of a word chip's take, or null
//   hooks.onUtterance(pcm, sampleRate)   called with every utterance (mono Float32Array at the context's rate)
//   hooks.showRecalled(recalled)         called with mind_view.recalled {moment, strength}
//   hooks.voice(code, what)              called with mind_view.said (what: paid, word or call), to turn a kept sound into audio
//   hooks.wordSound(text)                the samples of a word chip said aloud (at hooks.soundRate), or unset
//
// voice-wasm.js fills these from wasm/mochi_voice.wasm when the page has that file.

import { EAR_CODE } from './contract.js';
import { mulberry32 } from './look.js';

function hash(text) {
  let h = 0x811C9DC5;
  for (let i = 0; i < text.length; i++) { h ^= text.charCodeAt(i); h = Math.imul(h, 0x01000193); }
  return h >>> 0;
}

/**
 * A stand-in ear code for a word chip: 16 frames of 13 values from 0 to 1, the same for the same text
 * and different for different texts. It carries no sound. The ear's own code replaces it through
 * hooks.wordCode.
 */
export function standInWordCode(text) {
  const r = mulberry32(hash(String(text).trim().toLowerCase()));
  const code = new Array(EAR_CODE);
  const phase = [], pace = [], depth = [];
  for (let c = 0; c < 13; c++) { phase.push(r() * Math.PI * 2); pace.push(0.2 + r() * 0.9); depth.push(0.12 + r() * 0.3); }
  for (let f = 0; f < 16; f++) {
    for (let c = 0; c < 13; c++) {
      const v = 0.5 + depth[c] * Math.sin(phase[c] + f * pace[c]) + (r() - 0.5) * 0.06;
      code[f * 13 + c] = Math.round(Math.min(1, Math.max(0, v)) * 1e4) / 1e4;
    }
  }
  return code;
}

export const hooks = {
  wordCode: standInWordCode,
  utteranceCode: null,
  utteranceKey: null,
  wordKey: null,
  onUtterance: null,
  showRecalled: () => {},
  voice: null,
  wordSound: null,
  soundRate: 24000,
};
