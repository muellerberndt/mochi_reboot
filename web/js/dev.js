// The panels of ?dev=1: what the page keeps out of a player's way. main.js loads this file only with
// the flag, and this file brings its own markup and its own sheet (css/dev.css).
//
//   the name plate   with the keepsake file, the saved days and the diary
//   a tool bar       hand, light dot, the closer look, the page's sounds
//   Mochi's mind     needs, pay and surprise, with the switches of the marks drawn over the room
//                    (believed places, the focus, the thought bubble, chips of pay); mood and trust
//                    as two numbers, and who moves the body (the brain, or under a local bridge the
//                    mother of the nursery), where the mind view holds them
//   the word chips   a press says a word to Mochi's ear; with the shift key down the word is shouted
//   a line of timings from the two workers
//
// Keys under the flag: H (hand), L (light dot), T (toy box), Z (closer look). The mouse wheel sets the
// closer look by hand. Nothing here decides what Mochi does: the panels read and the tools send.

import { Overlays } from './overlays.js';
import { mulberry32 } from './look.js';
import { portrait } from './thumbs.js';
import { $, escapeHtml } from './ui.js';
import { kindName } from './contract.js';

const ICON = 'viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"';

const PANELS = `
  <header id="plate" class="plate card">
    <img id="portrait" alt="" width="48" height="48">
    <div><b id="pet-name"></b><small id="pet-day"></small></div>
    <button id="menu-open" class="icon-button" type="button" aria-label="Keepsake, saved days and diary" title="Keepsake, saved days and diary" aria-expanded="false">
      <svg ${ICON} stroke-width="2"><path d="M5 4h11a2 2 0 0 1 2 2v14l-4-2.5L10 20l-4-2.5V5a1 1 0 0 0-1-1z"/><path d="M9 9h5M9 13h5"/></svg>
    </button>
  </header>

  <nav id="tools" class="tools card" aria-label="Tools">
    <button class="tool on" type="button" data-tool="hand" title="Hand: point, pet and carry toys (H)" aria-pressed="true">
      <svg ${ICON} stroke-width="1.9"><path d="M8 12V5.5a1.5 1.5 0 0 1 3 0V11m0-1V4.5a1.5 1.5 0 0 1 3 0V11m0-.5V6a1.5 1.5 0 0 1 3 0v8.5c0 3.6-2.4 6-6 6-2.6 0-4-1-5.4-3L3.4 14a1.6 1.6 0 0 1 2.6-1.8L8 14.5"/></svg>
      <span>Hand</span>
    </button>
    <button class="tool" type="button" data-tool="light" title="Light dot: a dot of light on the floor (L)" aria-pressed="false">
      <svg ${ICON} stroke-width="1.9"><circle cx="12" cy="12" r="3.2" fill="currentColor"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/></svg>
      <span>Light dot</span>
    </button>
    <div class="tool-gap"></div>
    <button class="tool" type="button" id="closer" title="Closer: a closer look that stays with Mochi (Z, or the mouse wheel)" aria-pressed="false">
      <svg ${ICON} stroke-width="1.9"><circle cx="10.5" cy="10.5" r="6.5"/><path d="M15.5 15.5 20.5 20.5M10.5 7.8v5.4M7.8 10.5h5.4"/></svg>
      <span>Closer</span>
    </button>
    <button class="tool" type="button" id="sound" title="Sounds of the page" aria-pressed="true">
      <svg ${ICON} stroke-width="1.9"><path d="M4 9.5v5h3.5L12 18.5v-13L7.5 9.5z"/><path class="waves" d="M15.5 9a4.2 4.2 0 0 1 0 6M18 6.5a7.6 7.6 0 0 1 0 11"/></svg>
      <span>Sound</span>
    </button>
  </nav>

  <aside id="mind" class="mind card" aria-label="Mochi's mind">
    <div class="mind-head"><h2>Mochi&rsquo;s mind</h2>
      <button id="mind-fold" class="icon-button" type="button" aria-label="Fold the panel" aria-expanded="true"><svg ${ICON} stroke-width="2.2"><path d="M6 14l6-6 6 6"/></svg></button>
    </div>
    <div id="leader" class="leader" hidden></div>
    <div class="mind-body">
      <section id="needs-section"><div class="label">Needs</div><div id="needs" class="needs"></div>
        <div id="heart" class="mood-trust" hidden title="Mood and trust, each from 0 to 1">Mood <b></b> Trust <b></b></div>
        <div id="born" class="mood-trust born" hidden title="What this Mochi was born with: each number moves one rule of its mind"></div>
        <div id="quirk" class="mood-trust born" hidden title="Its quirks: what a treat with no word or its own delight bound to a kind of toy, and the quirk that shows"></div></section>
      <section id="pay-section"><div class="label">What a moment paid</div>
        <div id="pay-pills" class="pay-pills"></div>
        <canvas id="tape" class="tape" aria-hidden="true"></canvas>
        <div id="surprise" class="surprise" title="The moment's surprise against the usual one"><span>Surprise</span><i><b></b><u></u></i></div>
      </section>
      <section><div class="label">Show</div><div id="toggles" class="toggles"></div></section>
    </div>
  </aside>

  <div id="chips" class="chips" aria-label="Words to say to Mochi"></div>

  <div id="menu" class="popover card" hidden role="dialog" aria-label="Keepsake, saved days and diary">
    <h2>Keepsake</h2>
    <div class="row">
      <button id="export" class="pill go" type="button">Save a .mochi file</button>
      <button id="import" class="pill" type="button">Open a .mochi file</button>
      <input id="import-file" type="file" accept=".mochi,application/octet-stream" hidden>
    </div>
    <h2>Saved days</h2>
    <div class="row"><button id="snapshot" class="pill" type="button">Keep today</button></div>
    <ul id="snaps" class="snaps"></ul>
    <h2>Diary</h2>
    <ul id="diary" class="diary"></ul>
    <div id="menu-note" class="note-line" aria-live="polite"></div>
  </div>

  <div id="stats" class="stats"></div>
`;
const BUBBLE = '<div id="bubble" class="bubble"><div class="bubble-cloud"><img alt=""></div><i class="recall"></i></div>';

