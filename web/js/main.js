// The page: it draws the room, hands the player's tools to the simulation and keeps the pet stored.
// Nothing in the page's JavaScript decides what Mochi does. The room and the mind are WebAssembly
// modules behind sim.js; the page reads scenes and mind views and sends player messages.
//
// Address flags: ?fixture=1 (the renderer's test stream), ?seed=N and ?firstrun=1 with it,
// ?stats=1 (a line of timings).

import { Room } from './room.js';
import { View } from './view.js';
import { Overlays } from './overlays.js';
import { Input } from './input.js';
import { sim } from './sim.js';
import { hooks } from './hooks.js';
import { loadVoice } from './voice-wasm.js';
import { Sound, Ear } from './audio.js';
import { lookFromSeed, freshSeed, describeLook } from './look.js';
import { portrait } from './thumbs.js';
import * as storage from './storage.js';
import { STOCK_COLOUR } from './contract.js';
import { $, pressTreat, flyTreat, buildToyBox, buildChips, wordsFromSeed, showTrouble, showHatch, drawSnapshots, drawDiary } from './ui.js';

const query = new URLSearchParams(location.search);
const FIXTURE = sim.kind === 'fixture';
const motion = matchMedia('(prefers-reduced-motion: reduce)');

const app = $('app'), canvas = $('room');
let room, view, overlays, input, toybox, chips;
const sound = new Sound(), ear = new Ear(sound);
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
motion.addEventListener('change', () => { view.calm = motion.matches; });
overlays = new Overlays(view, {
  needs: $('needs'), needsSection: $('needs-section'), pills: $('pay-pills'), paySection: $('pay-section'), tape: $('tape'),
  surprise: $('surprise'), toggles: $('toggles'), bubble: $('bubble'),
});
view.layers.push(overlays);
input = new Input({ canvas, room, view, sim, bin: $('bin'), onChange: syncTools });

/** Fit the room into the part of the page the controls leave free. */
function layout() {
  const w = app.clientWidth, h = app.clientHeight;
  const tools = $('tools').getBoundingClientRect(), mind = $('mind').getBoundingClientRect(), treat = $('treat').getBoundingClientRect(), chipRow = $('chips').getBoundingClientRect();
  let left = tools.right + 8;
  const right = Math.min(mind.left, treat.left) - 8;
  // an open toy box stands beside the room where the page is wide enough, and over it on a small screen
  const drawer = $('drawer').hidden ? null : $('drawer').getBoundingClientRect();
  const beside = !!drawer && right - (drawer.right + 8) >= 480;
  if (beside) left = drawer.right + 8;
  app.dataset.drawer = drawer ? (beside ? 'beside' : 'over') : 'shut';
  const safe = { left, right: Math.max(left + 120, right), top: 10, bottom: Math.max(140, (chipRow.height ? chipRow.top : h) - 6) };
  room.resize(w, h, safe, true);
}
new ResizeObserver(layout).observe(app);
new ResizeObserver(layout).observe($('mind'));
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
  if (!live) { live = true; input.active = true; $('treat').disabled = false; chips && chips.enable(true); document.documentElement.dataset.live = '1'; }
});
sim.onMind(mind => {
  overlays.push(mind);
  if (mind.said && hooks.voice) hooks.voice(mind.said.code, mind.said.source);
});
sim.onError(report => {
  live = false; input.active = false; $('treat').disabled = true; chips && chips.enable(false);
  showTrouble(report, !FIXTURE);
});
view.onEvent = event => {
  if (event.e === 'rang') sound.ting(Number(event.v) || 0.7);
  else if (event.e === 'pressed') sound.clack();
  else if (event.e === 'slept' && save) save('sleep');
};
if (query.get('stats') === '1') {
  const line = $('stats'), seen = {};
  line.hidden = false;
  sim.onStats(stats => {
    seen[stats.who] = stats;
    const w = seen.world, m = seen.mind;
    line.textContent = `${w ? `room ${w.steps} steps/s, ${w.stepMs.toFixed(2)} ms a step, ${w.missed} moments the mind missed` : ''}${m ? `   mind ${m.moments} moments/s, ${m.momentMs.toFixed(1)} ms a moment` : ''}`;
  });
}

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
// tools, toy box, bin

