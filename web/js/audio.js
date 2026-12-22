// Sound in and out. Out: a few small sounds made with WebAudio (the treat button's click, a bell, a
// lever). In: the microphone, cut into utterances in an AudioWorklet. No audio file is loaded.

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

  /** The context for a sound of `seconds`, or null while the page is silent: before the first press, a sound is left out and never kept for later. */
  ready(seconds) {
    const ctx = this.ctx;
    if (this.muted || !ctx) return null;
    if (ctx.state !== 'running' && performance.now() - this.wokeAt > 400) return null;   // a context a press woke a moment ago is about to run
    if (this.onOwnSound) this.onOwnSound(seconds + 0.12);
    return ctx;
  }

  tone(at, hz, seconds, level, type = 'sine', glideTo = 0) {
    const ctx = this.ctx, osc = ctx.createOscillator(), env = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(hz, at);
    if (glideTo) osc.frequency.exponentialRampToValueAtTime(glideTo, at + seconds);
    env.gain.setValueAtTime(0.0001, at);
    env.gain.exponentialRampToValueAtTime(level, at + 0.006);
    env.gain.exponentialRampToValueAtTime(0.0001, at + seconds);
    osc.connect(env); env.connect(this.out);
    osc.start(at); osc.stop(at + seconds + 0.03);
  }

  snap(at, level, hz, ms) {
    const ctx = this.ctx, n = Math.max(8, Math.round((ctx.sampleRate * ms) / 1000));
    const buffer = ctx.createBuffer(1, n, ctx.sampleRate), x = buffer.getChannelData(0);
    for (let i = 0; i < n; i++) x[i] = (Math.random() * 2 - 1) * Math.exp(-i / (n / 4));
    const source = ctx.createBufferSource(), band = ctx.createBiquadFilter(), env = ctx.createGain();
    source.buffer = buffer;
    band.type = 'bandpass'; band.frequency.value = Math.min(hz, ctx.sampleRate / 2 - 400); band.Q.value = 1.3;
    env.gain.value = level;
    source.connect(band); band.connect(env); env.connect(this.out);
    source.start(at);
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

  /** A toy set down in the room or taken out. */
  pop(up = true) {
    const ctx = this.ready(0.15);
    if (!ctx) return;
    this.tone(ctx.currentTime + 0.005, up ? 420 : 520, 0.1, 0.16, 'sine', up ? 760 : 260);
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
