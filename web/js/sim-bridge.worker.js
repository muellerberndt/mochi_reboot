// The bridge's worker: it stands in the mind worker's place when the address carries ?bridge=1. The
// mind runs in a local process (nursery/bridge.py), which serves this page as well. Every set of
// senses the room sends goes there as one JSON request; the answer goes back to the room and the
// mind view to the page.
//
// One request is under way at a time: a `heard` and a `save` take their turn between two moments.
// The room offers its next senses when an answer has arrived, so a late answer costs the moments in
// between and nothing queues up here.
//
// The messages are those of sim-mind.worker.js (the list at the top of sim-wasm.js). The brain stays
// with the bridge. A `save` asks the bridge to write it and gives the page a few bytes to store in
// its place: the brain the page had stored before, untouched, or the marker below.

const BRIDGE = new URL('../bridge/', self.location.href);
const MARKER = new TextEncoder().encode('bridge');     // what a pet's store holds where the brain stays with the bridge
const encoder = new TextEncoder();
let port = null, running = false, stored = null;
let turn = Promise.resolve();           // the requests, one after the other
let asked = false;                      // a moment is with the bridge
const stats = { moments: 0, ms: 0, bridgeMs: 0, passed: 0, at: 0 };

/** One request to the bridge; its answer as an object. */
async function ask(what, body) {
  let response;
  try {
    response = await fetch(new URL(what, BRIDGE), { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body), cache: 'no-store' });
  } catch (error) { throw new Error(`the bridge at ${BRIDGE.href} does not answer (${error.message})`); }
  let answer = null;
  try { answer = await response.json(); } catch { /* no JSON: the status tells it */ }
  if (!response.ok || !answer) throw new Error(`the bridge answered ${what} with HTTP ${response.status}${answer && answer.error ? `: ${answer.error}` : ''}`);
  return answer;
}

/** Runs `work` when every request before it has its answer. */
function inTurn(work) {
  const result = turn.then(work);
  turn = result.catch(() => {});
  return result;
}

const isMarker = bytes => { const b = new Uint8Array(bytes); return b.length === MARKER.length && MARKER.every((v, i) => b[i] === v); };
const fault = error => postMessage({ type: 'failed', reason: String((error && error.message) || error) });

/** One moment: the room's four buffers to the bridge, the answer to the room, the mind view to the page. */
function moment(s) {
  if (asked) { stats.passed++; return; }
  asked = true;
  const began = performance.now();
  inTurn(() => ask('moment', { n: s.n, senses: Array.from(s.senses), things: s.things, seen: Array.from(s.seen), lit: Array.from(s.lit), count: s.count, events: Array.from(s.events) })).then(answer => {
    asked = false;
    if (!running) return;
    port.postMessage({ type: 'act', n: s.n, answers: answer.answers, head: answer.head, curiosity: answer.curiosity });
    if (answer.view) {
      const bytes = encoder.encode(JSON.stringify(answer.view)).buffer;
      postMessage({ type: 'mind', bytes }, [bytes]);
    }
    const now = performance.now();
    stats.moments++; stats.ms += now - began; stats.bridgeMs += Number(answer.ms) || 0;
    if (now - stats.at >= 1000) {
      // momentMs: from the senses to the answer, as the room waits; bridgeMs: the part of it the mind took
      postMessage({ type: 'stats', who: 'mind', moments: stats.moments, momentMs: stats.ms / stats.moments, bridgeMs: stats.bridgeMs / stats.moments, passed: stats.passed });
      stats.moments = 0; stats.ms = 0; stats.bridgeMs = 0; stats.passed = 0; stats.at = now;
    }
  }).catch(fault);
}

async function init(message) {
  const brain = message.brain instanceof ArrayBuffer && message.brain.byteLength ? message.brain : null;
  stored = brain && !isMarker(brain) ? brain : null;
  await inTurn(() => ask('init', { seed: message.seed >>> 0 }));
  port = message.port;
  port.onmessage = event => { if (running && event.data.type === 'senses') moment(event.data); };
  running = true;
  postMessage({ type: 'ready' });
}

onmessage = event => {
  const message = event.data;
  if (message.type === 'init') init(message).catch(fault);
  else if (message.type === 'stop') { running = false; close(); }
  else if (!running) return;
  else if (message.type === 'knock') inTurn(() => ask('knock', { pos: Array.from(message.pos) })).catch(fault);
  else if (message.type === 'heard') inTurn(() => ask('hear', { code: message.code ? Array.from(message.code) : null, key: message.key ? Array.from(message.key) : null, loud: !!message.loud })).catch(fault);
  else if (message.type === 'save') {
    inTurn(() => ask('save', {})).then(() => {
      const bytes = stored ? stored.slice(0) : MARKER.slice().buffer;
      postMessage({ type: 'saved', id: message.id, bytes }, [bytes]);
    }).catch(fault);
  }
};
