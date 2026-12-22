// The room as a cutaway dollhouse: the floor, the two back walls, the light and the fixed camera.
// Contract axes: x to the right, y up, z toward the viewer; the floor is y = 0, x in [0, 4], z in [0, 3.2].

import * as THREE from '../vendor/three/three.module.js';
import { ROOM } from './contract.js';
import { mulberry32 } from './look.js';

const WALL = 0.12, SLAB = 0.14;
const AZIMUTH = (13 * Math.PI) / 180;      // the camera stands this far to the right of straight ahead
const ELEVATION = (29 * Math.PI) / 180;    // and looks down at this angle
const TARGET = new THREE.Vector3(ROOM.w / 2 - 0.05, 0.3, ROOM.d / 2 - 0.1);
const EDGE = 36;                            // pixels of page the closer look may show beyond the room
const LEANS = [[0, 0], [-1, -1], [-1, 1], [1, -1], [1, 1]];   // the camera at rest and at the four ends of its lean toward the pointer
export const MAX_ZOOM = 2.6;                // the closest look: the picture this many times larger

function canvasTexture(w, h, draw, repeat) {
  const canvas = document.createElement('canvas');
  canvas.width = w; canvas.height = h;
  draw(canvas.getContext('2d'), w, h);
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = THREE.SRGBColorSpace;
  texture.anisotropy = 8;
  if (repeat) { texture.wrapS = texture.wrapT = THREE.RepeatWrapping; texture.repeat.set(repeat[0], repeat[1]); }
  return texture;
}

function floorTexture() {
  return canvasTexture(1280, 1024, (g, w, h) => {
    const r = mulberry32(7);
    g.fillStyle = '#ecd2ab'; g.fillRect(0, 0, w, h);
    const rows = 16, rowH = h / rows;
    for (let j = 0; j < rows; j++) {
      let x = -r() * 260;
      while (x < w) {
        const len = 220 + r() * 240, tone = 82 + r() * 6, warm = 34 + r() * 5;
        g.fillStyle = `hsl(${warm} 56% ${tone - 4}%)`;
        g.fillRect(x, j * rowH, len, rowH);
        g.strokeStyle = 'rgba(150, 104, 62, 0.07)'; g.lineWidth = 1;
        for (let k = 0; k < 3; k++) {
          const y = j * rowH + 8 + r() * (rowH - 16);
          g.beginPath(); g.moveTo(x + 6, y); g.bezierCurveTo(x + len * 0.3, y + 3 - r() * 6, x + len * 0.7, y + 3 - r() * 6, x + len - 6, y); g.stroke();
        }
        g.fillStyle = 'rgba(132, 88, 52, 0.22)'; g.fillRect(x + len - 1.5, j * rowH, 1.5, rowH);
        x += len;
      }
      g.fillStyle = 'rgba(132, 88, 52, 0.2)'; g.fillRect(0, j * rowH, w, 1.5);
    }
  });
}

function rugTexture() {
  return canvasTexture(512, 512, (g, w) => {
    const c = w / 2;
    g.clearRect(0, 0, w, w);
    const rings = [[1, '#f6b7a3'], [0.93, '#fff3e4'], [0.86, '#f39c8f'], [0.6, '#ffd9c4'], [0.53, '#fff3e4'], [0.46, '#f6b7a3'], [0.2, '#ffe9d6']];
    for (const [k, colour] of rings) { g.fillStyle = colour; g.beginPath(); g.arc(c, c, c * k, 0, Math.PI * 2); g.fill(); }
    g.fillStyle = '#fff3e4';
    for (let i = 0; i < 16; i++) { const a = (i / 16) * Math.PI * 2; g.beginPath(); g.arc(c + Math.cos(a) * c * 0.73, c + Math.sin(a) * c * 0.73, 9, 0, Math.PI * 2); g.fill(); }
  });
}

