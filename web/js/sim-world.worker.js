// The room's worker: the physics at a fixed step of 1/60 s, a scene to the page after every tick that
// stepped, and the senses to the mind every 6 steps. The room never waits for the mind: a moment the
// mind is too busy for is passed over (the room keeps summing the pay and the events until the mind
// takes its next senses). An answer is for one moment, as it was at school, where the room waited for
// every answer: in a moment passed over the body stays where it is (IDLE), its head and its lying as
// they were, until the next answer arrives.
//
// Every call into the module goes through `room` below; the export names come from sim-wasm.js.

import { loadModule } from './wasm-abi.js';

const MOST_EVENTS = 64;                 // events read for one moment
// the answer of a moment passed over, slot by slot: drive `stay`, turn `none`, no hop, the mouth
// `hold`s, quiet; the lie slot keeps its last answer
const IDLE = [1, 1, 0, 1, 0];
let lib = null, room = null, port = null;
let dt = 1 / 60, stepsPerMoment = 6;
let running = false, timer = 0, last = 0, owed = 0, sinceMoment = 0, moment = 0, mindFree = true;
let held = null;                        // the last answer while it moves the body: {answers, head}
const stats = { steps: 0, stepMs: 0, moments: 0, missed: 0, at: 0 };

/** The room module behind seven plain functions. */
function open(module, layout, handle) {
  const per = { seen: layout.seen.floats_per_thing, event: layout.events.floats_per_event };
  const cap = { senses: layout.senses.floats, seen: layout.seen.most * per.seen, lit: layout.lit.bytes, events: MOST_EVENTS * per.event };
  const out = { senses: module.room(cap.senses * 4), seen: module.room(cap.seen * 4), lit: module.room(cap.lit), events: module.room(cap.events * 4) };
  return {
    step: () => module.call('step', handle),
    scene: () => module.take(module.call('scene', handle)),
    /** One player message as a JSON line; the answer as text. */
    message(line) {
      const [ptr, len] = module.putText(line);
      const answer = module.call('message', handle, ptr, len);
      module.release(ptr);
      return module.takeText(answer);
    },
    /** The senses of this instant for the mind, with the pay and the events since the last call. */
    senses() {
      module.call('sense', handle);
      const senses = module.floats(out.senses, module.call('senses', handle, out.senses, cap.senses));
      const things = module.call('seen', handle, out.seen, cap.seen);
      const lit = module.bytes(out.lit, module.call('lit', handle, out.lit, cap.lit));
      const events = module.call('events', handle, out.events, cap.events);
      return { senses, things, seen: module.floats(out.seen, things * per.seen), lit, count: events, events: module.floats(out.events, events * per.event) };
    },
    /** The mind's answer: six slot answers, the bearing the head turns to, the moment's curiosity pay. */
    act(answers, head, curiosity) {
      module.call('act', handle, ...answers.slice(0, 6).map(a => a >>> 0));
      if (Number.isFinite(head)) module.call('head', handle, head);
      if (Number.isFinite(curiosity) && curiosity > 0) module.call('curiosity', handle, curiosity);
    },
    save: () => module.takeText(module.call('save', handle)),
    close: () => module.call('drop', handle),
  };
}

async function init(message) {
  lib = await loadModule(message.url, message.names);
  const layout = JSON.parse(lib.takeText(lib.call('layout')));
  let handle = 0;
  if (message.room) {
    const [ptr, len] = lib.putText(message.room);
    handle = lib.call('load', ptr, len);
    lib.release(ptr);
    if (!handle) throw new Error('unreadable: the room module could not read the stored room');
  } else handle = lib.call('fresh', message.seed >>> 0, message.firstRoom.difficulty);
  if (!handle) throw new Error('the room module gave no room');
  room = open(lib, layout, handle);
  dt = 1 / message.hz; stepsPerMoment = message.stepsPerMoment;
  port = message.port;
  port.onmessage = event => {
    const answer = event.data;
    if (answer.type !== 'act' || !room) return;
    room.act(answer.answers, answer.head, answer.curiosity);
    held = { answers: answer.answers, head: answer.head };
    mindFree = true;
  };
  postMessage({ type: 'ready', layout });
  sendScene();
}

function sendScene() {
  const bytes = room.scene();
  if (bytes) postMessage({ type: 'scene', bytes }, [bytes]);
}

function offerMoment() {
  if (!mindFree) {
    stats.missed++;
    if (held) {                         // its moment is over: the body stays until the next answer
      room.act([...IDLE, held.answers[5] >>> 0], held.head, 0);
      held = null;
    }
    return;
  }
  const s = room.senses();
  mindFree = false;
  stats.moments++;
  port.postMessage({ type: 'senses', n: ++moment, senses: s.senses, things: s.things, seen: s.seen, lit: s.lit, count: s.count, events: s.events },
    [s.senses.buffer, s.seen.buffer, s.lit.buffer, s.events.buffer]);
}

function tick() {
  if (!running) return;
  const now = performance.now();
  owed = Math.min(owed + (now - last) / 1000, 8 * dt);         // after a stall the room does not race to catch up
  last = now;
  let stepped = 0;
  const began = performance.now();
  while (owed >= dt) {
    room.step();
    owed -= dt; stepped++;
    if (++sinceMoment >= stepsPerMoment) { sinceMoment = 0; offerMoment(); }
  }
  if (stepped) {
    stats.steps += stepped; stats.stepMs += performance.now() - began;
    sendScene();
  }
  if (now - stats.at >= 1000) {
    postMessage({ type: 'stats', who: 'world', steps: stats.steps, stepMs: stats.steps ? stats.stepMs / stats.steps : 0, moments: stats.moments, missed: stats.missed });
    stats.steps = 0; stats.stepMs = 0; stats.moments = 0; stats.missed = 0; stats.at = now;
  }
  timer = setTimeout(tick, Math.max(1, (dt - owed) * 1000));
}

function run() { if (!running && room) { running = true; last = performance.now(); owed = 0; tick(); } }
function halt() { running = false; clearTimeout(timer); }
const fault = error => { halt(); postMessage({ type: 'failed', reason: String((error && error.message) || error) }); };

onmessage = event => {
  const message = event.data;
  try {
    if (message.type === 'init') init(message).catch(fault);
    else if (message.type === 'run' || message.type === 'resume') run();
    else if (message.type === 'pause') halt();
    else if (message.type === 'stop') { halt(); if (room) room.close(); room = null; close(); }
    else if (!room) return;
    else if (message.type === 'player') postMessage({ type: 'reply', id: message.id, text: room.message(message.line) });
    else if (message.type === 'save') postMessage({ type: 'saved', id: message.id, room: room.save() });
  } catch (error) { fault(error); }
};
