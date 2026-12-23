// The brain view: what Mochi's brain does, moment by moment, drawn as a scan of a brain seen from the
// side. Two forms: a small brain beside Mochi (`overlay`) and a larger panel (`scan`). The button in the
// corner (or the key B) goes from off to the overlay to the scan and back to off. On a desktop the scan
// is open from the first reading, on a phone or tablet the view starts off; the player's last choice is
// kept in the browser. The scan stands where it hides the least of the room and of the controls: it
// tries places along the four sides of the page at a few sizes, measures how much of the drawn room
// (the floor and the two back walls, as the camera shows them) and of the controls each place covers,
// and moves only where another place is clearly better.
//
// The readings are the mind view's `brain` field (nursery/brainview.py): a sample of the neurons of each
// region with their activations, how much each region's pattern changed since the moment before, the
// motor neurons, and the dopamine of a moment that learned. Each neuron is a dot, lit against the range it
// has had of late; each region glows as its pattern changes, against the most it has changed of late.
// Gold is dopamine: it floods out from the midbrain to the striatum and the prefrontal cortex when a
// moment brought more than the brain expected, and a blue dip shows where it brought less. The regions
// are the brain's own populations, placed on the drawing by what they do: the network has no shape. The
// view has no words: a dot in its corner blinks with every reading.

const W = 400, H = 300;                       // the drawing's own units: 4:3

// [reading, from, x, y, radius, label]: x from the back of the head (0) to the front (1), y from the top
const AREAS = [
  ['eyes', 'senses', 0.09, 0.44, 0.075, 'eyes'],
  ['gaze', 'senses', 0.15, 0.30, 0.055, 'gaze'],
  ['rays', 'senses', 0.13, 0.57, 0.055, 'sight lines'],
  ['ring', 'senses', 0.33, 0.17, 0.085, 'things around'],
  ['body', 'senses', 0.44, 0.09, 0.05, 'body'],
  ['touch', 'senses', 0.52, 0.12, 0.05, 'touch'],
  ['ear', 'senses', 0.52, 0.56, 0.07, 'hearing'],
  ['recall', 'senses', 0.37, 0.48, 0.05, 'words'],
  ['voice', 'senses', 0.76, 0.52, 0.055, 'own voice'],
  ['space', 'senses', 0.44, 0.65, 0.055, 'map'],
  ['needs', 'senses', 0.62, 0.64, 0.045, 'needs'],
  ['since', 'senses', 0.57, 0.67, 0.035, ''],
  ['heart', 'senses', 0.67, 0.60, 0.04, 'mood'],
  ['sensory', 'areas', 0.24, 0.35, 0.085, 'sensory cortex'],
  ['module_0', 'areas', 0.34, 0.31, 0.07, ''],
  ['module_1', 'areas', 0.26, 0.20, 0.06, ''],
  ['association', 'areas', 0.45, 0.28, 0.07, 'association'],
  ['history', 'areas', 0.57, 0.36, 0.07, 'what came before'],
  ['prefrontal', 'areas', 0.85, 0.32, 0.1, 'prefrontal'],
  ['recall', 'areas', 0.40, 0.59, 0.04, 'memory'],
  ['next', 'areas', 0.45, 0.60, 0.035, ''],
  ['recall_1', 'areas', 0.50, 0.61, 0.035, ''],
  ['next_1', 'areas', 0.55, 0.61, 0.03, ''],
  // an observer region (a brain composed with `observers`): it reads every region and the motor neurons and
  // returns to each from above, so it sits over the cortex it watches
  ['observer_0', 'areas', 0.66, 0.16, 0.075, 'observer'],
  ['observer_1', 'areas', 0.76, 0.14, 0.06, ''],
];
const STRIATUM = [0.64, 0.42, 0.07], VTA = [0.55, 0.75];
const MOTOR = [[0.60, 0.06], [0.70, 0.43]];  // the strip of the motor neurons, one dot per answer
const SLOT_OF = [0, 0, 0, 1, 1, 1, 2, 2, 3, 3, 3, 4, 4, 5, 5];   // the six slots' neurons, in order

const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const FORM_KEY = 'mochi2.brain';            // the form the player last chose
const SCAN_WIDTHS = [400, 360, 320, 280, 240];
const SCAN_SHAPE = 0.8;                     // the scan canvas, height over width
const SCAN_FRAME = 18;                      // the panel's padding and border around the canvas, both sides

