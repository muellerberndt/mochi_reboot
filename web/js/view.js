// The scene on screen. Scenes arrive from the room at 60 Hz or less; the view draws at the display's
// rate, one scene behind, and blends each pose between the two scenes around the drawn instant.
// Everything here is drawing: the view reads scenes and writes pixels.

import * as THREE from '../vendor/three/three.module.js';
import { BODY, HAND, ROOM, NATURAL, flag, kindName, stateNumber, thingExtent } from './contract.js';
import { buildMochi, animateMochi, kickMochi, disposeMochi } from './look.js';
import { buildThing, buildHand, buildLightDot, buildFloorGlow, sizeScale, disposeThing } from './things.js';

const MOCHI_DRAWN = 1.18;          // drawn a little larger than the body's ball, so the face reads from this far
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const lerp = (a, b, k) => a + (b - a) * k;
// what of a look a mesh is built from: its colour and its roundness. A lamp's lightness says whether it is lit, which the mesh shows by glowing.
const meshKey = (kind, look) => (look ? `${kind}|${Math.round(look[0] * 40)}.${Math.round(look[1] * 40)}.${kind === 'lamp' ? '' : Math.round(look[2] * 24)}.${Math.round((look[4] || 0) * 2)}` : `${kind}|-`);

export class View {
  constructor(room, floaters, options = {}) {
    this.room = room;
    this.floaters = floaters;
    this.calm = !!options.calm;                 // prefers-reduced-motion
    this.things = new Map();
    this.thingLayer = new THREE.Group();
    room.scene.add(this.thingLayer);
    this.buffer = [];
    this.pending = [];
    this.interval = 1 / 60;
    this.playT = null;
    this.clock = 0;
    this.mochi = null;
    this.pose = null;
    this.speed = 0;
    this.voice = 0;
    this.localHand = null;                      // {pos: [x, y, z], down} from the pointer, drawn at once
    this.onEvent = null;                        // (event, scene) for sounds and saving
    this.layers = [];                           // overlays: each has frame(dt, view)
    this.timers = { zed: 0 };
    this.heart = { mood: null, trust: null, shows: false };   // what the mind gives of itself (pushMind)

    this.hand = buildHand();
    this.hand.visible = false;
    this.handHolder = new THREE.Group();
    this.handHolder.add(this.hand);
    this.hand.rotation.set(0.5, Math.PI + 0.25, 0);
    room.scene.add(this.handHolder);
    this.dot = buildLightDot();
    this.dot.visible = false;
    room.scene.add(this.dot);
    // the thing the hand shows while Mochi attends to it (the mind's `shown`): a soft ring of light under it
    this.shown = { kind: null, at: 0, level: 0, glow: buildFloorGlow(0.34, 'rgba(255,246,222,') };
    room.scene.add(this.shown.glow);
    this.tmp = { a: new THREE.Vector3(), b: new THREE.Vector3(), qa: new THREE.Quaternion(), qb: new THREE.Quaternion() };
  }

  /** The look of the Mochi to draw. It appears with the first scene. */
  setLook(look) {
    if (this.mochi) { this.room.scene.remove(this.mochi); disposeMochi(this.mochi); }
    this.mochi = buildMochi(look);
    this.mochi.scale.setScalar(MOCHI_DRAWN);
    this.mochi.visible = false;
    this.mochi.userData.isMochi = true;
    this.room.scene.add(this.mochi);
  }

  reset() {
    this.buffer = []; this.pending = []; this.playT = null;
    for (const id of [...this.things.keys()]) this.dropThing(id);
    if (this.mochi) this.mochi.visible = false;
    this.hand.visible = false; this.dot.visible = false; this.pose = null;
    this.shown.kind = null; this.shown.level = 0; this.shown.glow.visible = false;
  }

