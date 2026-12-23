// The controls around the room: the treat button and the toy box, and the message when the room
// cannot open. Each function here builds or drives a piece of the page and reports what the player did.

import { TOYBOX, KIND_NAMES, TOY_THINGS, toyKind, toyExtent, lookFromColour, scaleForNew } from './contract.js';
import { kindThumb } from './thumbs.js';

export const $ = id => document.getElementById(id);
export const escapeHtml = text => String(text).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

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

const SWATCHES = [
  { h: 350, s: 0.72, l: 0.64 }, { h: 22, s: 0.8, l: 0.64 }, { h: 44, s: 0.85, l: 0.62 }, { h: 95, s: 0.5, l: 0.6 },
  { h: 160, s: 0.5, l: 0.58 }, { h: 198, s: 0.65, l: 0.62 }, { h: 228, s: 0.6, l: 0.68 }, { h: 268, s: 0.55, l: 0.7 },
  { h: 315, s: 0.5, l: 0.7 }, { h: 30, s: 0.4, l: 0.52 }, { h: 220, s: 0.08, l: 0.62 }, { h: 40, s: 0.5, l: 0.9 },
];
const cssOf = c => `hsl(${c.h} ${Math.round(c.s * 100)}% ${Math.round(c.l * 100)}%)`;

/**
 * Fill the toy box. `choice()` gives the toy the player would add: {kind, thing, add, look, scale, extent}.
 * `onPick(kind, event)` fires on a press of a toy (the start of a drag or a tap).
 */
export function buildToyBox({ list, swatches, sizes, onPick }) {
  const state = { colour: SWATCHES[0], size: 1, kind: null };
  const lookOf = kind => lookFromColour({ h: state.colour.h / 360, s: state.colour.s, l: state.colour.l }, kind, toyExtent(kind).map(v => v * state.size));
  const draw = () => {
    for (const button of list.querySelectorAll('.toy')) button.querySelector('img').src = kindThumb(button.dataset.kind, lookOf(button.dataset.kind), 128);
  };
  list.innerHTML = TOYBOX.map(kind => `<button type="button" class="toy" data-kind="${kind}" aria-label="${KIND_NAMES[kind]}"><img alt="" draggable="false"></button>`).join('');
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
      const extent = toyExtent(kind).map(v => Math.round(v * state.size * 1e4) / 1e4);
      // `kind` names the toy of the toy box; `thing` is the kind of thing it is and `add` what more `add` says of it
      return { kind, thing: toyKind(kind), add: TOY_THINGS[kind] ? TOY_THINGS[kind].add : null, look: lookOf(kind), scale: scaleForNew(kind, state.size), extent };
    },
    arm(kind) { for (const button of list.querySelectorAll('.toy')) button.classList.toggle('armed', button.dataset.kind === kind); },
    thumb: kind => kindThumb(kind, lookOf(kind), 128),
  };
}

// ---------------------------------------------------------------------------------------------------
// the message when the room cannot open

/** {title, lines, detail}. A line "Missing: <file>" becomes a list item with the file's name. */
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
  $('trouble').hidden = false;
  $('veil').hidden = false;
}