/** The convex hull of points {x, y}, in order around it. */
function hull(points) {
  const p = [...points].sort((a, b) => a.x - b.x || a.y - b.y);
  if (p.length < 3) return p;
  const cross = (o, a, b) => (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
  const lower = [], upper = [];
  for (const q of p) { while (lower.length >= 2 && cross(lower[lower.length - 2], lower[lower.length - 1], q) <= 0) lower.pop(); lower.push(q); }
  for (const q of p.reverse()) { while (upper.length >= 2 && cross(upper[upper.length - 2], upper[upper.length - 1], q) <= 0) upper.pop(); upper.push(q); }
  return lower.slice(0, -1).concat(upper.slice(0, -1));
}

/** Whether a point lies inside a polygon. */
function inside(poly, x, y) {
  let hit = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const a = poly[i], b = poly[j];
    if ((a.y > y) !== (b.y > y) && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) hit = !hit;
  }
  return hit;
}
const GOLDEN = Math.PI * (3 - Math.sqrt(5));

/** Where the neurons of a region lie: a small sunflower round its middle, in the drawing's units. */
function spots(x, y, r, n) {
  const out = [];
  for (let i = 0; i < n; i++) {
    const far = r * 0.85 * Math.sqrt((i + 0.5) / n), turn = i * GOLDEN;
    out.push([x * W + Math.cos(turn) * far * W, y * H + Math.sin(turn) * far * W * 0.8]);
  }
  return out;
}

/** A small seeded random source, so the folds of the drawing are the same every time. */
function seeded(seed) {
  let s = seed >>> 0;
  return () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 4294967296; };
}

/** The outline of the cerebrum, the cerebellum and the brain stem, in the drawing's units. */
function cerebrum(ctx) {
  const p = (x, y) => [x * W, y * H];
  ctx.beginPath();
  ctx.moveTo(...p(0.97, 0.50));
  ctx.bezierCurveTo(...p(1.0, 0.25), ...p(0.86, 0.03), ...p(0.62, 0.03));
  ctx.bezierCurveTo(...p(0.45, 0.0), ...p(0.2, 0.02), ...p(0.08, 0.18));
  ctx.bezierCurveTo(...p(0.0, 0.3), ...p(-0.01, 0.55), ...p(0.08, 0.66));
  ctx.bezierCurveTo(...p(0.15, 0.72), ...p(0.28, 0.7), ...p(0.36, 0.68));
  ctx.bezierCurveTo(...p(0.42, 0.75), ...p(0.56, 0.77), ...p(0.67, 0.7));
  ctx.bezierCurveTo(...p(0.8, 0.7), ...p(0.91, 0.64), ...p(0.97, 0.5));
  ctx.closePath();
}
function cerebellum(ctx) {
  ctx.beginPath();
  ctx.ellipse(0.27 * W, 0.79 * H, 0.13 * W, 0.095 * H, -0.12, 0, Math.PI * 2);
}
function stem(ctx) {
  ctx.beginPath();
  ctx.moveTo(0.49 * W, 0.7 * H);
  ctx.quadraticCurveTo(0.47 * W, 0.86 * H, 0.45 * W, 1.0 * H);
  ctx.lineTo(0.53 * W, 1.0 * H);
  ctx.quadraticCurveTo(0.55 * W, 0.86 * H, 0.6 * W, 0.7 * H);
  ctx.closePath();
}

