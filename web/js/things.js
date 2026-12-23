// What each kind of thing looks like. Every mesh is built here in code, coloured from the thing's look
// and sized by its scale.
//
// A model is drawn in the thing's own axes (see "Frames and places" in contract.js): y up, the front
// along +z, a ramp rising along +x. The view scales it to the thing's size in metres.

import * as THREE from '../vendor/three/three.module.js';
import { lookColour, stockLook } from './contract.js';

const TAU = Math.PI * 2;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const hsl = (c, dl = 0, ds = 1) => new THREE.Color().setHSL(c.h, clamp(c.s * ds, 0, 1), clamp(c.l + dl, 0, 1), THREE.SRGBColorSpace);
const css = (c, dl = 0, ds = 1) => `hsl(${Math.round(c.h * 360)} ${Math.round(clamp(c.s * ds, 0, 1) * 100)}% ${Math.round(clamp(c.l + dl, 0, 1) * 100)}%)`;
const matte = (color, extra = {}) => new THREE.MeshStandardMaterial({ color, roughness: 0.78, metalness: 0, ...extra });

function part(geometry, material, x = 0, y = 0, z = 0) {
  const m = new THREE.Mesh(geometry, material);
  m.position.set(x, y, z);
  m.castShadow = true; m.receiveShadow = true;
  return m;
}

/** A box with all edges rounded: a rounded rectangle pushed through with a bevel. */
export function roundedBox(w, h, d, r) {
  r = Math.min(r, w / 2 - 1e-4, h / 2 - 1e-4, d / 2 - 1e-4);
  const b = r * 0.6, iw = w - 2 * b, ih = h - 2 * b, c = Math.max(1e-4, r - b * 0.5);
  const s = new THREE.Shape();
  s.moveTo(-iw / 2 + c, -ih / 2);
  s.lineTo(iw / 2 - c, -ih / 2); s.quadraticCurveTo(iw / 2, -ih / 2, iw / 2, -ih / 2 + c);
  s.lineTo(iw / 2, ih / 2 - c); s.quadraticCurveTo(iw / 2, ih / 2, iw / 2 - c, ih / 2);
  s.lineTo(-iw / 2 + c, ih / 2); s.quadraticCurveTo(-iw / 2, ih / 2, -iw / 2, ih / 2 - c);
  s.lineTo(-iw / 2, -ih / 2 + c); s.quadraticCurveTo(-iw / 2, -ih / 2, -iw / 2 + c, -ih / 2);
  const g = new THREE.ExtrudeGeometry(s, { depth: d - 2 * b, bevelEnabled: true, bevelThickness: b, bevelSize: b, bevelSegments: 3, curveSegments: 5 });
  g.translate(0, 0, -(d - 2 * b) / 2);
  return g;
}

const SPHERE = new THREE.SphereGeometry(0.5, 28, 20);
const textures = new Map();
function ballTexture(c) {
  const key = `ball ${Math.round(c.h * 72)} ${Math.round(c.s * 12)} ${Math.round(c.l * 16)}`;
  if (textures.has(key)) return textures.get(key);
  const canvas = document.createElement('canvas');
  canvas.width = 256; canvas.height = 128;
  const g = canvas.getContext('2d');
  g.fillStyle = css(c); g.fillRect(0, 0, 256, 128);
  g.fillStyle = css(c, 0.2, 0.7); g.fillRect(0, 46, 256, 36);
  g.fillStyle = '#fffaf2'; g.fillRect(0, 42, 256, 5); g.fillRect(0, 81, 256, 5);
  g.fillStyle = css(c, -0.14);
  for (let i = 0; i < 4; i++) { g.beginPath(); g.arc(32 + i * 64, 64, 9, 0, TAU); g.fill(); }
  g.fillStyle = '#fffaf2';
  g.fillRect(0, 0, 256, 12); g.fillRect(0, 116, 256, 12);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.anisotropy = 4;
  textures.set(key, texture);
  return texture;
}

function starShape(outer, inner, points = 5) {
  const s = new THREE.Shape();
  for (let i = 0; i < points * 2; i++) {
    const a = (i / (points * 2)) * TAU + Math.PI / 2, r = i % 2 ? inner : outer;
    if (i === 0) s.moveTo(Math.cos(a) * r, Math.sin(a) * r); else s.lineTo(Math.cos(a) * r, Math.sin(a) * r);
  }
  s.closePath();
  return s;
}

// ---------------------------------------------------------------------------------------------------
// One builder per kind: (group, colour of the look, the look). A model is drawn in the thing's own
// axes in any convenient unit. What a builder returns may carry state(v), event(e, v), tick(dt, t)
// for what the thing shows, and `body`: the part of the model that fills the thing's box. Parts
// outside `body` stand out of the box (a lever's handle, a radio's aerial). With no `body` the whole
// model fills the box.