/** The sheet of the panels. Resolves once it applies, so the room is fitted around panels of their real size. */
function sheet() {
  return new Promise(resolve => {
    const link = document.createElement('link');
    link.rel = 'stylesheet';
    link.href = new URL('../css/dev.css', import.meta.url).href;
    link.onload = link.onerror = () => resolve();
    document.head.appendChild(link);
  });
}

// ---------------------------------------------------------------------------------------------------
// word chips

const SYLLABLES = ['mo', 'chi', 'pa', 'lu', 'ki', 'no', 'ta', 'bi', 'ro', 'su', 'me', 'na', 'po', 'li', 'ko', 'wa', 'yu', 'ha', 'ni', 'do', 'ti', 'ru', 'ba', 'fo', 'ze', 'ga'];

/** Six made-up words from a seed: a different set for every pet. */
function wordsFromSeed(seed) {
  const r = mulberry32((seed ^ 0x51ED270B) >>> 0), words = [];
  while (words.length < 6) {
    const count = 1 + Math.floor(r() * 2.6);
    let word = '';
    for (let i = 0; i < count; i++) word += SYLLABLES[Math.floor(r() * SYLLABLES.length)];
    if (!words.includes(word)) words.push(word);
  }
  return words;
}

/** The row of chips. `onSay(word, chip)` on a press, `onAdd(word)` when a new one is written. */
function buildChips(row, words, { onSay, onAdd, limit = 12 }) {
  let enabled = false;
  const able = () => { for (const chip of row.querySelectorAll('.chip')) chip.disabled = !enabled; };
  const draw = () => {
    row.innerHTML = '<span class="chip-label">Say</span>' + words.map(word => `<button type="button" class="chip" data-word="${escapeHtml(word)}">${escapeHtml(word)}</button>`).join('')
      + (words.length < limit ? '<button type="button" class="chip add" data-add="1" aria-label="Add a word of your own" title="Add a word of your own">+ word</button>' : '');
    able();
  };
  row.onclick = event => {
    const chip = event.target.closest('.chip');
    if (!chip) return;
    if (chip.dataset.add) {
      const field = document.createElement('input');
      field.className = 'chip-input'; field.maxLength = 12; field.placeholder = 'a word'; field.setAttribute('aria-label', 'A word of your own');
      chip.replaceWith(field);
      field.focus();
      let closed = false;
      const done = keep => {
        if (closed) return;
        closed = true;
        const word = field.value.trim().toLowerCase().replace(/\s+/g, ' ');
        if (keep && word && !words.includes(word)) { words.push(word); onAdd(word); }
        draw();
      };
      field.addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter') done(true); else if (e.key === 'Escape') done(false); });
      field.addEventListener('blur', () => done(true));
      return;
    }
    chip.classList.add('said'); setTimeout(() => chip.classList.remove('said'), 260);
    onSay(chip.dataset.word, chip, event.shiftKey);
    chip.blur();
  };
  draw();
  return { draw, enable(on) { enabled = !!on; able(); } };
}

