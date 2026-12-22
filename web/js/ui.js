// The controls around the room: the treat button, the toy box, the word chips, the small panels.
// Each function here builds or drives a piece of the page and reports what the player did.

import { TOYBOX, KIND_NAMES, NATURAL, lookFromColour, scaleForNew } from './contract.js';
import { kindThumb } from './thumbs.js';
import { mulberry32 } from './look.js';

export const $ = id => document.getElementById(id);
const escapeHtml = text => String(text).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

// ---------------------------------------------------------------------------------------------------
// the treat button

const TREAT_SVG = '<svg viewBox="0 0 64 64"><path d="M32 6.5l6.9 13.7 15.1 2.4-10.8 10.9 2.4 15.2L32 41.6l-13.6 7.1 2.4-15.2L10 22.6l15.1-2.4z" style="fill: var(--treat-fill, #ffd978); stroke: var(--treat-edge, #b9722a)" stroke-width="4" stroke-linejoin="round"/></svg>';

/** The press itself: the button dips and a ring leaves it. */
export function pressTreat(button) {
  button.classList.remove('pop'); void button.offsetWidth; button.classList.add('pop');
  button.classList.add('down');
  setTimeout(() => button.classList.remove('down'), 110);
}

/** A treat flies from the button to where `target()` says Mochi is on the page. */
export function flyTreat(button, target, calm) {
  if (calm) return;
  const from = button.getBoundingClientRect(), x0 = from.left + from.width / 2, y0 = from.top + from.height * 0.36;
  const el = document.createElement('div');
  el.className = 'flying-treat';
  el.innerHTML = TREAT_SVG;
  document.body.appendChild(el);
  const began = performance.now(), length = 430;
  let aim = target() || { x: innerWidth / 2, y: innerHeight / 2 };
  const step = now => {
    const t = Math.min(1, (now - began) / length), ease = 1 - (1 - t) * (1 - t);
    aim = target() || aim;
    const x = x0 + (aim.x - x0) * ease, y = y0 + (aim.y - y0) * ease - Math.sin(Math.PI * t) * Math.min(150, 60 + Math.abs(aim.x - x0) * 0.15);
    el.style.transform = `translate(${x}px, ${y}px) rotate(${t * 400}deg) scale(${1.15 - 0.6 * t})`;
    if (t < 1) requestAnimationFrame(step); else el.remove();
  };
  requestAnimationFrame(step);
}

// ---------------------------------------------------------------------------------------------------
// the toy box

const SHORT = { mouse: 'Mouse', lever: 'Lever' };          // labels that fit a small tile; the full name is the tooltip

const SWATCHES = [
  { h: 350, s: 0.72, l: 0.64 }, { h: 22, s: 0.8, l: 0.64 }, { h: 44, s: 0.85, l: 0.62 }, { h: 95, s: 0.5, l: 0.6 },
  { h: 160, s: 0.5, l: 0.58 }, { h: 198, s: 0.65, l: 0.62 }, { h: 228, s: 0.6, l: 0.68 }, { h: 268, s: 0.55, l: 0.7 },
  { h: 315, s: 0.5, l: 0.7 }, { h: 30, s: 0.4, l: 0.52 }, { h: 220, s: 0.08, l: 0.62 }, { h: 40, s: 0.5, l: 0.9 },
];
const cssOf = c => `hsl(${c.h} ${Math.round(c.s * 100)}% ${Math.round(c.l * 100)}%)`;

/**
 * Fill the toy box. `choice()` gives the toy the player would add: {kind, look, scale, extent}.
 * `onPick(kind, event)` fires on a press of a toy (the start of a drag or a tap).
 */
