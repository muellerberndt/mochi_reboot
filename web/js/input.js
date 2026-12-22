// The player's hand on the room: the pointer becomes player messages.
//
//   the hand     the pointer is the hand at all times. Moving over the room sends `hand`: held up
//                while it only looks, set down on what is under it while the button is pressed.
//                Pressing on a toy and dragging sends `move`; moving slowly over Mochi sends `stroke`;
//                letting a toy go over the toy box sends `remove`
//   placing      a toy from the toy box follows the pointer and `add` is sent where it is let go
//   light tool   with ?dev=1: the pointer on the floor sends `light`, and {at: null} when it leaves
//
// This file turns input into messages and nothing more: what a hand, a stroke or a moved toy does is
// the room's business.

import * as THREE from '../vendor/three/three.module.js';
import { BODY, HAND, ROOM } from './contract.js';
import { clampToRoom } from './room.js';
import { buildThing, sizeScale } from './things.js';

const REACH = 0.7;                  // how far outside the floor the pointer counts as in the room
const STROKE_EVERY = 0.4;           // seconds between two stroke messages
const STROKE_SPEED = [0.03, 0.9];   // metres a second over Mochi: slower is resting, faster is a swipe
const MOVABLE = kind => kind && kind !== 'hand' && kind !== 'light';
const round = v => Math.round(v * 1000) / 1000;

export class Input {
  /** `box`: the toy box's button, where a carried toy goes back in. `drawer`: the open toy box, which takes it too. */
  constructor({ canvas, room, view, sim, box, drawer, onChange }) {
    Object.assign(this, { canvas, room, view, sim, box, drawer, onChange });
    this.tool = 'hand';
    this.pointer = null;              // {x, y, down, type, moved}
    this.drag = null;                 // {id, height, dx, dz, lift}
    this.placing = null;              // {kind, look, scale, preview, armed}
    this.handSent = null; this.lightSent = null;
    this.strokeIn = 0; this.handBefore = null; this.handSpeed = 0;
    this.active = false;              // true while scenes flow
    this.onToyPlaced = null; this.onToyRemoved = null;

    canvas.addEventListener('pointermove', e => this.move(e));
    canvas.addEventListener('pointerdown', e => this.down(e));
    canvas.addEventListener('pointerup', e => this.up(e));
    canvas.addEventListener('pointercancel', e => this.leave(e));
    canvas.addEventListener('pointerleave', e => { if (!this.drag) this.leave(e); });
    canvas.addEventListener('contextmenu', e => e.preventDefault());
    window.addEventListener('pointermove', e => {
      if (e.pointerType === 'mouse') room.lean((e.clientX / innerWidth) * 2 - 1, 1 - (e.clientY / innerHeight) * 2);
    }, { passive: true });
  }

  setTool(tool) {
    if (tool === this.tool) return;
    this.tool = tool;
    this.endDrag(false);
    if (tool !== 'hand') this.sendHand(null);
    if (tool !== 'light') this.sendLight(null);
    this.pointer = this.pointer && { ...this.pointer, moved: true };
    this.onChange && this.onChange();
  }

  // ---- pointer ----
  move(e) {
    this.pointer = { x: e.clientX, y: e.clientY, down: (e.buttons & 1) === 1 || (e.pointerType !== 'mouse' && e.pressure > 0), type: e.pointerType, moved: true };
  }

  down(e) {
    if (e.button !== 0) return;
    this.pointer = { x: e.clientX, y: e.clientY, down: true, type: e.pointerType, moved: true };
    if (!this.active) return;
    if (this.placing) { this.place(e.clientX, e.clientY); return; }
    if (this.tool !== 'hand') return;
    const hit = this.view.pick(e.clientX, e.clientY);
    if (hit.thing != null && MOVABLE(hit.kind)) {
      const record = this.view.thing(hit.thing);
      const centre = record.root.position, height = hit.point ? hit.point[1] : centre.y;
      const on = this.room.onPlane(e.clientX, e.clientY, height) || centre;
      // `rest`: where the toy's middle is when it stands on the floor; `top`: how high it reaches there
      this.drag = { id: hit.thing, height, dx: centre.x - on.x, dz: centre.z - on.z, rest: record.extent[1] / 2, top: record.extent[1], lifted: false };
      try { this.canvas.setPointerCapture(e.pointerId); } catch { /* a pointer that is gone */ }
      this.canvas.classList.add('grabbing');
      this.box.classList.add('taking');
    }
  }

