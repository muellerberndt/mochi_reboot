// How one Mochi looks, and the body the page draws for it.
//
//   lookFromSeed(seed)   a small JSON "look" from a 32-bit seed (fields below)
//   buildMochi(look)     the three.js object for that look, with a rig the page animates
//   animateMochi(m, pose, dt)   moves the rig from the scene's pose channels
//   kickMochi(m, what, v)       a one-time impulse from an event of the scene or of the mind
//
// The model is built facing +z with y up, its floor point at y = -BODY.radius, so the object's origin
// is the centre of the body's ball. Nothing here decides what Mochi does: every motion below is a
// drawing of a number the scene or the mind gives, apart from blinking and breathing.

import * as THREE from '../vendor/three/three.module.js';
import { BODY } from './contract.js';

const TAU = Math.PI * 2;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const mix = (a, b, t) => a + (b - a) * t;
const sstep = (e0, e1, x) => { const t = clamp((x - e0) / (e1 - e0), 0, 1); return t * t * (3 - 2 * t); };

/** mulberry32: a tiny fixed generator, the same numbers for the same seed in every browser. */
export function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6D2B79F5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A fresh 32-bit seed from the browser's own random source. */
export function freshSeed() {
  const box = new Uint32Array(1);
  (globalThis.crypto || { getRandomValues: a => { a[0] = (Math.random() * 4294967296) >>> 0; return a; } }).getRandomValues(box);
  return box[0] >>> 0;
}

export const PATTERNS = ['plain', 'belly', 'spots', 'stripes', 'socks', 'mask'];
export const EARS = ['round', 'pointed', 'long', 'fold'];
export const TAILS = ['nub', 'puff', 'long', 'curl'];

/**
 * The look of the Mochi a seed gives. Every field is plain JSON, so a look can be stored and exported.
 *
 *   seed         the 32-bit seed
 *   coat         base coat colour {h degrees, s, l}
 *   second       second coat colour {h, s, l}, used by the pattern, the paws and the ear linings
 *   pattern      plain | belly | spots | stripes | socks | mask
 *   patternSeed  32-bit seed of the pattern's own details (where the spots sit, how the stripes bend)
 *   eyeGap       half the angle between the eyes around the head, radians (0.37 to 0.53)
 *   eyeSize      eye radius as a multiple of the usual (0.86 to 1.2)
 *   eyeColour    iris colour {h, s, l}
 *   ear          round | pointed | long | fold
 *   earSize      ear size as a multiple of the usual (0.85 to 1.2)
 *   tail         nub | puff | long | curl
 *   blush        strength of the cheek blush (0.35 to 0.85)
 *   blushHue     hue of the blush, degrees
 *   squish       body width over height against the usual (0.93 to 1.09; above 1 is wider and lower)
 *   size         overall size against the usual (0.92 to 1.08)
 */
export function lookFromSeed(seed) {
  seed = seed >>> 0;
  const r = mulberry32(seed);
  const span = (a, b) => a + (b - a) * r();
  const pick = (list, weights) => {
    let at = r() * weights.reduce((x, y) => x + y, 0);
    for (let i = 0; i < list.length; i++) { at -= weights[i]; if (at < 0) return list[i]; }
    return list[list.length - 1];
  };
  const wrap = h => ((h % 360) + 360) % 360;
  const round = (v, n = 3) => Math.round(v * 10 ** n) / 10 ** n;
  const colour = c => ({ h: round(wrap(c.h), 1), s: round(clamp(c.s, 0, 1)), l: round(clamp(c.l, 0, 1)) });

  const family = pick(['pastel', 'cream', 'earth', 'grey'], [0.64, 0.1, 0.15, 0.11]);
  let coat;
  if (family === 'pastel') coat = { h: span(0, 360), s: span(0.52, 0.78), l: span(0.69, 0.77) };
  else if (family === 'cream') coat = { h: span(26, 48), s: span(0.5, 0.8), l: span(0.83, 0.89) };
  else if (family === 'earth') coat = { h: span(14, 36), s: span(0.36, 0.54), l: span(0.55, 0.67) };
  else coat = { h: span(205, 290), s: span(0.1, 0.22), l: span(0.66, 0.8) };
  if (family === 'pastel' && coat.h > 55 && coat.h < 105) coat.l = Math.min(0.82, coat.l + 0.04);   // yellow greens read better lighter

  const way = pick(['cream', 'deep', 'near', 'far'], [0.4, 0.27, 0.2, 0.13]);
  let second;
  if (way === 'cream') second = { h: coat.h + span(-10, 10), s: span(0.3, 0.55), l: span(0.93, 0.965) };
  else if (way === 'deep') second = { h: coat.h + span(-12, 12), s: Math.min(0.56, coat.s + span(0, 0.1)), l: Math.max(0.5, coat.l - span(0.17, 0.25)) };
  else if (way === 'near') second = { h: coat.h + (r() < 0.5 ? -1 : 1) * span(30, 58), s: coat.s * span(0.9, 1.15), l: coat.l + span(-0.12, 0.0) };
  else second = { h: coat.h + span(150, 210), s: span(0.45, 0.65), l: span(0.72, 0.82) };
  const hueApart = Math.abs(((second.h - coat.h + 540) % 360) - 180);
  if (Math.abs(second.l - coat.l) < 0.1 && hueApart > 150) second.l = coat.l - 0.2;   // the pattern has to show

  const pattern = pick(PATTERNS, [0.12, 0.2, 0.19, 0.17, 0.16, 0.16]);
  const patternSeed = (r() * 4294967296) >>> 0;
  const eyeGap = span(0.37, 0.53);
  const eyeSize = span(0.86, 1.2);
  const eyeKind = pick(['dark', 'amber', 'green', 'blue', 'violet'], [0.22, 0.2, 0.2, 0.26, 0.12]);
  const eyeColour = eyeKind === 'dark' ? { h: span(8, 40), s: span(0.3, 0.45), l: span(0.2, 0.27) }
    : eyeKind === 'amber' ? { h: span(24, 44), s: span(0.6, 0.85), l: span(0.42, 0.52) }
    : eyeKind === 'green' ? { h: span(95, 155), s: span(0.45, 0.7), l: span(0.38, 0.5) }
    : eyeKind === 'blue' ? { h: span(180, 228), s: span(0.55, 0.8), l: span(0.42, 0.55) }
    : { h: span(248, 285), s: span(0.45, 0.65), l: span(0.45, 0.56) };
  const ear = pick(EARS, [0.3, 0.3, 0.2, 0.2]);
  const earSize = span(0.85, 1.2);
  const tail = pick(TAILS, [0.24, 0.26, 0.28, 0.22]);
  const blush = span(0.35, 0.85);
  const blushHue = wrap(span(338, 374));
  const squish = span(0.93, 1.09);
  const size = span(0.92, 1.08);

  return {
    seed, coat: colour(coat), second: colour(second), pattern, patternSeed,
    eyeGap: round(eyeGap), eyeSize: round(eyeSize), eyeColour: colour(eyeColour),
    ear, earSize: round(earSize), tail, blush: round(blush), blushHue: round(blushHue, 1),
    squish: round(squish), size: round(size),
  };
}