function wallTexture(tint) {
  return canvasTexture(1024, 512, (g, w, h) => {
    g.fillStyle = tint; g.fillRect(0, 0, w, h);
    g.fillStyle = 'rgba(255,255,255,0.16)';
    for (let j = 0; j < 9; j++) for (let i = 0; i < 32; i++) { g.beginPath(); g.arc(i * 32 + (j % 2 ? 16 : 0), 18 + j * 34, 3.2, 0, Math.PI * 2); g.fill(); }
    const rail = h * 0.64;
    g.fillStyle = '#fbf1e2'; g.fillRect(0, rail, w, h - rail);
    g.fillStyle = '#efe0cc'; g.fillRect(0, rail, w, 10);
    g.fillStyle = 'rgba(190, 160, 128, 0.25)';
    for (let i = 0; i <= 16; i++) g.fillRect(i * 64 - 1, rail + 10, 2, h - rail);
    g.fillStyle = '#efe0cc'; g.fillRect(0, h - 22, w, 22);
  });
}

function skyTexture() {
  return canvasTexture(256, 256, (g, w, h) => {
    const sky = g.createLinearGradient(0, 0, 0, h);
    sky.addColorStop(0, '#9fd3f7'); sky.addColorStop(0.7, '#d9effc'); sky.addColorStop(1, '#fff1d8');
    g.fillStyle = sky; g.fillRect(0, 0, w, h);
    g.fillStyle = 'rgba(255,255,255,0.95)';
    for (const [x, y, s] of [[70, 80, 1], [176, 136, 0.8]]) {
      for (const [dx, dy, r] of [[0, 0, 24], [26, 6, 19], [-26, 7, 17], [8, -13, 17]]) { g.beginPath(); g.arc(x + dx * s, y + dy * s, r * s, 0, Math.PI * 2); g.fill(); }
    }
    g.fillStyle = '#ffe48a'; g.beginPath(); g.arc(212, 46, 20, 0, Math.PI * 2); g.fill();
  });
}

function pictureTexture() {
  return canvasTexture(256, 200, (g, w, h) => {
    g.fillStyle = '#fff6e8'; g.fillRect(0, 0, w, h);
    g.fillStyle = '#bfe3d2'; g.beginPath(); g.moveTo(0, h); g.lineTo(70, 86); g.lineTo(140, h); g.fill();
    g.fillStyle = '#f7b7a3'; g.beginPath(); g.moveTo(80, h); g.lineTo(170, 60); g.lineTo(256, h); g.fill();
    g.fillStyle = '#ffd36e'; g.beginPath(); g.arc(62, 52, 22, 0, Math.PI * 2); g.fill();
  });
}

function softTexture(stops) {
  return canvasTexture(256, 256, (g, w) => {
    const glow = g.createRadialGradient(w / 2, w / 2, 0, w / 2, w / 2, w / 2);
    for (const [at, colour] of stops) glow.addColorStop(at, colour);
    g.fillStyle = glow; g.fillRect(0, 0, w, w);
  });
}

