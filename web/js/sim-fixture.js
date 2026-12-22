// A renderer fixture: a canned stream of scenes and mind views for work on the drawing code.
//
// It loads only when the address carries ?fixture=1 (sim.js imports it under that flag alone) and the
// page shows the label "renderer fixture" for as long as it runs. Nothing here is Mochi: the figure
// walks a fixed line and runs its pose channels through their ranges on a 24 second loop, the events
// fire on a timetable, and the "mind view" is made up to exercise the overlays. No brain is involved
// and nothing is stored.
//
// It echoes the player's tools so they can be tried: the hand, the light dot, add, move and remove.
// ?hz=20 sends scenes at another rate, to check the blending between scenes.

import { BODY, KINDS, NATURAL, STOCK_COLOUR, EAR_CODE, lookFromColour } from './contract.js';

const LOOP = 24;
const FIRST_ID = 10;                                               // the room counts its things from 10
const query = new URLSearchParams(location.search);
const HZ = Math.min(120, Math.max(2, Number(query.get('hz')) || 60));

const hue = (h, s = 0.6, l = 0.66) => ({ h: h / 360, s, l });
const stock = kind => { const c = STOCK_COLOUR[kind]; return { h: c[0] / 360, s: c[1], l: c[2] }; };

// Turns about +y, as the room has them: at 0 a thing's front (its own +z) points along +z, and a
// heading is counted to the left.
const yawFacing = (dx, dz) => Math.atan2(dx, dz);                  // the front along (dx, dz)
const yawRising = (dx, dz) => Math.atan2(-dz, dx);                 // a thing's own +x along (dx, dz): where a ramp rises
const quatY = angle => [0, Math.sin(angle / 2), 0, Math.cos(angle / 2)];
function quatMul(a, b) {
  return [
    a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
    a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
    a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
    a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
  ];
}
const tri = x => 1 - Math.abs(((x % 1) + 1) % 1 * 2 - 1);            // 0, up to 1, back to 0
const smooth = x => x * x * (3 - 2 * x);
const round = v => Math.round(v * 1e4) / 1e4;