  pushScene(scene) {
    const t = Number(scene.t) || 0, at = performance.now() / 1000;
    const last = this.buffer[this.buffer.length - 1];
    if (last && t < last.t - 1e-6) this.reset();                 // another life, or a step back
    if (last && t > last.t) {
      const gap = t - last.t;
      if (gap < 1) this.interval = clamp(this.interval * 0.9 + gap * 0.1, 1 / 240, 0.5);
    }
    const things = new Map();
    for (const thing of scene.things || []) things.set(thing.id, thing);
    this.buffer.push({ t, at, scene, things });
    if (this.buffer.length > 8) this.buffer.shift();
    for (const event of scene.events || []) this.pending.push({ t, event });
  }

  /**
   * A mind view: its mood and its trust go into the pose, and the marks of a moment are drawn once
   * (a fright, a word that shows it something, a treat that ties what it did to a word).
   */
  pushMind(mind) {
    if (!mind) return;
    if (Number.isFinite(mind.mood)) this.heart.mood = mind.mood;
    if (Number.isFinite(mind.trust)) this.heart.trust = mind.trust;
    if (mind.shown != null) { this.shown.kind = kindName(mind.shown); this.shown.at = performance.now() / 1000; }
    if (!this.mochi) return;
    if (mind.fright) kickMochi(this.mochi, 'fright');
    const recall = mind.recall;
    if (!recall) return;
    if (recall.event === 'bound') kickMochi(this.mochi, 'bound');
    else if (recall.event === 'named') kickMochi(this.mochi, 'named');
    const acts = recall.acts && Object.keys(recall.acts).length > 0;
    const thing = recall.wanted != null && kindName(recall.wanted) !== 'hand';
    const shows = !!recall.word && (acts || thing);
    if (shows && !this.heart.shows) kickMochi(this.mochi, 'known');
    this.heart.shows = shows;
  }

  // ------------------------------------------------------------------------------------------------

  frame(dt) {
    this.clock += dt;
    const room = this.room;
    room.update(dt, this.calm);
    if (this.buffer.length) this.draw(dt);
    for (const layer of this.layers) layer.frame(dt, this);
    room.render();
  }

  draw(dt) {
    const buffer = this.buffer, newest = buffer[buffer.length - 1], now = performance.now() / 1000;
    const delay = Math.min(0.3, this.interval * 1.2);
    const target = newest.t + Math.min(now - newest.at, this.interval * 1.5) - delay;
    if (this.playT == null || Math.abs(target - this.playT) > 0.6) this.playT = target;
    else this.playT += dt + (target - this.playT) * Math.min(1, dt * 2.5);
    this.playT = Math.min(this.playT, newest.t);

    let a = buffer[0], b = newest;
    for (let i = 0; i < buffer.length; i++) {
      if (buffer[i].t <= this.playT) a = buffer[i];
      else { b = buffer[i]; break; }
    }
    if (a.t > this.playT) b = a;
    const k = b.t > a.t ? clamp((this.playT - a.t) / (b.t - a.t), 0, 1) : 1;
    this.now = b.scene;

    this.drawThings(a, b, k, dt);
    this.drawMochi(a, b, k, dt);
    this.drawHand(a, b, k, dt);
    this.drawLight(b);
    this.drawShown(dt);
    this.lightLamps();

    while (this.pending.length && this.pending[0].t <= this.playT + 1e-6) this.fire(this.pending.shift().event);
    this.ambient(dt);
  }

  blendPose(pa, pb, k, out) {
    const { a, b } = this.tmp;
    a.fromArray(pa); b.fromArray(pb);
    if (a.distanceToSquared(b) > 2.25) out.copy(b); else out.lerpVectors(a, b, k);     // a jump of over 1.5 m is a jump
    return out;
  }
  blendTurn(qa, qb, k, out) {
    const t = this.tmp;
    t.qa.fromArray(qa || [0, 0, 0, 1]); t.qb.fromArray(qb || [0, 0, 0, 1]);
    if (t.qa.lengthSq() < 1e-8) t.qa.identity();
    if (t.qb.lengthSq() < 1e-8) t.qb.identity();
    out.slerpQuaternions(t.qa.normalize(), t.qb.normalize(), k);
    return out;
  }

