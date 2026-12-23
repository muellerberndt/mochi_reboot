// The simulation as WebAssembly: the room in one worker at 60 Hz, the mind in a second worker at
// 10 Hz. The room never waits for the mind. This file is the page's side of both workers.
//
// ---------------------------------------------------------------------------------------------------
// The exports of the two modules. These tables are the only place the names are written; the workers
// receive them from here and call a function by the name on the left.
//
// Both modules are plain C-ABI WebAssembly (no generated bindings) and export their linear memory.
// One convention holds for both (wasm-abi.js):
//
//   buffer(len) -> ptr      len bytes inside the module, aligned to 8, for the page to write into
//   bufferLen(ptr) -> len   the length of a buffer of the module
//   release(ptr)            gives a buffer back
//   text out                a function that answers with text or bytes returns a buffer of the module
//   numbers out             (.., out, cap) -> count: the module writes into a buffer the page passes
//   handle                  the room or the mind the call is about; 0 means there is none
//
// The room's table is the C ABI of the room module as it stands (world/src/abi.rs). The mind's table
// is the same shape, asked of the mind module.

export const FILES = {
  world: 'wasm/mochi_world.wasm',
  mind: 'wasm/mochi_mind.wasm',
  newborn: 'wasm/newborn.brain.gz',    // fetched only when the mind module carries no newborn of its own (its `fresh` gives 0), then born from the seed; gzip, unpacked in the mind's worker
};

export const EXPORTS = {
  world: {
    memory: 'memory',
    buffer: 'world_buffer',            // (len) -> ptr
    bufferLen: 'world_buffer_len',     // (ptr) -> len
    release: 'world_release',          // (ptr)
    layout: 'world_layout',            // () -> text        JSON: the layout of the number buffers, the stock things
    fresh: 'world_furnished',          // (seed: u32, difficulty: f32) -> handle   a first room drawn from the seed
    load: 'world_load',                // (ptr, len) -> handle   from the text `save` gave; 0 when it cannot be read
    drop: 'world_drop',                // (handle)
    step: 'world_step',                // (handle)          one physics step of 1/60 s
    scene: 'world_scene',              // (handle) -> text  the scene as JSON, with the events since the last call
    message: 'world_message',          // (handle, ptr, len) -> text   one player message as JSON; the answer as JSON
    sense: 'world_sense',              // (handle)          computes the senses of this instant; the four below read them
    senses: 'world_senses',            // (handle, out: f32*, cap) -> count   the sense values, the pay, the needs, the pose
    seen: 'world_seen',                // (handle, out: f32*, cap) -> things  the things in view, 14 values each
    lit: 'world_lit',                  // (handle, out: u8*, cap) -> bytes    the mask of the map cells in view
    events: 'world_events',            // (handle, out: f32*, cap) -> events  the events since the last senses, 3 values each
    act: 'world_act',                  // (handle, drive, turn, hop, mouth, voice, lie)   the six answers; they hold until the next call
    head: 'world_set_head',            // (handle, bearing: f32)   the bearing the head turns to
    curiosity: 'world_curiosity',      // (handle, amount: f32)    the curiosity pay of the moment
    save: 'world_save',                // (handle) -> text  the room as a compact description
  },
  mind: {
    memory: 'memory',
    buffer: 'mind_buffer',             // (len) -> ptr
    bufferLen: 'mind_buffer_len',      // (ptr) -> len
    release: 'mind_release',           // (ptr)
    fresh: 'mind_new',                 // (seed: u32) -> handle    a newborn of the module's own; 0 when it carries none
    born: 'mind_born',                 // (ptr, len, seed: u32) -> handle   a Mochi of the seed around the newborn brain of these bytes; 0 for a save or no brain
    load: 'mind_load',                 // (ptr, len) -> handle     from the bytes `save` gave; 0 when they cannot be read
    drop: 'mind_drop',                 // (handle)
    hear: 'mind_hear',                 // (handle, code: f32*, count)   an utterance's code of 208 values, for the ear
    hearKey: 'mind_hear_key',          // (handle, code: f32*, count, key: f32*, keyCount)   the same with the key of the spoken take
    scold: 'mind_scold',               // (handle)          a sharp sound: a fright with no hand in it, at the next moment
    genes: 'mind_genes',               // (handle, ptr, len) -> 1 or 0   genes by name, as JSON text; 0 with no gene changed
    move: 'mind_move',                 // (handle)          another room: the map is emptied, the next moment is the first on its clock
    knock: 'mind_knock',               // (handle, x: f32, z: f32)   the player's hand knocks on the floor at x, z of the room
    moment: 'mind_moment',             // (handle, senses: f32*, count, seen: f32*, things, lit: u8*, bytes, events: f32*, events)
                                       //                   one moment on what the room's four buffers held
    answer: 'mind_answer',             // (handle, out: f32*, cap) -> count   8 values: the six slot answers, the head's bearing, the curiosity pay
    view: 'mind_view',                 // (handle) -> text  the mind view of the last moment as JSON
    save: 'mind_save',                 // (handle) -> bytes the brain's state
  },
};