const bodyBox = (x, y0, y1, z0, z1) => new THREE.Box3(new THREE.Vector3(-x, y0, z0), new THREE.Vector3(x, y1, z1));
/** A rounded slab lying flat: w along x, d along z, h thick, its underside at y = 0. */
function slab(w, h, d, r) {
  const g = roundedBox(w, d, h, r);
  g.rotateX(-Math.PI / 2);
  g.translate(0, h / 2, 0);
  return g;
}

const builders = {
  food(g, c, look) {
    const round = look ? Number(look[4]) || 0 : 0.5;
    if (round >= 0.75) {                                       // a berry
      g.add(part(SPHERE, matte(hsl(c), { roughness: 0.45 })));
      const cap = part(new THREE.ConeGeometry(0.2, 0.14, 6), matte(new THREE.Color(0x6fae5c)), 0, 0.46, 0);
      g.add(cap);
      return { body: bodyBox(0.5, -0.5, 0.5, -0.5, 0.5) };
    }
    if (round >= 0.25) {                                       // a pellet
      const profile = [[0, 0], [0.4, 0], [0.5, 0.12], [0.5, 0.48], [0.4, 0.6], [0, 0.6]].map(p => new THREE.Vector2(p[0], p[1]));
      g.add(part(new THREE.LatheGeometry(profile, 20), matte(hsl(c, -0.03))));
      const speck = part(SPHERE, matte(hsl(c, 0.12)), 0.12, 0.6, 0.08);
      speck.scale.set(0.2, 0.05, 0.2);
      g.add(speck);
      return { body: bodyBox(0.5, 0, 0.6, -0.5, 0.5) };
    }
    const leaf = new THREE.Shape();                            // a leaf
    leaf.moveTo(-0.5, 0); leaf.quadraticCurveTo(-0.1, 0.38, 0.5, 0); leaf.quadraticCurveTo(-0.1, -0.38, -0.5, 0);
    const blade = new THREE.ExtrudeGeometry(leaf, { depth: 0.1, bevelEnabled: true, bevelThickness: 0.04, bevelSize: 0.03, bevelSegments: 2 });
    blade.rotateX(-Math.PI / 2);
    g.add(part(blade, matte(hsl(c))));
    g.add(part(new THREE.BoxGeometry(0.8, 0.03, 0.025), matte(hsl(c, 0.14, 0.7)), -0.03, 0.15, 0));
    return undefined;
  },

  bowl(g, c) {
    const outer = [[0, 0], [0.3, 0], [0.36, 0.02], [0.47, 0.12], [0.5, 0.15], [0.485, 0.16]].map(p => new THREE.Vector2(p[0], p[1]));
    const inner = [[0.485, 0.16], [0.455, 0.15], [0.43, 0.125], [0.31, 0.045], [0, 0.04]].map(p => new THREE.Vector2(p[0], p[1]));
    g.add(part(new THREE.LatheGeometry(outer, 40), matte(hsl(c))));
    g.add(part(new THREE.LatheGeometry(inner, 40), matte(hsl(c, 0.2, 0.6), { side: THREE.DoubleSide })));
    const band = part(new THREE.TorusGeometry(0.44, 0.012, 8, 40), matte(hsl(c, 0.26, 0.5)), 0, 0.09, 0);
    band.rotation.x = Math.PI / 2;
    g.add(band);
  },

  bed(g, c) {
    // a flat cushion: the mat fills the box, the quilt on it is soft and stands a little higher
    g.add(part(slab(0.6, 0.03, 0.45, 0.07), matte(hsl(c, -0.12))));
    const quilt = part(slab(0.55, 0.03, 0.4, 0.075), matte(hsl(c, 0.06, 0.8), { roughness: 0.95 }), 0, 0.018, 0);
    g.add(quilt);
    const pillow = part(SPHERE, matte(hsl(c, 0.17, 0.5), { roughness: 0.95 }), -0.17, 0.05, 0);
    pillow.scale.set(0.15, 0.03, 0.3);
    g.add(pillow);
    const button = matte(hsl(c, -0.08));
    for (const [x, z] of [[0.02, -0.09], [0.02, 0.09], [0.17, -0.09], [0.17, 0.09], [0.095, 0]]) {
      const tuft = part(SPHERE, button, x, 0.047, z);
      tuft.scale.set(0.018, 0.006, 0.018);
      g.add(tuft);
    }
    return { body: bodyBox(0.3, 0, 0.03, -0.225, 0.225) };
  },

  ball(g, c) {
    g.add(part(new THREE.SphereGeometry(0.5, 36, 24), matte(0xffffff, { map: ballTexture(c), roughness: 0.55 })));
  },

  // a ball on a string is a pom-pom: a soft core under tufts of two shades. The string is drawn apart (buildString).
  pom(g, c) {
    g.add(part(new THREE.SphereGeometry(0.4, 20, 14), matte(hsl(c, -0.06), { roughness: 1 })));
    const tuft = new THREE.SphereGeometry(0.14, 8, 6), light = matte(hsl(c, 0.08), { roughness: 1 }), dark = matte(hsl(c, -0.04), { roughness: 1 });
    const n = 42, turn = Math.PI * (3 - Math.sqrt(5));
    for (let i = 0; i < n; i++) {                              // spread evenly over the sphere
      const y = 1 - (2 * (i + 0.5)) / n, r = Math.sqrt(1 - y * y), a = i * turn;
      g.add(part(tuft, i % 3 ? light : dark, 0.36 * r * Math.cos(a), 0.36 * y, 0.36 * r * Math.sin(a)));
    }
    return { body: bodyBox(0.5, -0.5, 0.5, -0.5, 0.5) };
  },

  // the toy box's string: the pom-pom with its string and the handle above it
  string(g, c, look) {
    const act = builders.pom(g, c, look);
    const cord = part(new THREE.CylinderGeometry(0.03, 0.03, 0.8, 6), matte(new THREE.Color(STRING_COLOUR)), 0, 0.9, 0);
    g.add(cord);
    const handle = buildHandle();
    handle.scale.setScalar(5);
    handle.position.set(0, 1.3, 0);
    g.add(handle);
    return act;
  },

  block(g, c) {
    g.add(part(roundedBox(1, 1, 1, 0.09), matte(hsl(c))));
    const plate = matte(hsl(c, 0.17, 0.75));
    const face = roundedBox(0.66, 0.66, 0.04, 0.018);
    for (const [rx, ry] of [[0, 0], [0, Math.PI / 2], [0, Math.PI], [0, -Math.PI / 2], [Math.PI / 2, 0], [-Math.PI / 2, 0]]) {
      const holder = new THREE.Group();
      holder.rotation.set(rx, ry, 0);
      holder.add(part(face, plate, 0, 0, 0.487));
      const dot = part(new THREE.CylinderGeometry(0.13, 0.13, 0.03, 20), matte(hsl(c, -0.1)), 0, 0, 0.5);
      dot.rotation.x = Math.PI / 2;
      holder.add(dot);
      g.add(holder);
    }
  },

  box(g, c) {
    // a lid, a back and two sides: open toward +z and toward the floor
    const t = 0.04, h = 0.6, d = 0.9, wall = matte(hsl(c)), inside = matte(hsl(c, -0.14));
    g.add(part(new THREE.BoxGeometry(1, t, d), wall, 0, h - t / 2, 0));
    g.add(part(new THREE.BoxGeometry(1, h - t, t), wall, 0, (h - t) / 2, -d / 2 + t / 2));
    g.add(part(new THREE.BoxGeometry(t, h - t, d - t), wall, -0.5 + t / 2, (h - t) / 2, t / 2));
    g.add(part(new THREE.BoxGeometry(t, h - t, d - t), wall, 0.5 - t / 2, (h - t) / 2, t / 2));
    g.add(part(new THREE.BoxGeometry(1 - 2 * t, 0.004, d - t), inside, 0, h - t - 0.003, t / 2));
    const tape = matte(hsl(c, 0.2, 0.5));
    g.add(part(new THREE.BoxGeometry(0.15, 0.01, d + 0.002), tape, 0, h + 0.004, 0));
    g.add(part(new THREE.BoxGeometry(0.15, 0.26, 0.01), tape, 0, h - 0.13, -d / 2 - 0.004));
    return { body: bodyBox(0.5, 0, h, -d / 2, d / 2) };
  },

  ramp(g, c) {
    // rises along +x
    const rise = 1 / 3, depth = 2 / 3;
    const s = new THREE.Shape();
    s.moveTo(-0.5, 0); s.lineTo(0.5, 0); s.lineTo(0.5, rise); s.lineTo(-0.5, 0.012); s.closePath();
    const wedge = new THREE.ExtrudeGeometry(s, { depth, bevelEnabled: false });
    wedge.translate(0, 0, -depth / 2);
    g.add(part(wedge, matte(hsl(c))));
    const slope = Math.atan2(rise - 0.012, 1);
    const grip = matte(hsl(c, 0.18, 0.6));
    for (let i = 0; i < 5; i++) {
      const at = -0.36 + i * 0.18;
      const bar = part(new THREE.BoxGeometry(0.035, 0.012, depth * 0.86), grip, at, 0.012 + (at + 0.5) * (rise - 0.012) + 0.005, 0);
      bar.rotation.z = slope;
      g.add(bar);
    }
    return { body: bodyBox(0.5, 0, rise, -depth / 2, depth / 2) };
  },

  bell(g, c) {
    const swing = new THREE.Group();
    swing.position.y = 0.8;
    const profile = [[0.001, 0], [0.11, -0.02], [0.2, -0.08], [0.26, -0.24], [0.31, -0.45], [0.4, -0.63], [0.5, -0.73], [0.5, -0.77], [0.46, -0.78]]
      .map(p => new THREE.Vector2(p[0], p[1]));
    const metal = matte(hsl(c), { roughness: 0.34, metalness: 0.15, side: THREE.DoubleSide });
    swing.add(part(new THREE.LatheGeometry(profile, 36), metal));
    const lip = part(new THREE.TorusGeometry(0.49, 0.03, 8, 36), matte(hsl(c, 0.12), { roughness: 0.3 }), 0, -0.76, 0);
    lip.rotation.x = Math.PI / 2;
    swing.add(lip);
    const loop = part(new THREE.TorusGeometry(0.085, 0.03, 8, 20), matte(hsl(c, -0.1), { roughness: 0.4 }), 0, 0.07, 0);
    swing.add(loop);
    const clapper = part(SPHERE, matte(hsl(c, -0.2), { roughness: 0.4 }), 0, -0.74, 0);
    clapper.scale.setScalar(0.17);
    swing.add(clapper);
    g.add(swing);
    let rung = 0;
    return {
      body: bodyBox(0.5, 0, 0.8, -0.5, 0.5),
      event(e, v) { if (e === 'rang') rung = Math.max(rung, 0.5 + 0.5 * clamp(v || 1, 0, 1)); },
      tick(dt, t) {
        if (rung <= 0.001) { swing.rotation.z = 0; return; }
        rung *= Math.exp(-dt * 2.6);
        swing.rotation.z = Math.sin(t * 17) * 0.33 * rung;
        clapper.position.x = -Math.sin(t * 17 + 0.6) * 0.2 * rung;
      },
    };
  },

  mouse(g, c) {
    // its nose points along +z
    const fur = matte(hsl(c, 0, 0.9));
    const body = part(SPHERE, fur, 0, 0.24, -0.04);
    body.scale.set(0.5, 0.46, 0.84);
    g.add(body);
    const head = part(new THREE.ConeGeometry(0.2, 0.3, 20), fur, 0, 0.19, 0.36);
    head.rotation.x = Math.PI / 2;
    g.add(head);
    const pink = matte(new THREE.Color(0xf7a8b8));
    const nose = part(SPHERE, pink, 0, 0.19, 0.52); nose.scale.setScalar(0.085); g.add(nose);
    for (const side of [-1, 1]) {
      const ear = part(SPHERE, matte(hsl(c, -0.06)), side * 0.18, 0.47, 0.14); ear.scale.set(0.24, 0.24, 0.07); g.add(ear);
      const inner = part(SPHERE, pink, side * 0.18, 0.47, 0.165); inner.scale.set(0.15, 0.15, 0.04); g.add(inner);
      const eye = part(SPHERE, new THREE.MeshBasicMaterial({ color: 0x2b1d26 }), side * 0.1, 0.3, 0.36); eye.scale.setScalar(0.06); g.add(eye);
      const wheel = part(new THREE.CylinderGeometry(0.09, 0.09, 0.05, 16), matte(new THREE.Color(0x5b4a55)), side * 0.22, 0.09, -0.14);
      wheel.rotation.z = Math.PI / 2;
      g.add(wheel);
    }
    const curve = new THREE.CatmullRomCurve3([[0, 0.14, -0.44], [0.08, 0.1, -0.6], [-0.06, 0.08, -0.74], [0.04, 0.1, -0.88]].map(p => new THREE.Vector3(...p)));
    g.add(part(new THREE.TubeGeometry(curve, 16, 0.022, 6), pink));
    // the key on its back turns while it runs
    const key = new THREE.Group();
    key.position.set(0, 0.46, -0.16);
    const brass = matte(new THREE.Color(0xe7b64a), { roughness: 0.35, metalness: 0.2 });
    key.add(part(new THREE.CylinderGeometry(0.025, 0.025, 0.2, 8), brass, 0, 0.08, 0));
    for (const side of [-1, 1]) key.add(part(new THREE.TorusGeometry(0.075, 0.024, 6, 16), brass, side * 0.085, 0.24, 0));
    g.add(key);
    let level = 0;
    return {
      body: bodyBox(0.3, 0, 0.5, -0.46, 0.54),
      state(v) { level = v; },
      tick(dt) { key.rotation.y += dt * 9 * level; },
    };
  },

  lamp(g, seen) {
    // the look's lightness says whether the lamp is lit; the lamp keeps one colour and shows it by glowing
    const c = { h: seen.h, s: seen.s, l: 0.62 };
    g.add(part(new THREE.CylinderGeometry(0.3, 0.34, 0.07, 32), matte(hsl(c, -0.1)), 0, 0.035, 0));
    g.add(part(new THREE.CylinderGeometry(0.035, 0.035, 1.78, 12), matte(hsl(c, -0.16)), 0, 0.96, 0));
    const shadeMaterial = matte(hsl(c, 0.12, 0.8), { side: THREE.DoubleSide, emissive: new THREE.Color(0xffc978), emissiveIntensity: 0 });
    g.add(part(new THREE.CylinderGeometry(0.24, 0.46, 0.52, 36, 1, true), shadeMaterial, 0, 2.04, 0));
    const trim = part(new THREE.TorusGeometry(0.46, 0.018, 6, 36), matte(hsl(c, -0.05)), 0, 1.78, 0);
    trim.rotation.x = Math.PI / 2;
    g.add(trim);
    const bulbMaterial = new THREE.MeshBasicMaterial({ color: 0xd9d2c8 });
    const bulb = new THREE.Mesh(SPHERE, bulbMaterial);
    bulb.scale.setScalar(0.26); bulb.position.y = 1.98;
    g.add(bulb);
    const off = new THREE.Color(0xd9d2c8), on = new THREE.Color(0xfff3c4);
    let shown = 0, goal = 0;
    const act = {
      lit: 0,
      body: bodyBox(0.46, 0, 2.3, -0.46, 0.46),
      state(v) { goal = v; },
      tick(dt) {
        shown += (goal - shown) * (1 - Math.exp(-dt * 14));
        act.lit = shown;
        shadeMaterial.emissiveIntensity = 0.95 * shown;
        bulbMaterial.color.copy(off).lerp(on, shown);
      },
    };
    return act;
  },

  lever(g, c) {
    // A low base that fills the box, with the handle standing on it. The spout arches over to the
    // lever's own +x side, where the room lets the food fall. Lengths here are tenths of a metre.
    const baseMat = matte(hsl(c, -0.16, 0.8)), bodyMat = matte(hsl(c));
    g.add(part(slab(1.6, 0.5, 1.2, 0.2), baseMat));
    g.add(part(slab(1.3, 0.08, 0.9, 0.14), bodyMat, 0, 0.5, 0));
    const arm = new THREE.Group();
    arm.position.set(-0.3, 0.52, 0.12);
    arm.add(part(new THREE.CylinderGeometry(0.05, 0.05, 1.0, 10), matte(new THREE.Color(0x8d8690), { roughness: 0.4 }), 0, 0.5, 0));
    const knob = part(SPHERE, matte(new THREE.Color(0xf0604a), { roughness: 0.35 }), 0, 1.05, 0);
    knob.scale.setScalar(0.3);
    arm.add(knob);
    g.add(arm);
    const run = new THREE.CatmullRomCurve3([[0.45, 0.5, -0.25], [0.45, 2.1, -0.25], [0.75, 2.75, -0.18], [1.35, 2.92, -0.05], [1.8, 2.72, 0]].map(p => new THREE.Vector3(...p)));
    g.add(part(new THREE.TubeGeometry(run, 24, 0.11, 10), bodyMat));
    const mouth = part(new THREE.CylinderGeometry(0.17, 0.13, 0.2, 14, 1, true), matte(hsl(c, -0.2), { side: THREE.DoubleSide }), 1.8, 2.64, 0);
    g.add(mouth);
    const collar = part(new THREE.CylinderGeometry(0.16, 0.16, 0.12, 14), baseMat, 0.45, 0.6, -0.25);
    g.add(collar);
    let level = 0, dip = 0;
    return {
      body: bodyBox(0.8, 0, 0.5, -0.6, 0.6),
      state(v) { level = v; },
      event(e) { if (e === 'pressed') dip = 1; },
      tick(dt) {
        dip = Math.max(0, dip - dt * 2.2);
        arm.rotation.x = -0.5 + 1.0 * Math.max(level, Math.min(1, dip * 1.6));
      },
    };
  },

  radio(g, c) {
    // its face looks along +z; the aerial and the handle stand out of the box
    g.add(part(roundedBox(1.5, 0.92, 0.56, 0.12), matte(hsl(c)), 0, 0.5, 0));
    const face = matte(hsl(c, 0.2, 0.5));
    g.add(part(roundedBox(1.3, 0.72, 0.04, 0.06), face, 0, 0.5, 0.275));
    const grille = new THREE.Group();
    grille.position.set(-0.3, 0.5, 0.3);
    const disc = part(new THREE.CylinderGeometry(0.27, 0.27, 0.03, 28), matte(new THREE.Color(0x4a3a44)));
    disc.rotation.x = Math.PI / 2;
    grille.add(disc);
    for (const r of [0.09, 0.17]) grille.add(part(new THREE.TorusGeometry(r, 0.014, 6, 24), matte(new THREE.Color(0x7c6a74)), 0, 0, 0.016));
    g.add(grille);
    const dialMaterial = matte(new THREE.Color(0xfff1d0), { emissive: new THREE.Color(0xffc45e), emissiveIntensity: 0 });
    g.add(part(new THREE.BoxGeometry(0.44, 0.2, 0.02), dialMaterial, 0.33, 0.62, 0.297));
    const needle = part(new THREE.BoxGeometry(0.02, 0.17, 0.01), new THREE.MeshBasicMaterial({ color: 0xe0503c }), 0.3, 0.62, 0.31);
    g.add(needle);
    for (const x of [0.2, 0.46]) {
      const knob = part(new THREE.CylinderGeometry(0.07, 0.07, 0.06, 14), matte(hsl(c, -0.2)), x, 0.34, 0.31);
      knob.rotation.x = Math.PI / 2;
      g.add(knob);
    }
    const aerial = part(new THREE.CylinderGeometry(0.014, 0.014, 0.75, 6), matte(new THREE.Color(0x9a929c), { roughness: 0.3 }), 0.55, 1.25, -0.12);
    aerial.rotation.z = -0.35;
    g.add(aerial);
    const tip = part(SPHERE, matte(new THREE.Color(0x9a929c)), 0.68, 1.6, -0.12); tip.scale.setScalar(0.05); g.add(tip);
    const handle = part(new THREE.TorusGeometry(0.34, 0.03, 6, 20, Math.PI), matte(hsl(c, -0.18)), -0.1, 0.94, 0);
    g.add(handle);
    let level = 0, beat = 0;
    const act = {
      playing: 0,
      body: bodyBox(0.75, 0.04, 0.96, -0.28, 0.28),
      state(v) { level = v; act.playing = v; dialMaterial.emissiveIntensity = 0.9 * v; },
      event(e) { if (e === 'sound') beat = 1; },
      tick(dt, t) {
        beat = Math.max(0, beat - dt * 1.4);
        const pulse = 1 + 0.1 * beat * Math.abs(Math.sin(t * 13));
        grille.scale.set(pulse, pulse, 1);
        needle.position.x = 0.3 + (level > 0.5 ? 0.1 * Math.sin(t * 0.9) : 0);
      },
    };
    return act;
  },

  treat(g, c) {
    // a star biscuit lying flat in the middle of its box
    const star = new THREE.ExtrudeGeometry(starShape(0.5, 0.28), { depth: 0.16, bevelEnabled: true, bevelThickness: 0.07, bevelSize: 0.05, bevelSegments: 3 });
    star.translate(0, 0, -0.08);
    const biscuit = part(star, matte(hsl(c), { roughness: 0.55 }));
    biscuit.rotation.x = -Math.PI / 2;
    g.add(biscuit);
    const dot = part(SPHERE, matte(hsl(c, 0.2, 0.7)), 0, 0.15, 0);
    dot.scale.set(0.2, 0.06, 0.2);
    g.add(dot);
    return { body: bodyBox(0.5, -0.5, 0.5, -0.5, 0.5) };
  },

  hand(g, c) {
    const mitt = part(SPHERE, matte(hsl({ h: c.h, s: c.s * 0.4, l: 0.9 })));
    mitt.scale.set(1, 0.7, 1);
    g.add(mitt);
    const thumb = part(SPHERE, mitt.material, 0.42, 0, 0.12);
    thumb.scale.setScalar(0.34);
    g.add(thumb);
    return { body: bodyBox(0.5, -0.5, 0.5, -0.5, 0.5) };
  },

  light(g) {
    g.add(part(new THREE.CylinderGeometry(0.5, 0.5, 0.1, 24), new THREE.MeshBasicMaterial({ color: 0xff8a8a })));
  },

  other(g, c, look) {
    const round = look ? Number(look[4]) || 0 : 0;
    if (round > 0.6) g.add(part(new THREE.SphereGeometry(0.5, 28, 20), matte(hsl(c))));
    else {
      g.add(part(roundedBox(1, 1, 1, 0.04 + 0.2 * round), matte(hsl(c))));
      const mark = part(new THREE.TorusGeometry(0.16, 0.035, 8, 24), matte(hsl(c, 0.2, 0.6)), 0, 0, 0.5);
      g.add(mark);
    }
  },
};