export function buildToyBox({ list, swatches, sizes, onPick }) {
  const state = { colour: SWATCHES[0], size: 1, kind: null };
  const lookOf = kind => lookFromColour({ h: state.colour.h / 360, s: state.colour.s, l: state.colour.l }, kind, NATURAL[kind].map(v => v * state.size));
  const draw = () => {
    for (const button of list.querySelectorAll('.toy')) button.querySelector('img').src = kindThumb(button.dataset.kind, lookOf(button.dataset.kind), 128);
  };
  list.innerHTML = TOYBOX.map(kind => `<button type="button" class="toy" data-kind="${kind}" title="${KIND_NAMES[kind]}" aria-label="${KIND_NAMES[kind]}"><img alt="" draggable="false"><span>${SHORT[kind] || KIND_NAMES[kind]}</span></button>`).join('');
  swatches.innerHTML = SWATCHES.map((c, i) => `<button type="button" class="swatch${i ? '' : ' on'}" data-swatch="${i}" style="background:${cssOf(c)}" aria-label="Colour ${i + 1}" aria-pressed="${!i}"></button>`).join('');
  swatches.addEventListener('click', event => {
    const button = event.target.closest('[data-swatch]');
    if (!button) return;
    state.colour = SWATCHES[Number(button.dataset.swatch)];
    for (const other of swatches.children) { other.classList.toggle('on', other === button); other.setAttribute('aria-pressed', String(other === button)); }
    draw();
  });
  sizes.addEventListener('click', event => {
    const button = event.target.closest('[data-size]');
    if (!button) return;
    state.size = Number(button.dataset.size);
    for (const other of sizes.children) { other.classList.toggle('on', other === button); other.setAttribute('aria-pressed', String(other === button)); }
  });
  list.addEventListener('pointerdown', event => {
    const button = event.target.closest('.toy');
    if (button && event.button === 0) onPick(button.dataset.kind, event);
  });
  list.addEventListener('keydown', event => {
    const button = event.target.closest('.toy');
    if (button && (event.key === 'Enter' || event.key === ' ')) { event.preventDefault(); event.stopPropagation(); onPick(button.dataset.kind, null); }
  });
  draw();
  return {
    choice(kind) {
      const extent = NATURAL[kind].map(v => Math.round(v * state.size * 1e4) / 1e4);
      return { kind, look: lookOf(kind), scale: scaleForNew(kind, state.size), extent };
    },
    arm(kind) { for (const button of list.querySelectorAll('.toy')) button.classList.toggle('armed', button.dataset.kind === kind); },
    thumb: kind => kindThumb(kind, lookOf(kind), 128),
  };
}

// ---------------------------------------------------------------------------------------------------
// word chips

const SYLLABLES = ['mo', 'chi', 'pa', 'lu', 'ki', 'no', 'ta', 'bi', 'ro', 'su', 'me', 'na', 'po', 'li', 'ko', 'wa', 'yu', 'ha', 'ni', 'do', 'ti', 'ru', 'ba', 'fo', 'ze', 'ga'];

/** Six made-up words from a seed: a different set for every pet. */
export function wordsFromSeed(seed) {
  const r = mulberry32((seed ^ 0x51ED270B) >>> 0), words = [];
  while (words.length < 6) {
    const count = 1 + Math.floor(r() * 2.6);
    let word = '';
    for (let i = 0; i < count; i++) word += SYLLABLES[Math.floor(r() * SYLLABLES.length)];
    if (!words.includes(word)) words.push(word);
  }
  return words;
}

