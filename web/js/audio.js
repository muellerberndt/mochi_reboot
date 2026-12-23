// Sound in and out. Out: a few small sounds made with WebAudio (the treat button's click, a bell, a
// lever, a knock on the floor, a toy set down, food dropping from the lever, a munch) and the sounds of
// the room's gadgets: the radio's music-box tune and its switch, the clockwork of a wind-up mouse, the
// lamp's switch. In: the microphone, cut into utterances in an AudioWorklet. No audio file is loaded.

// The radio's tune: one little melody in eight phrases. The room sends a `sound` event every 2 s with the
// number of the phrase to play, so the song takes 16 s and starts again. A phrase is four beats; a note
// is [beat, MIDI note, beats]. Under each phrase a soft bass plays the root of its chord and the fifth.
const PHRASE = 2.0;
const BEAT = PHRASE / 4;
const TUNE = [
  [[0, 76, 1], [1, 79, 1], [2, 84, 1.5], [3.5, 83, 0.5]],
  [[0, 81, 1], [1, 77, 1], [2, 72, 2]],
  [[0, 74, 0.5], [0.5, 76, 0.5], [1, 77, 0.5], [1.5, 79, 0.5], [2, 83, 1], [3, 86, 1]],
  [[0, 84, 1], [1, 79, 1], [2, 76, 2]],
  [[0, 81, 1], [1, 84, 1], [2, 88, 1.5], [3.5, 86, 0.5]],
  [[0, 84, 1], [1, 81, 1], [2, 77, 2]],
  [[0, 86, 1], [1, 83, 1], [2, 79, 0.5], [2.5, 81, 0.5], [3, 83, 1]],
  [[0, 84, 2], [2, 79, 0.5], [2.5, 76, 0.5], [3, 72, 1]],
];
const ROOTS = [60, 53, 55, 60, 57, 53, 55, 60];   // C, F, G, C, A minor, F, G, C

/** The page's own small sounds. All are synthesised at the moment they play. */
export class Sound {
  constructor() {
    this.ctx = null;
    this.muted = false;
    this.wokeAt = -Infinity;           // when a press last woke the sound
    this.onOwnSound = null;            // (seconds): the ear skips the page's own output
  }

  /** Call from a press of the pointer or of a key: browsers start audio only after one. */
  wake() {
    if (!this.ctx) {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return null;
      this.ctx = new Ctx();
      this.out = this.ctx.createGain();
      this.out.gain.value = 0.9;
      this.out.connect(this.ctx.destination);
    }
    if (this.ctx.state !== 'running') { this.ctx.resume().catch(() => {}); this.wokeAt = performance.now(); }
    return this.ctx;
  }

  /**
   * The context for a sound of `seconds`, or null while the page is silent: before the first press, a sound is left out and never kept for later.
   * The ear skips the page's own sounds for their length. A `quiet` sound leaves the ear listening: the radio's music, which plays
   * for as long as the radio is on and which the microphone's echo cancelling takes out.
   */
  ready(seconds, quiet = false) {
    const ctx = this.ctx;
    if (this.muted || !ctx) return null;
    if (ctx.state !== 'running' && performance.now() - this.wokeAt > 400) return null;   // a context a press woke a moment ago is about to run
    if (this.onOwnSound && !quiet) this.onOwnSound(seconds + 0.12);
    return ctx;
  }

  /** A tone that starts at `at` and fades out over `seconds`. It plays into `dest` and is returned, so a gadget can stop it early. */
  tone(at, hz, seconds, level, type = 'sine', glideTo = 0, dest = this.out) {
    const ctx = this.ctx, osc = ctx.createOscillator(), env = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(hz, at);
    if (glideTo) osc.frequency.exponentialRampToValueAtTime(glideTo, at + seconds);
    env.gain.setValueAtTime(0.0001, at);
    env.gain.exponentialRampToValueAtTime(level, at + 0.006);
    env.gain.exponentialRampToValueAtTime(0.0001, at + seconds);
    osc.connect(env); env.connect(dest);
    osc.start(at); osc.stop(at + seconds + 0.03);
    return osc;
  }

