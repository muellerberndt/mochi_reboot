// The player's hand on the room: the pointer becomes player messages.
//
//   the hand     the pointer is the hand at all times, drawn as the pointer itself: what it is over and
//                can take (a thing, Mochi) is outlined. Moving over the room sends `hand`: held up
//                while it only looks, set down on what is under it while the button is pressed.
//                Moving slowly over Mochi sends `stroke`
//   a tap        a press let go in one place: on a thing it sends `poke` (a lever gives its food, a
//                bell rings, a lamp and a radio switch, a wind-up mouse runs), on Mochi `stroke`, on
//                the floor a knock (`onKnock`), which Mochi turns to
//   a carry      a press that moves, or one that is held: a toy follows the pointer (`move`), and
//                Mochi is taken off the floor and carried (`lift`). A toy let go while it moves
//                fast is thrown (`toss`), a toy let go over the toy box goes back in (`remove`),
//                and Mochi let go is set down (`lift` with no place)
//   a string     a carry of a ball on a string, from the ball or from its string's end, holds the string's
//                end STRING.hold above the floor under the pointer (`swing`): the ball hangs from it and
//                swings as the hand moves. Let go, the string drops (`swing` with no place); over the
//                toy box it goes back in. Mochi taking the ball in its mouth takes it from the hand
//   placing      a toy from the toy box follows the pointer and `add` is sent where it is let go
//   light tool   with ?dev=1: the pointer on the floor sends `light`, and {at: null} when it leaves
//
// This file turns input into messages and nothing more: what a hand, a stroke, a poke, a carried
// Mochi or a thrown toy does is the room's business.

import * as THREE from '../vendor/three/three.module.js';
import { BODY, HAND, ROOM, STRING } from './contract.js';
import { clampToRoom } from './room.js';
import { buildThing, sizeScale } from './things.js';

const REACH = 0.7;                  // how far outside the floor the pointer counts as in the room
const STROKE_EVERY = 0.4;           // seconds between two stroke messages
const STROKE_SPEED = [0.03, 0.9];   // metres a second over Mochi: slower is resting, faster is a swipe
const TAP_SLOP = 6;                 // page pixels a pressed pointer moves and is a tap all the same
const TAP_TIME = 0.35;              // seconds a press lasts and is a tap all the same: longer, the hand grips
const CARRY = 0.46;                 // metres above the floor Mochi's middle is carried at: clear of every toy
const LIFT_EVERY = 0.25;            // seconds between two `lift` messages of a hand that rests: the room sets
                                    // down a Mochi whose hand says nothing for two seconds
const TOSS_FROM = 1.2;              // metres a second a toy moves at, let go, to be thrown
const TOSS_UP = [0.45, 2.2];        // the share of that speed it leaves upward with, and the most, in m/s
const TOSS_OVER = [120, 60];        // milliseconds: the pointer's way is read over the first, and a pointer that
                                    // rested for the second before it let go throws nothing
const MOVABLE = kind => kind && kind !== 'hand' && kind !== 'light';
const round = v => Math.round(v * 1000) / 1000;