/**
 * The mesh of a thing in its own axes: a group whose `body` fills the unit box around the origin, so
 * the view only has to scale it by the thing's size. `userData.act` may carry state(v), event(e, v)
 * and tick(dt, t) for what the thing shows.
 */
export function buildThing(kind, look) {
  const c = lookColour(look);
  const inner = new THREE.Group();
  const act = (builders[kind] || builders.other)(inner, c, look) || {};
  inner.updateMatrixWorld(true);
  const box = act.body || new THREE.Box3().setFromObject(inner);
  const size = box.getSize(new THREE.Vector3()), centre = box.getCenter(new THREE.Vector3());
  const fit = new THREE.Group();
  fit.scale.set(1 / Math.max(size.x, 1e-6), 1 / Math.max(size.y, 1e-6), 1 / Math.max(size.z, 1e-6));
  const shift = new THREE.Group();
  shift.position.copy(centre).multiplyScalar(-1);
  shift.add(inner);
  fit.add(shift);
  const unit = new THREE.Group();
  unit.add(fit);
  unit.userData = { kind, act };
  return unit;
}

const STRING_COLOUR = 0xf4ead8;
const CORD = 0.0035;                       // the string's radius in metres, drawn thicker than a real one so it reads

/** The end of a string, in metres: a wooden bead where the string is tied and a short stick to hold, along its own +y. */
export function buildHandle() {
  const g = new THREE.Group();
  const wood = matte(new THREE.Color().setHSL(0.08, 0.45, 0.45, THREE.SRGBColorSpace), { roughness: 0.6 });
  g.add(part(new THREE.SphereGeometry(0.014, 12, 8), wood));
  g.add(part(new THREE.CylinderGeometry(0.006, 0.007, 0.09, 8), wood, 0, 0.052, 0));
  g.add(part(new THREE.SphereGeometry(0.009, 10, 6), wood, 0, 0.098, 0));
  return g;
}