  /** A short burst of noise through a band filter: the snap of a click, a tick, a crunch. */
  snap(at, level, hz, ms, dest = this.out) {
    const ctx = this.ctx, n = Math.max(8, Math.round((ctx.sampleRate * ms) / 1000));
    const buffer = ctx.createBuffer(1, n, ctx.sampleRate), x = buffer.getChannelData(0);
    for (let i = 0; i < n; i++) x[i] = (Math.random() * 2 - 1) * Math.exp(-i / (n / 4));
    const source = ctx.createBufferSource(), band = ctx.createBiquadFilter(), env = ctx.createGain();
    source.buffer = buffer;
    band.type = 'bandpass'; band.frequency.value = Math.min(hz, ctx.sampleRate / 2 - 400); band.Q.value = 1.3;
    env.gain.value = level;
    source.connect(band); band.connect(env); env.connect(dest);
    source.start(at);
    return source;
  }

  /** The treat button: a trainer's clicker, two sharp snaps with a small body under them. */
  click() {
    const ctx = this.ready(0.2);
    if (!ctx) return;
    const at = ctx.currentTime + 0.005;
    this.snap(at, 0.7, 3400, 7); this.tone(at, 300, 0.05, 0.25, 'sine', 140);
    this.snap(at + 0.075, 0.55, 2500, 9); this.tone(at + 0.075, 220, 0.06, 0.2, 'sine', 110);
  }

  /** A bell that rang in the room. */
  ting(strength = 1) {
    const ctx = this.ready(0.9);
    if (!ctx) return;
    const at = ctx.currentTime + 0.005, level = 0.1 + 0.12 * Math.min(1, strength);
    for (const [hz, gain, long] of [[1568, 1, 0.9], [3136, 0.4, 0.5], [4186, 0.22, 0.35], [2349, 0.18, 0.6]]) this.tone(at, hz, long, level * gain);
  }

  /** A lever that went down. */
  clack() {
    const ctx = this.ready(0.2);
    if (!ctx) return;
    const at = ctx.currentTime + 0.005;
    this.tone(at, 190, 0.09, 0.3, 'triangle', 90); this.snap(at, 0.3, 1400, 12);
  }

  /** The hand knocks on the floor: two dull knocks on wood. */
  knock() {
    const ctx = this.ready(0.3);
    if (!ctx) return;
    const at = ctx.currentTime + 0.005;
    for (const [lag, level] of [[0, 0.34], [0.13, 0.28]]) {
      this.tone(at + lag, 150, 0.07, level, 'triangle', 80); this.snap(at + lag, level * 0.6, 900, 14);
    }
  }

  /** A toy set down in the room or taken out. */
  pop(up = true) {
    const ctx = this.ready(0.15);
    if (!ctx) return;
    this.tone(ctx.currentTime + 0.005, up ? 420 : 520, 0.1, 0.16, 'sine', up ? 760 : 260);
  }

  /** The lamp's switch: a soft tick, higher when it goes on than when it goes off. */
  flick(on) {
    const ctx = this.ready(0.12);
    if (!ctx) return;
    const at = ctx.currentTime + 0.005;
    this.snap(at, 0.2, on ? 3000 : 2000, 5); this.tone(at, on ? 640 : 430, 0.05, 0.08, 'sine', on ? 500 : 330);
  }

  /** The radio's switch: a click, and when it goes on a little whistle of a dial finding the station. */
  radioSwitch(on) {
    const ctx = this.ready(on ? 0.45 : 0.12);
    if (!ctx) return;
    const at = ctx.currentTime + 0.005;
    this.snap(at, 0.3, on ? 2300 : 1700, 7); this.tone(at, on ? 270 : 210, 0.05, 0.13, 'triangle', on ? 190 : 150);
    if (!on) return;
    this.snap(at + 0.05, 0.05, 3200, 160);
    this.tone(at + 0.06, 620, 0.16, 0.04, 'sine', 1500);
    this.tone(at + 0.2, 1500, 0.2, 0.035, 'sine', 1050);
  }