/** The row of chips. `onSay(word, chip)` on a press, `onAdd(word)` when the player writes a new one. */
export function buildChips(row, words, { onSay, onAdd, limit = 12 }) {
  const draw = () => {
    row.innerHTML = '<span class="chip-label">Say</span>' + words.map(word => `<button type="button" class="chip" data-word="${escapeHtml(word)}">${escapeHtml(word)}</button>`).join('')
      + (words.length < limit ? '<button type="button" class="chip add" data-add="1" aria-label="Add a word of your own" title="Add a word of your own">+ word</button>' : '');
  };
  row.onclick = event => {
    const chip = event.target.closest('.chip');
    if (!chip) return;
    if (chip.dataset.add) {
      const field = document.createElement('input');
      field.className = 'chip-input'; field.maxLength = 12; field.placeholder = 'a word'; field.setAttribute('aria-label', 'A word of your own');
      chip.replaceWith(field);
      field.focus();
      const done = keep => {
        const word = field.value.trim().toLowerCase().replace(/\s+/g, ' ');
        if (keep && word && !words.includes(word)) { words.push(word); onAdd(word); }
        draw();
      };
      field.addEventListener('keydown', e => { e.stopPropagation(); if (e.key === 'Enter') done(true); else if (e.key === 'Escape') done(false); });
      field.addEventListener('blur', () => done(true));
      return;
    }
    chip.classList.add('said'); setTimeout(() => chip.classList.remove('said'), 260);
    onSay(chip.dataset.word, chip);
    chip.blur();
  };
  draw();
  return { draw, enable(on) { for (const chip of row.querySelectorAll('.chip')) chip.disabled = !on; } };
}

// ---------------------------------------------------------------------------------------------------
// panels

/** The message when the simulation cannot run: {title, lines, detail}. */
export function showTrouble(report, fixtureHint) {
  $('trouble-title').textContent = report.title || 'Something stopped';
  const lines = (report.lines || []).map(line => {
    const file = /^Missing: (.+)$/.exec(line);
    return file ? `<li>Missing: <code>${escapeHtml(file[1])}</code></li>` : `<p>${escapeHtml(line)}</p>`;
  });
  const html = [];
  let open = false;
  for (const line of lines) {
    const item = line.startsWith('<li>');
    if (item && !open) { html.push('<ul>'); open = true; }
    if (!item && open) { html.push('</ul>'); open = false; }
    html.push(line);
  }
  if (open) html.push('</ul>');
  if (fixtureHint) html.push('<p>The drawing code has a test stream of its own: <a href="?fixture=1">open the renderer fixture</a>.</p>');
  $('trouble-body').innerHTML = html.join('');
  $('trouble-detail').textContent = report.detail || '';
  $('hatch').hidden = true;
  $('trouble').hidden = false;
  $('veil').hidden = false;
}

/** The first-run panel. Resolves with the name the player gives. */
export function showHatch(portraitUrl, words) {
  return new Promise(resolve => {
    $('hatch-portrait').src = portraitUrl;
    $('hatch-words').textContent = words;
    $('trouble').hidden = true;
    $('hatch').hidden = false;
    $('veil').hidden = false;
    const field = $('hatch-name');
    setTimeout(() => { field.focus(); field.select(); }, 50);
    const go = () => {
      $('hatch-go').removeEventListener('click', go);
      field.removeEventListener('keydown', key);
      $('hatch').hidden = true; $('veil').hidden = true;
      resolve((field.value || '').trim().slice(0, 24) || 'Mochi');
    };
    const key = event => { event.stopPropagation(); if (event.key === 'Enter') go(); };
    $('hatch-go').addEventListener('click', go);
    field.addEventListener('keydown', key);
  });
}

const when = at => new Date(at).toLocaleString([], { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });

export function drawSnapshots(list, snapshots, onOpen) {
  list.innerHTML = snapshots.length
    ? snapshots.map(s => `<li><span>Day ${s.day}, ${escapeHtml(when(s.at))}${s.label ? `, ${escapeHtml(s.label)}` : ''}</span><button type="button" data-key="${s.key}">Go back to it</button></li>`).join('')
    : '<li><span>No saved day so far. The page keeps the last five.</span></li>';
  list.onclick = event => { const button = event.target.closest('[data-key]'); if (button) onOpen(Number(button.dataset.key)); };
}

export function drawDiary(list, diary) {
  const entries = (diary || []).slice(-30).reverse();
  list.innerHTML = entries.map(entry => `<li><b>Day ${entry.day}</b> ${escapeHtml(entry.text)}</li>`).join('') || '<li>Nothing written so far.</li>';
}