  makeThing(thing, grown = 0) {
    const unit = buildThing(thing.kind, thing.look);
    const sized = new THREE.Group(); sized.add(unit);
    const root = new THREE.Group(); root.add(sized);
    root.userData.thingId = thing.id;
    const record = { id: thing.id, kind: thing.kind, key: meshKey(thing.kind, thing.look), root, sized, unit, act: unit.userData.act, grown: this.calm ? 1 : grown, extent: [0.1, 0.1, 0.1], glow: null };
    if (thing.kind === 'lamp') { record.glow = buildFloorGlow(0.75); this.room.scene.add(record.glow); }
    this.thingLayer.add(root);
    this.things.set(thing.id, record);
    return record;
  }

  dropThing(id) {
    const record = this.things.get(id);
    if (!record) return;
    this.thingLayer.remove(record.root);
    if (record.glow) { this.room.scene.remove(record.glow); record.glow.material.map.dispose(); record.glow.material.dispose(); record.glow.geometry.dispose(); }
    disposeThing(record.unit);
    this.things.delete(id);
  }

  drawThings(a, b, k, dt) {
    const haveHand = !!(b.scene.hand || this.localHand), haveLight = !!b.scene.light;
    for (const [id, thing] of b.things) {
      // the hand and the light dot are drawn from the scene's own fields when it gives them
      if ((thing.kind === 'hand' && haveHand) || (thing.kind === 'light' && haveLight)) { this.dropThing(id); continue; }
      let record = this.things.get(id), grown = 0;
      if (record && record.key !== meshKey(thing.kind, thing.look)) { grown = record.grown; this.dropThing(id); record = null; }   // another colour: a new mesh in its place
      if (!record) record = this.makeThing(thing, grown);
      const before = a.things.get(id) || thing;
      this.blendPose(before.pos, thing.pos, k, record.root.position);
      this.blendTurn(before.quat, thing.quat, k, record.root.quaternion);
      const e0 = thingExtent(before), e1 = thingExtent(thing);
      record.extent = [lerp(e0[0], e1[0], k), lerp(e0[1], e1[1], k), lerp(e0[2], e1[2], k)];
      sizeScale(record.extent, record.sized.scale);
      record.grown = Math.min(1, record.grown + dt * 7);
      record.root.scale.setScalar(0.25 + 0.75 * easeOut(record.grown));
      record.held = flag(thing.held);
      record.level = stateNumber(thing.state);
      if (record.act.state) record.act.state(record.level);
      if (record.act.tick) record.act.tick(dt, this.clock);
    }
    for (const [id, record] of this.things) {            // a thing the scene dropped shrinks away
      if (b.things.has(id)) continue;
      record.grown -= dt * 9;
      record.root.scale.setScalar(Math.max(0.01, record.grown));
      if (record.grown <= 0.02 || this.calm) this.dropThing(id);
    }
  }