export class Input {
  /** `box`: the toy box's button, where a carried toy goes back in. `drawer`: the open toy box, which takes it too. */
  constructor({ canvas, room, view, sim, box, drawer, onChange }) {
    Object.assign(this, { canvas, room, view, sim, box, drawer, onChange });
    this.tool = 'hand';
    this.pointer = null;              // {x, y, down, type, moved}
    this.press = null;                // {x, y, at, id, point} or {x, y, at, mochi}: down, and a tap so far
    this.drag = null;                 // a toy {id, height, dx, dz, rest, top, lifted, trail}, {mochi, pos} or a string {id, string, pos}
    this.placing = null;              // {kind, look, scale, preview, armed}
    this.handSent = null; this.lightSent = null;
    this.strokeIn = 0; this.handBefore = null; this.handSpeed = 0;
    this.active = false;              // true while scenes flow
    this.onToyPlaced = null; this.onToyRemoved = null; this.onKnock = null;

    canvas.addEventListener('pointermove', e => this.move(e));
    canvas.addEventListener('pointerdown', e => this.down(e));
    canvas.addEventListener('pointerup', e => this.up(e));
    canvas.addEventListener('pointercancel', e => this.leave(e));
    canvas.addEventListener('pointerleave', e => { if (!this.drag && !this.press) this.leave(e); });
    canvas.addEventListener('contextmenu', e => e.preventDefault());
    window.addEventListener('blur', () => this.leave());
    // the hand that holds Mochi says so by the clock, whether frames are drawn or not
    setInterval(() => {
      const drag = this.drag;
      if (drag && drag.mochi && drag.pos) this.sim.send({ lift: { pos: drag.pos } });
      if (drag && drag.string && drag.pos) this.sim.send({ swing: { id: drag.id, pos: drag.pos } });   // so does the hand on a string
    }, LIFT_EVERY * 1000);
    document.addEventListener('visibilitychange', () => { if (document.hidden) this.leave(); });
    window.addEventListener('pointermove', e => {
      if (e.pointerType === 'mouse') room.lean((e.clientX / innerWidth) * 2 - 1, 1 - (e.clientY / innerHeight) * 2);
    }, { passive: true });
  }

  setTool(tool) {
    if (tool === this.tool) return;
    this.tool = tool;
    this.press = null;
    this.endDrag(false);
    if (tool !== 'hand') this.sendHand(null);
    if (tool !== 'light') this.sendLight(null);
    this.pointer = this.pointer && { ...this.pointer, moved: true };
    this.onChange && this.onChange();
  }

  // ---- pointer ----
  move(e) {
    this.pointer = { x: e.clientX, y: e.clientY, down: (e.buttons & 1) === 1 || (e.pointerType !== 'mouse' && e.pressure > 0), type: e.pointerType, moved: true };
    if (this.press && Math.hypot(e.clientX - this.press.x, e.clientY - this.press.y) > TAP_SLOP) this.grip();
    const drag = this.drag;
    if (drag && drag.mochi) drag.pos = this.carryPlace(e.clientX, e.clientY) || drag.pos;
    if (drag && drag.trail) {         // where the pointer was of late, for a throw
      const now = performance.now(), trail = drag.trail;
      drag.lifted = true;
      trail.push([now, e.clientX, e.clientY]);
      while (trail.length > 2 && now - trail[0][0] > TOSS_OVER[0]) trail.shift();
    }
  }

  down(e) {
    if (e.button !== 0) return;
    this.pointer = { x: e.clientX, y: e.clientY, down: true, type: e.pointerType, moved: true };
    if (!this.active) return;
    if (this.placing) { this.place(e.clientX, e.clientY); return; }
    if (this.tool !== 'hand') return;
    const hit = this.view.pick(e.clientX, e.clientY);
    const at = performance.now();
    if (hit.mochi) this.press = { x: e.clientX, y: e.clientY, at, mochi: true };
    else if (hit.thing != null && MOVABLE(hit.kind)) this.press = { x: e.clientX, y: e.clientY, at, id: hit.thing, point: hit.point };
    else if (hit.thing == null && hit.floor && hit.floor[0] >= 0 && hit.floor[0] <= ROOM.w && hit.floor[1] >= 0 && hit.floor[1] <= ROOM.d) this.press = { x: e.clientX, y: e.clientY, at, floor: hit.floor };
    if (this.press) { try { this.canvas.setPointerCapture(e.pointerId); } catch { /* a pointer that is gone */ } }
  }

  up(e) {
    this.pointer = { x: e.clientX, y: e.clientY, down: false, type: e.pointerType, moved: true };
    const press = this.press;
    this.press = null;
    if (press) this.tap(press);
    else if (this.drag) this.endDrag(this.overBox(e.clientX, e.clientY), e.clientX, e.clientY);
    if (e.pointerType !== 'mouse') this.leave(e);
  }

  /** A press let go in one place: the hand's finger on a thing, a pat on Mochi. */
  tap(press) {
    if (press.mochi) { this.strokeIn = STROKE_EVERY; this.sim.send({ stroke: {} }); }
    else if (press.floor) { if (this.onKnock) this.onKnock(press.floor.map(round)); }
    else this.sim.send({ poke: { id: press.id } });
  }

