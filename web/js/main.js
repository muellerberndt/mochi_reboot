// The page: Mochi's room filling the screen, the treat button, and two icons for the toy box and the
// microphone. The pointer is the player's hand. The pet is stored in the browser without a word.
//
// Nothing in the page's JavaScript decides what Mochi does. The room and the mind are WebAssembly
// modules behind sim.js; the page reads scenes and mind views and sends player messages.
//
// Address flags: ?dev=1 (the panels of dev.js), ?fixture=1 (the renderer's test stream, with ?seed=N
// and ?hz=N), ?bridge=1 (the mind in a local process, nursery/bridge.py).

import { Room } from './room.js';
import { View } from './view.js';
import { BrainView } from './brainview.js';
import { Input } from './input.js';
import { sim } from './sim.js';
import { hooks } from './hooks.js';
import { loadVoice } from './voice-wasm.js';
import { Sound, Ear, Gadgets } from './audio.js';
import { lookFromSeed, freshSeed } from './look.js';
import * as storage from './storage.js';
import { STOCK_COLOUR, EAR_CODE, LOUD, kindName } from './contract.js';
import { kindThumb } from './thumbs.js';
import { $, pressTreat, flyTreat, buildToyBox, showTrouble } from './ui.js';

const query = new URLSearchParams(location.search);
const FIXTURE = sim.kind === 'fixture';
const DEV = query.get('dev') === '1';
const BRIDGE = !FIXTURE && query.get('bridge') === '1';
const motion = matchMedia('(prefers-reduced-motion: reduce)');

const app = $('app'), canvas = $('room'), box = $('toybox-open'), drawer = $('drawer'), mic = $('mic');
let room, view, input, toybox;
let dev = null;                                    // the panels of ?dev=1, once dev.js has started
const sound = new Sound(), ear = new Ear(sound), gadgets = new Gadgets(sound);
let pet = null, live = false, save = null;

// ---------------------------------------------------------------------------------------------------
// drawing

try {
  room = new Room(canvas);
} catch (error) {
  showTrouble({ title: 'The room cannot be drawn here', lines: ['This browser gave the page no WebGL, which the room is drawn with.'], detail: String(error.message || error) }, false);
  throw error;
}
view = new View(room, $('floaters'), { calm: motion.matches });
const brainView = new BrainView({ host: app, button: $('brain'), view });
motion.addEventListener('change', () => { view.calm = motion.matches; });
input = new Input({ canvas, room, view, sim, box, drawer, onChange() { syncToyBox(); if (dev) dev.changed(); } });

const ROOM_SHAPE = 1.58;            // the room's picture, width over height: enough to choose between two places
const trims = [];                   // (safe, width, height): the panels of ?dev=1 take their part of the page here

/** Fit the room into the page: beside the treat button on a wide page, above it on a tall one. */
function layout() {
  const w = app.clientWidth, h = app.clientHeight, pad = 10;
  const treat = $('treat'), icons = box.parentElement;             // their places as laid out, whatever a press does to them
  const beside = { left: pad, top: pad, right: treat.offsetLeft - 8, bottom: h - pad };
  const above = { left: pad, top: icons.offsetTop + icons.offsetHeight + 6, right: w - pad, bottom: treat.offsetTop - 8 };
  const size = place => Math.min(place.right - place.left, (place.bottom - place.top) * ROOM_SHAPE);
  const safe = size(beside) >= size(above) ? beside : above;
  for (const trim of trims) trim(safe, w, h);
  safe.right = Math.max(safe.left + 120, safe.right);
  safe.bottom = Math.max(safe.top + 100, safe.bottom);
  // the open toy box stands beside the room where the page has the place, and over the room's far corner where it has none
  const open = drawer.hidden ? null : drawer.getBoundingClientRect();
  app.dataset.drawer = open ? (open.left >= safe.right - 2 || open.top >= safe.bottom - 2 ? 'beside' : 'over') : 'shut';
  room.resize(w, h, safe, true);
}
new ResizeObserver(layout).observe(app);
layout();

let before = performance.now();
function frame(now) {
  const dt = Math.min(0.1, Math.max(0, (now - before) / 1000));
  before = now;
  input.frame(dt);
  view.frame(dt);
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);

// ---------------------------------------------------------------------------------------------------
// the simulation's output