  drawMochi(a, b, k, dt) {
    const m0 = a.scene.mochi, m1 = b.scene.mochi;
    if (!this.mochi) return;
    if (!m1) { this.mochi.visible = false; this.pose = null; return; }
    const before = m0 || m1, root = this.mochi;
    this.blendPose(before.pos, m1.pos, k, root.position);
    root.position.y += BODY.radius * (MOCHI_DRAWN - 1);            // drawn larger, with its feet on the floor
    this.blendTurn(before.quat, m1.quat, k, root.quaternion);
    root.visible = true;
    this.room.watch(root.position);                                // the closer look stays with Mochi

    const span = b.t - a.t;
    if (m0 && span > 1e-4) {
      const moved = Math.hypot(m1.pos[0] - m0.pos[0], m1.pos[2] - m0.pos[2]) / span;
      this.speed = lerp(this.speed, moved < 4 ? moved : 0, 1 - Math.exp(-dt * 10));
    }
    this.voice = Math.max(0, this.voice - dt);
    const n0 = before.needs || [], n1 = m1.needs || [];
    this.pose = {
      head: lerp(Number(before.head) || 0, Number(m1.head) || 0, k),
      mouth: Number(m1.mouth) || 0,
      lying: flag(m1.lying), air: flag(m1.air),
      speaking: Math.max(flag(m1.speaking), this.voice > 0 ? 1 : 0),
      needs: [0, 1, 2, 3, 4].map(i => lerp(Number(n0[i]) || 0, Number(n1[i]) || 0, k)),
      asleep: flag(m1.lying) > 0.5,                    // the room's `slept` and `woke` are lying down and getting up
      speed: this.speed, calm: this.calm,
      mood: this.heart.mood, trust: this.heart.trust, hand: this.handFrom(root, b.scene.hand),
    };
    animateMochi(root, this.pose, dt);
  }

  /** The hand as the body has it: how near (1 at the body, 0 from 1.2 m on) and its bearing to the left of the heading. */
  handFrom(root, sceneHand) {
    const at = this.localHand ? this.localHand.pos : sceneHand ? sceneHand.pos : null;
    if (!at) return null;
    const { a, b } = this.tmp;
    const dx = at[0] - root.position.x, dz = at[2] - root.position.z, far = Math.hypot(dx, dz);
    a.set(0, 0, 1).applyQuaternion(root.quaternion);              // ahead
    b.set(1, 0, 0).applyQuaternion(root.quaternion);              // to its left
    return { near: clamp(1 - (far - 0.2), 0, 1), bearing: Math.atan2(dx * b.x + dz * b.z, dx * a.x + dz * a.z) };
  }

  drawHand(a, b, k, dt) {
    const h1 = b.scene.hand, h0 = a.scene.hand, local = this.localHand;
    if (!h1 && !local) { this.hand.visible = false; return; }
    const holder = this.handHolder.position;
    let down = false;
    if (local) { holder.fromArray(local.pos); down = !!local.down; }
    else { this.blendPose((h0 || h1).pos, h1.pos, k, holder); down = flag(h1.down) > 0.5; }
    holder.y -= HAND.radius * 0.4;                                  // the glove's palm lies low in the hand's ball
    this.hand.visible = true;
    this.hand.userData.set(down, !!(h1 && flag(h1.treat) > 0.5), dt);
  }

  drawLight(b) {
    const at = b.scene.light;
    if (!at) { this.dot.visible = false; return; }
    this.dot.visible = true;
    this.dot.position.set(at[0], 0, at[1]);
    this.dot.userData.tick(this.calm ? 0 : this.clock);
  }

  /**
   * The cue of a showing: while the mind reports a shown kind, the thing of this kind nearest the
   * hand stands in a soft light. A name said in these moments is a name for it.
   */
  drawShown(dt) {
    const shown = this.shown, glow = shown.glow;
    const held = shown.kind != null && performance.now() / 1000 - shown.at < 0.35;
    let best = null;
    if (held && this.hand.visible) {
      const hand = this.handHolder.position;
      let least = Infinity;
      for (const record of this.things.values()) {
        if (record.kind !== shown.kind) continue;
        const far = Math.hypot(record.root.position.x - hand.x, record.root.position.z - hand.z);
        if (far < least) { least = far; best = record; }
      }
    }
    shown.level = clamp(shown.level + (best ? dt * 6 : -dt * 3), 0, 1);
    if (best) {
      const wide = Math.max(best.extent[0], best.extent[2]) + 0.16;
      glow.position.set(best.root.position.x, 0.007, best.root.position.z);
      glow.scale.setScalar(wide / 0.34);
    }
    glow.visible = shown.level > 0.01;
    glow.material.opacity = shown.level * (this.calm ? 0.8 : 0.72 + 0.14 * Math.sin(this.clock * 5));
  }