/** The still part of the scan: the tissue, its folds and the grain, drawn once. */
function anatomy() {
  const canvas = document.createElement('canvas');
  canvas.width = W; canvas.height = H;
  const ctx = canvas.getContext('2d'), rnd = seeded(7);
  // the scalp and the skull: a pale rim round the head
  ctx.strokeStyle = 'rgba(210,210,210,0.55)'; ctx.lineWidth = 5;
  ctx.beginPath(); ctx.ellipse(0.5 * W, 0.44 * H, 0.53 * W, 0.5 * H, 0, Math.PI * 0.92, Math.PI * 2.12); ctx.stroke();
  ctx.strokeStyle = 'rgba(120,120,120,0.5)'; ctx.lineWidth = 2;
  ctx.beginPath(); ctx.ellipse(0.5 * W, 0.44 * H, 0.505 * W, 0.47 * H, 0, Math.PI * 0.92, Math.PI * 2.12); ctx.stroke();
  // grey matter, then white matter inside it
  for (const [shape, tone] of [[cerebellum, '#6d6d6d'], [stem, '#808080'], [cerebrum, '#727272']]) { shape(ctx); ctx.fillStyle = tone; ctx.fill(); }
  ctx.save(); cerebrum(ctx); ctx.clip();
  const white = ctx.createRadialGradient(0.5 * W, 0.4 * H, 10, 0.5 * W, 0.4 * H, 0.42 * W);
  white.addColorStop(0, 'rgba(178,178,178,0.95)'); white.addColorStop(0.7, 'rgba(160,160,160,0.6)'); white.addColorStop(1, 'rgba(160,160,160,0)');
  ctx.fillStyle = white; ctx.fillRect(0, 0, W, H);
  // the folds: wavy dark lines, the central sulcus and the lateral fissure the deepest
  ctx.lineCap = 'round';
  const fold = (x0, y0, x1, y1, deep) => {
    ctx.strokeStyle = deep ? 'rgba(25,25,25,0.85)' : 'rgba(40,40,40,0.6)'; ctx.lineWidth = deep ? 2.6 : 1.6;
    ctx.beginPath();
    const n = 14, phase = rnd() * 6, wave = 3 + rnd() * 4;
    for (let i = 0; i <= n; i++) {
      const t = i / n, x = (x0 + (x1 - x0) * t) * W, y = (y0 + (y1 - y0) * t) * H;
      const nx = -(y1 - y0) * H, ny = (x1 - x0) * W, l = Math.hypot(nx, ny) || 1;
      const off = Math.sin(t * 9 + phase) * wave;
      i ? ctx.lineTo(x + nx / l * off, y + ny / l * off) : ctx.moveTo(x + nx / l * off, y + ny / l * off);
    }
    ctx.stroke();
  };
  for (let i = 0; i < 26; i++) {
    const a = rnd() * Math.PI * 2, cx = 0.1 + rnd() * 0.82, cy = 0.08 + rnd() * 0.55, len = 0.06 + rnd() * 0.1;
    fold(cx, cy, cx + Math.cos(a) * len, cy + Math.sin(a) * len * 1.3, false);
  }
  fold(0.57, 0.03, 0.66, 0.46, true);           // the central sulcus
  fold(0.38, 0.52, 0.8, 0.5, true);             // the lateral fissure
  // the corpus callosum: a pale arch
  ctx.strokeStyle = 'rgba(215,215,215,0.7)'; ctx.lineWidth = 7;
  ctx.beginPath(); ctx.moveTo(0.3 * W, 0.44 * H); ctx.quadraticCurveTo(0.52 * W, 0.26 * H, 0.74 * W, 0.42 * H); ctx.stroke();
  ctx.restore();
  // the folia of the cerebellum
  ctx.save(); cerebellum(ctx); ctx.clip();
  ctx.strokeStyle = 'rgba(35,35,35,0.7)'; ctx.lineWidth = 1.3;
  for (let i = 0; i < 9; i++) { ctx.beginPath(); ctx.ellipse(0.27 * W, 0.79 * H, (0.13 - i * 0.013) * W, (0.095 - i * 0.0095) * H, -0.12, Math.PI * 1.05, Math.PI * 1.95); ctx.stroke(); }
  ctx.restore();
  // the grain of a scan
  const grain = ctx.getImageData(0, 0, W, H), d = grain.data;
  for (let i = 0; i < d.length; i += 4) {
    if (!d[i + 3]) continue;
    const n = (rnd() - 0.5) * 26;
    d[i] = clamp(d[i] + n, 0, 255); d[i + 1] = clamp(d[i + 1] + n, 0, 255); d[i + 2] = clamp(d[i + 2] + n, 0, 255);
  }
  ctx.putImageData(grain, 0, 0);
  return canvas;
}

/** Red through yellow to white for 0..1, as a scan colours a change of activity. */
function hot(level, alpha) {
  const t = clamp(level, 0, 1);
  const r = 255, g = Math.round(clamp(t * 2 - 0.35, 0, 1) * 235), b = Math.round(clamp(t * 3 - 2, 0, 1) * 200);
  return `rgba(${r},${g},${b},${alpha})`;
}

