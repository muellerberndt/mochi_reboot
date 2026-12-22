// Small pictures drawn from the same meshes the room uses: a toy for the toy box and the thought
// bubble, a Mochi's portrait for the name plate and the hatching panel. No image file is involved.

import * as THREE from '../vendor/three/three.module.js';
import { NATURAL } from './contract.js';
import { buildThing, sizeScale, disposeThing } from './things.js';
import { buildMochi, disposeMochi } from './look.js';

let stage = null;
const cache = new Map();

function setup() {
  const canvas = document.createElement('canvas');
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true, preserveDrawingBuffer: true });
  renderer.setPixelRatio(1);
  renderer.toneMapping = THREE.NeutralToneMapping;
  const scene = new THREE.Scene();
  scene.add(new THREE.HemisphereLight(0xfff8f0, 0xf0d6c2, 1.6));
  const sun = new THREE.DirectionalLight(0xfff1e0, 1.9);
  sun.position.set(0.7, 1.4, 1);
  scene.add(sun);
  const camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0.01, 50);
  stage = { canvas, renderer, scene, camera };
}

function shoot(object, size, yaw, pitch, pad, lift = 0) {
  if (!stage) setup();
  const { renderer, scene, camera, canvas } = stage;
  scene.add(object);
  object.updateMatrixWorld(true);
  const sphere = new THREE.Box3().setFromObject(object).getBoundingSphere(new THREE.Sphere());
  const r = Math.max(1e-4, sphere.radius * pad);
  camera.left = -r; camera.right = r; camera.top = r; camera.bottom = -r;
  camera.updateProjectionMatrix();
  const centre = sphere.center.clone(); centre.y += lift * r;
  camera.position.set(centre.x + 10 * Math.sin(yaw) * Math.cos(pitch), centre.y + 10 * Math.sin(pitch), centre.z + 10 * Math.cos(yaw) * Math.cos(pitch));
  camera.lookAt(centre);
  renderer.setSize(size, size, false);
  renderer.render(scene, camera);
  const url = canvas.toDataURL('image/png');
  scene.remove(object);
  return url;
}

/** A picture of a thing of a kind with a look, as a data URL. */
export function kindThumb(kind, look, size = 128) {
  const key = `${kind}|${look ? look.slice(0, 3).map(v => Math.round(v * 40)).join('.') : ''}|${size}`;
  if (cache.has(key)) return cache.get(key);
  const unit = buildThing(kind, look);
  const holder = new THREE.Group();
  holder.add(unit);
  sizeScale(NATURAL[kind] || NATURAL.other, unit.scale);
  if (unit.userData.act.state && kind === 'lamp') unit.userData.act.state(1);
  const url = shoot(holder, size, kind === 'box' ? 0.55 : 0.6, 0.5, kind === 'food' || kind === 'treat' ? 1.5 : 0.98);
  disposeThing(unit);
  cache.set(key, url);
  if (cache.size > 80) cache.delete(cache.keys().next().value);
  return url;
}

/** A portrait of the Mochi a look gives, as a data URL. */
export function portrait(look, size = 256) {
  const mochi = buildMochi(look, { shadows: false });
  const url = shoot(mochi, size, 0.42, 0.2, 0.95, 0.04);
  disposeMochi(mochi);
  return url;
}