sim.onScene(scene => {
  view.pushScene(scene);
  if (!live) { live = true; input.active = true; $('treat').disabled = false; document.documentElement.dataset.live = '1'; }
});
sim.onMind(mind => {
  view.pushMind(mind);
  brainView.push(mind);
  showThought(mind);
  if (mind.said && hooks.voice) hooks.voice(mind.said.code, mind.said.what);
  const label = $('bridge-label');                 // under ?bridge=1 a label names who moves the body
  if (BRIDGE && mind.leader && label.dataset.leader !== mind.leader) {
    label.dataset.leader = mind.leader; label.hidden = false;
    label.firstChild.textContent = mind.leader === 'mother' ? 'Mother over a local bridge' : 'Brain over a local bridge';
    label.lastChild.textContent = mind.leader === 'mother' ? 'her answers move the body, the brain watches' : 'the mind runs in nursery/bridge.py';
  }
});
// The thing a heard word names: while the memory of words wants a kind, its picture stands in a
// small cloud above Mochi's head, with the look of the one it believes in where it knows one.
const thought = $('thought');
let thoughtKey = '';
function showThought(mind) {
  const wanted = mind.recall ? mind.recall.wanted : null;
  const kind = wanted == null ? null : kindName(wanted);
  if (!kind || kind === 'hand' || kind === 'other') { thought.classList.remove('on'); return; }
  const believed = (mind.believed || []).find(thing => kindName(thing.kind) === kind);
  const look = believed && believed.look ? believed.look.map(v => Math.round(v * 8) / 8) : null;
  const key = `${kind}|${look ? look.slice(0, 5).join(',') : ''}`;
  if (key !== thoughtKey) { thoughtKey = key; thought.querySelector('img').src = kindThumb(kind, look, 104); }
  thought.classList.add('on');
}
view.layers.push({
  frame() {
    if (!thought.classList.contains('on')) return;
    const at = view.mochiPage();
    if (at) thought.style.transform = `translate(${Math.round(at.x)}px, ${Math.round(at.y)}px)`;
  },
});

sim.onError(report => {
  live = false; input.active = false; $('treat').disabled = true; thought.classList.remove('on');
  showTrouble(report, !FIXTURE);
});
// a knock on the floor: heard in the room, and the mind turns to it
input.onKnock = pos => {
  sound.knock();
  view.knock(pos);
  sim.send({ knock: { pos } });
};
view.onEvent = (event, scene) => {
  if (event.e === 'rang') sound.ting(Number(event.v) || 0.7);
  else if (event.e === 'pressed') sound.clack();
  else if (event.e === 'ate') sound.munch();
  else if (event.e === 'slept' && save) save('sleep');
  gadgets.event(event, scene);
};
// the gadgets' sounds: a radio plays while it is on, a mouse's clockwork runs while it runs, and both stop with a hidden page
view.layers.push({ frame: () => gadgets.frame(view.now) });
document.addEventListener('visibilitychange', () => { if (document.hidden) gadgets.hush(); });

// Sound starts with the first press of the pointer or of a key: a browser lets a page play from then on.
// Every later press wakes it again, should the browser have put it to rest.
addEventListener('pointerdown', () => sound.wake(), true);
addEventListener('keydown', () => sound.wake(), true);

// ---------------------------------------------------------------------------------------------------
// the treat button

/** The star on the button and the one that flies take the colour of the room's treats. */
function treatColours() {
  const [h, s, l] = STOCK_COLOUR.treat;
  const root = document.documentElement.style;
  root.setProperty('--treat-fill', `hsl(${h} ${Math.round(s * 100)}% ${Math.round(Math.min(0.8, l + 0.06) * 100)}%)`);
  root.setProperty('--treat-edge', `hsl(${h} ${Math.round(s * 60)}% 97%)`);
}
treatColours();

function giveTreat() {
  const button = $('treat');
  if (button.disabled) return;
  sound.click();
  pressTreat(button);
  flyTreat(button, () => view.mochiPage(), view.calm);
  sim.send({ treat: {} });
}
let keyedAt = 0;                                   // a key press on the focused button also fires its click: count it once
$('treat').addEventListener('click', event => {
  if (event.detail === 0 && performance.now() - keyedAt < 600) return;
  giveTreat();
  if (event.detail) $('treat').blur();
});

// ---------------------------------------------------------------------------------------------------
// the toy box: toys come out of it into the room, and a toy carried back to it leaves the room

function syncToyBox() {
  if (toybox) toybox.arm(input.placing ? input.placing.kind : null);
}

function openDrawer(open) {
  drawer.hidden = !open;
  box.setAttribute('aria-expanded', String(open));
  box.classList.toggle('on', open);
  if (open) { if (dev) dev.closePanels(); if (!toybox) makeToyBox(); } else input.cancelPlace();
  layout();
}
box.addEventListener('click', event => { openDrawer(drawer.hidden); if (event.detail) box.blur(); });

function makeToyBox() {
  toybox = buildToyBox({
    list: $('toy-list'), swatches: $('swatches'), sizes: $('sizes'),
    onPick(kind, event) {
      if (!live) return;
      if (input.placing && input.placing.kind === kind && !event) { input.cancelPlace(); return; }
      input.setTool('hand');
      input.beginPlace(toybox.choice(kind));
      if (event) dragFromBox(kind, event);
    },
  });
}