export class BrainView {
  /** `host`: where the panel and the overlay go. `button`: the corner button that changes the form. */
  constructor({ host, button, view }) {
    Object.assign(this, { host, button, view });
    this.form = 'off';
    this.still = anatomy();
    this.seen = false;                          // a reading has arrived: the button shows
    this.levels = new Map();                    // per region: {mean, dev, most, shown}
    this.motor = new Array(15).fill(0);
    this.flood = 0; this.dip = 0;               // the gold and the blue, falling back after each lesson
    this.drops = [];                            // the dopamine on its way: {path, t, life}
    this.trace = [];                            // the dopamine of the last moments, for the scan
    this.scale = 0.02;                          // the usual size of the dopamine, learned as it comes
    this.clock = 0;

    const phone = typeof matchMedia === 'function' && matchMedia('(max-width: 900px), (pointer: coarse)').matches;
    let kept = null;
    try { kept = localStorage.getItem(FORM_KEY); } catch { /* private mode */ }
    this.wanted = ['off', 'overlay', 'scan'].includes(kept) ? kept : phone ? 'off' : 'scan';
    this.spot = null;                           // where the scan stands: {left, top, width}
    this.placedAt = -Infinity;

    this.panel = document.createElement('section');
    this.panel.className = 'brain-scan card';
    this.panel.hidden = true;
    this.panel.setAttribute('aria-label', "Mochi's brain");
    this.panel.innerHTML = '<i class="beat"></i><canvas width="800" height="640"></canvas>';
    this.beat = this.panel.querySelector('.beat');
    this.scanCanvas = this.panel.querySelector('canvas');
    this.over = document.createElement('canvas');
    this.over.className = 'brain-overlay';
    this.over.width = 300; this.over.height = 240;
    this.over.hidden = true;
    this.halo = document.createElement('div');
    this.halo.className = 'dopamine-halo';
    host.append(this.panel, this.over, this.halo);
    button.hidden = true;
    button.addEventListener('click', () => this.next());
    addEventListener('keydown', e => { if ((e.key === 'b' || e.key === 'B') && !e.metaKey && !e.ctrlKey && !e.altKey && this.seen) this.next(); });
    addEventListener('resize', () => { if (this.form === 'scan') this.place(true); });
    view.layers.push(this);
  }

  next() {
    this.setForm({ off: 'overlay', overlay: 'scan', scan: 'off' }[this.form]);
    try { localStorage.setItem(FORM_KEY, this.form); } catch { /* private mode */ }
  }

  setForm(form) {
    this.form = form;
    if (form === 'scan') this.place(true);
    this.panel.hidden = form !== 'scan';
    this.over.hidden = form !== 'overlay';
    this.button.setAttribute('aria-pressed', String(form !== 'off'));
    this.button.dataset.form = form;
    this.button.title = { off: 'Brain: off', overlay: 'Brain: beside Mochi', scan: 'Brain: scan' }[form];
  }

  /** One mind view's reading. */
  push(mind) {
    const reading = mind && mind.brain;
    if (!reading) return;
    if (!this.seen) { this.seen = true; this.button.hidden = false; this.setForm(this.wanted); }
    this.beat.classList.remove('on'); void this.beat.offsetWidth; this.beat.classList.add('on');
    for (const [key, from, x, y, r] of AREAS) {
      const id = `${from}:${key}`;
      const moved = reading.change && reading.change[id], cells = reading.cells && reading.cells[id];
      if (!Number.isFinite(moved) || !Array.isArray(cells)) continue;
      let held = this.levels.get(id);
      if (!held) {
        held = { most: 1e-6, glow: 0, target: 0, cells: cells.map(v => ({ lo: v, hi: v + 1e-3, shown: 0, target: 0 })), at: spots(x, y, r, cells.length) };
        this.levels.set(id, held);
      }
      held.most = Math.max(held.most * 0.98, moved, 1e-6);
      held.target = clamp(moved / held.most, 0, 1);
      cells.forEach((v, i) => {
        const cell = held.cells[i];
        if (!cell) return;
        cell.lo = Math.min(cell.lo + (v - cell.lo) * 0.05, v);       // the range it has had of late
        cell.hi = Math.max(cell.hi + (v - cell.hi) * 0.05, v);
        cell.target = clamp((v - cell.lo) / Math.max(cell.hi - cell.lo, 1e-3), 0, 1);
      });
    }
    if (Array.isArray(reading.motor)) {
      const most = Math.max(1e-3, ...reading.motor);
      reading.motor.forEach((v, i) => { this.motor[i] = v / most; });
    }
    const d = reading.dopamine;
    if (Number.isFinite(d)) {
      this.scale += 0.05 * (Math.abs(d) - this.scale);
      const size = clamp(d / (3 * Math.max(this.scale, 1e-4)), -1, 1);
      if (size > 0.05) {
        this.flood = Math.max(this.flood, size);
        for (let i = 0; i < Math.round(6 + 26 * size); i++) this.drops.push({ to: Math.random() < 0.6 ? 'striatum' : 'prefrontal', t: -Math.random() * 0.4, life: 0.9 + Math.random() * 0.5, wobble: (Math.random() - 0.5) * 0.05 });
      } else if (size < -0.05) this.dip = Math.max(this.dip, -size);
      this.trace.push(size);
    } else this.trace.push(null);
    if (this.trace.length > 200) this.trace.shift();
    this.rewarded = mind.pay && mind.pay.total > 0 ? 1 : 0;
    if (this.rewarded) this.trace[this.trace.length - 1] = { size: this.trace[this.trace.length - 1], paid: true };
  }