// ---------------------------------------------------------------------------------------------------
// saved days and the diary

const when = at => new Date(at).toLocaleString([], { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });

function drawSnapshots(list, snapshots, onOpen) {
  list.innerHTML = snapshots.length
    ? snapshots.map(s => `<li><span>Day ${s.day}, ${escapeHtml(when(s.at))}${s.label ? `, ${escapeHtml(s.label)}` : ''}</span><button type="button" data-key="${s.key}">Go back to it</button></li>`).join('')
    : '<li><span>No saved days. The page keeps the last five.</span></li>';
  list.onclick = event => { const button = event.target.closest('[data-key]'); if (button) onOpen(Number(button.dataset.key)); };
}

function drawDiary(list, diary) {
  const entries = (diary || []).slice(-30).reverse();
  list.innerHTML = entries.map(entry => `<li><b>Day ${entry.day}</b> ${escapeHtml(entry.text)}</li>`).join('') || '<li>The diary is empty.</li>';
}

// ---------------------------------------------------------------------------------------------------

/**
 * Put the panels on the page and wire them. `page` is what main.js hands over: the room, the view,
 * the input, the seam to the simulation, the sound, the storage, and a few of its own functions.
 * Returns {changed(), closePanels()} for main.js to call.
 */
export async function start(page) {
  const { canvas, room, view, input, sim, sound, storage, hooks, trims, layout, collect, heard, fixture } = page;
  await sheet();
  $('veil').insertAdjacentHTML('beforebegin', PANELS);
  $('floaters').insertAdjacentHTML('beforeend', BUBBLE);
  const tools = $('tools'), mind = $('mind'), chips = $('chips'), menu = $('menu');
  let live = false;

  // ---- the room keeps clear of the panels ----
  const SHAPE = 1.58;
  trims.push(safe => {
    const bar = tools.getBoundingClientRect(), panel = mind.getBoundingClientRect(), row = chips.getBoundingClientRect();
    safe.left = Math.max(safe.left, bar.right + 8);
    if (row.height) safe.bottom = Math.min(safe.bottom, row.top - 6);
    // the mind's panel: the room stays beside it or under it, whichever leaves the larger picture
    const size = (right, top) => Math.min(right - safe.left, (safe.bottom - top) * SHAPE);
    const beside = Math.min(safe.right, panel.left - 8), under = Math.max(safe.top, panel.bottom + 6);
    if (size(beside, safe.top) >= size(safe.right, under)) safe.right = beside; else safe.top = under;
  });
  new ResizeObserver(layout).observe(mind);

  // ---- Mochi's mind: the panel and the marks over the room ----
  const overlays = new Overlays(view, {
    needs: $('needs'), needsSection: $('needs-section'), pills: $('pay-pills'), paySection: $('pay-section'), tape: $('tape'),
    surprise: $('surprise'), toggles: $('toggles'), bubble: $('bubble'),
  });
  view.layers.push(overlays);
  sim.onMind(mindView => overlays.push(mindView));
  const heart = $('heart'), [mood, trust] = heart.querySelectorAll('b'), leader = $('leader');
  sim.onMind(mindView => {                                           // shown where the mind view holds them
    heart.hidden = !(Number.isFinite(mindView.mood) && Number.isFinite(mindView.trust));
    if (!heart.hidden) { mood.textContent = mindView.mood.toFixed(2); trust.textContent = mindView.trust.toFixed(2); }
    if (mindView.born) {                                             // what it was born with, as the mind tells it
      const b = mindView.born, tastes = Object.entries(mindView.likes || b.taste || {}).sort((x, y) => y[1] - x[1]);   // its likes as they are, else as born
      const traits = ['bold', 'warm', 'touchy', 'jumpy', 'keen'].filter(name => Number.isFinite(b[name])).map(name => `${name} <b>${b[name].toFixed(2)}</b>`);
      if (Number.isFinite(b.sunny)) traits.push(`sunny <b>${b.sunny >= 0 ? '+' : ''}${b.sunny.toFixed(2)}</b>`);
      const likes = tastes.slice(0, 2).map(([kind]) => kind).join(', '), dull = tastes.slice(-1).map(([kind]) => kind).join('');
      const text = `Born ${traits.join(' ')}${tastes.length ? ` &middot; likes <b>${likes}</b>, finds <b>${dull}</b> dull` : ''}`;
      const born = $('born');
      if (born.dataset.text !== text) { born.innerHTML = text; born.dataset.text = text; born.hidden = false; }
    }
    if (mindView.quirk) {                                            // what last happened to a quirk, and the one that shows
      const q = mindView.quirk, line = $('quirk');
      if (q.event) { line.dataset.last = `${q.event}${q.at != null ? ` at the ${kindName(q.at)}` : ''}`; }
      const text = `Quirk ${q.kind != null ? `at the <b>${kindName(q.kind)}</b> shows` : 'none shows'}${line.dataset.last ? ` &middot; last: <b>${line.dataset.last}</b>` : ''}`;
      if (line.dataset.text !== text) { line.innerHTML = text; line.dataset.text = text; line.hidden = false; }
    }
    leader.hidden = !mindView.leader;
    if (leader.hidden) return;
    // the teacher's behaviour is never taken for the brain's: the line names who moves the body
    const text = mindView.leader === 'mother' ? `The mother moves the body${mindView.doing ? `: ${mindView.doing}` : ''}` : 'The brain moves the body';
    if (leader.textContent !== text) { leader.textContent = text; leader.dataset.leader = mindView.leader; }
  });
  const foldMind = folded => {
    mind.classList.toggle('folded', folded);
    $('mind-fold').setAttribute('aria-expanded', String(!folded));
    $('mind-fold').style.transform = folded ? 'rotate(180deg)' : '';
  };
  $('mind-fold').addEventListener('click', () => foldMind(!mind.classList.contains('folded')));
  if (matchMedia('(max-height: 420px)').matches) foldMind(true);        // a phone on its side: the room comes first

  // ---- tools: hand, light dot, closer look, sound ----
  const syncTools = () => {
    for (const button of tools.querySelectorAll('[data-tool]')) {
      const on = button.dataset.tool === input.tool && !input.placing;
      button.classList.toggle('on', on); button.setAttribute('aria-pressed', String(on));
    }
  };
  const pickTool = tool => { input.cancelPlace(); input.setTool(tool); syncTools(); };
  tools.addEventListener('click', event => {
    const button = event.target.closest('[data-tool]');
    if (!button) return;
    pickTool(button.dataset.tool);
    if (event.detail) button.blur();
  });

  // the closer look: the same angle, the picture larger around Mochi
  const CLOSER = 1.9;
  const lookCloser = zoom => {
    const on = room.closer(zoom) > 1.05;
    $('closer').classList.toggle('on', on); $('closer').setAttribute('aria-pressed', String(on));
  };
  $('closer').addEventListener('click', event => { lookCloser(room.zoomGoal > 1.05 ? 1 : CLOSER); if (event.detail) $('closer').blur(); });
  canvas.addEventListener('wheel', event => {
    event.preventDefault();
    const step = event.deltaMode === 1 ? event.deltaY * 16 : event.deltaY;
    lookCloser(room.zoomGoal * Math.exp(-Math.max(-120, Math.min(120, step)) * 0.0022));
  }, { passive: false });

  $('sound').addEventListener('click', event => {
    sound.muted = !sound.muted;
    $('sound').setAttribute('aria-pressed', String(!sound.muted));
    $('sound').querySelector('.waves').style.display = sound.muted ? 'none' : '';
    if (event.detail) $('sound').blur();
  });

  // ---- word chips ----
  const pet = page.pet();
  if (!pet.words || !pet.words.length) pet.words = wordsFromSeed(pet.seed);
  const chipRow = buildChips(chips, pet.words, {
    async onSay(word, chip, loud) {             // with the shift key down the word is shouted
      if (hooks.wordSound) sound.play(hooks.wordSound(word), hooks.soundRate); else sound.word(word);
      heard(await hooks.wordCode(word), !!loud, hooks.wordKey ? hooks.wordKey(word) : null);
    },
    onAdd() { page.saveNow('word'); },
  });
  sim.onScene(() => { if (!live) { live = true; chipRow.enable(true); } });
  sim.onError(() => { live = false; chipRow.enable(false); });

  // ---- the name plate, the keepsake file, saved days, the diary ----
  $('pet-name').textContent = pet.name;
  $('pet-day').textContent = `Day ${pet.day || 1}`;
  $('portrait').src = portrait(pet.look, 128);

  const note = text => { $('menu-note').textContent = text; };
  const closePanels = () => { menu.hidden = true; $('menu-open').setAttribute('aria-expanded', 'false'); };
  /** Put another record in the place of the stored pet and start the page with it. */
  const replacePet = async record => { page.stopSaving(); await storage.savePet(record); location.reload(); };
  const refreshMenu = async () => {
    drawDiary($('diary'), page.pet().diary);
    drawSnapshots($('snaps'), fixture ? [] : await storage.listSnapshots(), async key => {
      if (!confirm('Go back to this saved day? Today is kept as a saved day first.')) return;
      const current = await collect();
      if (current) await storage.snapshot(current, 'before going back');
      const old = await storage.loadSnapshot(key);
      if (old) await replacePet(old);
    });
  };
  $('menu-open').addEventListener('click', event => {
    const open = menu.hidden;
    page.closeDrawer();
    menu.hidden = !open;
    $('menu-open').setAttribute('aria-expanded', String(open));
    if (open) { note(fixture ? 'The renderer fixture stores nothing.' : ''); refreshMenu(); }
    if (event.detail) $('menu-open').blur();
  });
  $('export').addEventListener('click', async () => {
    if (fixture) return;
    await collect();
    storage.downloadPet(page.pet());
    note('Saved as a file.');
  });
  $('snapshot').addEventListener('click', async () => {
    if (fixture) return;
    const current = await collect();
    if (current) await storage.savePet(current);
    await storage.snapshot(current || page.pet(), 'kept by hand');
    note('Kept.');
    refreshMenu();
  });
  $('import').addEventListener('click', () => $('import-file').click());
  $('import-file').addEventListener('change', async event => {
    const file = event.target.files[0];
    event.target.value = '';
    if (!file || fixture) return;
    try {
      const opened = await storage.blobToPet(file);
      const mine = page.pet();
      if (!confirm(`Open ${opened.name}? ${mine.name} is kept as a saved day first.`)) return;
      const current = await collect();
      await storage.snapshot(current || mine, 'before opening a file');
      await replacePet(opened);
    } catch (error) { note(error.message || String(error)); }
  });

  // ---- the timings of the two workers ----
  const seen = {};
  sim.onStats(stats => {
    seen[stats.who] = stats;
    const w = seen.world, m = seen.mind;
    $('stats').textContent = `${w ? `room ${w.steps} steps/s, ${w.stepMs.toFixed(2)} ms a step, ${w.missed} moments the mind missed` : ''}${m ? `   mind ${m.moments} moments/s, ${m.momentMs.toFixed(1)} ms a moment` : ''}`;
  });

  // ---- keys ----
  window.addEventListener('keydown', event => {
    if (event.defaultPrevented || event.metaKey || event.ctrlKey || event.altKey) return;
    const target = event.target;
    if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable)) return;
    const key = event.key.length === 1 ? event.key.toLowerCase() : event.key;
    if (key === 'Escape') closePanels();
    else if (key === 'h') pickTool('hand');
    else if (key === 'l') pickTool('light');
    else if (key === 't') page.toggleDrawer();
    else if (key === 'z') lookCloser(room.zoomGoal > 1.05 ? 1 : CLOSER);
  });

  syncTools();
  return { changed: syncTools, closePanels };
}