/** A few plain words for a look, for the gallery. */
export function describeLook(look) {
  const names = [[15, 'rose'], [45, 'peach'], [70, 'butter'], [160, 'mint'], [200, 'aqua'], [250, 'sky'], [290, 'lilac'], [335, 'pink'], [361, 'rose']];
  let tone = names.find(([limit]) => look.coat.h < limit)[1];
  if (look.coat.s < 0.25) tone = look.coat.l > 0.74 ? 'pearl' : 'ash';
  else if (look.coat.l < 0.69 && look.coat.h > 10 && look.coat.h < 40) tone = 'cocoa';
  else if (look.coat.l > 0.82 && look.coat.h > 20 && look.coat.h < 55) tone = 'cream';
  const coat = { plain: 'plain coat', belly: 'belly patch', spots: 'spots', stripes: 'stripes', socks: 'socks', mask: 'mask' }[look.pattern];
  const ear = { round: 'round ears', pointed: 'pointed ears', long: 'long ears', fold: 'folded ears' }[look.ear];
  const tail = { nub: 'nub tail', puff: 'puff tail', long: 'long tail', curl: 'curly tail' }[look.tail];
  return { tone, coat, ear, tail, text: `${tone}, ${coat}, ${ear}, ${tail}` };
}

// ---------------------------------------------------------------------------------------------------
// colour

function hslToRgb(c) {
  const h = (((c.h % 360) + 360) % 360) / 360, s = c.s, l = c.l;
  const q = l < 0.5 ? l * (1 + s) : l + s - l * s, p = 2 * l - q;
  const f = t => {
    t = ((t % 1) + 1) % 1;
    if (t < 1 / 6) return p + (q - p) * 6 * t;
    if (t < 1 / 2) return q;
    if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6;
    return p;
  };
  return [255 * f(h + 1 / 3), 255 * f(h), 255 * f(h - 1 / 3)];
}
const threeColour = c => new THREE.Color().setHSL((((c.h % 360) + 360) % 360) / 360, c.s, c.l, THREE.SRGBColorSpace);
const shade = (c, dl, ds = 0) => ({ h: c.h, s: clamp(c.s + ds, 0, 1), l: clamp(c.l + dl, 0, 1) });

// ---------------------------------------------------------------------------------------------------
// the coat: one painted texture for the head and one for the body, both wrapped around a ball.
// A pattern is a function of the direction from the ball's centre (x to Mochi's left, y up, z ahead)
// that says how much of the second colour shows there.

const unit = (x, y, z) => { const n = Math.hypot(x, y, z) || 1; return [x / n, y / n, z / n]; };
const eyeDirection = (look, side) => {
  const lat = -0.07;
  return [side * Math.sin(look.eyeGap) * Math.cos(lat), Math.sin(lat), Math.cos(look.eyeGap) * Math.cos(lat)];
};
/** 1 inside a round patch around direction c of angular radius `radius`, soft over `edge`. */
const patch = (c, radius, edge = 0.07) => {
  const inner = Math.cos(radius - edge), outer = Math.cos(radius + edge);
  return (x, y, z) => sstep(outer, inner, x * c[0] + y * c[1] + z * c[2]);
};