  /** Lit lamps and the light dot borrow the room's three small lights. */
  lightLamps() {
    const spots = this.room.spots;
    let used = 0;
    for (const record of this.things.values()) {
      if (record.kind !== 'lamp') continue;
      const lit = record.act.lit || 0;
      if (record.glow) {
        record.glow.position.set(record.root.position.x, 0.005, record.root.position.z);
        record.glow.material.opacity = lit;
      }
      if (lit > 0.03 && used < 2) {
        const light = spots[used++];
        light.color.setHex(0xffd9a0);
        light.intensity = 1.5 * lit;
        light.distance = 2.6;
        light.position.set(record.root.position.x, record.root.position.y + record.extent[1] * 0.28, record.root.position.z);
      }
    }
    for (; used < 2; used++) spots[used].intensity = 0;
    const dot = spots[2];
    if (this.dot.visible) { dot.color.setHex(0xff6a70); dot.intensity = 0.35; dot.distance = 0.9; dot.position.set(this.dot.position.x, 0.1, this.dot.position.z); }
    else dot.intensity = 0;
  }

  // ------------------------------------------------------------------------------------------------
  // events of the scene, each drawn once

  fire(event) {
    const e = event.e, v = Number(event.v) || 0, record = event.id ? this.things.get(event.id) : null;
    if (this.mochi) {
      if (e === 'hopped') kickMochi(this.mochi, 'hop');
      else if (e === 'landed') kickMochi(this.mochi, 'land', clamp(v / 2, 0.3, 1.5));      // v is the speed of the landing in m/s
      else if (e === 'hit') kickMochi(this.mochi, 'hit', clamp(v / 4, 0.4, 1));
      else if (e === 'heard') kickMochi(this.mochi, 'perk');
      else if (e === 'stroke') kickMochi(this.mochi, 'stroke');
      else if (e === 'treat') kickMochi(this.mochi, 'treat');
    }
    if (e === 'said') this.voice = 0.5;
    else if (e === 'ate') this.sparks(this.mouthPoint(), 5, '#b9814d');
    else if (e === 'treat') this.sparks(this.headPoint(), 9, '#ffcb5c');
    else if (e === 'stroke') this.float('\u2665', 'heart', this.localHand ? new THREE.Vector3().fromArray(this.localHand.pos) : this.headPoint());
    else if (e === 'hit') this.float('\u2736', 'bump', this.headPoint());
    else if ((e === 'rang' || e === 'sound') && record) this.float('\u266A', 'note', record.root.position.clone().setY(record.root.position.y + record.extent[1] * 0.9), { drift: 12 });
    if (record && record.act.event) record.act.event(e, v);
    if (this.onEvent) this.onEvent(event, this.now);
  }

  /** What keeps showing between events: sleep. */
  ambient(dt) {
    const timers = this.timers;
    if (this.pose && this.pose.asleep) {
      timers.zed -= dt;
      if (timers.zed <= 0) { timers.zed = this.calm ? 2.4 : 1.1; this.float('z', 'zed', this.headPoint(), { drift: 16 }); }
    }
  }

  headPoint() {
    if (!this.mochi || !this.mochi.visible) return new THREE.Vector3(ROOM.w / 2, 0.3, ROOM.d / 2);
    return this.mochi.position.clone().setY(this.mochi.position.y + 0.17 * MOCHI_DRAWN);
  }
  mouthPoint() {
    if (!this.mochi || !this.mochi.visible) return this.headPoint();
    const ahead = new THREE.Vector3(0, 0, 0.13 * MOCHI_DRAWN).applyQuaternion(this.mochi.quaternion);
    return this.mochi.position.clone().add(ahead);
  }
  /** Where Mochi's head is on the page, or null while no scene shows it. */
  mochiPage() {
    if (!this.mochi || !this.mochi.visible) return null;
    return this.room.toPage(this.headPoint());
  }