function syncTools() {
  for (const button of document.querySelectorAll('[data-tool]')) {
    const on = button.dataset.tool === input.tool && !input.placing;
    button.classList.toggle('on', on); button.setAttribute('aria-pressed', String(on));
  }
  if (toybox) toybox.arm(input.placing ? input.placing.kind : null);
}
$('tools').addEventListener('click', event => {
  const button = event.target.closest('[data-tool]');
  if (!button) return;
  input.cancelPlace();
  input.setTool(button.dataset.tool);
  syncTools();
  if (event.detail) button.blur();
});

function openDrawer(open) {
  $('drawer').hidden = !open;
  $('toybox-open').setAttribute('aria-expanded', String(open));
  $('toybox-open').classList.toggle('on', open);
  if (open) { closePopovers(); if (!toybox) makeToyBox(); } else input.cancelPlace();
  layout();
}
$('toybox-open').addEventListener('click', event => { openDrawer($('drawer').hidden); if (event.detail) $('toybox-open').blur(); });
$('drawer-close').addEventListener('click', () => openDrawer(false));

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
  const overRoom = (x, y) => {
    const under = document.elementFromPoint(x, y);
    return under === canvas;
  };
  const move = event => {
    if (!dragged && Math.hypot(event.clientX - x0, event.clientY - y0) > 8) { dragged = true; $('drawer').classList.toggle('giving', app.dataset.drawer === 'over'); }   // where the toy box lies over the room, the floor under it is free to drop on
    ghost.style.left = `${event.clientX}px`; ghost.style.top = `${event.clientY}px`;
    const inRoom = dragged && overRoom(event.clientX, event.clientY) && !!input.preview(event.clientX, event.clientY);
    ghost.style.visibility = inRoom || !dragged ? 'hidden' : 'visible';
    if (!inRoom && input.placing) input.placing.preview.visible = false;
  };
  const up = event => {
    window.removeEventListener('pointermove', move); window.removeEventListener('pointerup', up); window.removeEventListener('pointercancel', up);
    ghost.remove();
    $('drawer').classList.remove('giving');
    if (!dragged) return;                                  // a tap: the toy stays armed for a tap on the floor
    if (event.type === 'pointerup' && overRoom(event.clientX, event.clientY) && input.place(event.clientX, event.clientY)) return;
    input.cancelPlace();
  };
  window.addEventListener('pointermove', move); window.addEventListener('pointerup', up); window.addEventListener('pointercancel', up);
}
input.onToyPlaced = () => sound.pop(true);
input.onToyRemoved = () => sound.pop(false);

// ---------------------------------------------------------------------------------------------------
// voice: the microphone and the word chips both end in a `heard` message

function heard(code) {
  if (!code || code.length !== 208) return;
  sim.send({ heard: { code: Array.from(code) } });
}
hooks.onUtterance = async (pcm, sampleRate) => {
  const button = $('mic');
  button.classList.remove('heard'); void button.offsetWidth; button.classList.add('heard');
  if (hooks.utteranceCode) heard(await hooks.utteranceCode(pcm, sampleRate));
};
ear.onUtterance = (pcm, sampleRate) => hooks.onUtterance && hooks.onUtterance(pcm, sampleRate);
ear.onLevel = level => $('mic').style.setProperty('--level', String(Math.min(1, level * 9)));

function closePopovers() {
  $('mic-panel').hidden = true; $('menu').hidden = true;
  $('menu-open').setAttribute('aria-expanded', 'false');
}
function micNote() {
  $('mic-note').textContent = hooks.utteranceCode ? '' : 'This page has no ear module, so your voice does not reach Mochi here. The word chips work.';
}
$('mic').addEventListener('click', event => {
  if (event.detail) $('mic').blur();
  if (ear.on) {
    ear.stop();
    $('mic').classList.remove('live'); $('mic').setAttribute('aria-pressed', 'false'); $('mic').style.removeProperty('--level');
    return;
  }
  const open = $('mic-panel').hidden;
  closePopovers(); openDrawer(false);
  $('mic-panel').hidden = !open;
  if (open) { micNote(); $('mic-panel').style.transform = 'translateY(-50%)'; }
});
$('mic-cancel').addEventListener('click', closePopovers);
$('mic-on').addEventListener('click', async () => {
  try {
    await ear.start();
    $('mic').classList.add('live'); $('mic').setAttribute('aria-pressed', 'true');
    closePopovers();
  } catch (error) {
    $('mic-note').textContent = error && error.name === 'NotAllowedError' ? 'The browser did not allow the microphone. The word chips work without it.' : `The microphone did not start: ${error.message || error}`;
  }
});
$('sound').addEventListener('click', event => {
  sound.muted = !sound.muted;
  $('sound').setAttribute('aria-pressed', String(!sound.muted));
  $('sound').querySelector('.waves').style.display = sound.muted ? 'none' : '';
  if (event.detail) $('sound').blur();
});

