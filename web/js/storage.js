// One pet per browser, kept in IndexedDB.
//
// A pet is plain data:
//   { format, name, seed, look, born, day, lastDay, room, diary: [{at, day, text}], words: [..], savedAt }
// and its brain, a large binary blob (several MB) stored beside it under its own key, so the small
// record can be read without the blob.
//
//   loadPet()                the pet with its brain, or null
//   savePet(pet)             write it (the brain is pet.brain, an ArrayBuffer, or null for none)
//   snapshot(pet, label)     keep a copy; the last five are kept
//   listSnapshots()          [{key, at, day, label, bytes}]
//   loadSnapshot(key)        a kept copy as a pet
//   forgetPet()              remove the pet and its snapshots
//   petToBlob(pet)           one .mochi file: a JSON line, then the brain's bytes
//   blobToPet(blob)          the pet a .mochi file holds
//   downloadPet(pet)         offer the .mochi file to the player
//   autosave(collect, opts)  save every minute, when the page is hidden and on request
//   newPet(seed, look, name) a fresh record
//   openDay(pet)             count a new day when the pet is opened on a new calendar day

const DB = 'mochi2', STORE = 'pet', SNAPSHOTS = 'snapshots', KEEP = 5;
export const FILE_FORMAT = 'mochi-2';

function open() {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB, 1);
    request.onupgradeneeded = () => {
      const db = request.result;
      if (!db.objectStoreNames.contains(STORE)) db.createObjectStore(STORE);
      if (!db.objectStoreNames.contains(SNAPSHOTS)) db.createObjectStore(SNAPSHOTS, { autoIncrement: true });
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
    request.onblocked = () => reject(new Error('The store is open in another tab.'));
  });
}

async function run(stores, mode, action) {
  const db = await open();
  try {
    return await new Promise((resolve, reject) => {
      const tx = db.transaction(stores, mode);
      let result;
      tx.oncomplete = () => resolve(result);
      tx.onerror = () => reject(tx.error);
      tx.onabort = () => reject(tx.error || new Error('The save was stopped.'));
      action(tx, value => { result = value; });
    });
  } finally { db.close(); }
}