function headMask(look) {
  const r = mulberry32(look.patternSeed);
  const left = eyeDirection(look, 1), right = eyeDirection(look, -1);
  if (look.pattern === 'belly') return patch(unit(0, -0.55, 0.85), 0.62, 0.1);          // a light muzzle
  if (look.pattern === 'spots') {
    const spots = [];
    if (r() < 0.45) spots.push(patch(r() < 0.5 ? left : right, 0.4, 0.05));              // a patch over one eye
    const count = 2 + Math.floor(r() * 3);
    for (let i = 0; i < count; i++) {
      const a = r() * TAU, up = 0.1 + r() * 0.85;
      spots.push(patch(unit(Math.cos(a), up, Math.sin(a) * 0.9 - 0.25), 0.2 + r() * 0.2, 0.045));
    }
    return (x, y, z) => { let m = 0; for (const s of spots) m = Math.max(m, s(x, y, z)); return m; };
  }
  if (look.pattern === 'stripes') {
    const bend = (r() - 0.5) * 0.5, gap = 0.27 + r() * 0.08;
    return (x, y, z) => {
      const u = x + bend * 0.1 * Math.sin(z * 5);
      const band = Math.cos((u / gap) * TAU);
      const cheek = sstep(0.5, 0.8, Math.cos(((y + 0.12) / 0.26) * TAU)) * sstep(0.62, 0.8, Math.abs(x)) * sstep(-0.42, -0.1, -Math.abs(y + 0.12)) * (z > -0.2 ? 1 : 0);
      return Math.max(sstep(0.45, 0.8, band) * sstep(0.3, 0.52, y) * sstep(0.62, 0.42, Math.abs(x)) * sstep(-0.75, -0.3, z), cheek * 0.9);
    };
  }
  if (look.pattern === 'mask') {
    const kind = r();
    if (kind < 0.4) {                                                                    // patches around both eyes
      const a = patch(left, 0.4, 0.06), b = patch(right, 0.4, 0.06);
      return (x, y, z) => Math.max(a(x, y, z), b(x, y, z));
    }
    if (kind < 0.72) {                                                                   // a cap over the top of the head
      const wave = 3 + Math.floor(r() * 3), low = 0.2 + r() * 0.12;
      return (x, y, z) => sstep(low, low + 0.1, y + 0.05 * Math.cos(wave * Math.atan2(x, z)) - 0.1 * Math.max(0, z) * (1 - Math.abs(x)));
    }
    const wide = 0.15 + r() * 0.07, muzzle = patch(unit(0, -0.5, 0.87), 0.5, 0.09);      // a blaze down the face
    return (x, y, z) => Math.max(sstep(wide, wide * 0.55, Math.abs(x)) * (z > 0 ? 1 : sstep(-0.5, -0.1, z)) * sstep(-0.3, 0, y + 0.3), muzzle(x, y, z));
  }
  if (look.pattern === 'socks') return patch(unit(0, -0.6, 0.8), 0.42, 0.1);             // a small light chin
  return () => 0;
}

function bodyMask(look) {
  const r = mulberry32((look.patternSeed ^ 0x9E3779B9) >>> 0);
  if (look.pattern === 'belly') return patch(unit(0, -0.25, 1), 0.98, 0.12);
  if (look.pattern === 'spots') {
    const spots = [], count = 4 + Math.floor(r() * 4);
    for (let i = 0; i < count; i++) {
      const a = r() * TAU, up = -0.15 + r() * 1.1;
      spots.push(patch(unit(Math.cos(a), up, Math.sin(a)), 0.2 + r() * 0.24, 0.05));
    }
    return (x, y, z) => { let m = 0; for (const s of spots) m = Math.max(m, s(x, y, z)); return m; };
  }
  if (look.pattern === 'stripes') {
    const phase = r() * TAU, bend = 0.4 + r() * 0.5, pace = 9.5 + r() * 3;
    return (x, y, z) => sstep(0.3, 0.7, Math.sin(z * pace + bend * Math.sin(x * 4 + phase))) * sstep(-0.28, 0.22, y) * sstep(0.98, 0.8, z);
  }
  if (look.pattern === 'socks') return patch(unit(0, 0.25, 0.97), 0.46, 0.1);            // a bib
  if (look.pattern === 'mask') {
    r();
    const saddle = patch(unit(0, 0.85, -0.5), 0.7, 0.1);
    return (x, y, z) => saddle(x, y, z) * 0.9;
  }
  return () => 0;
}

function coatTexture(look, part) {
  const W = 384, H = 192;
  const canvas = document.createElement('canvas');
  canvas.width = W; canvas.height = H;
  const ctx = canvas.getContext('2d');
  const image = ctx.createImageData(W, H), data = image.data;
  const base = hslToRgb(look.coat), second = hslToRgb(look.second);
  const belly = hslToRgb(shade(look.coat, 0.07, -0.04));
  const mask = part === 'head' ? headMask(look) : bodyMask(look);
  const blush = hslToRgb({ h: look.blushHue, s: 0.9, l: 0.76 });
  const cheeks = part === 'head' ? [1, -1].map(side => {
    const lon = side * (look.eyeGap + 0.27), lat = -0.4;
    return patch([Math.sin(lon) * Math.cos(lat), Math.sin(lat), Math.cos(lon) * Math.cos(lat)], 0.17, 0.12);
  }) : null;
  for (let j = 0; j < H; j++) {
    const theta = (Math.PI * (j + 0.5)) / H, st = Math.sin(theta), y = Math.cos(theta);
    for (let i = 0; i < W; i++) {
      const phi = (TAU * (i + 0.5)) / W, x = -Math.cos(phi) * st, z = Math.sin(phi) * st;
      const m = mask(x, y, z);
      const under = part === 'body' ? sstep(0.1, -0.7, y) * 0.8 : sstep(-0.2, -0.9, y) * 0.5;   // a lighter underside
      const lit = 1 + 0.035 * y - 0.03 * Math.max(0, -z);
      const at = 4 * (j * W + i);
      for (let k = 0; k < 3; k++) {
        let v = mix(mix(base[k], belly[k], under), second[k], m) * lit;
        if (cheeks) v = mix(v, blush[k], look.blush * 0.7 * Math.max(cheeks[0](x, y, z), cheeks[1](x, y, z)));
        data[at + k] = v;
      }
      data[at + 3] = 255;
    }
  }
  ctx.putImageData(image, 0, 0);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.wrapS = THREE.RepeatWrapping;
  texture.anisotropy = 4;
  return texture;
}