function makeChips() {
  chips = buildChips($('chips'), pet.words, {
    async onSay(word) {
      if (hooks.wordSound) sound.play(hooks.wordSound(word), hooks.soundRate); else sound.word(word);
      heard(await hooks.wordCode(word));
    },
    onAdd() { if (save) save('word'); },
  });
  chips.enable(live);
}

// ---------------------------------------------------------------------------------------------------
// keys

window.addEventListener('keydown', event => {
  if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) return;
  const target = event.target, typing = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);
  if (typing) return;
  if (event.code === 'Space' || (event.key === 'Enter' && target === $('treat'))) {
    if (target && target.tagName === 'BUTTON' && target !== $('treat')) return;       // a focused button keeps its own keys
    event.preventDefault();
    keyedAt = performance.now();
    if (!event.repeat) giveTreat();
  } else if (event.key === 'Escape') { input.cancelPlace(); closePopovers(); openDrawer(false); }
  else if (event.key === 'h' || event.key === 'H') { input.cancelPlace(); input.setTool('hand'); syncTools(); }
  else if (event.key === 'l' || event.key === 'L') { input.cancelPlace(); input.setTool('light'); syncTools(); }
  else if (event.key === 't' || event.key === 'T') openDrawer($('drawer').hidden);
  else if (event.key === 'z' || event.key === 'Z') lookCloser(room.zoomGoal > 1.05 ? 1 : CLOSER);
});

// the closer look: the same angle, the picture larger around Mochi
const CLOSER = 1.9;
function lookCloser(zoom) {
  const on = room.closer(zoom) > 1.05;
  $('closer').classList.toggle('on', on); $('closer').setAttribute('aria-pressed', String(on));
}
$('closer').addEventListener('click', () => lookCloser(room.zoomGoal > 1.05 ? 1 : CLOSER));
canvas.addEventListener('wheel', event => {
  event.preventDefault();
  const step = event.deltaMode === 1 ? event.deltaY * 16 : event.deltaY;
  lookCloser(room.zoomGoal * Math.exp(-Math.max(-120, Math.min(120, step)) * 0.0022));
}, { passive: false });
function foldMind(folded) {
  $('mind').classList.toggle('folded', folded);
  $('mind-fold').setAttribute('aria-expanded', String(!folded));
  $('mind-fold').style.transform = folded ? 'rotate(180deg)' : '';
}
$('mind-fold').addEventListener('click', () => foldMind(!$('mind').classList.contains('folded')));
if (matchMedia('(max-height: 420px)').matches) foldMind(true);        // a phone on its side: the room comes first

// ---------------------------------------------------------------------------------------------------
// the pet: storage, the keepsake file, saved days

function showPlate() {
  $('pet-name').textContent = pet.name;
  $('pet-day').textContent = `Day ${pet.day || 1}`;
  $('portrait').src = portrait(pet.look, 128);
  $('plate').hidden = false;
  document.title = `${pet.name} \u00b7 Mochi`;
}

async function collect() {
  if (!pet || FIXTURE || !live) return null;
  const state = await sim.save();
  if (!state) return null;                       // no state came back: the stored pet stays as it is
  pet.room = state.room; pet.brain = state.brain;
  return pet;
}