/**
 * A string between two points, as a chain of thin segments. `userData.lay(from, to, length)` lays it from the
 * end `from` to the point `to` on the ball (THREE.Vector3s): taut when they lie `length` apart, sagging when they
 * lie closer, and never below the floor.
 */
export function buildString(segments = 14) {
  const g = new THREE.Group();
  const cord = new THREE.CylinderGeometry(CORD, CORD, 1, 5, 1, true), material = matte(new THREE.Color(STRING_COLOUR), { side: THREE.DoubleSide });
  const pieces = [];
  for (let i = 0; i < segments; i++) { const piece = part(cord, material); piece.receiveShadow = false; g.add(piece); pieces.push(piece); }
  const points = Array.from({ length: segments + 1 }, () => new THREE.Vector3());
  const up = new THREE.Vector3(0, 1, 0), way = new THREE.Vector3();
  g.userData.lay = (from, to, length) => {
    const chord = from.distanceTo(to);
    // a parabola of sag h over a chord d is d + 8 h^2 / (3 d) long
    const sag = chord > 1e-4 && length > chord ? Math.sqrt((3 * chord * (length - chord)) / 8) : 0;
    for (let i = 0; i <= segments; i++) {
      const t = i / segments;
      points[i].lerpVectors(from, to, t);
      points[i].y = Math.max(CORD, points[i].y - sag * 4 * t * (1 - t));
    }
    for (let i = 0; i < segments; i++) {
      const piece = pieces[i], a = points[i], b = points[i + 1];
      way.subVectors(b, a);
      const long = way.length();
      piece.position.addVectors(a, b).multiplyScalar(0.5);
      if (long > 1e-6) piece.quaternion.setFromUnitVectors(up, way.multiplyScalar(1 / long));
      piece.scale.set(1, Math.max(long, 1e-4), 1);
    }
  };
  return g;
}