function eyeTexture(look) {
  const canvas = document.createElement('canvas');
  canvas.width = 8; canvas.height = 64;
  const ctx = canvas.getContext('2d');
  const g = ctx.createLinearGradient(0, 0, 0, 64);
  const iris = look.eyeColour;
  g.addColorStop(0, `hsl(${iris.h} ${Math.round(iris.s * 50)}% 8%)`);
  g.addColorStop(0.5, `hsl(${iris.h} ${Math.round(iris.s * 60)}% 10%)`);
  g.addColorStop(0.78, `hsl(${iris.h} ${Math.round(iris.s * 90)}% ${Math.round(iris.l * 55)}%)`);
  g.addColorStop(1, `hsl(${iris.h} ${Math.round(iris.s * 95)}% ${Math.round(iris.l * 95)}%)`);
  ctx.fillStyle = g; ctx.fillRect(0, 0, 8, 64);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  return texture;
}

// ---------------------------------------------------------------------------------------------------
// the body

const Z = new THREE.Vector3(0, 0, 1), Y = new THREE.Vector3(0, 1, 0);
const BALL = new THREE.SphereGeometry(1, 40, 28);
const SMALL_BALL = new THREE.SphereGeometry(1, 20, 14);

/** Where direction d leaves an ellipsoid of the given radii, and the outward normal there. */
function onEllipsoid(radii, d) {
  const point = new THREE.Vector3(radii.x * d[0], radii.y * d[1], radii.z * d[2]);
  const normal = new THREE.Vector3(d[0] / radii.x, d[1] / radii.y, d[2] / radii.z).normalize();
  return { point, normal };
}

/**
 * The three.js object of a Mochi. `userData.rig` holds the parts animateMochi moves, `userData.look`
 * the look it was built from. Options: shadows (default true).
 */