  float(text, kind, point, options = {}) {
    const at = this.room.toPage(point);
    const el = document.createElement('div');
    el.className = `float ${kind}`;
    el.textContent = text;
    const shift = options.shift || [0, 0];                         // page pixels, to keep clear of other marks
    el.style.setProperty('--x', `${Math.round(at.x + shift[0])}px`);
    el.style.setProperty('--y', `${Math.round(at.y + shift[1])}px`);
    if (options.drift && !this.calm) el.style.setProperty('--drift', `${options.drift}px`);
    if (options.colour) el.style.setProperty('--c', options.colour);
    el.addEventListener('animationend', () => el.remove());
    this.floaters.appendChild(el);
    if (this.floaters.childElementCount > 40) this.floaters.querySelector('.float')?.remove();
  }

  sparks(point, count, colour) {
    const at = this.room.toPage(point);
    if (this.calm) count = Math.min(count, 3);
    for (let i = 0; i < count; i++) {
      const el = document.createElement('i');
      el.className = 'spark';
      const angle = (i / count) * Math.PI * 2 + Math.random() * 0.6, far = 22 + Math.random() * 26;
      el.style.left = `${at.x}px`; el.style.top = `${at.y}px`;
      el.style.background = colour;
      el.style.setProperty('--dx', `${Math.cos(angle) * far}px`);
      el.style.setProperty('--dy', `${Math.sin(angle) * far - 12}px`);
      el.addEventListener('animationend', () => el.remove());
      this.floaters.appendChild(el);
    }
  }

  // ------------------------------------------------------------------------------------------------
  // what lies under a point of the page

  /**
   * {point: [x, y, z], floor: [x, z] or null, thing: id or null, kind, mochi: true when it is Mochi}
   * `floor` is where the ray meets the floor plane, inside the room or not.
   */
  pick(clientX, clientY) {
    const room = this.room, caster = room.ray(clientX, clientY);
    const targets = [this.thingLayer];
    if (this.mochi && this.mochi.visible) targets.push(this.mochi);
    const hits = caster.intersectObjects(targets, true).filter(hit => hit.object.material && hit.object.material.visible !== false && hit.object.material.opacity !== 0);
    const floorHit = room.onPlane(clientX, clientY, 0);
    const result = { point: null, floor: floorHit ? [floorHit.x, floorHit.z] : null, thing: null, kind: null, mochi: false };
    if (hits.length) {
      let node = hits[0].object;
      while (node && node.userData.thingId == null && !node.userData.isMochi) node = node.parent;
      if (node) {
        result.point = hits[0].point.toArray();
        if (node.userData.isMochi) result.mochi = true;
        else { result.thing = node.userData.thingId; result.kind = this.things.get(result.thing)?.kind || null; }
        return result;
      }
    }
    // small things are hard to hit: take the nearest one within a few pixels
    let best = null, bestDistance = 18;
    for (const record of this.things.values()) {
      const at = room.toPage(record.root.position);
      const distance = Math.hypot(at.x - clientX, at.y - clientY);
      if (distance < bestDistance) { best = record; bestDistance = distance; }
    }
    if (best) { result.thing = best.id; result.kind = best.kind; result.point = best.root.position.toArray(); return result; }
    if (floorHit) result.point = [floorHit.x, 0, floorHit.z];
    return result;
  }

  thing(id) { return this.things.get(id) || null; }
}

function easeOut(t) { const u = 1 - t; return 1 - u * u * u; }

/** The size a thing of a kind is drawn at when only its look is known (a belief of the map). */
export function extentFromLook(kind, look) {
  const natural = NATURAL[kindName(kind)] || NATURAL.other;
  const radius = look && look[3] > 0 ? 0.5 * clamp(look[3], 0, 1) : 0;
  if (!radius) return natural;
  const k = radius / (0.5 * Math.hypot(natural[0], natural[1], natural[2]));
  return [natural[0] * k, natural[1] * k, natural[2] * k];
}
