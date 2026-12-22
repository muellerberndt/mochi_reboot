// What the mind gives beside the scene, drawn lightly over the room:
//   beliefs   a faint ghost where the map believes each thing is (mind_view.believed)
//   focus     a soft ring where the focus rests, and a dotted line from the head to it
//   thoughts  a bubble above Mochi with the believed thing in focus while it is out of sight
//   pay       what each moment paid: six pills, a tape of the total, small chips above Mochi
//   needs     five bars from the scene's needs
// Each one can be switched off. Nothing here feeds back into the room or the mind.
// The page shows these with ?dev=1 only: dev.js builds the panel and makes the one Overlays.

import * as THREE from '../vendor/three/three.module.js';
import { NEEDS, NEED_NAMES, PAYS, PAY_NAMES, kindName, surprisePair } from './contract.js';
import { buildThing, sizeScale, ghostMaterial, tintGhost, makeGhost, disposeThing } from './things.js';
import { extentFromLook } from './view.js';
import { kindThumb } from './thumbs.js';
import { hooks } from './hooks.js';

const NEED_COLOURS = ['#ff9d5c', '#a996ee', '#77bff0', '#f58fb0', '#e0604a'];
const PAY_COLOURS = { meal: '#ffcb8a', treat: '#ffd76a', stroke: '#f9b5cb', sleep: '#cabdf5', curiosity: '#a9dcf7', hit: '#f3a79b' };
const KEY = 'mochi2.overlays';