  /** A wind-up mouse sets off: a quick rising ratchet, zrrt. */
  windUp() {
    const ctx = this.ready(0.3);
    if (!ctx) return;
    let at = ctx.currentTime + 0.005;
    for (let i = 0; i < 9; i++) {
      this.snap(at, 0.16 + 0.012 * i, 1800 + 260 * i, 4);
      at += 0.03 - 0.0017 * i;
    }
    this.tone(ctx.currentTime + 0.005, 360, 0.2, 0.03, 'triangle', 760);
  }

  /** Food lands on the floor `after` seconds from now: a soft plink and a smaller one as it bounces. */
  plink(after = 0) {
    const ctx = this.ready(after + 0.25);
    if (!ctx) return;
    const at = ctx.currentTime + 0.005 + after;
    this.tone(at, 1760, 0.14, 0.06, 'sine', 1700); this.tone(at, 3520, 0.05, 0.015);
    this.tone(at + 0.09, 1800, 0.08, 0.025, 'sine', 1750);
  }

  /** Mochi eats: three soft crunches, nom nom nom. */
  munch() {
    const ctx = this.ready(0.4);
    if (!ctx) return;
    const at = ctx.currentTime + 0.005;
    for (const [lag, level] of [[0, 0.12], [0.13, 0.1], [0.27, 0.08]]) {
      this.snap(at + lag, level, 750, 35); this.snap(at + lag + 0.01, level * 0.5, 1900, 14);
      this.tone(at + lag, 250, 0.06, level * 0.4, 'sine', 190);
    }
  }

  /** One second of white noise, made once: the whirr of a mouse's clockwork loops over it. */
  noise() {
    const ctx = this.ctx;
    if (!this.noiseBuffer || this.noiseBuffer.sampleRate !== ctx.sampleRate) {
      this.noiseBuffer = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
      const x = this.noiseBuffer.getChannelData(0);
      for (let i = 0; i < x.length; i++) x[i] = Math.random() * 2 - 1;
    }
    return this.noiseBuffer;
  }

  /** A tooth of a clockwork's ratchet: a grain of noise of a few milliseconds, played into `dest` (a band filter). */
  tick(at, level, rate, dest) {
    const ctx = this.ctx;
    if (!this.grain || this.grain.sampleRate !== ctx.sampleRate) {
      const n = Math.round(ctx.sampleRate * 0.006), rise = Math.round(ctx.sampleRate * 0.0003);
      this.grain = ctx.createBuffer(1, n, ctx.sampleRate);
      const x = this.grain.getChannelData(0);
      for (let i = 0; i < n; i++) x[i] = (Math.random() * 2 - 1) * Math.min(1, i / rise) * Math.exp(-i / (n / 5));
    }
    const source = ctx.createBufferSource(), env = ctx.createGain();
    source.buffer = this.grain; source.playbackRate.value = rate; env.gain.value = level;
    source.connect(env); env.connect(dest);
    source.start(at);
    return source;
  }

  /** One note of a music box: a plucked tooth of its comb that rings and fades, the higher notes sooner. */
  chime(at, midi, beats, level, dest, out) {
    const hz = 440 * 2 ** ((midi - 69) / 12);
    const ring = Math.min(1.2, 0.55 + 0.3 * beats) * (hz > 1000 ? 0.8 : 1);
    out.push(this.tone(at, hz, ring, level, 'sine', 0, dest));
    out.push(this.tone(at, hz * 2, ring * 0.4, level * 0.22, 'sine', 0, dest));
    out.push(this.tone(at, hz * 3, ring * 0.15, level * 0.07, 'sine', 0, dest));
  }

  /** Phrase `pattern` of the radio's tune from `at`, into `dest`. Returns the oscillators, so the radio can stop them. */
  phrase(pattern, at, dest) {
    const nodes = [], p = ((Math.round(pattern) % TUNE.length) + TUNE.length) % TUNE.length, root = ROOTS[p];
    for (const [beat, midi, beats] of TUNE[p]) this.chime(at + beat * BEAT, midi, beats, 0.12, dest, nodes);
    this.chime(at, root, 2, 0.065, dest, nodes);
    this.chime(at + 2 * BEAT, root + 7, 2, 0.05, dest, nodes);
    return nodes;
  }