export function buildMochi(look, options = {}) {
  const shadows = options.shadows !== false;
  const coatSoft = threeColour(shade(look.coat, 0.1));
  const fur = map => new THREE.MeshPhysicalMaterial({
    map, roughness: 0.88, metalness: 0, sheen: 0.45, sheenRoughness: 0.5, sheenColor: coatSoft,
  });
  const flat = c => new THREE.MeshStandardMaterial({ color: threeColour(c), roughness: 0.82 });
  const mesh = (geometry, material, cast = true) => {
    const m = new THREE.Mesh(geometry, material);
    m.castShadow = shadows && cast; m.receiveShadow = shadows;
    return m;
  };

  const root = new THREE.Group();
  root.name = 'mochi';
  const base = new THREE.Group();                         // origin on the floor under the body
  base.position.y = -BODY.radius;
  base.scale.setScalar(look.size);
  root.add(base);
  const squash = new THREE.Group();                       // squash and stretch, from the floor up
  base.add(squash);

  // body
  const s = look.squish;
  const bodyRadii = new THREE.Vector3(0.108 * s, 0.079 / Math.sqrt(s), 0.118 * (0.55 + 0.45 * s));
  const body = new THREE.Group();
  body.position.set(0, bodyRadii.y + 0.004, -0.012);
  squash.add(body);
  const bodyMesh = mesh(BALL, fur(coatTexture(look, 'body')));
  bodyMesh.scale.copy(bodyRadii);
  body.add(bodyMesh);

  // paws
  const pawColour = look.pattern === 'socks' ? look.second : shade(look.coat, -0.05, 0.02);
  const pawMaterial = flat(pawColour);
  const paws = [];
  for (const [x, z, front] of [[0.052, 0.082, 1], [-0.052, 0.082, 1], [0.066, -0.066, 0], [-0.066, -0.066, 0]]) {
    const paw = mesh(SMALL_BALL, pawMaterial);
    paw.scale.set(0.028, 0.019, front ? 0.036 : 0.034);
    paw.position.set(x * s, 0.019, z);
    paw.userData.rest = paw.position.clone();
    squash.add(paw);
    paws.push(paw);
  }

  // tail
  const tailPivot = new THREE.Group();
  tailPivot.position.set(0, -0.008, -bodyRadii.z * 0.9);
  body.add(tailPivot);
  const tipColour = (look.pattern === 'socks' || look.pattern === 'mask') ? look.second : shade(look.coat, 0.05);
  if (look.tail === 'nub' || look.tail === 'puff') {
    const big = look.tail === 'puff';
    const ball = mesh(SMALL_BALL, flat(big ? shade(look.second, 0, 0) : shade(look.coat, -0.02)));
    ball.scale.setScalar(big ? 0.043 : 0.026);
    ball.position.set(0, big ? 0.012 : 0.004, big ? -0.02 : -0.008);
    tailPivot.add(ball);
  } else {
    const points = [];
    if (look.tail === 'long') {
      for (const [y, z] of [[0, 0], [0.012, -0.05], [0.055, -0.088], [0.11, -0.085], [0.145, -0.058]]) points.push(new THREE.Vector3(0, y, z));
    } else {
      for (let i = 0; i <= 14; i++) {
        const t = i / 14, a = t * 1.75 * Math.PI, rad = 0.036 * (1 - 0.5 * t);
        points.push(new THREE.Vector3(0.012 * t, 0.036 - rad * Math.cos(a), -0.012 - rad * Math.sin(a)));
      }
    }
    const curve = new THREE.CatmullRomCurve3(points);
    const tube = mesh(new THREE.TubeGeometry(curve, 28, look.tail === 'long' ? 0.0125 : 0.011, 10), flat(shade(look.coat, -0.02)));
    tailPivot.add(tube);
    const tip = mesh(SMALL_BALL, flat(tipColour));
    tip.scale.setScalar(look.tail === 'long' ? 0.0165 : 0.013);
    tip.position.copy(points[points.length - 1]);
    tailPivot.add(tip);
    const root0 = mesh(SMALL_BALL, flat(shade(look.coat, -0.02)));
    root0.scale.setScalar(look.tail === 'long' ? 0.0125 : 0.011);
    tailPivot.add(root0);
  }

  // head
  const headRadii = new THREE.Vector3(0.113, 0.097, 0.104);
  const head = new THREE.Group();
  const headRest = new THREE.Vector3(0, bodyRadii.y * 1.52 + 0.036, 0.034);
  head.position.copy(headRest);
  squash.add(head);
  const headMesh = mesh(BALL, fur(coatTexture(look, 'head')));
  headMesh.scale.copy(headRadii);
  head.add(headMesh);

  // eyes
  const eyeMap = eyeTexture(look);
  const eyeMaterial = new THREE.MeshBasicMaterial({ map: eyeMap });
  const glint = new THREE.MeshBasicMaterial({ color: 0xffffff });
  const eyes = [];
  const eyeR = 0.0265 * look.eyeSize;
  for (const side of [1, -1]) {
    const { point, normal } = onEllipsoid(headRadii, eyeDirection(look, side));
    const holder = new THREE.Group();
    holder.position.copy(point).addScaledVector(normal, -eyeR * 0.2);
    holder.quaternion.setFromUnitVectors(Z, normal);
    const eye = new THREE.Mesh(SMALL_BALL, eyeMaterial);
    eye.scale.set(eyeR, eyeR * 1.14, eyeR * 0.5);
    holder.add(eye);
    for (const [gx, gy, gr] of [[0.34, 0.4, 0.27], [-0.3, -0.26, 0.13]]) {
      const dot = new THREE.Mesh(SMALL_BALL, glint);
      dot.scale.set(gr, gr / 1.14, gr * 0.6);
      dot.position.set(gx - side * 0.1, gy, 0.86);
      eye.add(dot);
    }
    head.add(holder);
    eyes.push(eye);
  }

  // nose and mouth
  const dark = new THREE.MeshBasicMaterial({ color: 0x3a2430 });
  const face = new THREE.Group();
  {
    const { point, normal } = onEllipsoid(headRadii, unit(0, -0.3, 0.95));
    face.position.copy(point);
    face.quaternion.setFromUnitVectors(Z, normal);
  }
  head.add(face);
  const nose = new THREE.Mesh(SMALL_BALL, new THREE.MeshBasicMaterial({ color: threeColour({ h: look.blushHue, s: 0.45, l: 0.42 }) }));
  nose.scale.set(0.0085, 0.006, 0.005);
  nose.position.set(0, 0.012, 0.001);
  face.add(nose);
  const smile = new THREE.Group();
  for (const side of [1, -1]) {
    const arc = new THREE.Mesh(new THREE.TorusGeometry(0.0092, 0.0023, 6, 14, Math.PI), dark);
    arc.rotation.z = Math.PI;
    arc.position.set(side * 0.0092, 0.004, 0.0015);
    smile.add(arc);
  }
  face.add(smile);
  const cavity = new THREE.Mesh(SMALL_BALL, new THREE.MeshBasicMaterial({ color: 0x6b2338 }));
  cavity.position.set(0, -0.006, 0.001);
  cavity.scale.set(0.012, 0.001, 0.004);
  face.add(cavity);

  // ears
  const E = look.earSize;
  const liningColour = look.pattern === 'socks' || look.pattern === 'mask' ? look.second : { h: look.blushHue, s: 0.6, l: 0.82 };
  const earOuter = flat(look.pattern === 'mask' ? shade(look.second, 0) : shade(look.coat, -0.03));
  const earInner = flat(liningColour);
  const ears = [];
  for (const side of [1, -1]) {
    const spread = look.ear === 'long' ? 0.36 : look.ear === 'fold' ? 0.92 : 0.62;
    const { point, normal } = onEllipsoid(headRadii, unit(side * Math.sin(spread), Math.cos(spread), -0.12));
    const seat = new THREE.Group();                         // +y out of the head, +z ahead
    seat.position.copy(point).addScaledVector(normal, -0.008);
    seat.quaternion.setFromUnitVectors(Y, normal);
    const pivot = new THREE.Group();
    seat.add(pivot);
    let outer, inner;
    if (look.ear === 'round') {
      outer = mesh(SMALL_BALL, earOuter); outer.scale.set(0.036 * E, 0.036 * E, 0.017 * E); outer.position.y = 0.016 * E;
      inner = mesh(SMALL_BALL, earInner, false); inner.scale.set(0.022 * E, 0.022 * E, 0.008 * E); inner.position.set(0, 0.016 * E, 0.012 * E);
    } else if (look.ear === 'pointed') {
      outer = mesh(new THREE.ConeGeometry(0.038 * E, 0.078 * E, 24), earOuter); outer.scale.z = 0.55; outer.position.y = 0.028 * E;
      inner = mesh(new THREE.ConeGeometry(0.023 * E, 0.05 * E, 20), earInner, false); inner.scale.z = 0.4; inner.position.set(0, 0.022 * E, 0.011 * E);
    } else if (look.ear === 'long') {
      outer = mesh(SMALL_BALL, earOuter); outer.scale.set(0.023 * E, 0.074 * E, 0.014 * E); outer.position.y = 0.062 * E;
      inner = mesh(SMALL_BALL, earInner, false); inner.scale.set(0.012 * E, 0.054 * E, 0.007 * E); inner.position.set(0, 0.062 * E, 0.009 * E);
    } else {
      outer = mesh(SMALL_BALL, earOuter); outer.scale.set(0.029 * E, 0.046 * E, 0.015 * E); outer.position.y = 0.036 * E;
      inner = mesh(SMALL_BALL, earInner, false); inner.scale.set(0.017 * E, 0.031 * E, 0.007 * E); inner.position.set(0, 0.036 * E, 0.0105 * E);
    }
    pivot.add(outer, inner);
    head.add(seat);
    ears.push({ pivot, side, rest: look.ear === 'fold' ? 1.3 : look.ear === 'long' ? -0.1 : 0.0 });
  }

  // the pulse of a voice: three rings that leave the mouth while `speaking` holds
  const rings = [];
  const ringHolder = new THREE.Group();
  ringHolder.position.set(0, -0.028, headRadii.z + 0.01);
  head.add(ringHolder);
  for (let i = 0; i < 3; i++) {
    const ring = new THREE.Mesh(new THREE.TorusGeometry(0.03, 0.0035, 6, 28),
      new THREE.MeshBasicMaterial({ color: 0xffffff, transparent: true, opacity: 0, depthWrite: false }));
    ring.visible = false;
    ringHolder.add(ring);
    rings.push(ring);
  }

  root.userData.look = look;
  root.userData.rig = {
    base, squash, body, bodyMesh, bodyRadii, paws, tailPivot, head, headRest, headRadii, eyes, eyeR, smile, cavity, ears, rings,
    state: {
      head: 0, lying: 0, air: 0, speak: 0, open: 1, sq: 0, sqV: 0, breath: Math.random() * TAU, walk: 0, wag: Math.random() * TAU,
      blinkIn: 1.5 + Math.random() * 3, blink: 0, perk: 0, startle: 0, droop: 0, back: 0, mouth: 0, ring: 0, time: 0,
      joy: 0, gloom: 0, wary: 0, fond: 0, cower: 0, purr: 0, glee: 0, tilt: 0, nod: 0, toward: 0,
    },
  };
  return root;
}

