// The seam between the page and the simulation. The page uses this module and nothing behind it.
//
//   sim.kind                  'wasm' or 'fixture'
//   sim.check()               {ok, title, lines, detail}: can the simulation load? (the wasm files are there)
//   sim.start({seed, room, brain})   begin a life: the pet's seed, its stored room description (a text,
//                             or null for a first room) and its stored brain bytes (or null for a newborn)
//   sim.layout                the room module's own description of its buffers and stock things, once started
//   sim.send(message)         one player message, an object with one key named as in the contract:
//                             {treat: {}}, {hand: {pos, down}}, {add: {kind, pos, look, scale}} ...
//                             Resolves with the room's answer ({id} for add and treat, {ok} or {error}) or null.
//   sim.onScene(callback)     called with every scene the room gives (60 a second or fewer)
//   sim.onMind(callback)      called with every mind view (10 a second or fewer)
//   sim.onError(callback)     called with {title, lines, detail} when the simulation cannot run
//   sim.save()                {room, brain}: the room description as a text and the brain as bytes
//   sim.pause() / sim.resume() / sim.stop()
//
// Two implementations sit behind it. sim-wasm.js runs the room and the mind as WebAssembly in two
// workers. sim-fixture.js plays a canned test stream for work on the drawing code; it loads only
// when the address carries ?fixture=1, and the page labels it.

const FIXTURE = new URLSearchParams(location.search).get('fixture') === '1';
const listeners = { scene: [], mind: [], error: [], stats: [] };
const emit = {
  scene: scene => { for (const callback of listeners.scene) callback(scene); },
  mind: mind => { for (const callback of listeners.mind) callback(mind); },
  error: error => { for (const callback of listeners.error) callback(error); },
  stats: stats => { for (const callback of listeners.stats) callback(stats); },
};
let backend = null;

async function load() {
  if (!backend) {
    const module = FIXTURE ? await import('./sim-fixture.js') : await import('./sim-wasm.js');
    backend = module.create(emit);
  }
  return backend;
}

export const sim = {
  kind: FIXTURE ? 'fixture' : 'wasm',
  running: false,
  layout: null,
  async check() { return (await load()).check(); },
  async start(options) {
    const b = await load();
    const begun = await b.start({ seed: options.seed >>> 0, room: options.room || null, brain: options.brain || null });
    this.layout = (begun && begun.layout) || null;
    this.running = true;
  },
  send(message) {
    if (!backend || !this.running) return Promise.resolve(null);
    return backend.send(message);
  },
  onScene(callback) { listeners.scene.push(callback); },
  onMind(callback) { listeners.mind.push(callback); },
  onError(callback) { listeners.error.push(callback); },
  onStats(callback) { listeners.stats.push(callback); },
  async save() {
    if (!backend || !this.running) return null;
    return backend.save();
  },
  pause() { if (backend && this.running) backend.pause(); },
  resume() { if (backend && this.running) backend.resume(); },
  stop() { if (backend) backend.stop(); this.running = false; },
};
