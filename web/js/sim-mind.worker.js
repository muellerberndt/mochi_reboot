// The mind's worker: one moment for every set of senses the room sends, the answer back to the room,
// and the mind view to the page. A moment takes as long as it takes; the room goes on meanwhile.
//
// Every call into the module goes through `mind` below; the export names come from sim-wasm.js.

import { loadModule } from './wasm-abi.js';

const ANSWER_FLOATS = 8;                // six slot answers, the head's bearing, the curiosity pay
let lib = null, mind = null, port = null;
const stats = { moments: 0, ms: 0, at: 0 };

/** The mind module behind six plain functions. */
function open(module, handle) {
  const rooms = new Map();              // lasting buffers of the module, one per input, grown when an input grows
  const hold = (name, data) => {
    let held = rooms.get(name);
    if (!held || held.size < data.byteLength) {
      if (held) module.release(held.ptr);
      held = { ptr: module.room(Math.max(64, data.byteLength * 2)), size: Math.max(64, data.byteLength * 2) };
      rooms.set(name, held);
    }
    module.fill(held.ptr, data);
    return held.ptr;
  };
  const answer = module.room(ANSWER_FLOATS * 4);
  return {
    hear(code, key) {
      if (key && key.length) module.call('hearKey', handle, hold('ear', code), code.length, hold('key', key), key.length);
      else module.call('hear', handle, hold('ear', code), code.length);
    },
    scold() { module.call('scold', handle); },
    knock(pos) { module.call('knock', handle, Number(pos[0]), Number(pos[1])); },
    /** One moment: the room's senses in, the answer for the body out. */
    moment(s) {
      module.call('moment', handle, hold('senses', s.senses), s.senses.length, hold('seen', s.seen), s.things,
        hold('lit', s.lit), s.lit.length, hold('events', s.events), s.count);
      const wrote = module.call('answer', handle, answer, ANSWER_FLOATS);
      const a = module.floats(answer, Math.min(wrote, ANSWER_FLOATS));
      return { answers: Array.from(a.subarray(0, 6), v => Math.max(0, Math.round(v))), head: a[6], curiosity: a[7] };
    },
    view: () => module.take(module.call('view', handle)),
    save: () => module.take(module.call('save', handle)),
    close: () => module.call('drop', handle),
  };
}

/** The bytes of a response; gzip (its first two bytes 1f 8b) is unpacked here, since a static host
 *  serves a .gz file as it lies. */
async function unpacked(response) {
  const bytes = await response.arrayBuffer();
  const head = new Uint8Array(bytes, 0, Math.min(2, bytes.byteLength));
  if (head[0] !== 0x1f || head[1] !== 0x8b) return bytes;
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Response(stream).arrayBuffer();
}

async function init(message) {
  lib = await loadModule(message.url, message.names);
  // A stored brain is loaded. A fresh Mochi is the module's own newborn; a module that carries none
  // (its `fresh` gives 0) is given the newborn brain the site ships beside it, born from the seed.
  const load = (bytes, what, ...seed) => {
    const ptr = lib.put(bytes);
    const handle = lib.call(seed.length ? 'born' : 'load', ptr, bytes.byteLength, ...seed);
    lib.release(ptr);
    if (!handle) throw new Error(`unreadable: the mind module could not read ${what}`);
    return handle;
  };
  let handle = 0;
  if (message.brain && message.brain.byteLength) handle = load(message.brain, 'the stored brain');
  else {
    handle = lib.call('fresh', message.seed >>> 0);
    if (!handle && message.newborn) {
      let response;
      try { response = await fetch(message.newborn, { cache: 'no-cache' }); } catch (error) { throw new Error(`missing: ${message.newborn} could not be fetched (${error.message})`); }
      if (!response.ok) throw new Error(`missing: ${message.newborn} answered HTTP ${response.status}`);
      handle = load(await unpacked(response), 'the newborn brain', message.seed >>> 0);
    }
  }
  if (!handle) throw new Error('the mind module gave no mind');
  mind = open(lib, handle);
  port = message.port;
  port.onmessage = event => {
    const s = event.data;
    if (s.type !== 'senses' || !mind) return;
    try {
      const began = performance.now();
      const answer = mind.moment(s);
      port.postMessage({ type: 'act', n: s.n, ...answer });
      const view = mind.view();
      if (view) postMessage({ type: 'mind', bytes: view }, [view]);
      stats.moments++; stats.ms += performance.now() - began;
      if (began - stats.at >= 1000) {
        postMessage({ type: 'stats', who: 'mind', moments: stats.moments, momentMs: stats.ms / stats.moments });
        stats.moments = 0; stats.ms = 0; stats.at = began;
      }
    } catch (error) { fault(error); }
  };
  postMessage({ type: 'ready' });
}

const fault = error => postMessage({ type: 'failed', reason: String((error && error.message) || error) });

onmessage = event => {
  const message = event.data;
  try {
    if (message.type === 'init') init(message).catch(fault);
    else if (message.type === 'stop') { if (mind) mind.close(); mind = null; close(); }
    else if (!mind) return;
    else if (message.type === 'heard') {             // an utterance for the ear, a sharp sound, or both in one
      if (message.code) mind.hear(message.code, message.key || null);
      if (message.loud) mind.scold();
    }
    else if (message.type === 'knock') {             // the player's hand knocks on the floor at [x, z] of the room
      if (Array.isArray(message.pos) && message.pos.length === 2) mind.knock(message.pos);
    }
    else if (message.type === 'save') {
      const bytes = mind.save();
      postMessage({ type: 'saved', id: message.id, bytes }, bytes ? [bytes] : []);
    }
  } catch (error) { fault(error); }
};