/**
 * One event as a one-time impulse on the rig. From the scene: hop (stretch), land (squash by speed v),
 * hit (flinch), perk (the ears at a sound heard), stroke (the eyes close and the head rises into the
 * hand), treat (a wiggle). From the mind: fright (a crouch with the ears flat), known (the head tilts at
 * a word that shows something), bound (a nod as a treat ties what was done to a word), named (the head
 * tilts as a word comes to mean a thing).
 */
export function kickMochi(mochi, what, v = 1) {
  const s = mochi.userData.rig.state;
  if (what === 'hop') s.sqV += 2.6;
  else if (what === 'land') s.sqV -= 2.2 + 1.6 * clamp(v, 0, 2);
  else if (what === 'hit') { s.startle = 1; s.cower = Math.max(s.cower, 0.7); s.sqV -= 1.5; }
  else if (what === 'perk') s.perk = 1;
  else if (what === 'fright') { s.startle = 1; s.cower = 1; s.sqV -= 1.2; }
  else if (what === 'stroke') s.purr = 1;
  else if (what === 'treat') { s.glee = 1; s.sqV += 1.4; }
  else if (what === 'known' || what === 'named') { s.perk = 1; s.tilt = (what === 'named') === (s.tilt >= 0) ? -1 : 1; }
  else if (what === 'bound') { s.perk = 1; s.nod = 1; }
}

/**
 * Draw the scene's pose channels on the rig.
 *   pose.head      head turn, radians to the left
 *   pose.mouth     0 empty, 1 holding, 2 biting
 *   pose.lying, pose.air, pose.speaking   0 to 1
 *   pose.needs     [hunger, tiredness, boredom, loneliness, pain], each 0 to 1
 *   pose.asleep    true between the events slept and woke
 *   pose.speed     speed over the floor in m/s (from the scene's positions)
 *   pose.calm      true for prefers-reduced-motion: no bounce, no wag, no blink
 *   pose.mood      the mind's mood, 0 to 1 (0.5 when the page has none)
 *   pose.trust     the mind's trust in the hand, 0 to 1 (0.5 when the page has none)
 *   pose.hand      the hand in the room: { near: 1 at the body down to 0 a good metre off,
 *                  bearing: radians to the left of the heading }, or null with no hand
 *
 * Mood shows in the tail, the ears, the mouth and the step. Trust shows where the hand is near: a
 * low trust crouches and leans away with the ears flat, a high trust leans to the hand.
 */
