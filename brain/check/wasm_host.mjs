// The core's WebAssembly module behind a pipe: this process holds the module and serves its
// C ABI to a caller that writes requests to the standard input and reads replies from the
// standard output (`wasm_core.py` is that caller for the checks).
//
//     node check/wasm_host.mjs path/to/cadence_core.wasm            serve the pipe
//     node check/wasm_host.mjs path/to/cadence_core.wasm --exports  print the exports and end
//
// A request is a length (u32, little-endian) and that many bytes: one byte for the call, then
// the call's fields, each a length (u32) and its bytes.
//
//     0 version      no field                       the reply holds the version (u32)
//     1 probe        name, input                    core_probe
//     2 call         part, method, state, args      core_call
//     3 brain new    state                          core_brain_new; the reply holds the handle
//     4 brain call   handle (i64), method, args     core_brain_call
//     5 brain export handle (i64)                   core_brain_export
//     6 brain drop   handle (i64)                   core_brain_drop
//     7 exports      no field                       the module's exports and memory, as JSON
//
// A reply is a length (u32) and that many bytes: the call's code (i32), the milliseconds the
// call spent inside the module (f64, the clock of `node:perf_hooks` around the exported function alone:
// the copies into and out of the module's memory are outside it), then the call's output.
// The code -100 is the host's own: the output holds the reason as text (a field that does not
// fit, a trap of the module). After a trap the module's memory is not to be trusted, and every
// later request is answered with -100.
//
// The module's memory may grow in any call, and a grown memory is another buffer: every view
// of it is taken anew after the call it follows, and every address and length the module
// gives is checked against the memory's size before it is read.

import { readFileSync, readSync, writeSync } from 'node:fs';
import { performance } from 'node:perf_hooks';

const HOST = -100;
const [path, flag] = process.argv.slice(2);
if (!path) {
  process.stderr.write('usage: node wasm_host.mjs path/to/cadence_core.wasm [--exports]\n');
  process.exit(2);
}
const binary = readFileSync(path);
const module = new WebAssembly.Module(binary);
const needs = WebAssembly.Module.imports(module);
if (needs.length) {
  process.stderr.write(`the module imports ${needs.map((i) => `${i.module}.${i.name}`).join(', ')}: the core imports nothing\n`);
  process.exit(2);
}
const core = new WebAssembly.Instance(module, {}).exports;

function described() {
  return {
    bytes: binary.length,
    exports: WebAssembly.Module.exports(module).map((e) => `${e.name} (${e.kind})`),
    imports: needs.length,
    memory: core.memory.buffer.byteLength,
  };
}

if (flag === '--exports') {
  const told = described();
  process.stdout.write(`${path}: ${told.bytes} bytes, ${told.imports} imports, memory ${told.memory} bytes at the start\n`);
  for (const name of told.exports) process.stdout.write(`  ${name}\n`);
  process.exit(0);
}

// -- the pipe

const pause = new Int32Array(new SharedArrayBuffer(4));

/// Exactly `n` bytes of the standard input, null at its end.
function read(n) {
  const out = Buffer.allocUnsafe(n);
  let at = 0;
  while (at < n) {
    let got = 0;
    try {
      got = readSync(0, out, at, n - at, null);
    } catch (e) {
      if (e.code === 'EAGAIN') {
        Atomics.wait(pause, 0, 0, 1);
        continue;
      }
      if (e.code === 'EOF') return null;
      throw e;
    }
    if (got === 0) {
      if (at === 0) return null;
      throw new Error('the request ends before its length');
    }
    at += got;
  }
  return out;
}

function write(bytes) {
  let at = 0;
  while (at < bytes.length) {
    try {
      at += writeSync(1, bytes, at, bytes.length - at);
    } catch (e) {
      if (e.code !== 'EAGAIN') throw e;
      Atomics.wait(pause, 0, 0, 1);
    }
  }
}

function reply(code, ms, out) {
  const head = Buffer.allocUnsafe(16);
  head.writeUInt32LE(12 + out.length, 0);
  head.writeInt32LE(code, 4);
  head.writeDoubleLE(ms, 8);
  write(head);
  if (out.length) write(out);
}