/** The scale that draws a unit model at a size in metres (a flat thing keeps a sliver of height). */
export function sizeScale(extent, out = new THREE.Vector3()) {
  return out.set(Math.max(extent[0], 0.004), Math.max(extent[1], 0.004), Math.max(extent[2], 0.004));
}

/** The player's hand: a soft glove whose fingers point ahead. `set(down, treat)` shows a press and a held treat. */
export function buildHand() {
  const g = new THREE.Group();
  const glove = matte(new THREE.Color(0xfffaf3), { roughness: 0.7 });
  const palm = part(SPHERE, glove, 0, 0, -0.01);
  palm.scale.set(0.13, 0.055, 0.14);
  g.add(palm);
  const fingers = [];
  for (let i = 0; i < 4; i++) {
    const hinge = new THREE.Group();
    hinge.position.set(-0.045 + i * 0.03, 0.002, 0.045);
    const len = [0.07, 0.082, 0.078, 0.064][i];
    const finger = part(new THREE.CapsuleGeometry(0.0135, len, 4, 10), glove, 0, 0, len / 2);
    finger.rotation.x = Math.PI / 2;
    hinge.add(finger);
    g.add(hinge);
    fingers.push(hinge);
  }
  const thumbHinge = new THREE.Group();
  thumbHinge.position.set(0.055, 0, -0.01);
  thumbHinge.rotation.y = 0.9;
  const thumb = part(new THREE.CapsuleGeometry(0.015, 0.05, 4, 10), glove, 0, 0, 0.035);
  thumb.rotation.x = Math.PI / 2;
  thumbHinge.add(thumb);
  g.add(thumbHinge);
  const cuff = part(new THREE.CylinderGeometry(0.047, 0.052, 0.04, 20), matte(new THREE.Color(0xff8a5f)), 0, 0, -0.085);
  cuff.rotation.x = Math.PI / 2;
  cuff.scale.set(1, 1, 0.55);
  g.add(cuff);
  const treat = buildThing('treat', treatLook());
  treat.scale.setScalar(0.05);
  treat.position.set(0, -0.03, 0.1);
  treat.visible = false;
  g.add(treat);
  g.userData.treat = treat;
  let curl = 0;
  g.userData.set = (down, holdsTreat, dt) => {
    curl += ((down ? 1 : holdsTreat ? 0.55 : 0) - curl) * (1 - Math.exp(-18 * dt));
    fingers.forEach((hinge, i) => { hinge.rotation.x = curl * (0.75 + 0.06 * i); });
    thumbHinge.rotation.z = -curl * 0.5;
    treat.visible = !!holdsTreat;
  };
  return g;
}

