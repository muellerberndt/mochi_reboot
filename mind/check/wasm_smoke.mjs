// Loads the WebAssembly module of the mind as a page does and makes every call of its interface.
//
//     node mind/check/wasm_smoke.mjs mind/target/wasm32-unknown-unknown/release/mochi_mind.wasm
//
// The module imports nothing: it is instantiated with no imports. The mind behind it stands on the
// placeholder brain, which answers `stay`; this check proves the interface, and no pet.

import { readFile } from 'node:fs/promises';

const path = process.argv[2];
if (!path) {
  console.error('usage: node wasm_smoke.mjs <mochi_mind.wasm>');
  process.exit(2);
}

const CALLS = ['mind_buffer', 'mind_buffer_len', 'mind_release', 'mind_new', 'mind_load', 'mind_drop',
  'mind_hear', 'mind_moment', 'mind_answer', 'mind_view', 'mind_save'];
// the room's buffers: rays, touch, body, needs, since, pay, raw needs, then eight single values
const SENSE_FLOATS = 16 + 12 + 16 + 20 + 24 + 5 + 5 + 8;
const BODY = 16 + 12;                   // where the body sense begins
const LIT_BYTES = 26 * 4;               // 26 rows of map cells, 32 bits a row
const EAR = 208;                        // an utterance's code: 16 frames of 13 bands
const ANSWER_FLOATS = 8;                // six slot answers, the head's bearing, the curiosity pay
const EVENT_FLOATS = 3;                 // an event: its place among the room's event names, an id, a value
const LIFTED = 17;                      // the event `lifted`: the hand took the body off the floor

function check(holds, what) {
  if (!holds) {
    console.error(`failed: ${what}`);
    process.exit(1);
  }
}

const bytes = await readFile(path);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
check(imports.length === 0, `the module imports nothing (it imports ${imports.map(i => i.name).join(', ')})`);
const names = WebAssembly.Module.exports(module).map(e => e.name);
for (const name of [...CALLS, 'memory']) check(names.includes(name), `the module exports ${name}`);

const { exports: lib } = await WebAssembly.instantiate(module, {});
const room = len => { const ptr = lib.mind_buffer(len); check(ptr !== 0, 'a buffer'); return ptr; };
const put = (ptr, data) => new Uint8Array(lib.memory.buffer).set(new Uint8Array(data.buffer, data.byteOffset, data.byteLength), ptr);
const take = ptr => {
  check(ptr !== 0, 'the module gave a buffer');
  const out = new Uint8Array(lib.memory.buffer, ptr, lib.mind_buffer_len(ptr)).slice();
  lib.mind_release(ptr);
  return out;
};

const mind = lib.mind_new(7);
check(mind !== 0, 'mind_new gives a mind');
const answer = room(ANSWER_FLOATS * 4);
check(lib.mind_answer(mind, answer, ANSWER_FLOATS) === 0, 'no answer before the first moment');

// moments of a body at rest in the middle of an empty floor, facing +z
const senses = new Float32Array(SENSE_FLOATS);
senses[BODY + 9] = 0.5;                 // the sine of the heading
senses[BODY + 10] = 1.0;                // its cosine
senses[BODY + 11] = 0.5;                // x over the floor's size
senses[BODY + 12] = 0.5;                // z over the floor's size
const sensesAt = room(senses.byteLength), litAt = room(LIT_BYTES), earAt = room(EAR * 4);
put(sensesAt, senses);
put(litAt, new Uint8Array(LIT_BYTES));
const code = Float32Array.from({ length: EAR }, (_, k) => Math.sin(0.37 * k) + 0.2 * (k % 13));
put(earAt, code);
lib.mind_hear(mind, earAt, EAR);
for (let n = 0; n < 3; n++) lib.mind_moment(mind, sensesAt, SENSE_FLOATS, 0, 0, litAt, LIT_BYTES, 0, 0);
check(lib.mind_answer(mind, answer, ANSWER_FLOATS) === ANSWER_FLOATS, 'mind_answer writes eight floats');
const told = Array.from(new Float32Array(lib.memory.buffer, answer, ANSWER_FLOATS));
check(told.join(',') === '1,1,0,1,0,0,0,0', `the placeholder answers stay, with the head ahead and no curiosity (${told})`);

const read = () => JSON.parse(new TextDecoder().decode(take(lib.mind_view(mind))));
const view = read();
for (const field of ['focus', 'believed', 'surprise', 'pay', 'answers', 'resting', 'at', 'heading', 'mood', 'trust',
  'fright', 'recall', 'shown']) {
  check(field in view, `the view holds ${field}`);
}
check(Math.abs(view.at[0] - 2.0) < 1e-3 && Math.abs(view.at[1] - 1.6) < 1e-3, `the view gives the room's own place (${view.at})`);
check(Math.abs(view.heading) < 1e-3, `and the room's own heading (${view.heading})`);
check(view.mood > 0 && view.mood < 1 && view.trust > 0 && view.trust < 0.5, `a mood and the trust of a newborn (${view.mood}, ${view.trust})`);
check(view.fright === false && !('fright' in view.pay), 'a quiet moment holds no fright');
for (const field of ['acts', 'wanted', 'word', 'event']) check(field in view.recall, `the view's recall holds ${field}`);

// an event of the room reaches the mind: lifted by a hand it trusts little, it takes a fright
const eventsAt = room(EVENT_FLOATS * 4);
put(eventsAt, Float32Array.from([LIFTED, 0, 0.4]));
lib.mind_moment(mind, sensesAt, SENSE_FLOATS, 0, 0, litAt, LIT_BYTES, eventsAt, 1);
const lifted = read();
check(lifted.fright === true && lifted.pay.fright < 0, `a lift frightens a newborn (${JSON.stringify(lifted.pay)})`);
check(lifted.trust < view.trust && lifted.mood < view.mood, 'and its trust and its mood fall');

const saved = take(lib.mind_save(mind));
check(new TextDecoder().decode(saved.subarray(0, 10)) === 'MOCHI-MIND', 'a save begins as a save of the mind');
const savedAt = room(saved.byteLength);
put(savedAt, saved);
const again = lib.mind_load(savedAt, saved.byteLength);
check(again !== 0, 'mind_load reads what mind_save gave');
check(lib.mind_load(savedAt, 4) === 0, 'and refuses bytes cut short');
lib.mind_moment(again, sensesAt, SENSE_FLOATS, 0, 0, litAt, LIT_BYTES, 0, 0);
check(lib.mind_answer(again, answer, ANSWER_FLOATS) === ANSWER_FLOATS, 'the loaded mind lives a moment');
lib.mind_drop(again);
lib.mind_drop(mind);
for (const ptr of [answer, sensesAt, litAt, earAt, eventsAt, savedAt]) lib.mind_release(ptr);

console.log(`${path}: ${bytes.byteLength} bytes, no imports, ${CALLS.length} calls answered`);
console.log(`view: ${Object.keys(view).join(', ')}`);
