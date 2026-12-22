// The microphone in the audio thread. Samples go into a ring buffer; a gate on loudness cuts the
// stream into utterances and posts each one to the page as mono Float32 at the context's sample rate.
// Nothing leaves the browser: the samples go to the page that loaded this file and nowhere else.
//
// to the page:   {level}                       loudness, about 20 times a second
//                {utterance, sampleRate, seconds}  one utterance (the buffer is transferred)
// from the page: {quietFor: seconds}           skip the page's own sounds for that long
//                {gate: {open, least, hold, lead, shortest, longest}}  the gate's settings

const RING_SECONDS = 6;

class MochiEar extends AudioWorkletProcessor {
  constructor() {
    super();
    this.ring = new Float32Array(Math.ceil(sampleRate * RING_SECONDS));
    this.at = 0;                       // where the next sample goes
    this.count = 0;                    // samples written in all
    this.floor = 0.004;                // the room's own noise, tracked slowly
    this.level = 0;
    this.speaking = false;
    this.startedAt = 0;                // sample count where the utterance began
    this.lastLoudAt = 0;
    this.loudBlocks = 0;
    this.quietUntil = 0;
    this.sinceLevel = 0;
    this.gate = { open: 3.2, least: 0.012, hold: 0.38, lead: 0.16, shortest: 0.12, longest: 4.0 };
    this.port.onmessage = event => {
      const data = event.data || {};
      if (data.quietFor) this.quietUntil = Math.max(this.quietUntil, currentTime + data.quietFor);
      if (data.gate) Object.assign(this.gate, data.gate);
    };
  }

  cut(from, to) {
    const length = Math.min(this.ring.length, to - from);
    const out = new Float32Array(length);
    const first = ((to - length) % this.ring.length + this.ring.length) % this.ring.length;
    const head = Math.min(length, this.ring.length - first);
    out.set(this.ring.subarray(first, first + head), 0);
    if (head < length) out.set(this.ring.subarray(0, length - head), head);
    return out;
  }

  process(inputs) {
    const input = inputs[0] && inputs[0][0];
    if (!input) return true;
    const ring = this.ring, size = ring.length;
    let energy = 0;
    for (let i = 0; i < input.length; i++) {
      const v = input[i];
      ring[this.at] = v;
      this.at = (this.at + 1) % size;
      energy += v * v;
    }
    this.count += input.length;
    const rms = Math.sqrt(energy / input.length);
    this.level += (rms - this.level) * 0.35;
    const quiet = currentTime < this.quietUntil;
    if (!this.speaking && !quiet) this.floor += (Math.min(rms, 0.05) - this.floor) * (rms < this.floor ? 0.2 : 0.002);
    const threshold = Math.max(this.gate.least, this.floor * this.gate.open);
    const loud = !quiet && this.level > threshold;

    if (loud) {
      this.loudBlocks++;
      this.lastLoudAt = this.count;
      if (!this.speaking && this.loudBlocks >= 3) {
        this.speaking = true;
        this.startedAt = this.count - Math.round(sampleRate * this.gate.lead) - 3 * input.length;
      }
    } else this.loudBlocks = 0;

    if (this.speaking) {
      const silent = (this.count - this.lastLoudAt) / sampleRate, total = (this.count - this.startedAt) / sampleRate;
      if (quiet) this.speaking = false;
      else if (silent >= this.gate.hold || total >= this.gate.longest) {
        this.speaking = false;
        const end = Math.min(this.count, this.lastLoudAt + Math.round(sampleRate * 0.08));
        const voiced = (end - this.startedAt) / sampleRate - this.gate.lead;
        if (voiced >= this.gate.shortest) {
          const utterance = this.cut(Math.max(0, this.startedAt), end);
          this.port.postMessage({ utterance, sampleRate, seconds: utterance.length / sampleRate }, [utterance.buffer]);
        }
      }
    }

    this.sinceLevel += input.length;
    if (this.sinceLevel >= sampleRate / 20) {
      this.sinceLevel = 0;
      this.port.postMessage({ level: this.level, speaking: this.speaking });
    }
    return true;
  }
}

registerProcessor('mochi-ear', MochiEar);