/** The look of the treats the page draws itself (the one in the hand, the one that flies): the room's stock treat. */
export const treatLook = () => stockLook('treat');

/** The light dot on the floor: a bright core and a soft halo, both lying flat. */
export function buildLightDot() {
  const g = new THREE.Group();
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 128;
  const ctx = canvas.getContext('2d');
  const glow = ctx.createRadialGradient(64, 64, 2, 64, 64, 64);
  glow.addColorStop(0, 'rgba(255,255,255,1)'); glow.addColorStop(0.16, 'rgba(255,120,110,0.95)');
  glow.addColorStop(0.45, 'rgba(255,70,90,0.35)'); glow.addColorStop(1, 'rgba(255,70,90,0)');
  ctx.fillStyle = glow; ctx.fillRect(0, 0, 128, 128);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  const halo = new THREE.Mesh(new THREE.PlaneGeometry(0.3, 0.3),
    new THREE.MeshBasicMaterial({ map: texture, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, toneMapped: false }));
  halo.rotation.x = -Math.PI / 2;
  halo.position.y = 0.006;
  halo.renderOrder = 5;
  g.add(halo);
  g.userData.tick = t => { const s = 1 + 0.08 * Math.sin(t * 9); halo.scale.set(s, s, 1); };
  return g;
}