/// The fields of a request's body after its first byte.
function fields(body) {
  const out = [];
  let at = 1;
  while (at < body.length) {
    if (at + 4 > body.length) throw new Error('a field ends before its length');
    const n = body.readUInt32LE(at);
    at += 4;
    if (at + n > body.length) throw new Error('a field is longer than the request');
    out.push(body.subarray(at, at + n));
    at += n;
  }
  return out;
}

// -- the module's memory

/// Room in the module holding `data`: its address and length, released by the caller.
function put(data) {
  const p = core.core_buffer(data.length) >>> 0;
  if (p === 0) throw new Error(`the module has no room for ${data.length} bytes`);
  // the view is taken after the room: making the room may have grown the memory
  new Uint8Array(core.memory.buffer).set(data, p);
  return [p, data.length];
}

/// One call of an exported function that gives its output through two cells (an address and a
/// length, 4 bytes each): the code, the milliseconds inside the function, the output copied.
/// The cells lie at an odd address: the core writes them with no alignment asked.
function taken(call, args, held) {
  const cells = core.core_buffer(9) >>> 0;
  if (cells === 0) throw new Error('the module has no room for the output cells');
  const at = cells + 1;
  const cleared = new DataView(core.memory.buffer);
  cleared.setUint32(at, 0, true);
  cleared.setUint32(at + 4, 0, true);
  const before = performance.now();
  const code = call(...args, at, at + 4);
  const ms = performance.now() - before;
  let out = Buffer.alloc(0);
  if (code >= 0) {
    const memory = core.memory.buffer;  // anew: the call may have grown the memory
    const view = new DataView(memory);
    const p = view.getUint32(at, true);
    const n = view.getUint32(at + 4, true);
    if (p === 0 || p + n > memory.byteLength) {
      throw new Error(`an output of ${n} bytes at ${p} lies outside the module's memory`);
    }
    out = Buffer.from(new Uint8Array(memory, p, n));  // a copy: the room is released below
    core.core_release(p, n);
  }
  core.core_release(cells, 9);
  for (const [p, n] of held) core.core_release(p, n);
  return [code, ms, out];
}

function handle(field) {
  if (field.length !== 8) throw new Error('a handle is 8 bytes');
  return field.readBigInt64LE(0);
}

function need(given, count) {
  if (given.length !== count) throw new Error(`the call takes ${count} fields, got ${given.length}`);
  return given;
}

function served(body) {
  const given = fields(body);
  switch (body[0]) {
    case 0: {
      need(given, 0);
      const out = Buffer.alloc(4);
      out.writeUInt32LE(core.core_version() >>> 0, 0);
      return [0, 0, out];
    }
    case 1: {
      const held = need(given, 2).map(put);
      return taken(core.core_probe, held.flat(), held);
    }
    case 2: {
      const held = need(given, 4).map(put);
      return taken(core.core_call, held.flat(), held);
    }
    case 3: {
      const [p, n] = put(need(given, 1)[0]);
      const before = performance.now();
      const made = core.core_brain_new(p, n);
      const ms = performance.now() - before;
      core.core_release(p, n);
      const out = Buffer.alloc(8);
      out.writeBigInt64LE(made, 0);
      return [made < 0n ? Number(made) : 0, ms, out];
    }
    case 4: {
      const [which, method, args] = need(given, 3);
      const held = [put(method), put(args)];
      return taken(core.core_brain_call, [handle(which), ...held.flat()], held);
    }
    case 5:
      return taken(core.core_brain_export, [handle(need(given, 1)[0])], []);
    case 6:
      core.core_brain_drop(handle(need(given, 1)[0]));
      return [0, 0, Buffer.alloc(0)];
    case 7:
      need(given, 0);
      return [0, 0, Buffer.from(JSON.stringify(described()))];
    default:
      throw new Error(`no call ${body[0]}`);
  }
}

let trapped = null;
for (;;) {
  const head = read(4);
  if (head === null) break;
  const body = read(head.readUInt32LE(0));
  if (body === null || body.length === 0) throw new Error('a request holds its call');
  if (trapped !== null) {
    reply(HOST, 0, Buffer.from(`the module trapped before: ${trapped}`));
    continue;
  }
  try {
    reply(...served(body));
  } catch (e) {
    if (e instanceof WebAssembly.RuntimeError) trapped = e.message;
    reply(HOST, 0, Buffer.from(e instanceof WebAssembly.RuntimeError ? `the module trapped: ${e.message}` : String(e.message)));
  }
}