export function create(emit) {
  let things = [], nextId = FIRST_ID, t = 0, timer = 0, last = 0, owed = 0, running = false;
  let hand = null, light = null, queued = [], mindIn = 0, ballTurn = [0, 0, 0, 1], ballAt = null;
  let recalledIn = 4, pose = null, shownTreat = null;

  function thing(kind, x, z, options = {}) {
    const scale = options.scale || NATURAL[kind].map(v => round(v * (options.size || 1)));
    const entry = {
      id: nextId++, kind, pos: [x, options.y ?? scale[1] / 2, z], quat: quatY(options.turn || 0), scale,
      look: lookFromColour(options.colour || stock(kind), options.like || kind, scale), held: false, state: options.state ?? 0,
    };
    things.push(entry);
    return entry;
  }

  function lay() {
    things = []; nextId = FIRST_ID;
    const named = {};
    named.bowl = thing('bowl', 0.62, 2.45);
    for (const [dx, dz] of [[0.035, 0.02], [-0.045, 0.03], [0.0, -0.05]]) thing('food', 0.62 + dx, 2.45 + dz, { y: 0.02 });
    thing('food', 0.6, 2.46, { y: 0.045, like: 'ball', scale: [0.04, 0.04, 0.04], colour: hue(320, 0.8, 0.45) });          // a berry
    thing('food', 0.8, 2.6, { like: 'other', scale: [0.06, 0.012, 0.04], colour: hue(110, 0.6, 0.45), turn: 0.6 });        // a leaf
    named.bed = thing('bed', 3.3, 0.62, { turn: 0.25 });
    named.ball = thing('ball', 2.6, 1.75);
    thing('block', 1.22, 0.52); thing('block', 1.34, 0.55, { colour: hue(200, 0.7, 0.6), turn: 0.3 });
    thing('block', 1.28, 0.535, { y: 0.15, colour: hue(350, 0.7, 0.62), turn: 0.7 });
    named.box = thing('box', 0.62, 1.1, { turn: yawFacing(0.5, 1) });
    named.ramp = thing('ramp', 2.35, 0.55, { turn: yawRising(-1, 0) });
    named.bell = thing('bell', 3.55, 1.75);
    named.mouse = thing('mouse', 1.15, 1.75, { turn: yawFacing(0.6, 1) });
    named.lamp = thing('lamp', 0.3, 0.3, { state: 1 });
    named.lever = thing('lever', 3.3, 2.72, { turn: 0.3 });
    named.radio = thing('radio', 1.9, 0.18, { turn: yawFacing(0, 1) });
    named.treat = thing('treat', 2.95, 2.5);
    named.other = thing('other', 1.72, 2.82, { colour: hue(300, 0.35, 0.7) });
    return named;
  }
  let named = lay();

  /** The figure's pose channels at loop time u, each run through its range. */
  function figure(u) {
    const out = { x: 1.5, z: 2.2, face: [1, 0], head: 0, mouth: 0, lying: 0, air: 0, y: 0, speaking: 0 };
    if (u < 4) { out.x = 1.5 + 1.1 * smooth(u / 4); out.head = Math.sin((u / 4) * Math.PI * 2) * BODY.headTurn; }
    else if (u < 16) out.x = 2.6;
    else if (u < 20) { out.x = 2.6 - 1.1 * smooth((u - 16) / 4); out.face = [-1, 0]; out.head = -Math.sin(((u - 16) / 4) * Math.PI * 2) * BODY.headTurn * 0.6; }
    else { out.x = 1.5; out.face = [Math.cos(((u - 20) / 4) * Math.PI) * -1, Math.sin(((u - 20) / 4) * Math.PI)]; }
    if (u >= 4 && u < 5) out.mouth = 1;
    if (u >= 5 && u < 6) out.mouth = 2;
    for (const start of [6, 7.2]) {
      const k = (u - start) / 0.48;
      if (k >= 0 && k < 1) { out.air = 1; out.y = BODY.hop * 4 * k * (1 - k); }
    }
    if (u >= 8.5 && u < 10) out.speaking = 1;
    if (u >= 11 && u < 16) out.lying = 1;
    out.heading = yawFacing(out.face[0], out.face[1]);
    return out;
  }
  /** Where the room holds a thing at the mouth: ahead of the body's ball, where the head points. */
  function mouthPlace(f, ahead) {
    const dir = f.heading + f.head, far = BODY.radius + ahead;
    return [f.x + Math.sin(dir) * far, BODY.radius + f.y, f.z + Math.cos(dir) * far];
  }

  // [loop time, event, thing, value]: values as the room gives them (speeds in m/s, the pay of a treat)
  const timetable = [
    [2, 'rang', 'bell', 0.8], [6, 'hopped', null, 2.3], [6.48, 'landed', null, 2.3], [7.2, 'hopped', null, 2.3], [7.68, 'landed', null, 2.3],
    [8.5, 'said', null, 0], [9, 'pressed', 'lever', 1], [10.5, 'heard', null, 0], [11, 'slept', null, 0],
    [14, 'rang', 'bell', 0.4], [16, 'woke', null, 0], [17, 'hit', null, 3.6], [20, 'pressed', 'lever', 1],
  ];

  function step(dt) {
    const before = t;
    t += dt;
    const u = t % LOOP, uBefore = before % LOOP, wrapped = u < uBefore;
    const events = queued; queued = [];
    const crossed = at => (uBefore < at && u >= at) || (wrapped && at <= u);
    const push = (e, who, v) => events.push({ e, id: who ? who.id : 0, v });
    for (const [at, e, who, v] of timetable) if (crossed(at)) push(e, who ? named[who] : null, v);

    // the ball rolls around an ellipse and turns as far as it travels
    const a = t * 0.9, bx = 2.05 + 0.78 * Math.cos(a), bz = 1.72 + 0.5 * Math.sin(a), ball = named.ball;
    if (ball && things.includes(ball) && !ball.dragged) {
      const radius = ball.scale[1] / 2;
      if (ballAt) {
        const dx = bx - ballAt[0], dz = bz - ballAt[1], far = Math.hypot(dx, dz);
        if (far > 1e-6) {
          const angle = far / radius, s = Math.sin(angle / 2);
          ballTurn = quatMul([(dz / far) * s, 0, (-dx / far) * s, Math.cos(angle / 2)], ballTurn);
        }
      }
      ballAt = [bx, bz];
      ball.pos = [bx, radius, bz]; ball.quat = ballTurn;
    }
    // things that show a state switch it on a slow beat, with the room's events for it
    const flip = (who, on, event = 'switched') => { if (who && (who.state > 0.5) !== on) { who.state = on ? 1 : 0; if (event && things.includes(who)) push(event, who, on ? 1 : 0); } };
    flip(named.lamp, Math.floor(t / 3) % 2 === 0);
    flip(named.radio, Math.floor(t / 6) % 2 === 1);
    if (named.radio && named.radio.state > 0.5 && things.includes(named.radio) && Math.floor(t / 2) !== Math.floor(before / 2)) push('sound', named.radio, Math.floor(t / 2) % 8);
    if (named.mouse) { const runs = t % 8 < 3; if (runs && named.mouse.state < 0.5 && things.includes(named.mouse)) push('ran', named.mouse, 3); named.mouse.state = runs ? 1 : 0; }
    if (named.lever) named.lever.state = (u > 9 && u < 11) || (u > 20 && u < 22) ? 1 : 0;
    if (named.bell) named.bell.state = (u > 2 && u < 2.3) || (u > 14 && u < 14.3) ? 1 : 0;

    const f = pose = figure(u);
    // the treat on the floor is taken, held at the mouth and eaten once a loop, as the room would show it
    const treat = named.treat;
    if (treat && !treat.dragged) {
      if (crossed(4) && things.includes(treat)) { treat.held = true; push('took', treat, 0.02); }
      if (crossed(5.5) && things.includes(treat)) { push('ate', treat, 0.05); things = things.filter(th => th !== treat); }
      if (wrapped && !things.includes(treat)) { treat.held = false; treat.pos = [2.95, 0.025, 2.5]; things.push(treat); }
      if (treat.held) { treat.pos = mouthPlace(f, 0.025); treat.quat = quatY(f.heading + f.head); }
    }
    // a treat from the button shows at the mouth for a second
    if (shownTreat) {
      shownTreat.left -= dt;
      if (shownTreat.left <= 0) { things = things.filter(th => th !== shownTreat.thing); shownTreat = null; }
      else { shownTreat.thing.pos = mouthPlace(f, 0.025); shownTreat.thing.quat = quatY(f.heading + f.head); }
    }

    const needs = [0, 1, 2, 3, 4].map(i => round(smooth(tri(t / 20 + i / 5)) * (i === 4 ? 0.9 : 1)));
    const scene = {
      t: round(t),
      mochi: {
        pos: [round(f.x), round(BODY.radius + f.y), round(f.z)], quat: quatY(f.heading).map(round),
        head: round(f.head), mouth: f.mouth, lying: !!f.lying, air: !!f.air, needs, speaking: !!f.speaking,
      },
      things: things.map(th => ({ id: th.id, kind: th.kind, pos: th.pos.map(round), quat: th.quat.map(round), scale: th.scale, look: th.look, held: th.held, state: th.state })),
      hand: hand ? { pos: hand.pos, down: hand.down, treat: false } : null,
      light,
      events,
    };
    emit.scene(scene);

    mindIn -= dt;
    if (mindIn <= 0) { mindIn += 0.1; emit.mind(mindView(u, f, events)); }
  }

  /** A made-up mind view: ghosts that trail the ball and misplace the treat, a focus that moves, pay on a timetable. */
  function mindView(u, f, events) {
    const believed = [];
    for (const th of things) {
      const far = Math.hypot(th.pos[0] - f.x, th.pos[2] - f.z);
      let place = [th.pos[0], th.pos[2]], seen = far < 1.6, age = seen ? 0 : 20 + far * 10;
      if (th === named.ball) { const a = (t - 1.4) * 0.9; place = [2.05 + 0.78 * Math.cos(a), 1.72 + 0.5 * Math.sin(a)]; seen = Math.floor(t / 4) % 2 === 0; age = seen ? 0 : 3; }
      if (th === named.treat) { place = [th.pos[0] - 0.45, th.pos[2] - 0.3]; seen = false; age = 30; }
      if (th === named.other) { place = [th.pos[0] + 0.3, th.pos[2] - 0.25]; seen = false; age = 90; }
      believed.push({ kind: th.kind, place: place.map(round), look: th.look, seen, age });
    }
    const turn = Math.floor(t / 3) % 4;
    const target = [named.ball, named.treat, named.bell, null][turn];
    let focus = null;
    if (target && things.includes(target)) {
      const belief = believed[things.indexOf(target)];
      focus = { place: belief.place, held: turn === 0, seen: belief.seen, salience: round(0.4 + 0.5 * tri(t / 3)) };
    }
    const pay = { meal: 0, treat: 0, stroke: 0, sleep: 0, curiosity: 0, hit: 0, total: 0 };
    for (const event of events) {
      if (event.e === 'ate') pay.meal += 1;
      if (event.e === 'treat') pay.treat += 2;
      if (event.e === 'stroke') pay.stroke += 0.6;
      if (event.e === 'hit') pay.hit -= 1.2;
    }
    if (u >= 12 && u < 15.5) pay.sleep = 0.04;
    if (Math.floor(t * 10) % 37 === 0) pay.curiosity = 0.2;
    pay.total = round(pay.meal + pay.treat + pay.stroke + pay.sleep + pay.curiosity + pay.hit);
    const view = {
      focus, believed, surprise: [round(0.25 + 0.2 * Math.sin(t * 1.3) + (events.length ? 0.4 : 0)), 0.3], pay,
      answers: [1, 1, 0, 0, 0, 0], resting: u >= 12 && u < 15.5,
      // mood and trust run through their ranges, at paces of their own, to exercise the drawing of both
      mood: round(0.5 - 0.5 * Math.cos((t / 16) * Math.PI * 2)), trust: round(tri(t / 22)), fright: false,
      // for four seconds of every twelve a word wants the first thing the map believes in
      recall: { acts: {}, wanted: believed.length && t % 12 < 4 ? believed[0].kind : null, word: t % 12 < 2.4, event: null },
    };
    if (events.some(event => event.e === 'said')) view.said = { code: new Array(EAR_CODE).fill(0), source: 'fixture' };
    recalledIn -= 0.1;
    if (recalledIn <= 0) { recalledIn = 7; view.recalled = { moment: Math.floor(t * 10), strength: 0.7 }; }
    return view;
  }

  function tick() {
    if (!running) return;
    const now = performance.now();
    owed = Math.min(owed + (now - last) / 1000, 0.25);
    last = now;
    const dt = 1 / HZ;
    while (owed >= dt) { step(dt); owed -= dt; }
    timer = setTimeout(tick, Math.max(1, (dt - owed) * 1000));
  }
  const run = () => { if (!running) { running = true; last = performance.now(); tick(); } };
  const halt = () => { running = false; clearTimeout(timer); };
  document.addEventListener('visibilitychange', () => { if (document.hidden) halt(); else if (started) run(); });
  let started = false;

  return {
    async check() { return { ok: true }; },
    async start() { named = lay(); t = 0; ballAt = null; shownTreat = null; started = true; run(); },
    /** The player's tools, echoed so they can be tried. */
    send(message) {
      const [name, body] = Object.entries(message)[0] || [];
      if (name === 'hand') hand = body && body.pos ? { pos: body.pos, down: !!body.down } : null;
      else if (name === 'light') light = body && body.at ? body.at : null;
      else if (name === 'add' && KINDS.includes(body.kind)) {
        const scale = body.scale || NATURAL[body.kind];
        const entry = { id: nextId++, kind: body.kind, pos: [body.pos[0], scale[1] / 2, body.pos[2]], quat: quatY(0), scale, look: body.look || lookFromColour(stock(body.kind), body.kind, scale), held: false, state: 0 };
        things.push(entry);
        return Promise.resolve({ id: entry.id });
      } else if (name === 'move') {
        const entry = things.find(th => th.id === body.id);
        if (entry) { entry.pos = [body.pos[0], Math.max(entry.scale[1] / 2, body.pos[1]), body.pos[2]]; entry.dragged = true; }
      } else if (name === 'remove') things = things.filter(th => th.id !== body.id);
      else if (name === 'treat') {
        if (shownTreat) things = things.filter(th => th !== shownTreat.thing);
        const entry = { id: nextId++, kind: 'treat', pos: pose ? mouthPlace(pose, 0.025) : [2, 0.12, 1.6], quat: quatY(0), scale: NATURAL.treat, look: lookFromColour(stock('treat'), 'treat', NATURAL.treat), held: true, state: 0 };
        things.push(entry);
        shownTreat = { thing: entry, left: 1 };
        queued.push({ e: 'treat', id: entry.id, v: 2 });
        return Promise.resolve({ id: entry.id });
      } else if (name === 'stroke') queued.push({ e: 'stroke', id: 1, v: 0.6 });
      else if (name === 'heard') queued.push({ e: 'heard', id: 0, v: 0 });
      return Promise.resolve({ ok: true });
    },
    async save() { return null; },
    pause: halt,
    resume: () => { if (started) run(); },
    stop() { halt(); started = false; },
  };
}