const split = pet => { const { brain = null, ...record } = pet; return { record, brain }; };
const sizeOf = brain => (brain ? brain.byteLength ?? brain.size ?? 0 : 0);
const today = () => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`; };

export function newPet(seed, look, name) {
  const at = Date.now();
  return {
    format: FILE_FORMAT, name: (name || 'Mochi').trim().slice(0, 24) || 'Mochi', seed: seed >>> 0, look,
    born: at, day: 1, lastDay: today(), room: null, brain: null,
    diary: [{ at, day: 1, text: 'Hatched.' }], words: [], savedAt: 0,
  };
}

/** A new calendar day since the pet was last opened counts one day of its life. True when the day turned. */
export function openDay(pet) {
  const date = today();
  if (pet.lastDay === date) return false;
  pet.lastDay = date;
  pet.day = (pet.day || 1) + 1;
  return true;
}

export function addDiary(pet, text) {
  pet.diary = pet.diary || [];
  pet.diary.push({ at: Date.now(), day: pet.day || 1, text: String(text).slice(0, 200) });
  if (pet.diary.length > 500) pet.diary.splice(0, pet.diary.length - 500);
}

export function loadPet() {
  return run(STORE, 'readonly', (tx, done) => {
    const store = tx.objectStore(STORE), record = store.get('home'), brain = store.get('brain');
    brain.onsuccess = () => done(record.result ? { ...record.result, brain: brain.result || null } : null);   // requests finish in order
  }).catch(error => { console.warn('The pet could not be read.', error); return null; });
}

let asked = false;
export async function savePet(pet) {
  const { record, brain } = split(pet);
  record.savedAt = Date.now();
  await run(STORE, 'readwrite', tx => {
    const store = tx.objectStore(STORE);
    store.put(record, 'home');
    if (brain) store.put(brain, 'brain'); else store.delete('brain');     // a pet with no brain leaves none of another behind
  });
  pet.savedAt = record.savedAt;
  if (!asked && navigator.storage && navigator.storage.persist) { asked = true; navigator.storage.persist().catch(() => {}); }
  return record.savedAt;
}

export async function snapshot(pet, label = '') {
  const { record, brain } = split(pet);
  const entry = { at: Date.now(), day: record.day || 1, label, record, brain, bytes: sizeOf(brain) };
  await run(SNAPSHOTS, 'readwrite', tx => {
    const store = tx.objectStore(SNAPSHOTS);
    store.add(entry);
    const keys = store.getAllKeys();
    keys.onsuccess = () => { const all = keys.result; for (const key of all.slice(0, Math.max(0, all.length - KEEP))) store.delete(key); };
  });
  return entry.at;
}

export function listSnapshots() {
  return run(SNAPSHOTS, 'readonly', (tx, done) => {
    const list = [];
    tx.objectStore(SNAPSHOTS).openCursor(null, 'prev').onsuccess = event => {
      const cursor = event.target.result;
      if (!cursor) { done(list); return; }
      const v = cursor.value;
      list.push({ key: cursor.key, at: v.at, day: v.day, label: v.label, bytes: v.bytes, name: v.record.name });
      cursor.continue();
    };
  }).catch(() => []);
}

export function loadSnapshot(key) {
  return run(SNAPSHOTS, 'readonly', (tx, done) => {
    const request = tx.objectStore(SNAPSHOTS).get(key);
    request.onsuccess = () => done(request.result ? { ...request.result.record, brain: request.result.brain || null } : null);
  });
}

export function forgetPet() {
  return run([STORE, SNAPSHOTS], 'readwrite', tx => { tx.objectStore(STORE).clear(); tx.objectStore(SNAPSHOTS).clear(); });
}

/** A pet as one file: a line of JSON (everything but the brain), a line break, then the brain's bytes. */
export function petToBlob(pet) {
  const { record, brain } = split(pet);
  const head = new TextEncoder().encode(`${JSON.stringify({ ...record, format: FILE_FORMAT, brainBytes: sizeOf(brain) })}\n`);
  return new Blob(brain ? [head, brain] : [head], { type: 'application/octet-stream' });
}

export async function blobToPet(blob) {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  const cut = bytes.indexOf(10);
  if (cut < 0) throw new Error('This is no Mochi file.');
  let record;
  try { record = JSON.parse(new TextDecoder().decode(bytes.subarray(0, cut))); } catch { throw new Error('This is no Mochi file.'); }
  if (!record || record.format !== FILE_FORMAT || typeof record.seed !== 'number' || !record.look) throw new Error('This file holds no Mochi of this version.');
  const rest = bytes.slice(cut + 1);
  if (typeof record.brainBytes === 'number' && record.brainBytes !== rest.byteLength) throw new Error('The file is cut short.');
  delete record.brainBytes;
  return { ...record, brain: rest.byteLength ? rest.buffer : null };
}

export function downloadPet(pet) {
  const url = URL.createObjectURL(petToBlob(pet));
  const link = document.createElement('a');
  const safe = (pet.name || 'mochi').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'mochi';
  link.href = url; link.download = `${safe}-day-${pet.day || 1}.mochi`;
  document.body.appendChild(link); link.click(); link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
}

/**
 * The autosave hook. `collect()` gives the pet to store (or null to skip). Saves run every `every`
 * milliseconds, when the page is hidden, and whenever the returned function is called. One save at a
 * time: a call during a save waits for it and saves once more.
 */
export function autosave(collect, options = {}) {
  const every = options.every || 60000;
  let busy = null, again = false;
  const save = async reason => {
    if (busy) { again = true; return busy; }
    busy = (async () => {
      try {
        const pet = await collect(reason);
        if (pet) { await savePet(pet); if (options.onSaved) options.onSaved(pet, reason); }
      } catch (error) { if (options.onError) options.onError(error); else console.warn('The save failed.', error); }
    })();
    await busy; busy = null;
    if (again) { again = false; return save('again'); }
  };
  const timer = setInterval(() => { if (!document.hidden) save('timer'); }, every);
  const hidden = () => { if (document.hidden) save('hidden'); };
  document.addEventListener('visibilitychange', hidden);
  window.addEventListener('pagehide', hidden);
  save.stop = () => { clearInterval(timer); document.removeEventListener('visibilitychange', hidden); window.removeEventListener('pagehide', hidden); };
  return save;
}