  /** Samples from a module (mono, at `rate` a second), played as they are. */
  play(samples, rate, gain = 0.8) {
    if (!samples || !samples.length) return;
    const ctx = this.ready(samples.length / rate);
    if (!ctx) return;
    const buffer = ctx.createBuffer(1, samples.length, rate);
    buffer.copyToChannel(samples, 0);
    const source = ctx.createBufferSource(), level = ctx.createGain();
    source.buffer = buffer; level.gain.value = gain;
    source.connect(level); level.connect(this.out);
    source.start(ctx.currentTime + 0.01);
  }

  /** A word chip: a short run of notes, the same for the same word. The ear's own voice replaces this later. */
  word(text) {
    const ctx = this.ready(0.5);
    if (!ctx) return;
    let h = 2166136261;
    for (let i = 0; i < text.length; i++) { h ^= text.charCodeAt(i); h = Math.imul(h, 16777619); }
    const syllables = Math.min(4, Math.max(1, Math.round(text.length / 2.5)));
    let at = ctx.currentTime + 0.01;
    for (let i = 0; i < syllables; i++) {
      h = Math.imul(h ^ (h >>> 13), 0x5bd1e995);
      const hz = 330 + ((h >>> 8) % 9) * 38;
      this.tone(at, hz, 0.11, 0.14, 'triangle', hz * (1 + (((h >>> 4) % 5) - 2) * 0.05));
      at += 0.115;
    }
  }
}

const WHIRR = 0.035;                // the level of a running mouse's whirr
const isOn = thing => (typeof thing.state === 'number' ? thing.state : thing.state ? 1 : 0) > 0.5;
const hidden = () => typeof document !== 'undefined' && document.hidden;
const thingIn = (scene, id) => (scene && scene.things && scene.things.find(thing => thing.id === id)) || null;

/** Fades a gadget's sound out over `seconds`, stops its sources and lets go of it. */
function silence(ctx, gain, sources, seconds) {
  const now = ctx.currentTime;
  gain.gain.setTargetAtTime(0, now, seconds / 4);
  for (const source of sources) { try { source.stop(now + seconds + 0.02); } catch { /* it has ended */ } }
  setTimeout(() => gain.disconnect(), (seconds + 0.15) * 1000);
}

/**
 * The sounds of the room's gadgets. A radio that is on plays its tune, one phrase for each of its `sound`
 * events; one radio is heard at a time, the one switched on last. A wind-up mouse whirrs and ticks for as
 * long as the scene shows it running, one clockwork for each mouse, and the clockwork slows as the run
 * nears its end. The lamp and the radio click when they switch, and food from the lever plinks as it lands.
 * Every frame looks at the scene on screen (each thing's id, kind and state, and the room's time `t`), so
 * a sound ends when its gadget is switched off, stops, or leaves the room.
 */
export class Gadgets {
  constructor(sound) {
    this.sound = sound;
    this.heard = null;               // the id of the radio that is heard
    this.radio = null;               // its music while it plays: {id, input, gain, next, phrases}
    this.mice = new Map();           // id: the clockwork of a running mouse
    this.lastFrame = 0;              // the audio time of the last frame
  }

  /** An event of the room, with the scene it came in. */
  event(event, scene) {
    if (hidden()) return;
    const e = event.e, v = Number(event.v) || 0, thing = event.id ? thingIn(scene, event.id) : null, kind = thing ? thing.kind : null;
    if (e === 'switched' && kind === 'lamp') this.sound.flick(v > 0.5);
    else if (e === 'switched' && kind === 'radio') {
      this.sound.radioSwitch(v > 0.5);
      if (v > 0.5) this.heard = event.id;
      else if (this.heard === event.id) this.heard = null;
      if (this.radio && (this.radio.id !== this.heard || v <= 0.5)) this.stopRadio();
    } else if (e === 'sound') this.playPhrase(event.id, v);
    else if (e === 'ran') this.run(event.id, v, Number(scene && scene.t) || 0);
    else if (e === 'pressed' && v > 0.5) this.sound.plink(0.2);          // the food falls from 25 cm and lands about 0.2 s later
  }