  /** A press that moved or was held: the hand grips what it pressed on. */
  grip() {
    const press = this.press;
    this.press = null;
    if (!press || press.floor) return;                // a press on the floor that is held knocks nothing
    if (press.mochi) this.drag = { mochi: true, pos: null };
    else {
      const record = this.view.thing(press.id);
      if (!record) return;
      if (record.tether) {                              // a ball on a string: the hand takes the string
        this.drag = { id: press.id, string: true, pos: null };
        this.box.classList.add('taking');
        this.canvas.classList.add('grabbing');
        return;
      }
      const centre = record.root.position, height = press.point ? press.point[1] : centre.y;
      const on = this.room.onPlane(press.x, press.y, height) || centre;
      // `rest`: where the toy's middle is when it stands on the floor; `top`: how high it reaches there
      this.drag = { id: press.id, height, dx: centre.x - on.x, dz: centre.z - on.z, rest: record.extent[1] / 2, top: record.extent[1], lifted: false, trail: [] };
      this.box.classList.add('taking');
    }
    this.canvas.classList.add('grabbing');
  }

  leave() {
    this.pointer = null;
    this.press = null;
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
    if (drag.mochi) { this.sim.send({ lift: { pos: null } }); return; }                                        // set Mochi down
    if (drag.string && !remove) { this.sim.send({ swing: { id: drag.id, pos: null } }); return; }               // the string drops
    if (remove) { this.sim.send({ remove: { id: drag.id } }); this.onToyRemoved && this.onToyRemoved(drag.id); return; }
    if (drag.lifted && x != null) {
      const at = this.dragPlace(drag, x, y);
      if (at) this.sim.send({ move: { id: drag.id, pos: [round(at[0]), round(drag.rest), round(at[1])] } });   // set it down
      const vel = this.fling(drag), speed = Math.hypot(vel[0], vel[1]);
      if (speed >= TOSS_FROM) {                                                                                // let go while it moves fast: thrown
        const up = Math.min(TOSS_UP[1], TOSS_UP[0] * speed);
        this.sim.send({ toss: { id: drag.id, vel: [round(vel[0]), round(up), round(vel[1])] } });
      }
    }
  }

  /** How fast a carried toy moves over the floor as it is let go, [x, z] in metres a second, from the pointer's own way. */
  fling(drag) {
    const trail = drag.trail, now = performance.now();
    if (trail.length < 2 || now - trail[trail.length - 1][0] > TOSS_OVER[1]) return [0, 0];
    const first = trail.find(sample => now - sample[0] <= TOSS_OVER[0]) || trail[0], last = trail[trail.length - 1];
    const seconds = (last[0] - first[0]) / 1000;
    const from = this.room.onPlane(first[1], first[2], drag.height), to = this.room.onPlane(last[1], last[2], drag.height);
    if (!from || !to || seconds < 0.012) return [0, 0];
    return [(to.x - from.x) / seconds, (to.z - from.z) / seconds];
  }