export function animateMochi(mochi, pose, dt) {
  const rig = mochi.userData.rig, s = rig.state;
  dt = clamp(dt, 0, 0.1);
  s.time += dt;
  const ease = (from, to, rate) => from + (to - from) * (1 - Math.exp(-rate * dt));
  const needs = pose.needs || [0, 0, 0, 0, 0];
  const hunger = clamp(needs[0] || 0, 0, 1), tired = clamp(needs[1] || 0, 0, 1), bored = clamp(needs[2] || 0, 0, 1);
  const lonely = clamp(needs[3] || 0, 0, 1), pain = clamp(needs[4] || 0, 0, 1);
  const calm = !!pose.calm, asleep = !!pose.asleep;

  s.head = ease(s.head, clamp(pose.head || 0, -BODY.headTurn, BODY.headTurn), 16);
  s.lying = ease(s.lying, pose.lying || 0, 7);
  s.air = ease(s.air, pose.air || 0, 16);
  s.speak = ease(s.speak, pose.speaking || 0, 14);
  s.perk = Math.max(0, s.perk - dt * 1.6);
  s.startle = Math.max(0, s.startle - dt * 3.5);

  // mood and trust, and the marks the events leave
  const awake = asleep ? 0 : 1;
  const mood = pose.mood == null ? 0.5 : clamp(pose.mood, 0, 1);
  const trust = pose.trust == null ? 0.5 : clamp(pose.trust, 0, 1);
  const near = pose.hand ? clamp(pose.hand.near || 0, 0, 1) : 0;
  if (pose.hand && near > 0) s.toward = pose.hand.bearing || 0;
  s.joy = ease(s.joy, awake * sstep(0.55, 0.9, mood), 2.5);
  s.gloom = ease(s.gloom, awake * sstep(0.45, 0.15, mood), 2.5);
  s.wary = ease(s.wary, awake * near * sstep(0.5, 0.15, trust), 6);
  s.fond = ease(s.fond, awake * near * sstep(0.5, 0.85, trust), 4);
  s.cower = Math.max(0, s.cower - dt * 0.9);
  s.purr = Math.max(0, s.purr - dt * 0.7);
  s.glee = Math.max(0, s.glee - dt * 0.7);
  s.nod = Math.max(0, s.nod - dt * 1.7);
  s.tilt = ease(s.tilt, 0, 1.3);
  const shrink = Math.max(s.wary, s.cower);
  const speed = clamp((pose.speed || 0) / 0.5, 0, 1.4);

  // squash and stretch: a damped spring the hop and the landing kick
  if (calm) { s.sq = 0; s.sqV = 0; } else {
    s.sqV += (-s.sq * 260 - s.sqV * 17) * dt;
    s.sq = clamp(s.sq + s.sqV * dt, -0.34, 0.3);
  }
  s.breath += dt * (asleep ? 1.5 : 2.4 + 1.2 * s.air);
  const breath = calm ? 0 : Math.sin(s.breath) * (asleep ? 0.022 : 0.013);
  const lie = s.lying;
  // a glad step bounces, a treat wiggles, a low mood and a hand it fears press the body down
  const spring = calm ? 0 : 0.05 * s.joy * Math.min(1, speed) * Math.abs(Math.sin(s.walk)) * (1 - lie) + 0.022 * s.glee * Math.sin(s.time * 19);
  const up = (1 + s.sq + breath + spring) * (1 - 0.3 * lie) * (1 + 0.06 * s.air) * (1 - 0.05 * tired * (1 - lie))
    * (1 - (0.06 * s.gloom + 0.13 * shrink) * (1 - lie));
  const out = (1 - 0.5 * s.sq - 0.5 * breath - 0.4 * spring) * (1 + 0.13 * lie) * (1 - 0.03 * s.air) * (1 + 0.05 * shrink * (1 - lie));
  rig.squash.scale.set(out, up, out);
  const ache = pain > 0.55 && !calm ? Math.sin(s.time * 55) * 0.0018 * (pain - 0.55) / 0.45 : 0;
  const tremble = s.wary > 0.5 && !calm ? Math.sin(s.time * 47) * 0.0014 * (s.wary - 0.5) * 2 : 0;
  rig.squash.position.x = ache + tremble + (s.startle > 0 && !calm ? Math.sin(s.time * 70) * 0.004 * s.startle : 0);
  // the lean: to a hand it trusts, away from a hand it fears (the body turns about its floor point)
  const lean = (0.08 * s.fond - 0.17 * shrink) * (1 - lie) * (1 - s.air);
  rig.squash.rotation.set(lean * Math.cos(s.toward), 0, -lean * Math.sin(s.toward));

  // head: the turn the scene gives, lower when tired, lying or low, a small nod with the voice
  const nod = calm ? 0 : Math.sin(s.time * 11) * 0.05 * s.speak + Math.sin(s.time * 13) * 0.11 * s.nod;
  const sway = calm ? 0 : Math.sin(s.time * 3.1) * 0.06 * s.purr;
  rig.head.rotation.set(0.13 * tired * (1 - lie) + 0.1 * lie + (asleep ? 0.12 : 0) + 0.1 * lonely * (1 - lie) - nod - 0.18 * s.startle
    + (0.13 * s.gloom - 0.05 * s.joy + 0.07 * s.wary) * (1 - lie) - 0.09 * s.purr,
    s.head, -0.14 * s.head + 0.34 * s.tilt + sway);
  rig.head.position.set(rig.headRest.x, rig.headRest.y - 0.012 * tired * (1 - lie) - 0.006 * lie - 0.008 * s.gloom * (1 - lie) + 0.004 * s.purr,
    rig.headRest.z + 0.026 * lie - 0.012 * shrink * (1 - lie));

  // eyes: lids from tiredness, shut asleep, a blink, a squint in pain
  s.blinkIn -= dt;
  if (s.blinkIn <= 0) { s.blink = 0.13; s.blinkIn = 2.2 + Math.random() * 4; }
  s.blink = Math.max(0, s.blink - dt);
  let open = (1 - 0.5 * sstep(0.35, 1, tired)) * (1 - 0.24 * s.gloom) * (1 - 0.14 * s.fond);
  if (pain > 0.4) open = Math.min(open, 1 - 0.75 * sstep(0.4, 0.9, pain));
  if (s.purr > 0) open = Math.min(open, 1 - 0.7 * sstep(0, 0.6, s.purr));
  if (asleep) open = 0.1;
  if (s.blink > 0 && !calm) open = Math.min(open, 0.1);
  open = Math.max(open, 0.1) + 0.22 * s.startle + 0.1 * s.perk * awake + 0.17 * shrink * awake + 0.05 * s.joy;
  s.open = ease(s.open, open, 30);
  for (const eye of rig.eyes) eye.scale.y = rig.eyeR * 1.14 * clamp(s.open, 0.1, 1.25);

  // ears: droop with tiredness, loneliness and a low mood, lie back with pain, hunger, a flight and a
  // hand it fears, prick at a sound
  s.droop = ease(s.droop, clamp(0.85 * tired + 0.45 * lonely + (asleep ? 0.3 : 0) + 0.25 * lie - 0.5 * s.perk - 0.3 * s.startle
    + 0.5 * s.gloom - 0.15 * s.joy, -0.4, 1.2), 9);
  s.back = ease(s.back, clamp(0.9 * pain + 0.3 * hunger + 0.55 * s.air - 0.3 * s.perk + 0.85 * shrink, -0.3, 1.1), 10);
  for (const ear of rig.ears) {
    const twitch = calm ? 0 : Math.sin(s.time * 2.1 + ear.side) * 0.03 + Math.sin(s.time * 31) * 0.22 * s.nod;
    ear.pivot.rotation.set(-0.75 * s.back, 0, -ear.side * (ear.rest + 0.8 * s.droop + twitch));
  }

  // tail: wags with the mood and at a hand it trusts, less with boredom and tiredness, hangs with
  // loneliness and a low mood, holds low and nearly still before a hand it fears
  const lively = clamp((1 - 0.75 * bored) * (1 - 0.6 * tired) * (1 - 0.7 * lie)
    * (0.75 + 0.9 * s.joy + 0.6 * s.fond + 1.2 * s.glee) * (1 - 0.6 * s.gloom) * (1 - 0.85 * shrink), 0, 2);
  s.wag += dt * (2.2 + 7 * lively);
  const wag = calm ? 0 : Math.sin(s.wag) * (0.14 + 0.5 * Math.min(lively, 1.3));
  rig.tailPivot.rotation.set(0.5 * lonely + 0.35 * tired + 0.4 * lie + 0.45 * s.gloom + 0.5 * shrink, wag, 0);

  // mouth: the small smile when empty, open around a thing it holds, chewing when biting, moving with the voice
  let gape = 0;
  if (pose.mouth === 1) gape = 0.55;
  else if (pose.mouth === 2) gape = calm ? 0.8 : 0.35 + 0.65 * Math.abs(Math.sin(s.time * 15));
  if (s.speak > 0.05) gape = Math.max(gape, s.speak * (calm ? 0.7 : 0.3 + 0.7 * Math.abs(Math.sin(s.time * 12.5))));
  s.mouth = ease(s.mouth, gape, 34);
  rig.cavity.scale.set(0.0115 + 0.003 * s.mouth, 0.0012 + 0.0125 * s.mouth, 0.004);
  rig.cavity.visible = s.mouth > 0.04;
  rig.smile.visible = s.mouth <= 0.12;
  // the mouth's corners: up and wide with a high mood, turned down with a low one, with pain and hunger
  const down = Math.max(s.gloom, 0.7 * sstep(0.4, 1, Math.max(pain, hunger * 0.7)), 0.6 * shrink);
  rig.smile.position.y = -0.004 * sstep(0.4, 1, Math.max(pain, hunger * 0.7)) - 0.002 * down;
  rig.smile.scale.set(1 + 0.22 * s.joy, mix(1, -0.8, down), 1);

  // paws: steps from the speed over the floor, tucked when lying, hanging in the air
  s.walk += dt * (6 + 16 * speed) * (speed > 0.04 ? 1 : 0);
  rig.paws.forEach((paw, i) => {
    const rest = paw.userData.rest, phase = (i === 0 || i === 3) ? 0 : Math.PI;
    const stride = calm ? 0 : Math.sin(s.walk + phase) * 0.017 * Math.min(1, speed) * (1 - lie);
    const lift = calm ? 0 : Math.max(0, Math.cos(s.walk + phase)) * 0.008 * Math.min(1, speed) * (1 - lie);
    paw.position.set(rest.x * (1 + 0.12 * lie), rest.y + lift - 0.012 * s.air, rest.z + stride + (i < 2 ? 0.014 : -0.012) * lie);
  });
  rig.body.rotation.z = calm ? 0 : Math.sin(s.walk) * 0.035 * Math.min(1, speed) * (1 - lie);

  // the voice's rings
  if (s.speak > 0.03 && !calm) {
    s.ring = (s.ring + dt * 1.7) % 1;
    rig.rings.forEach((ring, i) => {
      const t = (s.ring + i / 3) % 1;
      ring.visible = true;
      ring.scale.setScalar(0.5 + 2.4 * t);
      ring.position.z = 0.05 * t;
      ring.material.opacity = 0.85 * s.speak * (1 - t) * sstep(0, 0.15, t);
    });
  } else if (rig.rings[0].visible || (calm && s.speak > 0.03)) {
    rig.rings.forEach((ring, i) => {
      ring.visible = calm && s.speak > 0.03;
      ring.scale.setScalar(0.9 + 0.7 * i);
      ring.position.z = 0.012 * i;
      ring.material.opacity = 0.5 * s.speak * (1 - i / 3.5);
    });
  }
}

/** Free the textures and materials of a Mochi the page built. */
export function disposeMochi(mochi) {
  mochi.traverse(node => {
    if (!node.isMesh) return;
    if (node.geometry !== BALL && node.geometry !== SMALL_BALL) node.geometry.dispose();
    const material = node.material;
    if (material.map) material.map.dispose();
    material.dispose();
  });
}