export class Room {
  constructor(canvas) {
    this.canvas = canvas;
    this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'high-performance' });
    this.renderer.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
    this.renderer.shadowMap.enabled = true;
    this.renderer.shadowMap.type = THREE.PCFShadowMap;
    this.renderer.toneMapping = THREE.NeutralToneMapping;
    this.renderer.toneMappingExposure = 1.02;
    this.scene = new THREE.Scene();
    this.camera = new THREE.PerspectiveCamera(25, 1, 0.5, 60);
    this.raycaster = new THREE.Raycaster();
    this.floorPlane = new THREE.Plane(new THREE.Vector3(0, 1, 0), 0);
    this.width = 1; this.height = 1; this.distance = 11;
    this.sway = new THREE.Vector2(); this.swayTarget = new THREE.Vector2();
    this.leaning = matchMedia('(pointer: fine)').matches;          // a mouse leans the camera, and the fit leaves room for the lean
    this.safe = null;
    this.zoom = 1; this.zoomGoal = 1;                              // the closer look: 1 shows the whole room
    this.base = { x: 0, y: 0 };
    this.focus = new THREE.Vector3(ROOM.w / 2, 0.1, ROOM.d / 2); this.focusGoal = this.focus.clone();
    this.scratch = new THREE.Vector3();
    this.build();
    this.lights();
  }

  build() {
    const scene = this.scene, w = ROOM.w, d = ROOM.d, hgt = ROOM.wall;
    const cut = new THREE.MeshStandardMaterial({ color: 0xfff6ea, roughness: 0.9 });
    const wood = new THREE.MeshStandardMaterial({ color: 0xcfa377, roughness: 0.85 });

    // the floor slab, planks on top
    const top = new THREE.MeshStandardMaterial({ map: floorTexture(), roughness: 0.82 });
    const floor = new THREE.Mesh(new THREE.PlaneGeometry(w, d), top);
    floor.rotation.x = -Math.PI / 2;
    floor.position.set(w / 2, 0, d / 2);
    floor.receiveShadow = true;
    floor.name = 'floor';
    scene.add(floor);
    this.floor = floor;
    const slab = new THREE.Mesh(new THREE.BoxGeometry(w + WALL, SLAB, d + WALL), wood);
    slab.position.set(w / 2 - WALL / 2, -SLAB / 2 - 0.002, d / 2 - WALL / 2);
    slab.receiveShadow = true;
    scene.add(slab);

    // the rug
    const rug = new THREE.Mesh(new THREE.CircleGeometry(0.82, 64),
      new THREE.MeshStandardMaterial({ map: rugTexture(), roughness: 1, transparent: true, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }));
    rug.rotation.x = -Math.PI / 2;
    rug.position.set(1.95, 0.002, 1.72);
    rug.receiveShadow = true;
    scene.add(rug);

    // the two back walls, papered on the inside, plain where they are cut
    const paperBack = new THREE.MeshStandardMaterial({ map: wallTexture('#cfe5dc'), roughness: 0.95 });
    const paperLeft = new THREE.MeshStandardMaterial({ map: wallTexture('#c5ddd6'), roughness: 0.95 });
    const back = new THREE.Mesh(new THREE.BoxGeometry(w + WALL, hgt, WALL), [cut, cut, cut, cut, paperBack, cut]);
    back.position.set(w / 2 - WALL / 2, hgt / 2, -WALL / 2);
    back.receiveShadow = true; back.castShadow = true;
    scene.add(back);
    const left = new THREE.Mesh(new THREE.BoxGeometry(WALL, hgt, d), [paperLeft, cut, cut, cut, cut, cut]);
    left.position.set(-WALL / 2, hgt / 2, d / 2);
    left.receiveShadow = true; left.castShadow = true;
    scene.add(left);

    // a window in the back wall and its patch of sun on the floor
    const frame = new THREE.MeshStandardMaterial({ color: 0xfffaf2, roughness: 0.7 });
    const windowAt = new THREE.Vector3(1.25, 0.74, 0);
    const glass = new THREE.Mesh(new THREE.PlaneGeometry(0.74, 0.56), new THREE.MeshBasicMaterial({ map: skyTexture(), toneMapped: false }));
    glass.position.set(windowAt.x, windowAt.y, 0.004);
    scene.add(glass);
    for (const [bw, bh, x, y] of [[0.84, 0.05, 0, 0.305], [0.84, 0.05, 0, -0.305], [0.05, 0.66, -0.395, 0], [0.05, 0.66, 0.395, 0], [0.028, 0.56, 0, 0], [0.74, 0.028, 0, 0]]) {
      const bar = new THREE.Mesh(new THREE.BoxGeometry(bw, bh, 0.03), frame);
      bar.position.set(windowAt.x + x, windowAt.y + y, 0.015);
      scene.add(bar);
    }
    const sill = new THREE.Mesh(new THREE.BoxGeometry(0.94, 0.03, 0.09), frame);
    sill.position.set(windowAt.x, windowAt.y - 0.34, 0.045);
    sill.castShadow = true;
    scene.add(sill);
    const sun = new THREE.Mesh(new THREE.PlaneGeometry(1.2, 1.5),
      new THREE.MeshBasicMaterial({ map: softTexture([[0, 'rgba(255,240,190,0.55)'], [0.55, 'rgba(255,240,190,0.2)'], [1, 'rgba(255,240,190,0)']]), transparent: true, depthWrite: false, toneMapped: false }));
    sun.rotation.x = -Math.PI / 2;
    sun.position.set(windowAt.x + 0.1, 0.004, 0.86);
    sun.renderOrder = 1;
    scene.add(sun);

    // a shelf with a plant, and a picture on the left wall
    const shelf = new THREE.Mesh(new THREE.BoxGeometry(0.62, 0.03, 0.15), wood);
    shelf.position.set(3.05, 0.78, 0.075);
    shelf.castShadow = true; shelf.receiveShadow = true;
    scene.add(shelf);
    const pot = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.045, 0.09, 18), new THREE.MeshStandardMaterial({ color: 0xf4a78c, roughness: 0.8 }));
    pot.position.set(2.92, 0.84, 0.08); pot.castShadow = true;
    scene.add(pot);
    const leaf = new THREE.MeshStandardMaterial({ color: 0x86c79b, roughness: 0.9 });
    for (const [x, y, z, s] of [[0, 0.075, 0, 0.062], [-0.045, 0.045, 0.01, 0.045], [0.048, 0.05, -0.01, 0.048], [0.01, 0.12, 0.01, 0.04]]) {
      const ball = new THREE.Mesh(new THREE.SphereGeometry(s, 14, 10), leaf);
      ball.position.set(2.92 + x, 0.885 + y, 0.08 + z); ball.castShadow = true;
      scene.add(ball);
    }
    for (const [x, colour, hh] of [[3.12, 0xa996ee, 0.13], [3.165, 0xffcb5c, 0.11], [3.21, 0x77bff0, 0.14]]) {
      const book = new THREE.Mesh(new THREE.BoxGeometry(0.036, hh, 0.1), new THREE.MeshStandardMaterial({ color: colour, roughness: 0.85 }));
      book.position.set(x, 0.795 + hh / 2, 0.075); book.castShadow = true;
      scene.add(book);
    }
    const picture = new THREE.Mesh(new THREE.BoxGeometry(0.03, 0.4, 0.5), [new THREE.MeshBasicMaterial({ map: pictureTexture(), toneMapped: false }), frame, frame, frame, frame, frame]);
    picture.position.set(0.015, 0.76, 1.3);
    scene.add(picture);
    const border = new THREE.Mesh(new THREE.BoxGeometry(0.02, 0.46, 0.56), frame);
    border.position.set(0.008, 0.76, 1.3);
    scene.add(border);

    // baseboards
    const board = new THREE.MeshStandardMaterial({ color: 0xfff3e2, roughness: 0.8 });
    const b1 = new THREE.Mesh(new THREE.BoxGeometry(w, 0.07, 0.018), board); b1.position.set(w / 2, 0.035, 0.009); scene.add(b1);
    const b2 = new THREE.Mesh(new THREE.BoxGeometry(0.018, 0.07, d), board); b2.position.set(0.009, 0.035, d / 2); scene.add(b2);

    // the soft shadow the whole house throws on the page
    const under = new THREE.Mesh(new THREE.PlaneGeometry(w * 1.75, d * 1.9),
      new THREE.MeshBasicMaterial({ map: softTexture([[0, 'rgba(120,70,50,0.3)'], [0.55, 'rgba(120,70,50,0.16)'], [1, 'rgba(120,70,50,0)']]), transparent: true, depthWrite: false, toneMapped: false }));
    under.rotation.x = -Math.PI / 2;
    under.position.set(w / 2, -SLAB - 0.01, d / 2 + 0.1);
    under.renderOrder = -1;
    scene.add(under);

    this.corners = [];
    for (const x of [-WALL, w]) for (const y of [-SLAB, hgt + 0.03]) for (const z of [-WALL, d]) this.corners.push(new THREE.Vector3(x, y, z));
  }

  lights() {
    this.scene.add(new THREE.HemisphereLight(0xfff8f0, 0xf2d5bd, 1.35));
    const sun = new THREE.DirectionalLight(0xfff0dc, 2.0);
    sun.position.set(ROOM.w / 2 + 3.2, 5.6, ROOM.d / 2 + 3.4);
    sun.target.position.set(ROOM.w / 2 - 0.2, 0, ROOM.d / 2 - 0.2);
    sun.castShadow = true;
    sun.shadow.mapSize.set(2048, 2048);
    sun.shadow.radius = 4.5;
    sun.shadow.bias = -0.0006;
    sun.shadow.normalBias = 0.012;
    Object.assign(sun.shadow.camera, { left: -3.4, right: 3.4, top: 3.2, bottom: -3.2, near: 1, far: 16 });
    this.scene.add(sun, sun.target);
    this.sun = sun;
    // a fixed set of small lights the lamps and the light dot borrow, so their number never changes
    this.spots = [];
    for (let i = 0; i < 3; i++) {
      const light = new THREE.PointLight(0xffd9a0, 0, 2.6, 1.6);
      light.position.set(2, 1, 1.6);
      this.scene.add(light);
      this.spots.push(light);
    }
  }

  /** Size the drawing to the canvas and fit the room into the part of it the controls leave free. */
  resize(width, height, safe, glide = false) {
    const sized = width !== this.width || height !== this.height;
    this.width = Math.max(1, width); this.height = Math.max(1, height);
    if (sized) this.renderer.setSize(this.width, this.height, false);
    this.safeGoal = safe || { left: 0, top: 0, right: this.width, bottom: this.height };
    if (!glide || sized || !this.safe) { this.safe = { ...this.safeGoal }; this.fit(); }
  }

  /** Slide the room toward the free part of the page after a panel opened or closed. */
  glide(dt, calm) {
    const from = this.safe, to = this.safeGoal;
    if (!from || !to) return;
    const k = calm ? 1 : 1 - Math.exp(-dt * 12);
    let far = 0;
    for (const side of ['left', 'top', 'right', 'bottom']) {
      const gap = to[side] - from[side];
      from[side] = Math.abs(gap) < 0.5 ? to[side] : from[side] + gap * k;
      far = Math.max(far, Math.abs(gap));
    }
    if (far > 0) this.fit();
  }

  place(distance, swayX = 0, swayY = 0) {
    const az = AZIMUTH + swayX * 0.045, el = ELEVATION + swayY * 0.028;
    this.camera.position.set(
      TARGET.x + distance * Math.sin(az) * Math.cos(el),
      TARGET.y + distance * Math.sin(el),
      TARGET.z + distance * Math.cos(az) * Math.cos(el));
    this.camera.lookAt(TARGET);
    this.camera.updateMatrixWorld(true);
  }

  fit() {
    const cam = this.camera, W = this.width, H = this.height, safe = this.safe;
    const x0 = (safe.left / W) * 2 - 1, x1 = (safe.right / W) * 2 - 1, y1 = 1 - (safe.top / H) * 2, y0 = 1 - (safe.bottom / H) * 2;
    cam.clearViewOffset();
    cam.aspect = W / H;
    cam.updateProjectionMatrix();
    let box = null;
    const v = new THREE.Vector3();
    for (let i = 0; i < 10; i++) {
      box = { x0: Infinity, x1: -Infinity, y0: Infinity, y1: -Infinity };
      for (const [leanX, leanY] of this.leaning ? LEANS : LEANS.slice(0, 1)) {     // the room stays inside the free part however far the camera leans
        this.place(this.distance, leanX, leanY);
        for (const corner of this.corners) {
          v.copy(corner).project(cam);
          box.x0 = Math.min(box.x0, v.x); box.x1 = Math.max(box.x1, v.x); box.y0 = Math.min(box.y0, v.y); box.y1 = Math.max(box.y1, v.y);
        }
      }
      const need = Math.max((box.x1 - box.x0) / Math.max(0.05, x1 - x0), (box.y1 - box.y0) / Math.max(0.05, y1 - y0));
      if (Math.abs(need - 1) < 0.002) break;
      this.distance = Math.min(60, Math.max(3, this.distance * need));
    }
    const dx = (x0 + x1) / 2 - (box.x0 + box.x1) / 2, dy = (y0 + y1) / 2 - (box.y0 + box.y1) / 2;
    this.base = { x: (-dx * W) / 2, y: (dy * H) / 2 };
    // the room's own rectangle in the unshifted picture, in pixels: the closer look stays inside it
    this.whole = { left: ((box.x0 + 1) / 2) * W, right: ((box.x1 + 1) / 2) * W, top: ((1 - box.y1) / 2) * H, bottom: ((1 - box.y0) / 2) * H };
    this.place(this.distance, this.sway.x, this.sway.y);
    this.frameView();
  }

  /** The closer look. The angle stays; the picture grows around the watched point (Mochi) and the
   *  pointer slides it a little, so the rest of the room stays in reach. 1 is the whole room. */
  closer(zoom) { this.zoomGoal = Math.min(MAX_ZOOM, Math.max(1, zoom)); return this.zoomGoal; }
  watch(point) { this.focusGoal.set(point.x, 0.1, point.z); }

  frameView() {
    const cam = this.camera, W = this.width, H = this.height, z = this.zoom, base = this.base, safe = this.safe;
    cam.setViewOffset(W, H, base.x, base.y, W, H);
    cam.updateProjectionMatrix();
    if (z <= 1.001 || !safe) return;
    const v = this.scratch.copy(this.focus).project(cam);
    const px = ((v.x + 1) / 2) * W, py = ((1 - v.y) / 2) * H, k = Math.min(1, (z - 1) / 0.5);
    const tx = px + ((safe.left + safe.right) / 2 - this.sway.x * W * 0.17 - px) * k;
    const ty = py + ((safe.top + safe.bottom) / 2 + this.sway.y * H * 0.17 - py) * k;
    // keep the free part of the page inside the room where the room is large enough, and centred on it where it is small
    const within = (offset, low, high, from, to) => {
      const least = z * low - from - EDGE, most = z * high - to + EDGE;
      return least <= most ? Math.min(most, Math.max(least, offset)) : (least + most) / 2;
    };
    const whole = this.whole;
    const ox = within(z * (px + base.x) - tx, whole.left, whole.right, safe.left, safe.right);
    const oy = within(z * (py + base.y) - ty, whole.top, whole.bottom, safe.top, safe.bottom);
    cam.setViewOffset(W * z, H * z, ox, oy, W, H);
    cam.updateProjectionMatrix();
  }

  /** The pointer's place over the page, from -1 to 1 each way: the camera leans a little toward it. */
  lean(nx, ny) {
    this.swayTarget.set(Math.max(-1, Math.min(1, nx)), Math.max(-1, Math.min(1, ny)));
    if (!this.leaning) { this.leaning = true; if (this.safe) this.fit(); }       // a mouse on a touch screen's page
  }

  update(dt, calm) {
    this.glide(dt, calm);
    if (calm) this.swayTarget.set(0, 0);
    const k = 1 - Math.exp(-dt * 3.2);
    this.sway.x += (this.swayTarget.x - this.sway.x) * k;
    this.sway.y += (this.swayTarget.y - this.sway.y) * k;
    this.place(this.distance, this.sway.x, this.sway.y);
    const gap = this.zoomGoal - this.zoom;
    this.zoom = calm || Math.abs(gap) < 0.002 ? this.zoomGoal : this.zoom + gap * (1 - Math.exp(-dt * 7));
    this.focus.lerp(this.focusGoal, calm ? 1 : 1 - Math.exp(-dt * 3.5));
    if (this.zoom > 1.001 || this.zoomed) this.frameView();
    this.zoomed = this.zoom > 1.001;
  }

  render() { this.renderer.render(this.scene, this.camera); }

  /** The ray under a point of the page. */
  ray(clientX, clientY) {
    const rect = this.canvas.getBoundingClientRect();
    const ndc = new THREE.Vector2(((clientX - rect.left) / rect.width) * 2 - 1, 1 - ((clientY - rect.top) / rect.height) * 2);
    this.raycaster.setFromCamera(ndc, this.camera);
    return this.raycaster;
  }

  /** Where the ray under a point of the page meets the horizontal plane at height y, or null. */
  onPlane(clientX, clientY, y = 0) {
    const ray = this.ray(clientX, clientY).ray;
    this.floorPlane.constant = -y;
    const hit = ray.intersectPlane(this.floorPlane, new THREE.Vector3());
    return hit;
  }

  /** A point of the room in page pixels. */
  toPage(point) {
    const rect = this.canvas.getBoundingClientRect();
    const v = point.clone().project(this.camera);
    return { x: rect.left + ((v.x + 1) / 2) * rect.width, y: rect.top + ((1 - v.y) / 2) * rect.height, behind: v.z > 1 };
  }
}

export const inRoom = (x, z, margin = 0) => x >= margin && x <= ROOM.w - margin && z >= margin && z <= ROOM.d - margin;
export const clampToRoom = (x, z, margin = 0.04) => [Math.min(ROOM.w - margin, Math.max(margin, x)), Math.min(ROOM.d - margin, Math.max(margin, z))];
