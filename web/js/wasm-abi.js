// Loading a plain C-ABI WebAssembly module in a worker and passing bytes, text and numbers across.
// The names of its exports come from the tables at the top of sim-wasm.js.
//
// The convention is the room module's, and the mind is asked for the same:
//   buffer(len) -> ptr        `len` bytes inside the module, aligned to 8, for the caller to write into
//   buffer_len(ptr) -> len    the length of a buffer of the module
//   release(ptr)              gives a buffer back
// A function that answers with text or bytes returns such a buffer; the caller copies it and releases it.
// A function that answers with numbers writes them into a buffer the caller passes with its capacity,
// and returns how many it wrote.

const encoder = new TextEncoder(), decoder = new TextDecoder();

/** Fetch and start a module. Throws an Error whose message says what is wrong, in plain words. */
export async function loadModule(url, names) {
  let response;
  try { response = await fetch(url, { cache: 'no-cache' }); } catch (error) { throw new Error(`missing: ${url} could not be fetched (${error.message})`); }
  if (!response.ok) throw new Error(`missing: ${url} answered HTTP ${response.status}`);
  const bytes = await response.arrayBuffer();
  const head = new Uint8Array(bytes, 0, Math.min(4, bytes.byteLength));
  if (head.length < 4 || head[0] !== 0 || head[1] !== 0x61 || head[2] !== 0x73 || head[3] !== 0x6d) throw new Error(`missing: ${url} holds no WebAssembly module`);
  const module = await WebAssembly.compile(bytes);

  let memory = null;
  const supplied = {
    host_log: (ptr, len) => console.log(decoder.decode(new Uint8Array(memory.buffer, ptr, len))),
    host_now: () => performance.now(),
  };
  const imports = {};
  for (const wanted of WebAssembly.Module.imports(module)) {
    if (wanted.kind !== 'function' || wanted.module !== 'env' || !(wanted.name in supplied)) {
      throw new Error(`${url} imports ${wanted.module}.${wanted.name} (${wanted.kind}), which this page does not supply`);
    }
    (imports.env = imports.env || {})[wanted.name] = supplied[wanted.name];
  }
  const instance = await WebAssembly.instantiate(module, imports);
  const exports = instance.exports;
  const lacking = Object.values(names).filter(name => !(name in exports));
  if (lacking.length) throw new Error(`${url} does not export: ${lacking.join(', ')}`);
  memory = exports[names.memory];
  if (!(memory instanceof WebAssembly.Memory)) throw new Error(`${url}: the export ${names.memory} is no memory`);

  const buffer = exports[names.buffer], bufferLen = exports[names.bufferLen], release = exports[names.release];
  // memory.buffer is another object after the module's memory grew: every view is made fresh
  const at = (ptr, len) => new Uint8Array(memory.buffer, ptr, len);
  const room = len => {
    const ptr = buffer(len);
    if (!ptr) throw new Error(`${url} gave no buffer of ${len} bytes`);
    return ptr;
  };

  return {
    /** The exported function with a role's name: call('step', handle). */
    call: (role, ...args) => exports[names[role]](...args),
    /** A buffer of the module holding these bytes (a typed array or an ArrayBuffer). Release it after the call. */
    put(data) {
      const view = data instanceof ArrayBuffer ? new Uint8Array(data) : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
      const ptr = room(view.byteLength);
      at(ptr, view.byteLength).set(view);
      return ptr;
    },
    /** A buffer of the module holding a text as UTF-8: [ptr, len]. Release it after the call. */
    putText(text) {
      const data = encoder.encode(text);
      const ptr = room(data.byteLength);
      at(ptr, data.byteLength).set(data);
      return [ptr, data.byteLength];
    },
    /** Write bytes into a buffer that lasts (from `room`). */
    fill(ptr, data) { at(ptr, data.byteLength).set(new Uint8Array(data.buffer, data.byteOffset, data.byteLength)); },
    /** Copy an answer of the module out and release it: an ArrayBuffer the caller owns, or null. */
    take(ptr) {
      if (!ptr) return null;
      const out = at(ptr, bufferLen(ptr)).slice().buffer;
      release(ptr);
      return out;
    },
    takeText(ptr) {
      if (!ptr) return null;
      const text = decoder.decode(at(ptr, bufferLen(ptr)));
      release(ptr);
      return text;
    },
    /** A buffer that lasts, for numbers the module writes on every call. */
    room,
    release,
    /** Copies of numbers the module wrote into a lasting buffer. */
    floats: (ptr, count) => new Float32Array(memory.buffer, ptr, count).slice(),
    bytes: (ptr, count) => at(ptr, count).slice(),
  };
}