  /** Each drawn frame of the view. */
  frame(dt) {
    this.clock += dt;
    const ease = Math.min(1, dt * 10);
    for (const held of this.levels.values()) {
      held.glow += (held.target - held.glow) * ease;
      for (const cell of held.cells) cell.shown += (cell.target - cell.shown) * ease;
    }
    this.flood = Math.max(0, this.flood - dt * 0.55);
    this.dip = Math.max(0, this.dip - dt * 0.7);
    for (const drop of this.drops) drop.t += dt;
    this.drops = this.drops.filter(drop => drop.t < drop.life);
    if (this.form === 'scan') {
      if (this.clock - this.placedAt > 0.5) this.place(false);
      this.drawScan();
    } else if (this.form === 'overlay') this.drawOverlay();
    const at = this.form !== 'off' && this.flood > 0.02 ? this.view.mochiPage() : null;
    this.halo.style.opacity = at ? String(Math.min(0.9, this.flood)) : '0';
    if (at) this.halo.style.transform = `translate(${Math.round(at.x)}px, ${Math.round(at.y + 40)}px)`;
  }

  /** Where the scan hides the least: the drawn room's outline on the page and the controls' boxes
   *  against places along each side of the page at each width. `now` moves it to the best place; otherwise it moves only
   *  where the best place covers clearly less than where it stands. */
  place(now) {
    this.placedAt = this.clock;
    const room = this.view.room, host = this.host.getBoundingClientRect();
    if (!room || !room.corners || !room.corners.length || host.width < 50) return;
    const pageW = host.width, pageH = host.height;
    const edge = parseFloat(getComputedStyle(this.host).getPropertyValue('--edge')) || 16;
    // the drawn room: the floor slab and the tops of the two back walls (the near walls are cut away)
    const xs = [Math.min(...room.corners.map(c => c.x)), Math.max(...room.corners.map(c => c.x))];
    const ys = [Math.min(...room.corners.map(c => c.y)), Math.max(...room.corners.map(c => c.y))];
    const zs = [Math.min(...room.corners.map(c => c.z)), Math.max(...room.corners.map(c => c.z))];
    const at = (x, y, z) => { const q = room.toPage(room.corners[0].clone().set(x, y, z)); return { x: q.x - host.left, y: q.y - host.top }; };
    const drawn = [];
    for (const x of xs) for (const z of zs) { drawn.push(at(x, ys[0], z)); drawn.push(at(x, 0, z)); }
    drawn.push(at(xs[0], ys[1], zs[0]), at(xs[1], ys[1], zs[0]), at(xs[0], ys[1], zs[1]));
    const outline = hull(drawn);
    // the controls: every part of the page in view but the room's own canvas, layers and veils
    const skip = new Set([this.panel, this.over, this.halo]);
    const boxes = [];
    for (const el of this.host.children) {
      if (skip.has(el) || el.hidden || el.tagName === 'CANVAS') continue;
      const r = el.getBoundingClientRect();
      if (r.width < 4 || r.height < 4 || r.width * r.height > 0.5 * pageW * pageH) continue;
      if (getComputedStyle(el).visibility === 'hidden' || getComputedStyle(el).opacity === '0') continue;
      boxes.push({ left: r.left - host.left - 6, top: r.top - host.top - 6, right: r.right - host.left + 6, bottom: r.bottom - host.top + 6 });
    }
    const covered = (left, top, w, h) => {
      let inRoom = 0, onControls = 0, n = 0;
      for (let i = 0; i < 12; i++) for (let j = 0; j < 10; j++) {
        const x = left + ((i + 0.5) / 12) * w, y = top + ((j + 0.5) / 10) * h;
        n++;
        if (inside(outline, x, y)) inRoom++;
        if (boxes.some(b => x >= b.left && x <= b.right && y >= b.top && y <= b.bottom)) onControls++;
      }
      return (inRoom + 4 * onControls) / n;
    };
    const cost = spot => covered(spot.left, spot.top, spot.width, spot.height) + (SCAN_WIDTHS[0] - spot.width) * 0.00025;
    let best = null;
    for (const width of SCAN_WIDTHS) {
      if (width > pageW * 0.5) continue;
      const height = Math.round((width - SCAN_FRAME) * SCAN_SHAPE + SCAN_FRAME);
      const right = pageW - edge - width, low = pageH - edge - height, places = [];
      for (let k = 0; k <= 8; k++) {           // along each side of the page, the corners among them
        const y = edge + ((low - edge) * k) / 8, x = edge + ((right - edge) * k) / 8;
        places.push([edge, y], [right, y], [x, edge], [x, low]);
      }
      for (const [left, top] of places) {
        if (left < 0 || top < 0 || left + width > pageW || top + height > pageH) continue;
        const spot = { left, top, width, height };
        spot.cost = cost(spot);
        if (!best || spot.cost < best.cost) best = spot;
      }
    }
    if (!best) return;
    const here = this.spot && this.spot.left + this.spot.width <= pageW && this.spot.top + this.spot.height <= pageH ? cost(this.spot) : Infinity;
    if (!now && here - best.cost < 0.04) return;
    this.spot = best;
    Object.assign(this.panel.style, { left: `${best.left}px`, top: `${best.top}px`, right: 'auto', bottom: 'auto', width: `${best.width}px` });
  }

