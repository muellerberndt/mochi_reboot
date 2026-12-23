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

const CALLS = ['mind_buffer', 'mind_buffer_len', 'mind_release', 'mind_new', 'mind_born', 'mind_load', 'mind_drop',
  'mind_hear', 'mind_scold', 'mind_knock', 'mind_genes', 'mind_move', 'mind_moment', 'mind_answer', 'mind_view', 'mind_save'];
// the room's buffers: rays, touch, body, needs, since, pay, raw needs, then eight single values
const SENSE_FLOATS = 16 + 12 + 16 + 20 + 24 + 5 + 5 + 8;
const BODY = 16 + 12;                   // where the body sense begins
const LIT_BYTES = 26 * 4;               // 26 rows of map cells, 32 bits a row
const EAR = 208;                        // an utterance's code: 16 frames of 13 bands
const ANSWER_FLOATS = 8;                // six slot answers, the head's bearing, the curiosity pay
const EVENT_FLOATS = 3;                 // an event: its place among the room's event names, an id, a value
const LIFTED = 17;                      // the event `lifted`: the hand took the body off the floor
const EVERY = 10;                       // a fright comes at most once in this many moments
const TRAITS = ['bold', 'warm', 'touchy', 'jumpy', 'sunny', 'keen'];
const REST = '1,1,0,1,0,0';             // the placeholder's answers: stay, no turn, no hop, hold, quiet, up
const STOPPED = '1,1,0,0,0,0';          // a body a fright stopped lets go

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
const live = (m, eventsAt = 0, events = 0) => lib.mind_moment(m, sensesAt, SENSE_FLOATS, 0, 0, litAt, LIT_BYTES, eventsAt, events);
const read = (m = mind) => JSON.parse(new TextDecoder().decode(take(lib.mind_view(m))));
const body = (m = mind) => {
  check(lib.mind_answer(m, answer, ANSWER_FLOATS) === ANSWER_FLOATS, 'mind_answer writes eight floats');
  return Array.from(new Float32Array(lib.memory.buffer, answer, 6)).join(',');
};

// the view of the first moment tells what this Mochi was born with, and the next one does not
live(mind);
const born = read().born;
check(born && TRAITS.every(name => Number.isFinite(born[name])), `the first view tells the traits (${JSON.stringify(born)})`);
check(Object.keys(born.taste).length === 10 && Number.isFinite(born.taste.ball), 'and a taste for each kind of toy');
check(Math.abs(born.bold - 1.1218918795065198) < 1e-9 && Math.abs(born.sunny - 0.03353306676179635) < 1e-9
  && Math.abs(born.taste.other - 0.8647668300165491) < 1e-9, `the traits of the seed 7 (${born.bold}, ${born.sunny}, ${born.taste.other})`);
for (let n = 0; n < 2; n++) live(mind);
check(lib.mind_answer(mind, answer, ANSWER_FLOATS) === ANSWER_FLOATS, 'mind_answer writes eight floats');
const told = Array.from(new Float32Array(lib.memory.buffer, answer, ANSWER_FLOATS));
check(told.join(',') === `${REST},0,0`, `the placeholder answers stay, with the head ahead and no curiosity (${told})`);

const view = read();
check(!('born' in view), 'a later view tells no traits');
for (const field of ['focus', 'believed', 'surprise', 'pay', 'answers', 'resting', 'at', 'heading', 'mood', 'trust',
  'fright', 'recall', 'shown']) {
  check(field in view, `the view holds ${field}`);
}
check(Math.abs(view.at[0] - 2.0) < 1e-3 && Math.abs(view.at[1] - 1.6) < 1e-3, `the view gives the room's own place (${view.at})`);
check(Math.abs(view.heading) < 1e-3, `and the room's own heading (${view.heading})`);
check(view.mood > 0 && view.mood < 1 && Math.abs(view.trust - 0.3 * born.bold) < 1e-4, `a mood, and the trust a life begins at times bold (${view.mood}, ${view.trust})`);
check(view.fright === false && !('fright' in view.pay), 'a quiet moment holds no fright');
for (const field of ['acts', 'wanted', 'word', 'event']) check(field in view.recall, `the view's recall holds ${field}`);