/** A toy pressed in the toy box follows the pointer: let go over the floor to set it down. A tap arms it for the next tap on the floor. */
function dragFromBox(kind, down) {
  down.preventDefault();
  const ghost = document.createElement('img');
  ghost.className = 'drag-ghost'; ghost.src = toybox.thumb(kind); ghost.alt = '';
  document.body.appendChild(ghost);
  const x0 = down.clientX, y0 = down.clientY;
  let dragged = false;
  const overRoom = (x, y) => document.elementFromPoint(x, y) === canvas;
  const move = event => {
    if (!dragged && Math.hypot(event.clientX - x0, event.clientY - y0) > 8) { dragged = true; drawer.classList.toggle('giving', app.dataset.drawer === 'over'); }   // where the toy box lies over the room, the floor under it is free to drop on
    ghost.style.left = `${event.clientX}px`; ghost.style.top = `${event.clientY}px`;
    const inRoom = dragged && overRoom(event.clientX, event.clientY) && !!input.preview(event.clientX, event.clientY);
    ghost.style.visibility = inRoom || !dragged ? 'hidden' : 'visible';
    if (!inRoom && input.placing) input.placing.preview.visible = false;
  };
  const up = event => {
    window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up); window.removeEventListener('pointercancel', up);
    ghost.remove();
    const inRoom = dragged && event.type === 'pointerup' && overRoom(event.clientX, event.clientY);   // asked while the toy box gives way
    drawer.classList.remove('giving');
    if (!dragged) return;                                  // a tap: the toy stays armed for a tap on the floor
    if (inRoom && input.place(event.clientX, event.clientY)) return;
    input.cancelPlace();
  };
  window.addEventListener('pointermove', move); window.addEventListener('pointerup', up); window.addEventListener('pointercancel', up);
}
input.onToyPlaced = () => {
  sound.pop(true);
  if (app.dataset.drawer === 'over') openDrawer(false);    // the room comes back into full view
};
input.onToyRemoved = () => sound.pop(false);

// ---------------------------------------------------------------------------------------------------
// the microphone: every utterance ends in a `heard` message. Its icon is the whole of it: off, live,
// or none to be had (no microphone, no leave to use it, or no ear on this page).

function heard(code, loud = false, key = null) {
  if (!code || code.length !== EAR_CODE) { if (loud) sim.send({ heard: { loud: true } }); return; }
  sim.send({ heard: { code: Array.from(code), key: key && key.length ? Array.from(key) : null, loud } });
}
// A shout: an utterance at LOUD times the usual level of the voices heard, or more. An utterance's
// level is that of its louder frames (20 ms each, the ninth of ten by loudness), so the quiet at
// its ends does not count. The usual level is the middle one of the last 24, known from the third on.
const levels = [];
function shout(pcm, sampleRate) {
  const frame = Math.max(1, Math.round(sampleRate * 0.02)), frames = [];
  for (let at = 0; at + frame <= pcm.length; at += frame) {
    let sum = 0;
    for (let i = at; i < at + frame; i++) sum += pcm[i] * pcm[i];
    frames.push(Math.sqrt(sum / frame));
  }
  if (!frames.length) return false;
  frames.sort((a, b) => a - b);
  const level = frames[Math.min(frames.length - 1, Math.floor(frames.length * 0.9))];
  const sorted = [...levels].sort((a, b) => a - b), usual = sorted.length >= 3 ? sorted[sorted.length >> 1] : null;
  levels.push(level);
  if (levels.length > 24) levels.shift();
  return usual != null && usual > 0 && level >= LOUD * usual;
}
function micState(state) {
  mic.dataset.state = state;
  mic.setAttribute('aria-pressed', String(state === 'live'));
  if (state !== 'live') mic.style.removeProperty('--level');
}
hooks.onUtterance = async (pcm, sampleRate) => {
  mic.classList.remove('heard'); void mic.offsetWidth; mic.classList.add('heard');
  const loud = shout(pcm, sampleRate);
  if (!hooks.utteranceCode) { if (loud) heard(null, true); return; }
  heard(await hooks.utteranceCode(pcm, sampleRate), loud, hooks.utteranceKey ? hooks.utteranceKey(pcm, sampleRate) : null);
};
ear.onUtterance = (pcm, sampleRate) => hooks.onUtterance && hooks.onUtterance(pcm, sampleRate);
ear.onLevel = level => mic.style.setProperty('--level', String(Math.min(1, level * 9)));
let asking = false;                                // true while the browser asks for leave to use the microphone
mic.addEventListener('click', async event => {
  if (event.detail) mic.blur();
  if (asking) return;
  if (ear.on) { ear.stop(); micState('off'); return; }
  if (!hooks.utteranceCode) { micState('none'); return; }
  asking = true;
  try { await ear.start(); micState('live'); } catch { ear.stop(); micState('none'); } finally { asking = false; }
});
if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) micState('none');