  up(e) {
    this.pointer = { x: e.clientX, y: e.clientY, down: false, type: e.pointerType, moved: true };
    if (this.drag) this.endDrag(this.overBox(e.clientX, e.clientY), e.clientX, e.clientY);
    if (e.pointerType !== 'mouse') this.leave(e);
  }

  leave() {
    this.pointer = null;
    this.endDrag(false);
    this.sendHand(null);
    this.sendLight(null);
    if (this.placing && this.placing.preview) this.placing.preview.visible = false;
  }

  /** Is a point of the page over the toy box: its button, or the box itself while it is open? */
  overBox(x, y) {
    if (!this.drag) return false;
    const inside = (el, reach) => { const r = el.getBoundingClientRect(); return x >= r.left - reach && x <= r.right + reach && y >= r.top - reach && y <= r.bottom + reach; };
    return inside(this.box, 14) || (!!this.drawer && !this.drawer.hidden && inside(this.drawer, 0));
  }

  endDrag(remove, x, y) {
    const drag = this.drag;
    if (!drag) return;
    this.drag = null;
    this.canvas.classList.remove('grabbing');
    this.box.classList.remove('taking', 'over');
    if (remove) { this.sim.send({ remove: { id: drag.id } }); this.onToyRemoved && this.onToyRemoved(drag.id); return; }
    if (drag.lifted && x != null) {
      const at = this.dragPlace(drag, x, y);
      if (at) this.sim.send({ move: { id: drag.id, pos: [round(at[0]), round(drag.rest), round(at[1])] } });   // set it down
    }
  }

  dragPlace(drag, x, y) {
    const on = this.room.onPlane(x, y, drag.height);
    if (!on) return null;
    return clampToRoom(on.x + drag.dx, on.z + drag.dz, 0.05);
  }

  // ---- once a frame: at most one message of each kind per drawn frame ----
  frame(dt) {
    const p = this.pointer;
    this.strokeIn = Math.max(0, this.strokeIn - dt);
    this.canvas.classList.toggle('tool-hand', this.active && this.tool === 'hand' && !this.placing && !!this.view.hand.visible);
    this.canvas.classList.toggle('tool-light', this.active && this.tool === 'light' && !this.placing);
    if (!p || !this.active) { this.view.localHand = null; return; }

    if (this.placing) { if (p.moved) this.preview(p.x, p.y); p.moved = false; this.view.localHand = null; return; }

    if (this.drag) {
      this.box.classList.toggle('over', this.overBox(p.x, p.y));
      if (p.moved) {
        const at = this.dragPlace(this.drag, p.x, p.y);
        if (at) {
          this.drag.lifted = true;
          this.sim.send({ move: { id: this.drag.id, pos: [round(at[0]), round(this.drag.rest), round(at[1])] } });
          this.setHand([at[0], this.drag.top + HAND.radius + 0.04, at[1]], true);      // the hand rides above the toy it moves
        }
      }
      p.moved = false;
      return;
    }

    if (this.tool === 'light') {
      this.view.localHand = null;
      if (p.moved) {
        const on = this.room.onPlane(p.x, p.y, 0);
        this.sendLight(on && on.x >= -REACH && on.x <= ROOM.w + REACH && on.z >= -REACH && on.z <= ROOM.d + REACH ? clampToRoom(on.x, on.z, 0.03) : null);
      }
      p.moved = false;
      return;
    }

    // the hand: where the pointer's ray lands, on a thing, on Mochi or on the floor
    // A hand's place is the middle of its ball. A pressed hand lies on what is under it; a hand that
    // only looks is held up at HAND.hover, which over Mochi is the height of a stroke.
    const hit = this.view.pick(p.x, p.y);
    let pos = null;
    if (hit.mochi) {
      const body = this.view.now && this.view.now.mochi, top = (body ? body.pos[1] : BODY.radius) + BODY.radius;
      pos = [hit.point[0], top + HAND.radius, hit.point[2]];                        // on top of the body's ball
    }
    else if (hit.thing != null) pos = [hit.point[0], p.down ? hit.point[1] + HAND.radius : Math.max(HAND.hover, hit.point[1] + HAND.radius + 0.03), hit.point[2]];
    else if (hit.floor && hit.floor[0] >= -REACH && hit.floor[0] <= ROOM.w + REACH && hit.floor[1] >= -REACH && hit.floor[1] <= ROOM.d + REACH) {
      const [x, z] = clampToRoom(hit.floor[0], hit.floor[1], HAND.radius);
      pos = [x, p.down ? HAND.radius : HAND.hover, z];
    }
    if (!pos) { this.sendHand(null); this.view.localHand = null; this.handBefore = null; p.moved = false; return; }
    this.setHand(pos, p.down);

    // a slow pass over Mochi is a stroke
    if (this.handBefore && dt > 0) {
      const speed = Math.hypot(pos[0] - this.handBefore[0], pos[1] - this.handBefore[1], pos[2] - this.handBefore[2]) / dt;
      this.handSpeed += (speed - this.handSpeed) * Math.min(1, dt * 12);
    }
    this.handBefore = pos;
    if (hit.mochi && this.strokeIn <= 0 && this.handSpeed >= STROKE_SPEED[0] && this.handSpeed <= STROKE_SPEED[1]) {
      this.strokeIn = STROKE_EVERY;
      this.sim.send({ stroke: {} });
    }
    p.moved = false;
  }