  /** Every drawn frame, with the scene on screen. */
  frame(scene) {
    const sound = this.sound;
    if (!sound.ctx) return;
    if (sound.muted || !scene || hidden()) { this.hush(); return; }
    if (this.heard != null) {
      const radio = thingIn(scene, this.heard);
      if (!radio || !isOn(radio)) { this.heard = null; this.stopRadio(); }
    }
    for (const thing of scene.things || []) if (thing.kind === 'mouse' && isOn(thing) && !this.mice.has(thing.id)) this.startMouse(thing.id, 0.15);
    const now = sound.ctx.currentTime, ahead = Math.min(1, Math.max(0.25, 1.5 * (now - this.lastFrame)));   // slow frames: ticks further ahead
    this.lastFrame = now;
    const t = Number(scene.t) || 0, share = 1 / Math.sqrt(Math.max(1, this.mice.size));
    for (const [id, mouse] of this.mice) {
      const thing = thingIn(scene, id);
      if (!thing || !isOn(thing)) this.stopMouse(id);
      else this.clockwork(mouse, t, share, ahead);
    }
  }

  /** Every gadget falls silent: the page is hidden or its sound is off. A radio plays again from its next phrase, a running mouse from the next frame. */
  hush() {
    this.stopRadio();
    for (const id of [...this.mice.keys()]) this.stopMouse(id);
  }

  // the radio

  playPhrase(id, pattern) {
    if (this.heard != null && this.heard !== id) return;                  // another radio is the one heard
    this.heard = id;
    const sound = this.sound, ctx = sound.ready(PHRASE, true);            // quiet: the ear goes on listening while music plays
    if (!ctx) return;
    if (this.radio && this.radio.id !== id) this.stopRadio();
    if (!this.radio) this.radio = this.radioVoice(ctx, id);
    const radio = this.radio, now = ctx.currentTime;
    if (radio.next - now > PHRASE / 2) return;                            // a slow frame brought several phrases at once: the first one plays
    let at = now + 0.05;
    if (Math.abs(radio.next - at) < 0.12 && radio.next > now + 0.005) at = radio.next;   // the room's 2 s and the audio clock agree: the beat stays even
    radio.next = at + PHRASE;
    radio.phrases = radio.phrases.filter(phrase => phrase.end > now);
    radio.phrases.push({ end: at + PHRASE + 1.3, nodes: sound.phrase(pattern, at, radio.input) });
  }

  /** The radio's small speaker: little bass and soft highs. */
  radioVoice(ctx, id) {
    const input = ctx.createGain(), low = ctx.createBiquadFilter(), high = ctx.createBiquadFilter(), gain = ctx.createGain();
    low.type = 'highpass'; low.frequency.value = 150;
    high.type = 'lowpass'; high.frequency.value = 2600; high.Q.value = 0.8;
    input.connect(low); low.connect(high); high.connect(gain); gain.connect(this.sound.out);
    return { id, input, gain, next: 0, phrases: [] };
  }

  stopRadio() {
    const radio = this.radio, ctx = this.sound.ctx;
    this.radio = null;
    if (radio && ctx) silence(ctx, radio.gain, radio.phrases.flatMap(phrase => phrase.nodes), 0.08);
  }

  // the wind-up mouse

  /** A mouse set off on a run of `seconds` at the room's time `t`: the ratchet's zrrt, then the clockwork. */
  run(id, seconds, t) {
    this.sound.windUp();
    const mouse = this.mice.get(id) || this.startMouse(id, 0.2);
    if (!mouse) return;
    mouse.end = t + seconds;
    if (!mouse.ticks) mouse.next = Math.max(mouse.next, this.sound.ctx.currentTime + 0.2);   // the clockwork starts after the zrrt
  }