// ---------------------------------------------------------------------------------------------------
// keys: the space bar gives a treat, Escape puts the toy box away

// a corner button pressed with the pointer lets go of the focus, so the space bar gives treats again;
// a button reached with the keyboard keeps it
for (const button of document.querySelectorAll('.corner .dot')) button.addEventListener('click', event => { if (event.detail) button.blur(); });

window.addEventListener('keydown', event => {
  if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) return;
  const target = event.target, typing = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);
  if (typing) return;
  if (event.code === 'Space' || (event.key === 'Enter' && target === $('treat'))) {
    if (target && target.tagName === 'BUTTON' && target !== $('treat')) return;       // a focused button keeps its own keys
    event.preventDefault();
    keyedAt = performance.now();
    if (!event.repeat) giveTreat();
  } else if (event.key === 'Escape') { input.cancelPlace(); if (!drawer.hidden) openDrawer(false); }
});

// ---------------------------------------------------------------------------------------------------
// the pet: kept in the browser's storage, saved as the life goes on

async function collect() {
  if (!pet || FIXTURE || !live) return null;
  const state = await sim.save();
  if (!state) return null;                       // no state came back: the stored pet stays as it is
  pet.room = state.room; pet.brain = state.brain;
  return pet;
}

/** The ear and the voice, where the page has the module: it takes the places of the stand-ins. */
async function plugVoice() {
  let voice = null;
  try { voice = await loadVoice(); } catch (error) { console.warn(String(error && error.message || error)); }
  if (!voice) return;
  const mine = voice.voiceOf(pet.seed);
  let spoken = { word: null, samples: null };                  // a word's sound is made once and both played and heard
  const speak = word => { if (spoken.word !== word) spoken = { word, samples: voice.speak(word) }; return spoken.samples; };
  hooks.soundRate = voice.rate;
  hooks.wordSound = speak;
  hooks.wordCode = word => voice.hear(speak(word), voice.rate);
  hooks.utteranceCode = (pcm, sampleRate) => voice.hear(pcm, sampleRate);
  hooks.wordKey = word => voice.keyOf(speak(word), voice.rate);
  hooks.utteranceKey = (pcm, sampleRate) => voice.keyOf(pcm, sampleRate);
  let busyUntil = 0;                                           // one voice at a time, however often `said` arrives
  hooks.voice = code => {
    const at = performance.now();
    if (at < busyUntil) return;
    const samples = voice.say(Float32Array.from(code), mine);
    if (!samples.length) return;
    busyUntil = at + (samples.length / voice.rate) * 1000 + 150;
    sound.play(samples, voice.rate);
  };
  window.mochi.voice = voice;
}

// ---------------------------------------------------------------------------------------------------
// start

async function boot() {
  if (FIXTURE) {
    $('fixture-label').hidden = false;
    const seed = (parseInt(query.get('seed') || '1', 10) || 1) >>> 0;
    pet = storage.newPet(seed, lookFromSeed(seed), 'Fixture');
  } else {
    const ready = await sim.check();
    if (!ready.ok) { showTrouble(ready, true); return; }
    pet = await storage.loadPet();
    if (!pet) {                                                // a new Mochi simply is in the room
      const seed = freshSeed();
      pet = storage.newPet(seed, lookFromSeed(seed));
      await storage.savePet(pet);
    } else if (storage.openDay(pet)) {
      await storage.snapshot(pet, 'end of the day');           // yesterday, as it was left
      await storage.savePet(pet);
    }
  }
  if (DEV) {
    const module = await import('./dev.js');
    dev = await module.start({
      app, canvas, room, view, input, sim, sound, storage, hooks, trims, layout, collect, heard,
      fixture: FIXTURE,
      pet: () => pet,
      saveNow: reason => { if (save) save(reason); },
      stopSaving: () => { if (save) save.stop(); save = null; },
      closeDrawer: () => { if (!drawer.hidden) openDrawer(false); },
      toggleDrawer: () => openDrawer(drawer.hidden),
    });
  }
  view.setLook(pet.look);
  layout();
  try {
    await sim.start({ seed: pet.seed, room: pet.room, brain: pet.brain });
  } catch (error) { return; }                                  // sim.onError has put the message on the page
  treatColours();
  if (!FIXTURE) { save = storage.autosave(collect, { every: 30000 }); await plugVoice(); }
  if (!hooks.utteranceCode && !ear.on) micState('none');       // a page with no ear: the icon says so
}

window.mochi = { sim, hooks, ear, sound, storage, view, input, get pet() { return pet; } };   // for the modules that plug in, and for the console
boot().catch(error => {
  console.error(error);
  showTrouble({ title: 'The page stopped while starting', lines: ['Loading the page again may help.'], detail: String(error && error.message || error) }, false);
});