/** A soft round glow that lies on the floor (under a lit lamp). */
export function buildFloorGlow(radius, colour = 'rgba(255,214,140,') {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = 128;
  const ctx = canvas.getContext('2d');
  const glow = ctx.createRadialGradient(64, 64, 4, 64, 64, 64);
  glow.addColorStop(0, `${colour}0.6)`); glow.addColorStop(0.5, `${colour}0.25)`); glow.addColorStop(1, `${colour}0)`);
  ctx.fillStyle = glow; ctx.fillRect(0, 0, 128, 128);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  const mesh = new THREE.Mesh(new THREE.PlaneGeometry(radius * 2, radius * 2),
    new THREE.MeshBasicMaterial({ map: texture, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, opacity: 0, toneMapped: false }));
  mesh.rotation.x = -Math.PI / 2;
  mesh.renderOrder = 4;
  return mesh;
}

/** A faint copy of a thing for where the map believes it is: one pale see-through material over its shape. */
export function ghostMaterial(look) {
  return tintGhost(new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.3, depthWrite: false, toneMapped: false }), look);
}
/** Give a ghost the pale colour of a look. */
export function tintGhost(material, look) {
  const c = lookColour(look);
  material.color.copy(hsl({ h: c.h, s: c.s * 0.7, l: 0.5 + 0.5 * c.l }, 0));
  return material;
}
export function makeGhost(unit, material) {
  unit.traverse(node => {
    if (!node.isMesh) return;
    if (node.material.visible === false) return;
    node.material = material;
    node.castShadow = false; node.receiveShadow = false;
    node.renderOrder = 3;
  });
  return unit;
}

export function disposeThing(unit) {
  unit.traverse(node => {
    if (!node.isMesh) return;
    if (node.geometry !== SPHERE) node.geometry.dispose();
    if (node.material && !node.material.map) node.material.dispose();
  });
}