// A newborn's first room is the room module's to draw: `fresh` is called with the pet's seed and this.
const FIRST_ROOM = { difficulty: 0.3 };

// A module may import nothing. If it asks for one of these from "env", the worker supplies it:
//   host_log(ptr, len)     a line of UTF-8 for the console
//   host_now() -> f64      milliseconds, from performance.now()
// Any other import stops the load with a message that names it.

// ---------------------------------------------------------------------------------------------------
// The messages between the page and the workers.
//
//   page -> world    {type: 'init', url, names, seed, room, firstRoom, hz, stepsPerMoment}  with a MessagePort to the mind
//                    {type: 'run'} {type: 'pause'} {type: 'resume'} {type: 'stop'}
//                    {type: 'player', id, line}       one JSON line
//                    {type: 'save', id}
//   world -> page    {type: 'ready', layout} or {type: 'failed', reason}
//                    {type: 'scene', bytes}           the scene JSON as UTF-8, after every tick that stepped
//                    {type: 'reply', id, text}        the room's answer to a player message, as JSON
//                    {type: 'saved', id, room}        the room description, a text
//                    {type: 'stats', ...}             once a second: steps, moments offered, moments the mind missed
//   page -> mind     {type: 'init', url, names, seed, brain, newborn}  with the other MessagePort
//                    {type: 'heard', code, key, loud} a Float32Array of 208 values, the take's key or null; loud for a sharp sound (then code may be null)
//                    {type: 'save', id} {type: 'stop'}
//   mind -> page     {type: 'ready'} or {type: 'failed', reason}
//                    {type: 'mind', bytes}            the mind view JSON as UTF-8, after every moment
//                    {type: 'saved', id, bytes}       the brain's bytes
//   world -> mind    {type: 'senses', n, senses, things, seen, lit, count, events}   every 6 steps, if the mind
//                    has answered the last one: three Float32Arrays and a Uint8Array as the room wrote them,
//                    `things` and `count` the numbers of things seen and of events
//   mind -> world    {type: 'act', n, answers, head, curiosity}   six slot answers, the head's bearing, the
//                    curiosity pay; the room applies them when they arrive
//
// Scenes, mind views, senses and brains travel as transferred buffers.
//
// With ?bridge=1 in the address, sim-bridge.worker.js takes the mind worker's place and speaks the same
// messages: the mind runs in a local process (nursery/bridge.py), a tool for work on the interactions.
// There &pace=0.5 runs the room at half its speed, so that a mind that takes up to a fifth of a second
// for a moment is given every moment.

import { CLOCK, EAR_CODE, playerLine, takeLayout } from './contract.js';