  startMouse(id, delay) {
    const sound = this.sound, ctx = sound.ready(delay + 0.25);
    if (!ctx) return null;
    const now = ctx.currentTime, gain = ctx.createGain(), band = ctx.createBiquadFilter();
    const whirr = ctx.createBufferSource(), whirrBand = ctx.createBiquadFilter(), whirrGain = ctx.createGain();
    band.type = 'bandpass'; band.frequency.value = 3000; band.Q.value = 2.5;
    whirr.buffer = sound.noise(); whirr.loop = true;
    whirrBand.type = 'bandpass'; whirrBand.frequency.value = 4200; whirrBand.Q.value = 5;
    whirrGain.gain.value = 0;
    whirrGain.gain.setTargetAtTime(WHIRR, now + delay, 0.06);
    band.connect(gain); whirr.connect(whirrBand); whirrBand.connect(whirrGain); whirrGain.connect(gain); gain.connect(sound.out);
    whirr.start(now + delay);
    const mouse = { gain, band, whirr, whirrBand, whirrGain, next: now + delay, end: Infinity, ticks: 0 };
    this.mice.set(id, mouse);
    return mouse;
  }

  /** Ticks for the next `ahead` seconds: about 20 a second while the spring is wound, slowing to 10 over the run's last 0.8 s. */
  clockwork(mouse, t, share, ahead = 0.25) {
    const sound = this.sound, now = sound.ctx.currentTime;
    if (mouse.next < now) mouse.next = now + 0.01;                       // the frames paused: go on from now
    if (mouse.next > now + ahead - 0.15) return;
    const until = now + ahead;
    if (!sound.ready(until - now)) return;
    const pace = at => Math.min(1, Math.max(0, (mouse.end - t - (at - now)) / 0.8));
    while (mouse.next < until) {
      const p = pace(mouse.next), strong = mouse.ticks++ % 2 === 0;
      sound.tick(mouse.next, (strong ? 0.45 : 0.28) * (0.55 + 0.45 * p) * share, strong ? 1 : 0.8, mouse.band);
      mouse.next += (0.94 + 0.12 * Math.random()) / (10 + 10 * p);
    }
    const p = pace(now);
    if (p < 1) {
      mouse.whirrBand.frequency.setTargetAtTime(2600 + 1600 * p, now, 0.1);
      mouse.whirrGain.gain.setTargetAtTime(WHIRR * (0.35 + 0.65 * p), now, 0.1);
    }
  }

  stopMouse(id) {
    const mouse = this.mice.get(id), ctx = this.sound.ctx;
    this.mice.delete(id);
    if (mouse && ctx) silence(ctx, mouse.gain, [mouse.whirr], 0.06);
  }
}

/**
 * The microphone. Off until start() is called from a tap. Every utterance the gate cuts goes to
 * onUtterance(pcm, sampleRate); the level goes to onLevel(level, speaking).
 */
export class Ear {
  constructor(sound) {
    this.sound = sound;
    this.on = false;
    this.onUtterance = null;
    this.onLevel = null;
    this.stream = null; this.node = null; this.source = null;
  }

  async start() {
    if (this.on) return;
    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) throw new Error('This browser gives the page no microphone.');
    const ctx = this.sound.wake();
    if (!ctx || !ctx.audioWorklet) throw new Error('This browser has no audio worklet.');
    this.stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true, autoGainControl: true }, video: false });
    await ctx.audioWorklet.addModule(new URL('./ear-worklet.js', import.meta.url));
    this.source = ctx.createMediaStreamSource(this.stream);
    this.node = new AudioWorkletNode(ctx, 'mochi-ear', { numberOfInputs: 1, numberOfOutputs: 0, channelCount: 1 });
    this.node.port.onmessage = event => {
      const data = event.data;
      if (data.utterance) { if (this.onUtterance) this.onUtterance(data.utterance, data.sampleRate); }
      else if (this.onLevel) this.onLevel(data.level, data.speaking);
    };
    this.source.connect(this.node);
    this.sound.onOwnSound = seconds => { if (this.node) this.node.port.postMessage({ quietFor: seconds }); };
    this.on = true;
  }

  stop() {
    if (this.source) this.source.disconnect();
    if (this.node) { this.node.port.onmessage = null; this.node.disconnect(); }
    if (this.stream) for (const track of this.stream.getTracks()) track.stop();
    this.stream = this.node = this.source = null;
    this.sound.onOwnSound = null;
    this.on = false;
  }
}