// an event of the room reaches the mind: lifted by a hand it trusts little, it takes a fright
const eventsAt = room(EVENT_FLOATS * 4);
put(eventsAt, Float32Array.from([LIFTED, 0, 0.4]));
live(mind, eventsAt, 1);
const lifted = read();
check(lifted.fright === true && lifted.pay.fright < 0, `a lift frightens a newborn (${JSON.stringify(lifted.pay)})`);
check(lifted.trust < view.trust && lifted.mood < view.mood, 'and its trust and its mood fall');
// the fright stops the body: it stays, does not hop and lets go, for six moments times its `jumpy`
const start = Math.round(6 * born.jumpy);
check(body() === STOPPED && lifted.answers.join(',') === STOPPED, `a frightened body is stopped (${body()})`);

// a sharp sound: sooner after a fright than one may come again it frightens no one
lib.mind_scold(mind);
live(mind);
check(read().fright === false, 'a sharp sound too soon after a fright is no fright');
for (let n = 2; n < EVERY; n++) {
  live(mind);
  check(body() === (n < start ? STOPPED : REST), `moment ${n} after the fright: stopped for ${start} moments (${body()})`);
}
lib.mind_scold(mind);
live(mind);
const shouted = read();
check(shouted.fright === true && shouted.pay.fright < 0 && body() === STOPPED, 'a sharp sound frightens at the next moment, and the body is stopped');

// genes by name: with `startle` at 0 a fright stops no body
const text = words => { const data = new TextEncoder().encode(words); const at = room(data.byteLength); put(at, data); return [at, data.byteLength]; };
const genes = words => { const [at, len] = text(words); const taken = lib.mind_genes(mind, at, len); lib.mind_release(at); return taken; };
check(genes('{"startle": 0, "consolidation": null}') === 1, 'mind_genes takes genes by name');
check(genes('{"tail": 1}') === 0 && genes('{"startle": 0.5}') === 0 && genes('startle') === 0, 'and refuses a name that is no gene, a value of another kind and a text that is no JSON');
for (let n = 0; n < EVERY; n++) live(mind);
lib.mind_scold(mind);
live(mind);
check(read().fright === true && body() === REST, 'with the gene startle at 0 a fright stops no body');

// a knock of the player's hand on the floor takes the head at the next moment
lib.mind_knock(mind, 2.3, 1.2);
live(mind);
const knocked = read();
check(lib.mind_answer(mind, answer, ANSWER_FLOATS) === ANSWER_FLOATS, 'the answer after a knock');
const turned = new Float32Array(lib.memory.buffer, answer, ANSWER_FLOATS)[6];
check(knocked.orient === 'knock' && Math.abs(turned) > 0.1, `a knock turns the head to it (${knocked.orient}, ${turned})`);
live(mind);
check(read().orient === null, 'and is named at its moment alone');

// another room: the mind lives on
lib.mind_move(mind);
live(mind);
check(body() === REST && read().believed.length === 0, 'after a change of room the mind lives its next moment');

const saved = take(lib.mind_save(mind));
check(new TextDecoder().decode(saved.subarray(0, 10)) === 'MOCHI-MIND', 'a save begins as a save of the mind');
const savedAt = room(saved.byteLength);
put(savedAt, saved);
const again = lib.mind_load(savedAt, saved.byteLength);
check(again !== 0, 'mind_load reads what mind_save gave');
check(lib.mind_load(savedAt, 4) === 0, 'and refuses bytes cut short');
live(again);
check(lib.mind_answer(again, answer, ANSWER_FLOATS) === ANSWER_FLOATS, 'the loaded mind lives a moment');
check(JSON.stringify(read(again).born) === JSON.stringify(born), 'and tells the traits it was saved with at its first moment');
lib.mind_drop(again);

// the bytes of a brain alone are a newborn: born from the seed given, or from the seed 0
const [brainAt, brainLen] = text('placeholder');
const other = lib.mind_born(brainAt, brainLen, 21);
check(other !== 0, 'mind_born makes a newborn around a brain of bytes');
live(other);
const others = read(other).born;
check(others && others.bold !== born.bold && Math.abs(read(other).trust - Math.min(1, 0.3 * others.bold)) < 1e-4, `a newborn of another seed has traits of its own (${others.bold})`);
lib.mind_drop(other);
check(lib.mind_born(savedAt, saved.byteLength, 21) === 0, 'mind_born takes no save');
const plain = lib.mind_load(brainAt, brainLen);
check(plain !== 0, 'mind_load reads the bytes of a brain alone');
lib.mind_drop(plain);
lib.mind_drop(mind);
for (const ptr of [answer, sensesAt, litAt, earAt, eventsAt, savedAt, brainAt]) lib.mind_release(ptr);

console.log(`${path}: ${bytes.byteLength} bytes, no imports, ${CALLS.length} calls answered`);
console.log(`view: ${Object.keys(view).join(', ')}`);