const BRIDGE = new URLSearchParams(location.search).get('bridge') === '1';
const PACE = BRIDGE ? Math.min(1, Math.max(0.05, Number(new URLSearchParams(location.search).get('pace')) || 1)) : 1;
const RUN_WHILE_HIDDEN = false;        // a hidden tab pauses the room; the life goes on when it shows again
const decoder = new TextDecoder();
const readJson = bytes => (bytes && bytes.byteLength ? JSON.parse(decoder.decode(new Uint8Array(bytes))) : null);
const readText = text => { try { return text ? JSON.parse(text) : null; } catch { return null; } };

function missingReport(missing, detail) {
  return {
    title: 'Mochi\u2019s room cannot open here',
    lines: [
      'The room and the mind are two WebAssembly files that this page loads from its own folder.',
      ...missing.map(file => `Missing: ${file}`),
      'Put the files there and load the page again.',
    ],
    files: missing,
    detail: detail || '',
  };
}

export function create(emit) {
  let world = null, mind = null, nextId = 1, started = false;
  const waiting = new Map();

  const ask = (worker, message, transfer) => new Promise((resolve, reject) => {
    const id = nextId++;
    waiting.set(id, { resolve, reject });
    worker.postMessage({ ...message, id }, transfer || []);
  });
  const settle = (id, value) => { const w = waiting.get(id); if (w) { waiting.delete(id); w.resolve(value); } };

  function fail(report) {
    stop();
    emit.error(report);
  }

  function stop() {
    for (const worker of [world, mind]) if (worker) { try { worker.postMessage({ type: 'stop' }); } catch { /* gone */ } worker.terminate(); }
    world = mind = null; started = false;
    for (const w of waiting.values()) w.resolve(null);
    waiting.clear();
  }

  async function check() {
    const missing = [];
    let detail = '';
    for (const key of BRIDGE ? ['world'] : ['world', 'mind']) {
      try {
        const response = await fetch(FILES[key], { method: 'HEAD', cache: 'no-store' });
        if (!response.ok) { missing.push(FILES[key]); detail = `${FILES[key]}: HTTP ${response.status}`; }
      } catch (error) { missing.push(FILES[key]); detail = `${FILES[key]}: ${error.message}`; }
    }
    if (BRIDGE && !missing.length) {
      const there = await fetch(new URL('../bridge/ping', import.meta.url), { cache: 'no-store' }).then(response => response.json()).then(answer => !!answer && answer.ok === true, () => false);
      if (!there) return { ok: false, title: 'The bridge does not answer', lines: ['With ?bridge=1 in the address the mind runs in a local process, and none answers at this address.', 'Start nursery/bridge.py and open the address it prints.'], detail: '' };
    }
    return missing.length ? { ok: false, ...missingReport(missing, detail) } : { ok: true };
  }

  function start({ seed, room, brain }) {
    stop();
    return new Promise((resolve, reject) => {
      const link = new MessageChannel();
      world = new Worker(new URL('./sim-world.worker.js', import.meta.url), { type: 'module' });
      mind = new Worker(new URL(BRIDGE ? './sim-bridge.worker.js' : './sim-mind.worker.js', import.meta.url), { type: 'module' });
      let ready = 0, done = false;
      let layout = null;
      const failed = (who, reason) => {
        if (done) return;
        done = true;
        const part = who === 'world' ? 'room' : 'mind';
        const report = /^missing/.test(reason) ? missingReport([Object.values(FILES).find(file => file && reason.includes(file)) || FILES[who]], reason)
          : /^unreadable/.test(reason) ? { title: `Mochi\u2019s ${part} could not be read`, lines: [`What this browser stored of the ${part} does not open in the ${part} module of this page.`, 'Nothing was changed. With ?dev=1 in the address, the name plate can save Mochi to a file.'], detail: reason }
            : { title: 'Mochi\u2019s room cannot open here', lines: [`The ${part} module did not start.`], detail: reason };
        fail(report);
        reject(new Error(reason));
      };
      const oneReady = () => {
        if (++ready < 2 || done) return;
        done = true; started = true;
        world.postMessage({ type: 'run' });
        resolve({ layout });
      };
      world.onmessage = event => {
        const m = event.data;
        if (m.type === 'scene') emit.scene(readJson(m.bytes));
        else if (m.type === 'reply') settle(m.id, readText(m.text));
        else if (m.type === 'saved') settle(m.id, m.room);
        else if (m.type === 'stats') emit.stats(m);
        else if (m.type === 'ready') { layout = m.layout; takeLayout(layout); oneReady(); }
        else if (m.type === 'failed') { if (started) fail({ title: 'The room stopped', lines: ['The room module reported a fault.'], detail: m.reason }); else failed('world', m.reason); }
      };
      mind.onmessage = event => {
        const m = event.data;
        if (m.type === 'mind') emit.mind(readJson(m.bytes));
        else if (m.type === 'saved') settle(m.id, m.bytes);
        else if (m.type === 'stats') emit.stats(m);
        else if (m.type === 'ready') oneReady();
        else if (m.type === 'failed') { if (started) fail({ title: 'The mind stopped', lines: ['The mind module reported a fault.'], detail: m.reason }); else failed('mind', m.reason); }
      };
      world.onerror = event => failed('world', event.message || 'The room worker did not load.');
      mind.onerror = event => failed('mind', event.message || 'The mind worker did not load.');
      const at = name => new URL(`../${FILES[name]}`, import.meta.url).href;
      world.postMessage({ type: 'init', url: at('world'), names: EXPORTS.world, seed, room: typeof room === 'string' ? room : null, firstRoom: FIRST_ROOM,
        hz: CLOCK.physicsHz * PACE, stepsPerMoment: CLOCK.stepsPerMoment, port: link.port1 }, [link.port1]);
      const brainCopy = brain ? (brain instanceof ArrayBuffer ? brain.slice(0) : brain) : null;
      mind.postMessage({ type: 'init', url: at('mind'), names: EXPORTS.mind, seed, brain: brainCopy, newborn: FILES.newborn ? at('newborn') : null, port: link.port2 },
        brainCopy instanceof ArrayBuffer ? [link.port2, brainCopy] : [link.port2]);
    });
  }

  function send(message) {
    if (!world || !started) return Promise.resolve(null);
    // an utterance is the mind's to hear; the room is told that a voice was heard
    if (message.heard && Array.isArray(message.heard.code) && message.heard.code.length === EAR_CODE) {
      const code = Float32Array.from(message.heard.code);
      const key = Array.isArray(message.heard.key) && message.heard.key.length ? Float32Array.from(message.heard.key) : null;
      mind.postMessage({ type: 'heard', code, key, loud: !!message.heard.loud }, key ? [code.buffer, key.buffer] : [code.buffer]);
      return ask(world, { type: 'player', line: playerLine({ heard: {} }) });
    }
    if (message.heard && message.heard.loud) {       // a sharp sound that is no utterance
      mind.postMessage({ type: 'heard', code: null, loud: true });
      return Promise.resolve(null);
    }
    if (message.knock && Array.isArray(message.knock.pos) && message.knock.pos.length === 2) {   // the hand knocks on the floor: the mind's to hear
      mind.postMessage({ type: 'knock', pos: message.knock.pos.map(Number) });
      return Promise.resolve(null);
    }
    return ask(world, { type: 'player', line: playerLine(message) });
  }

  async function save() {
    if (!world || !mind || !started) return null;
    const [room, brain] = await Promise.all([ask(world, { type: 'save' }), ask(mind, { type: 'save' })]);
    if (!room || !brain) return null;
    return { room, brain };
  }

  const pause = () => { if (world && started) world.postMessage({ type: 'pause' }); };
  const resume = () => { if (world && started) world.postMessage({ type: 'resume' }); };
  if (!RUN_WHILE_HIDDEN) document.addEventListener('visibilitychange', () => (document.hidden ? pause() : resume()));

  return { check, start, send, save, pause, resume, stop };
}
