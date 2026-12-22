// The gallery: Mochis from consecutive seeds, side by side, to check how much one differs from the next.
// URL: ?start=1 (first seed), ?n=24 (how many), ?cols=6, ?calm=1 (no motion),
// ?pose=idle|tired|lying|speak|turn|glad|low|wary|fond (the last four draw a mood or a trust with the hand near)

import * as THREE from '../vendor/three/three.module.js';
import { lookFromSeed, buildMochi, animateMochi, describeLook } from './look.js';
import { BODY } from './contract.js';

const query = new URLSearchParams(location.search);
const start = (parseInt(query.get('start') || '1', 10) || 1) >>> 0;
const count = clampInt(query.get('n'), 24, 1, 96);
const cols = clampInt(query.get('cols'), 6, 1, 12);
const calm = query.get('calm') === '1' || matchMedia('(prefers-reduced-motion: reduce)').matches;
const poseName = query.get('pose') || 'idle';

function clampInt(text, fallback, low, high) {
  const n = parseInt(text || '', 10);
  return Number.isFinite(n) ? Math.min(high, Math.max(low, n)) : fallback;
}

const grid = document.getElementById('grid');
const canvas = document.getElementById('view');
grid.style.setProperty('--cols', String(cols));

const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true });
renderer.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFShadowMap;
renderer.toneMapping = THREE.NeutralToneMapping;
renderer.setScissorTest(true);

const scene = new THREE.Scene();
scene.add(new THREE.HemisphereLight(0xfff7ee, 0xf1d9c6, 1.5));
const sun = new THREE.DirectionalLight(0xfff1e0, 2.1);
sun.position.set(0.5, 1.1, 0.8);
sun.castShadow = true;
sun.shadow.mapSize.set(512, 512);
sun.shadow.radius = 5;
sun.shadow.bias = -0.0015;
sun.shadow.normalBias = 0.006;
Object.assign(sun.shadow.camera, { left: -0.4, right: 0.4, top: 0.4, bottom: -0.4, near: 0.2, far: 3 });
scene.add(sun);

const ground = new THREE.Mesh(new THREE.CircleGeometry(0.3, 48), new THREE.ShadowMaterial({ opacity: 0.2 }));
ground.rotation.x = -Math.PI / 2;
ground.position.y = -BODY.radius;
ground.receiveShadow = true;
scene.add(ground);

const camera = new THREE.PerspectiveCamera(24, 1, 0.1, 10);
camera.position.set(0.0, 0.2, 1.02);
camera.lookAt(0, 0.012, 0);

const cells = [];
for (let i = 0; i < count; i++) {
  const seed = (start + i) >>> 0;
  const look = lookFromSeed(seed);
  const mochi = buildMochi(look);
  mochi.rotation.y = 0.42;
  mochi.visible = false;
  scene.add(mochi);
  const cell = document.createElement('figure');
  cell.className = 'cell';
  const words = describeLook(look);
  cell.innerHTML = `<div class="stage"></div><figcaption><b>seed ${seed}</b><span>${words.text}</span></figcaption>`;
  cell.title = JSON.stringify(look, null, 1);
  grid.appendChild(cell);
  cells.push({ mochi, stage: cell.firstChild, phase: i * 0.7 });
}

function poseAt(t, phase) {
  const pose = { head: 0, mouth: 0, lying: 0, air: 0, speaking: 0, needs: [0, 0, 0, 0, 0], asleep: false, speed: 0, calm };
  if (calm) return pose;
  if (poseName === 'tired') pose.needs = [0, 0.9, 0.5, 0.4, 0];
  else if (poseName === 'lying') { pose.lying = 1; pose.asleep = true; pose.needs = [0, 0.7, 0, 0, 0]; }
  else if (poseName === 'speak') pose.speaking = 1;
  else if (poseName === 'turn') pose.head = Math.sin(t * 1.1 + phase) * BODY.headTurn;
  else if (poseName === 'glad') { pose.mood = 0.95; pose.speed = 0.3; }
  else if (poseName === 'low') { pose.mood = 0.08; pose.needs = [0, 0, 0.3, 0.6, 0]; }
  else if (poseName === 'wary') { pose.trust = 0.05; pose.hand = { near: 0.9, bearing: 0.3 }; }
  else if (poseName === 'fond') { pose.trust = 0.95; pose.mood = 0.8; pose.hand = { near: 0.9, bearing: 0.3 }; }
  else pose.head = Math.sin(t * 0.5 + phase) * 0.35;
  return pose;
}

function resize() {
  const box = grid.getBoundingClientRect();
  renderer.setSize(Math.max(1, Math.round(box.width)), Math.max(1, Math.round(box.height)), false);
  canvas.style.width = `${Math.round(box.width)}px`;
  canvas.style.height = `${Math.round(box.height)}px`;
}
new ResizeObserver(resize).observe(grid);
resize();

let last = performance.now();
function frame(now) {
  const dt = Math.min(0.1, (now - last) / 1000);
  last = now;
  const box = grid.getBoundingClientRect();
  renderer.setScissorTest(false);
  renderer.clear();
  renderer.setScissorTest(true);
  for (const cell of cells) {
    const r = cell.stage.getBoundingClientRect();
    if (r.bottom < 0 || r.top > innerHeight) continue;
    animateMochi(cell.mochi, poseAt(now / 1000, cell.phase), dt);
    const x = r.left - box.left, y = box.bottom - r.bottom;
    renderer.setViewport(x, y, r.width, r.height);
    renderer.setScissor(x, y, r.width, r.height);
    camera.aspect = r.width / r.height;
    camera.updateProjectionMatrix();
    cell.mochi.visible = true;
    renderer.render(scene, camera);
    cell.mochi.visible = false;
  }
  if (!calm || !frame.done) requestAnimationFrame(frame);
  frame.done = true;
  document.documentElement.dataset.ready = '1';
}
requestAnimationFrame(frame);
window.addEventListener('scroll', () => { if (calm) requestAnimationFrame(frame); }, { passive: true });
window.addEventListener('resize', () => { if (calm) requestAnimationFrame(frame); });