  drawOverlay() {
    const at = this.view.mochiPage();
    if (!at) { this.over.style.opacity = '0'; return; }
    this.over.style.opacity = '1';
    this.over.style.transform = `translate(${Math.round(at.x - 175)}px, ${Math.round(at.y - 135)}px)`;
    const ctx = this.over.getContext('2d');
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, this.over.width, this.over.height);
    ctx.setTransform(this.over.width / W * 0.9, 0, 0, this.over.height / H * 0.9, this.over.width * 0.05, this.over.height * 0.05);
    ctx.globalAlpha = 0.92;
    this.drawBrain(ctx);
    ctx.globalAlpha = 1;
  }

  drawScan() {
    const canvas = this.scanCanvas, ctx = canvas.getContext('2d');
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.fillStyle = '#050608'; ctx.fillRect(0, 0, canvas.width, canvas.height);
    const k = canvas.width / W * 0.92, top = 16;
    ctx.setTransform(k, 0, 0, k, canvas.width * 0.04, top);
    this.drawBrain(ctx);
    // the dopamine of the last moments, along the bottom: up gold, down blue, a white tick where the room paid
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    const y0 = canvas.height - 52, x0 = 40, wide = canvas.width - 80, n = 200;
    ctx.strokeStyle = 'rgba(255,255,255,0.18)'; ctx.lineWidth = 1;
    ctx.beginPath(); ctx.moveTo(x0, y0); ctx.lineTo(x0 + wide, y0); ctx.stroke();
    this.trace.forEach((entry, i) => {
      const x = x0 + wide * (i + n - this.trace.length) / n;
      const size = entry && typeof entry === 'object' ? entry.size : entry;
      if (entry && typeof entry === 'object' && entry.paid) { ctx.fillStyle = 'rgba(255,255,255,0.8)'; ctx.fillRect(x - 1, y0 + 30, 2, 10); }
      if (!Number.isFinite(size) || Math.abs(size) < 0.01) return;
      ctx.fillStyle = size > 0 ? 'rgba(255,196,60,0.95)' : 'rgba(90,160,255,0.95)';
      const h = Math.abs(size) * 34;
      ctx.fillRect(x - 1.5, size > 0 ? y0 - h : y0, 3, h);
    });
  }

  /** The brain in the drawing's units on `ctx`. */
  drawBrain(ctx) {
    ctx.drawImage(this.still, 0, 0, W, H);
    ctx.save();
    ctx.beginPath(); cerebrum(ctx); ctx.save(); ctx.clip();
    ctx.globalCompositeOperation = 'lighter';
    for (const [key, from, x, y, r] of AREAS) {
      const held = this.levels.get(`${from}:${key}`);
      if (!held || held.glow < 0.03) continue;
      const reach = r * W * (0.9 + 0.5 * held.glow);
      const g = ctx.createRadialGradient(x * W, y * H, 0, x * W, y * H, reach);
      g.addColorStop(0, hot(held.glow * 0.8, 0.55 * held.glow));
      g.addColorStop(1, hot(0, 0));
      ctx.fillStyle = g;
      ctx.fillRect(x * W - reach, y * H - reach, 2 * reach, 2 * reach);
    }
    for (const held of this.levels.values()) {        // each neuron of the sample, lit by its own range
      held.cells.forEach((cell, i) => {
        const [px, py] = held.at[i], v = cell.shown;
        ctx.fillStyle = hot(0.25 + 0.75 * v, 0.12 + 0.88 * v);
        ctx.beginPath(); ctx.arc(px, py, 1.2 + 1.6 * v, 0, Math.PI * 2); ctx.fill();
      });
    }
    // the dopamine: gold at the striatum and, less, at the prefrontal cortex; blue for a dip
    const [sx, sy, sr] = STRIATUM;
    if (this.flood > 0.01) {
      for (const [x, y, r, k] of [[sx, sy, sr, 1], [0.85, 0.32, 0.12, 0.55]]) {
        const g = ctx.createRadialGradient(x * W, y * H, 0, x * W, y * H, r * W * (1 + this.flood));
        g.addColorStop(0, `rgba(255,205,70,${0.9 * this.flood * k})`); g.addColorStop(1, 'rgba(255,190,40,0)');
        ctx.fillStyle = g; ctx.fillRect(0, 0, W, H);
      }
    }
    ctx.restore();
    if (this.dip > 0.01) {
      const g = ctx.createRadialGradient(sx * W, sy * H, 0, sx * W, sy * H, sr * W * 1.6);
      g.addColorStop(0, `rgba(80,150,255,${0.8 * this.dip})`); g.addColorStop(1, 'rgba(80,150,255,0)');
      ctx.fillStyle = g; ctx.fillRect(0, 0, W, H);
    }
    // the drops on their way from the midbrain
    ctx.globalCompositeOperation = 'lighter';
    for (const drop of this.drops) {
      const t = clamp(drop.t / drop.life, 0, 1);
      if (drop.t < 0) continue;
      const [ex, ey] = drop.to === 'striatum' ? [sx, sy] : [0.84, 0.3];
      const cx = drop.to === 'striatum' ? 0.66 : 0.72, cy = drop.to === 'striatum' ? 0.6 : 0.5;
      const u = 1 - t, x = u * u * VTA[0] + 2 * u * t * (cx + drop.wobble) + t * t * ex, y = u * u * VTA[1] + 2 * u * t * cy + t * t * ey;
      ctx.fillStyle = `rgba(255,210,90,${0.9 * (1 - t * 0.6)})`;
      ctx.beginPath(); ctx.arc(x * W, y * H, 2.6, 0, Math.PI * 2); ctx.fill();
    }
    // the motor strip: one dot per answer, the slot's chosen answer brightest
    ctx.globalCompositeOperation = 'source-over';
    for (let i = 0; i < 15; i++) {
      const t = i / 14, x = MOTOR[0][0] + (MOTOR[1][0] - MOTOR[0][0]) * t, y = MOTOR[0][1] + (MOTOR[1][1] - MOTOR[0][1]) * t;
      const v = clamp(this.motor[i], 0, 1);
      ctx.fillStyle = v > 0.6 ? hot(v, 0.95) : `rgba(255,255,255,${0.12 + 0.3 * v})`;
      ctx.beginPath(); ctx.arc(x * W + (SLOT_OF[i] % 2) * 2, y * H, 2.2 + 2 * v, 0, Math.PI * 2); ctx.fill();
    }
    ctx.restore();
  }
}
