// Loads the WebAssembly build of the room with no glue code, steps a furnished room 600
// moments with fixed answers and prints two hashes: one of the final scene text and one of
// the room's exact state. `cargo run --release --example smoke` runs the same life on the
// native build and prints the same lines.
//
//   cargo build --release --target wasm32-unknown-unknown
//   node check/wasm_smoke.mjs [path to mochi_world.wasm]

import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const SEED = 7;
const DIFFICULTY = 0.8;
const PLAYER = 3;
const MOMENTS = 600;

const file =
  process.argv[2] ??
  fileURLToPath(new URL('../target/wasm32-unknown-unknown/release/mochi_world.wasm', import.meta.url));
const bytes = await readFile(file);
const module = await WebAssembly.compile(bytes);
const wanted = WebAssembly.Module.imports(module);
if (wanted.length > 0) {
  throw new Error(`the module asks for imports: ${JSON.stringify(wanted)}`);
}
const { exports: room } = await WebAssembly.instantiate(module, {});

// Text that the module gives: a buffer, its length, then the release.
function text(ptr) {
  if (ptr === 0) return null;
  const len = room.world_buffer_len(ptr);
  const out = new TextDecoder().decode(new Uint8Array(room.memory.buffer, ptr, len));
  room.world_release(ptr);
  return out;
}

// A buffer of floats inside the module's memory.
function floats(count) {
  const ptr = room.world_buffer(4 * count);
  return { ptr, count, view: () => new Float32Array(room.memory.buffer, ptr, count) };
}

function fnv1a(string) {
  let h = 0xcbf29ce484222325n;
  for (const b of new TextEncoder().encode(string)) {
    h ^= BigInt(b);
    h = (h * 0x100000001b3n) & 0xffffffffffffffffn;
  }
  return h.toString(16).padStart(16, '0');
}

// The answers of moment m: a fixed round of driving, turning, hopping, taking and lying.
function answers(m) {
  const drive = m % 50 < 35 ? 2 : m % 50 < 40 ? 0 : 1;
  const turn = Math.floor(m / 30) % 3;
  const hop = m % 45 === 0 ? 1 : 0;
  const mouth = Math.floor(m / 25) % 3;
  const voice = m % 60 < 3 ? 1 : 0;
  const lie = m % 200 >= 180 ? 1 : 0;
  return [drive, turn, hop, mouth, voice, lie];
}

const layout = JSON.parse(text(room.world_layout()));
const payAt = layout.senses.fields.find((f) => f.name === 'pay').at;
const senses = floats(layout.senses.floats);

const w = room.world_furnished(SEED, DIFFICULTY);
room.world_play(w, PLAYER, 1);
let pay = 0;
const f = Math.fround;
for (let m = 0; m < MOMENTS; m++) {
  room.world_act(w, ...answers(m));
  room.world_set_head(w, f(f(((m % 40) - 20) / 20) * 0.75));
  room.world_curiosity(w, (m % 7) * 0.0078125);
  room.world_moment(w);
  room.world_senses(w, senses.ptr, senses.count);
  const p = senses.view().subarray(payAt, payAt + 5);
  pay += f(f(f(f(p[0] + p[1]) + p[2]) + p[3]) + p[4]);
}

const scene = text(room.world_scene(w));
const things = JSON.parse(scene).things.length;
const lo = room.world_hash(w, 0) >>> 0;
const hi = room.world_hash(w, 1) >>> 0;
room.world_release(senses.ptr);
room.world_drop(w);

console.log(`things ${things}`);
console.log(`pay ${pay.toFixed(6)}`);
console.log(`scene ${fnv1a(scene)}`);
console.log(`state ${hi.toString(16).padStart(8, '0')}${lo.toString(16).padStart(8, '0')}`);
console.log(`wasm ${bytes.length} bytes`);