async function refreshMenu() {
  drawDiary($('diary'), pet ? pet.diary : []);
  drawSnapshots($('snaps'), FIXTURE ? [] : await storage.listSnapshots(), async key => {
    if (!confirm('Go back to this saved day? Today is kept as a saved day first.')) return;
    const current = await collect();
    if (current) await storage.snapshot(current, 'before going back');
    const old = await storage.loadSnapshot(key);
    if (old) { await storage.savePet(old); location.reload(); }
  });
}
const note = text => { $('menu-note').textContent = text; };
$('menu-open').addEventListener('click', event => {
  const open = $('menu').hidden;
  closePopovers(); openDrawer(false);
  $('menu').hidden = !open;
  $('menu-open').setAttribute('aria-expanded', String(open));
  if (open) { note(FIXTURE ? 'The renderer fixture stores nothing.' : ''); refreshMenu(); }
  if (event.detail) $('menu-open').blur();
});
$('export').addEventListener('click', async () => {
  if (!pet || FIXTURE) return;
  await collect();
  storage.downloadPet(pet);
  note('Saved as a file.');
});
$('snapshot').addEventListener('click', async () => {
  if (!pet || FIXTURE) return;
  const current = await collect();
  if (current) await storage.savePet(current);
  await storage.snapshot(current || pet, 'kept by hand');
  note('Kept.');
  refreshMenu();
});
$('import').addEventListener('click', () => $('import-file').click());
$('import-file').addEventListener('change', async event => {
  const file = event.target.files[0];
  event.target.value = '';
  if (!file || FIXTURE) return;
  try {
    const opened = await storage.blobToPet(file);
    if (pet && !confirm(`Open ${opened.name}? ${pet.name} is kept as a saved day first.`)) return;
    if (pet) { const current = await collect(); await storage.snapshot(current || pet, 'before opening a file'); }
    await storage.savePet(opened);
    location.reload();
  } catch (error) { note(error.message || String(error)); }
});

// ---------------------------------------------------------------------------------------------------
// start

async function hatch(seed, store) {
  const look = lookFromSeed(seed);
  const name = await showHatch(portrait(look, 384), describeLook(look).text);
  const fresh = storage.newPet(seed, look, name);
  fresh.words = wordsFromSeed(seed);
  if (store) await storage.savePet(fresh);
  return fresh;
}

/** The ear and the voice, where the page has the module: it takes the places of the stand-ins. */
async function plugVoice() {
  let voice = null;
  try { voice = await loadVoice(); } catch (error) { console.warn(String(error && error.message || error)); }
  if (!voice) return;
  const mine = voice.voiceOf(pet.seed);
  let spoken = { word: null, samples: null };                  // a chip's sound is made once and both played and heard
  const speak = word => { if (spoken.word !== word) spoken = { word, samples: voice.speak(word) }; return spoken.samples; };
  hooks.soundRate = voice.rate;
  hooks.wordSound = speak;
  hooks.wordCode = word => voice.hear(speak(word), voice.rate);
  hooks.utteranceCode = (pcm, sampleRate) => voice.hear(pcm, sampleRate);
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

async function boot() {
  if (FIXTURE) {
    $('fixture-label').hidden = false;
    const seed = (parseInt(query.get('seed') || '1', 10) || 1) >>> 0;
    if (query.get('firstrun') === '1') pet = await hatch(seed, false);
    else { pet = storage.newPet(seed, lookFromSeed(seed), 'Fixture'); pet.words = wordsFromSeed(seed); }
  } else {
    const ready = await sim.check();
    if (!ready.ok) { showTrouble(ready, true); return; }
    pet = await storage.loadPet();
    if (!pet) pet = await hatch(freshSeed(), true);
    else if (storage.openDay(pet)) {
      await storage.snapshot(pet, 'end of the day');           // yesterday, as it was left
      await storage.savePet(pet);
    }
    if (!pet.words || !pet.words.length) pet.words = wordsFromSeed(pet.seed);
  }
  view.setLook(pet.look);
  showPlate();
  makeChips();
  layout();
  try {
    await sim.start({ seed: pet.seed, room: pet.room, brain: pet.brain });
  } catch (error) { return; }                                  // sim.onError has put the message on the page
  treatColours();
  if (!FIXTURE) { save = storage.autosave(collect, { every: 30000 }); await plugVoice(); }
}

window.mochi = { sim, hooks, ear, sound, storage, view, input, get pet() { return pet; } };   // for the modules that plug in, and for the console
boot().catch(error => {
  console.error(error);
  showTrouble({ title: 'The page stopped while starting', lines: ['Loading the page again may help.'], detail: String(error && error.message || error) }, false);
});