  /** Where Mochi's middle is carried for a point of the page, or null off the room's plane. */
  carryPlace(x, y) {
    const on = this.room.onPlane(x, y, CARRY);
    if (!on) return null;
    const [px, pz] = clampToRoom(on.x, on.z, BODY.radius);
    return [round(px), CARRY, round(pz)];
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
    this.canvas.classList.toggle('tool-light', this.active && this.tool === 'light' && !this.placing);
    // what the pointer is over and can take is outlined, and the pointer shows a hand that can grip
    const drag = this.drag, press = this.press;
    let hover = drag ? (drag.mochi ? 'mochi' : drag.id) : press ? (press.mochi ? 'mochi' : press.id) : null;
    if (hover == null && p && this.active && this.tool === 'hand' && !this.placing) {
      const hit = this.view.pick(p.x, p.y);
      hover = hit.mochi ? 'mochi' : hit.thing != null && MOVABLE(hit.kind) ? hit.thing : null;
    }
    this.view.setHover(this.active ? hover : null);
    this.canvas.classList.toggle('can-grab', this.active && hover != null && !drag);
    if (!p || !this.active) { this.press = null; this.endDrag(false); this.view.localHand = null; return; }

    if (this.placing) { if (p.moved) this.preview(p.x, p.y); p.moved = false; this.view.localHand = null; return; }

    if (this.press && performance.now() - this.press.at > TAP_TIME * 1000) this.grip();      // held: the hand grips

    if (this.drag && this.drag.mochi) {
      // Mochi in the hand: its middle is carried under the pointer at CARRY, and the hand rides on it
      const drag = this.drag, at = p.moved || !drag.pos ? this.carryPlace(p.x, p.y) : null;
      if (at) {
        drag.pos = at;
        this.sim.send({ lift: { pos: at } });
        this.setHand([at[0], CARRY + BODY.radius + HAND.radius + 0.03, at[2]], true);
      }
      p.moved = false;
      return;
    }

    if (this.drag && this.drag.string) {
      // a ball on a string: its end is held under the pointer, STRING.hold above the floor
      const drag = this.drag, record = this.view.thing(drag.id);
      if (!record || record.held || !record.tether) { this.endDrag(false); p.moved = false; return; }   // gone, or in Mochi's mouth
      this.box.classList.toggle('over', this.overBox(p.x, p.y));
      const on = p.moved || !drag.pos ? this.room.onPlane(p.x, p.y, STRING.hold) : null;
      if (on) {
        const [x, z] = clampToRoom(on.x, on.z, 0.03);
        drag.pos = [round(x), STRING.hold, round(z)];
        this.sim.send({ swing: { id: drag.id, pos: drag.pos } });
        this.setHand(drag.pos, false);                // held up: the hand touches nothing in the room
      }
      p.moved = false;
      return;
    }

    if (this.drag) {
      const drag = this.drag;
      this.box.classList.toggle('over', this.overBox(p.x, p.y));
      const at = p.moved ? this.dragPlace(drag, p.x, p.y) : null;
      if (at) {
        this.sim.send({ move: { id: drag.id, pos: [round(at[0]), round(drag.rest), round(at[1])] } });
        this.setHand([at[0], drag.top + HAND.radius + 0.04, at[1]], true);             // the hand rides above the toy it moves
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

    // the hand: where the pointer's ray lands, on a thing, on Mochi or on the floor. Held up it touches
    // nothing in the room; pressed down on the floor it is solid and pushes what it meets
    // A hand's place is the middle of its ball. A pressed hand lies on what is under it; a hand that
    // only looks is held up at HAND.hover, which over Mochi is the height of a stroke.
    const hit = this.view.pick(p.x, p.y);
    let pos = null;
    if (hit.mochi) {
      const body = this.view.now && this.view.now.mochi, top = (body ? body.pos[1] : BODY.radius) + BODY.radius;
      pos = [hit.point[0], top + HAND.radius + (p.down ? 0.02 : 0), hit.point[2]];  // on top of the body's ball
    }
    // on a thing the pressed hand stays a finger's breadth off it: what its touch does is the tap's `poke`
    else if (hit.thing != null) pos = [hit.point[0], p.down ? hit.point[1] + HAND.radius + 0.02 : Math.max(HAND.hover, hit.point[1] + HAND.radius + 0.03), hit.point[2]];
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
  /**
   * Begin placing a toy: {kind, look, scale, extent}, and from the toy box `thing`, the kind of thing the toy is,
   * and `add`, what more `add` says of it. It follows the pointer until it is set down or cancelled.
   */
  beginPlace(toy) {
    this.cancelPlace();
    const unit = buildThing(toy.kind, toy.look);
    const preview = new THREE.Group(); preview.add(unit); sizeScale(toy.extent, unit.scale);
    preview.visible = false;
    this.room.scene.add(preview);
    this.placing = { ...toy, preview };
    this.press = null;
    this.endDrag(false);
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
    this.sim.send({ add: { kind: placing.thing || placing.kind, pos, look: placing.look, scale: placing.scale, ...(placing.add || {}) } }).then(reply => this.onToyPlaced && this.onToyPlaced(placing.kind, reply));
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