  setHand(pos, down) {
    this.view.localHand = { pos, down: !!down };
    this.sendHand({ pos: pos.map(round), down: !!down });
  }

  sendHand(hand) {
    const key = hand ? `${hand.pos.join(',')}|${hand.down}` : 'none';
    if (key === this.handSent) return;
    this.handSent = key;
    this.sim.send({ hand: hand || { pos: null, down: false } });
  }

  sendLight(at) {
    const key = at ? at.map(round).join(',') : 'none';
    if (key === this.lightSent) return;
    this.lightSent = key;
    this.sim.send({ light: { at: at ? at.map(round) : null } });
  }

  // ---- a new toy from the toy box ----
  /** Begin placing a toy: {kind, look, scale, extent}. It follows the pointer until it is set down or cancelled. */
  beginPlace(toy) {
    this.cancelPlace();
    const unit = buildThing(toy.kind, toy.look);
    const preview = new THREE.Group(); preview.add(unit); sizeScale(toy.extent, unit.scale);
    preview.visible = false;
    this.room.scene.add(preview);
    this.placing = { ...toy, preview };
    this.sendHand(null);
    this.onChange && this.onChange();
  }

  preview(x, y) {
    const placing = this.placing;
    if (!placing) return null;
    const on = this.room.onPlane(x, y, 0);
    const inside = on && on.x >= -REACH && on.x <= ROOM.w + REACH && on.z >= -REACH && on.z <= ROOM.d + REACH;
    placing.preview.visible = !!inside;
    if (!inside) return null;
    const [px, pz] = clampToRoom(on.x, on.z, Math.max(placing.extent[0], placing.extent[2]) / 2 + 0.02);
    placing.preview.position.set(px, placing.extent[1] / 2 + 0.03, pz);
    return [px, pz];
  }

  /** Set the toy down under a point of the page. True when it landed in the room. */
  place(x, y) {
    const placing = this.placing;
    if (!placing) return false;
    const at = this.preview(x, y);
    if (!at) return false;
    const pos = [round(at[0]), round(placing.extent[1] / 2), round(at[1])];
    this.sim.send({ add: { kind: placing.kind, pos, look: placing.look, scale: placing.scale } }).then(reply => this.onToyPlaced && this.onToyPlaced(placing.kind, reply));
    this.cancelPlace();
    return true;
  }

  cancelPlace() {
    if (!this.placing) return;
    this.room.scene.remove(this.placing.preview);
    this.placing = null;
    this.onChange && this.onChange();
  }
}