function softRing(dashed) {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 256;
  const g = canvas.getContext('2d');
  const glow = g.createRadialGradient(128, 128, 60, 128, 128, 128);
  glow.addColorStop(0, 'rgba(169,150,238,0)'); glow.addColorStop(0.55, 'rgba(169,150,238,0.28)'); glow.addColorStop(1, 'rgba(169,150,238,0)');
  g.fillStyle = glow; g.fillRect(0, 0, 256, 256);
  g.strokeStyle = 'rgba(124,100,220,0.95)'; g.lineWidth = 9; g.lineCap = 'round';
  if (dashed) g.setLineDash([22, 20]);
  g.beginPath(); g.arc(128, 128, 96, 0, Math.PI * 2); g.stroke();
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

export class Overlays {
  constructor(view, elements) {
    this.view = view;
    this.el = elements;                    // {needs, pay, pills, tape, surprise, toggles, bubble}
    this.on = { beliefs: true, focus: true, thoughts: true, pay: true, needs: true };
    try { Object.assign(this.on, JSON.parse(localStorage.getItem(KEY) || '{}')); } catch { /* first visit */ }
    this.mind = null;
    this.ghosts = [];
    this.layer = new THREE.Group();
    view.room.scene.add(this.layer);
    this.sum = Object.fromEntries(PAYS.map(name => [name, 0]));
    this.chipIn = 0;
    this.tape = [];
    this.needsIn = 0;

    // the focus: a ring on the floor, solid while the thing is seen, dashed while it is believed
    const flat = texture => {
      const mesh = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.MeshBasicMaterial({ map: texture, transparent: true, depthWrite: false, toneMapped: false }));
      mesh.rotation.x = -Math.PI / 2; mesh.renderOrder = 6; mesh.visible = false;
      this.layer.add(mesh);
      return mesh;
    };
    this.ringSeen = flat(softRing(false));
    this.ringBelieved = flat(softRing(true));
    this.focusAt = new THREE.Vector3();
    this.focusShown = 0;
    const lineGeometry = new THREE.BufferGeometry().setFromPoints([new THREE.Vector3(), new THREE.Vector3(1, 0, 0)]);
    this.gaze = new THREE.Line(lineGeometry, new THREE.LineDashedMaterial({ color: 0x7c64dc, dashSize: 0.05, gapSize: 0.05, transparent: true, opacity: 0.5, depthWrite: false }));
    this.gaze.visible = false; this.gaze.renderOrder = 6; this.gaze.frustumCulled = false;
    this.layer.add(this.gaze);

    this.buildPanel();
    hooks.showRecalled = recalled => this.showRecalled(recalled);
  }

  buildPanel() {
    const { needs, pills, toggles } = this.el;
    needs.innerHTML = NEEDS.map((name, i) => `<div class="need" data-need="${name}" style="--c:${NEED_COLOURS[i]}"><span>${NEED_NAMES[i]}</span><i><b></b></i></div>`).join('');
    this.needBars = [...needs.querySelectorAll('.need')];
    pills.innerHTML = PAYS.map(name => `<div class="pay-pill" data-pay="${name}" style="--c:${PAY_COLOURS[name]}">${PAY_NAMES[name]}<b>0</b></div>`).join('');
    this.payPills = Object.fromEntries([...pills.querySelectorAll('.pay-pill')].map(el => [el.dataset.pay, el]));
    const names = { beliefs: 'Beliefs', focus: 'Focus', thoughts: 'Thoughts', pay: 'Pay', needs: 'Needs' };
    toggles.innerHTML = Object.keys(names).map(key => `<button type="button" class="toggle" data-overlay="${key}" aria-pressed="${this.on[key]}">${names[key]}</button>`).join('');
    toggles.addEventListener('click', event => {
      const button = event.target.closest('[data-overlay]');
      if (button) this.set(button.dataset.overlay, !this.on[button.dataset.overlay]);
    });
    this.apply();
  }

  set(name, value) {
    this.on[name] = !!value;
    try { localStorage.setItem(KEY, JSON.stringify(this.on)); } catch { /* private mode */ }
    this.apply();
  }

  apply() {
    for (const button of this.el.toggles.querySelectorAll('[data-overlay]')) button.setAttribute('aria-pressed', String(!!this.on[button.dataset.overlay]));
    this.el.needsSection.hidden = !this.on.needs;
    this.el.paySection.hidden = !this.on.pay;
    if (!this.on.thoughts) this.el.bubble.classList.remove('on');
  }

  /** One moment of the mind. */
  push(mind) {
    this.mind = mind;
    this.matchGhosts(mind.believed || []);
    const pay = mind.pay || {};
    let any = false;
    for (const name of PAYS) {
      const value = Number(pay[name]) || 0;
      if (Math.abs(value) < 0.005) continue;
      any = true;
      this.sum[name] += value;
      const pill = this.payPills[name];
      pill.querySelector('b').textContent = signed(value);
      pill.classList.remove('lit'); void pill.offsetWidth; pill.classList.add('lit');
      clearTimeout(pill.timer);
      pill.timer = setTimeout(() => pill.classList.remove('lit'), 260);
    }
    this.tape.push(Number(pay.total) || 0);
    if (this.tape.length > 150) this.tape.shift();
    if (this.on.pay) this.drawTape();
    const [moment, usual] = surprisePair(mind.surprise);
    const scale = Math.max(1e-6, 2 * usual, moment);
    this.el.surprise.style.setProperty('--v', String(Math.min(1, moment / scale)));
    this.el.surprise.style.setProperty('--u', String(Math.min(1, usual / scale)));
    if (mind.recalled) hooks.showRecalled(mind.recalled);
    return any;
  }

  /** The hook for a memory the recall reads: {moment, strength}. A ring pulses on the bubble; a picture can replace this. */
  showRecalled(recalled) {
    if (!this.on.thoughts) return;
    const ring = this.el.bubble.querySelector('.recall');
    ring.style.setProperty('opacity', '');
    ring.classList.remove('on'); void ring.offsetWidth; ring.classList.add('on');
    this.recalledFor = 1.2;
    this.recalled = recalled;
  }

  // ---- beliefs ----
  matchGhosts(believed) {
    const free = new Set(this.ghosts);
    for (const belief of believed) {
      const key = kindName(belief.kind);                 // a belief has no id: the nearest ghost of its kind is taken to be the same thing
      let best = null, bestDistance = Infinity;
      for (const ghost of free) {
        if (ghost.key !== key) continue;
        const distance = Math.hypot(ghost.to.x - belief.place[0], ghost.to.z - belief.place[1]);
        if (distance < bestDistance) { best = ghost; bestDistance = distance; }
      }
      if (!best) best = this.makeGhostOf(belief, key);
      else { free.delete(best); tintGhost(best.material, belief.look); }
      const extent = best.extent;
      best.to.set(belief.place[0], extent[1] / 2, belief.place[1]);
      best.seen = !!belief.seen;
      best.age = Number(belief.age) || 0;
      best.belief = belief;
      best.live = true;
    }
    for (const ghost of free) ghost.live = false;
  }

  makeGhostOf(belief, key) {
    const material = ghostMaterial(belief.look);
    const unit = makeGhost(buildThing(key, belief.look), material);
    const extent = extentFromLook(key, belief.look);
    const root = new THREE.Group(); root.add(unit); sizeScale(extent, unit.scale);
    root.position.set(belief.place[0], extent[1] / 2, belief.place[1]);
    this.layer.add(root);
    const ghost = { key, root, unit, material, extent, to: root.position.clone(), seen: false, age: 0, live: true, shown: 0 };
    this.ghosts.push(ghost);
    return ghost;
  }

  frame(dt, view) {
    const k = 1 - Math.exp(-dt * 9);
    // ghosts drift to where the map holds the thing, fade with the age of the sighting, and step back while the thing is in view
    for (let i = this.ghosts.length - 1; i >= 0; i--) {
      const ghost = this.ghosts[i];
      ghost.root.position.lerp(ghost.to, k);
      const want = !this.on.beliefs || !ghost.live ? 0 : ghost.seen ? 0.07 : 0.2 + 0.2 * Math.exp(-ghost.age / 40);
      ghost.shown += (want - ghost.shown) * (1 - Math.exp(-dt * 6));
      ghost.material.opacity = ghost.shown;
      ghost.root.visible = ghost.shown > 0.01;
      if (!ghost.live && ghost.shown < 0.01) {
        this.layer.remove(ghost.root); disposeThing(ghost.unit); ghost.material.dispose();
        this.ghosts.splice(i, 1);
      }
    }

    // focus
    const focus = this.mind && this.mind.focus, head = view.mochi && view.mochi.visible ? view.headPoint() : null;
    const showFocus = !!(focus && this.on.focus);
    this.focusShown += ((showFocus ? 1 : 0) - this.focusShown) * (1 - Math.exp(-dt * 8));
    if (showFocus) {
      const to = new THREE.Vector3(focus.place[0], 0.008, focus.place[1]);
      if (this.focusShown < 0.05) this.focusAt.copy(to); else this.focusAt.lerp(to, 1 - Math.exp(-dt * 14));
      this.focusSeen = !!focus.seen; this.focusHeld = !!focus.held; this.salience = Math.min(1, Math.max(0, Number(focus.salience) || 0));
    }
    const ring = this.focusSeen ? this.ringSeen : this.ringBelieved, other = this.focusSeen ? this.ringBelieved : this.ringSeen;
    other.visible = false;
    ring.visible = this.focusShown > 0.02;
    if (ring.visible) {
      const pulse = view.calm ? 1 : 1 + 0.06 * Math.sin(view.clock * 5);
      const size = (0.3 + 0.16 * (this.salience || 0)) * pulse * (this.focusHeld ? 1.1 : 1);
      ring.position.copy(this.focusAt);
      ring.scale.set(size, size, 1);
      if (!view.calm) ring.rotation.z = view.clock * 0.4;
      ring.material.opacity = this.focusShown * (0.45 + 0.55 * (this.salience || 0));
    }
    this.gaze.visible = ring.visible && !!head;
    if (this.gaze.visible) {
      const points = this.gaze.geometry.attributes.position;
      points.setXYZ(0, head.x, head.y - 0.05, head.z);
      points.setXYZ(1, this.focusAt.x, 0.03, this.focusAt.z);
      points.needsUpdate = true;
      this.gaze.computeLineDistances();
      this.gaze.material.opacity = 0.45 * this.focusShown;
    }

    // the thought bubble: the believed thing under the focus, while it is out of sight
    const bubble = this.el.bubble;
    this.recalledFor = Math.max(0, (this.recalledFor || 0) - dt);
    let thought = null;
    if (this.on.thoughts && focus && !focus.seen && this.mind.believed) {
      let nearest = 0.45;
      for (const belief of this.mind.believed) {
        const distance = Math.hypot(belief.place[0] - focus.place[0], belief.place[1] - focus.place[1]);
        if (distance < nearest) { nearest = distance; thought = belief; }
      }
    }
    const page = this.on.thoughts && head ? view.room.toPage(head) : null;
    if (thought && page) {
      // the map's reading of a look wavers: the picture is drawn from the look in coarse steps
      const coarse = (thought.look || []).map(v => Math.round(v * 8) / 8), key = `${kindName(thought.kind)}|${coarse.slice(0, 5).join(',')}`;
      if (this.thoughtKey !== key) { this.thoughtKey = key; bubble.querySelector('img').src = kindThumb(kindName(thought.kind), coarse, 104); }
    }
    const show = !!(page && thought);
    bubble.classList.toggle('on', show);
    if (page) bubble.style.transform = `translate(${Math.round(page.x)}px, ${Math.round(page.y)}px)`;

    // chips of pay above Mochi, summed over a second so sleep and curiosity do not flood the room
    this.chipIn -= dt;
    if (this.chipIn <= 0 && this.on.pay && head) {
      let sent = 0;
      for (const name of PAYS) {
        if (Math.abs(this.sum[name]) < 0.05) continue;
        // to the left of the head: the thought bubble has the right
        view.float(`${signed(this.sum[name])} ${PAY_NAMES[name].toLowerCase()}`, 'paid', head, { colour: PAY_COLOURS[name], shift: [-30, -4 - 24 * sent] });
        this.sum[name] = 0; sent++;
      }
      this.chipIn = 1;
    }
    if (!this.on.pay) for (const name of PAYS) this.sum[name] = 0;

    // needs
    this.needsIn -= dt;
    if (this.needsIn <= 0 && this.on.needs && view.pose) {
      this.needsIn = 0.15;
      view.pose.needs.forEach((value, i) => this.needBars[i].style.setProperty('--v', String(Math.min(1, Math.max(0, value)).toFixed(3))));
    }
  }

  drawTape() {
    const canvas = this.el.tape, ratio = Math.min(2, window.devicePixelRatio || 1);
    const w = canvas.clientWidth, h = canvas.clientHeight;
    if (!w || !h) return;
    if (canvas.width !== Math.round(w * ratio)) { canvas.width = Math.round(w * ratio); canvas.height = Math.round(h * ratio); }
    const g = canvas.getContext('2d');
    g.setTransform(ratio, 0, 0, ratio, 0, 0);
    g.clearRect(0, 0, w, h);
    const zero = h * 0.72, step = w / 150;
    let top = 1;
    for (const v of this.tape) top = Math.max(top, Math.abs(v));
    g.fillStyle = 'rgba(74,51,64,0.18)'; g.fillRect(0, zero, w, 1);
    this.tape.forEach((v, i) => {
      if (!v) return;
      const x = w - (this.tape.length - i) * step, tall = (Math.abs(v) / top) * (v > 0 ? zero - 3 : h - zero - 3);
      g.fillStyle = v > 0 ? '#f2a53a' : '#d9624a';
      g.fillRect(x, v > 0 ? zero - tall : zero + 1, Math.max(1, step - 0.5), Math.max(1, tall));
    });
  }
}

function signed(value) {
  const text = Math.abs(value) >= 10 ? value.toFixed(0) : value.toFixed(1);
  return value > 0 ? `+${text}` : text.replace('-', '\u2212');
}
