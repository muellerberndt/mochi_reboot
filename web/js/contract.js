// The page's reading of spec/interface.json, version 3, and of what the room module settles beside it.
//
// Everything the page takes from the contract is named here once: the room, the kinds, the look of a
// thing, the events and the messages. Where the page reads a point the contract leaves to the room
// (which way a thing faces, what a scale means, where a hand's place sits), the reading is in the
// block "Frames and places" below.

export const CONTRACT_VERSION = 3;

export const ROOM = { w: 4.0, d: 3.2, wall: 1.2 };          // floor x in [0, w], z in [0, d]; walls 1.2 m
export const BODY = { radius: 0.12, hop: 0.28, reach: 0.22, eye: 0.14, headTurn: (75 * Math.PI) / 180 };
export const CLOCK = { physicsHz: 60, momentHz: 10, stepsPerMoment: 6 };

export const KINDS = [
  'food', 'bowl', 'bed', 'ball', 'block', 'box', 'ramp', 'bell',
  'mouse', 'lamp', 'lever', 'radio', 'hand', 'light', 'treat', 'other',
];
/** A kind as its name, from a name or from its index in the contract's list. */
export const kindName = kind => (typeof kind === 'number' ? KINDS[kind] || 'other' : KINDS.includes(kind) ? kind : 'other');
// the toys the toy box offers: kinds, and `string`; the hand, the light dot and the treat have their own tools
export const TOYBOX = ['ball', 'string', 'block', 'box', 'ramp', 'bell', 'mouse', 'bed', 'bowl', 'food', 'lamp', 'lever', 'radio'];
export const KIND_NAMES = {
  food: 'Food', bowl: 'Bowl', bed: 'Bed', ball: 'Ball', block: 'Block', box: 'Box', ramp: 'Ramp', bell: 'Bell',
  mouse: 'Wind-up mouse', lamp: 'Lamp', lever: 'Food lever', radio: 'Radio', hand: 'Hand', light: 'Light dot',
  treat: 'Treat', other: 'Thing', string: 'String',
};
// A toy of the toy box that is a thing of a kind with more to it, named apart from the kinds: the string is a
// pom-pom on a string, a ball of 10 cm to the senses, and `add` ties a string of the room's usual length to it.
// The page holds a string's end STRING.hold above the floor.
export const TOY_THINGS = { string: { kind: 'ball', extent: [0.1, 0.1, 0.1], add: { string: true } } };
export const STRING = { hold: 0.55 };
/** The kind of thing a toy of the toy box is. */
export const toyKind = toy => (TOY_THINGS[toy] ? TOY_THINGS[toy].kind : toy);
/** The size in metres of a toy of the toy box at its stock size. */
export const toyExtent = toy => (TOY_THINGS[toy] ? TOY_THINGS[toy].extent : NATURAL[toy] || NATURAL.other);

export const NEEDS = ['hunger', 'tiredness', 'boredom', 'loneliness', 'pain'];
export const NEED_NAMES = ['Hunger', 'Tiredness', 'Boredom', 'Loneliness', 'Pain'];
export const PAYS = ['meal', 'treat', 'stroke', 'sleep', 'curiosity', 'hit'];
export const PAY_NAMES = { meal: 'Meal', treat: 'Treat', stroke: 'Stroke', sleep: 'Sleep', curiosity: 'Curiosity', hit: 'Hit' };
// the events in the room's order: a radio plays a pattern (`sound`, v is its number), a lamp or a radio
// changed state (`switched`, v is 1 for on), a wind-up mouse started to run (`ran`), the hand took
// Mochi off the floor (`lifted`, v is the height of its middle)
export const EVENTS = ['ate', 'took', 'dropped', 'hopped', 'landed', 'hit', 'rang', 'pressed', 'treat', 'stroke',
  'slept', 'woke', 'said', 'heard', 'sound', 'switched', 'ran', 'lifted'];
export const EAR_CODE = 208;                                 // 16 frames of 13 values
export const LOUD = 2.0;                                     // a sharp sound: this many times the usual level of the voices heard (mind.heart.fright.loud)

// ---------------------------------------------------------------------------------------------------
// Frames and places, as the room module has them.
//
//   turn      A quaternion [x, y, z, w]. At the identity turn Mochi's nose and a thing's front point
//             along +z; a heading is counted to the left, seen from above.
//   own axes  A ramp rises along its own +x. A box is open toward its own +z and has no bottom. A
//             wind-up mouse runs along its own +z. A lever drops its food beside it, on its own +x.
//   scale     A thing's full size in metres along its own x, y, z; `pos` is the middle of that box.
//   mochi     `mochi.pos` is the middle of the body's ball, 0.12 m above the floor it stands on.
//   hand      A hand's `pos` is the middle of a ball of radius HAND.radius. A hand that leaves the
//             room is sent as {pos: null}, as the light dot is sent as {at: null}.
//   state     One number: a lamp or a radio on (1) or off (0), a mouse running, a bell ringing, a
//             lever that was pressed a moment ago.
//   tether    A ball on a string has `tether`, the middle of the string's end, and `string`, the
//             string's length in metres from that end to the ball's surface. The string ties to the
//             ball's middle: it is drawn to the point of the ball's surface toward the end.
export const HAND = { radius: 0.06, hover: 0.3 };            // `hover`: how high the middle of a hand that only looks is held

// A player message is one JSON object with one key, the message's name: {"treat": {}}.
export function playerLine(message) { return JSON.stringify(message); }

// ---------------------------------------------------------------------------------------------------
// Stock things: the shape and the size in metres a thing of each kind has when nobody says another.
// The room module reports the same table (its "layout"); `takeLayout` brings these in step with it.
export const FORM = {
  food: 'cylinder', bowl: 'bowl', bed: 'cuboid', ball: 'ball', block: 'cuboid', box: 'open_box', ramp: 'wedge',
  bell: 'cylinder', mouse: 'cuboid', lamp: 'cylinder', lever: 'cuboid', radio: 'cuboid', hand: 'ball', light: 'disc',
  treat: 'ball', other: 'cuboid',
};
export const NATURAL = {
  food: [0.04, 0.024, 0.04], bowl: [0.2, 0.03, 0.2], bed: [0.6, 0.03, 0.45], ball: [0.14, 0.14, 0.14],
  block: [0.1, 0.1, 0.1], box: [0.44, 0.26, 0.4], ramp: [0.6, 0.2, 0.4], bell: [0.1, 0.08, 0.1],
  mouse: [0.06, 0.05, 0.1], lamp: [0.12, 0.3, 0.12], lever: [0.16, 0.05, 0.12], radio: [0.2, 0.12, 0.08],
  hand: [0.12, 0.12, 0.12], light: [0.08, 0, 0.08], treat: [0.05, 0.05, 0.05], other: [0.2, 0.2, 0.2],
};
// colours as hue in degrees, saturation, lightness
export const STOCK_COLOUR = {
  food: [30, 0.6, 0.4], bowl: [210, 0.5, 0.55], bed: [280, 0.35, 0.7], ball: [0, 0.85, 0.5], block: [55, 0.85, 0.55],
  box: [35, 0.45, 0.6], ramp: [160, 0.5, 0.5], bell: [45, 1, 0.7], mouse: [0, 0.05, 0.55], lamp: [50, 0.5, 0.3],
  lever: [310, 0.7, 0.5], radio: [185, 0.6, 0.4], hand: [25, 0.5, 0.7], light: [60, 1, 0.9], treat: [340, 0.9, 0.65],
  other: [0, 0, 0.5],
};

/** Take the stock shapes, sizes and colours from the room module's own description of them. */
export function takeLayout(layout) {
  for (const kind of (layout && layout.kinds) || []) {
    if (!KINDS.includes(kind.name)) continue;
    if (typeof kind.shape === 'string') FORM[kind.name] = kind.shape;
    if (Array.isArray(kind.scale) && kind.scale.length === 3) NATURAL[kind.name] = kind.scale.map(Number);
    if (Array.isArray(kind.color) && kind.color.length === 3) STOCK_COLOUR[kind.name] = kind.color.map(Number);
  }
}

// ---------------------------------------------------------------------------------------------------
// The look of a thing: 8 readings from 0 to 1, named hue_a, hue_b, light, size, round, tall, hollow,
// corners. hue_a = 0.5 + 0.5 s sin(hue), hue_b = 0.5 + 0.5 s cos(hue).
export const LOOK = ['hue_a', 'hue_b', 'light', 'size', 'round', 'tall', 'hollow', 'corners'];
const clamp01 = v => Math.min(1, Math.max(0, Number(v) || 0));
const cut4 = v => Math.round(v * 1e4) / 1e4;

/** The colour of a look as hue (turns, 0 to 1), saturation and lightness. */
export function lookColour(look) {
  if (!look || look.length < 3) return { h: 0.08, s: 0.2, l: 0.7 };
  const s = Number(look[0]) - 0.5, c = Number(look[1]) - 0.5;
  let h = Math.atan2(s, c) / (2 * Math.PI);
  if (h < 0) h += 1;
  return { h, s: Math.min(1, 2 * Math.hypot(s, c)), l: clamp01(look[2]) };
}

/** The five readings of a shape at a size: size, round, tall, hollow, corners, by the contract's `look.code`. */
function shapeReadings(form, e) {
  const round = form === 'ball' || form === 'disc' ? 1 : form === 'cylinder' || form === 'bowl' ? 0.5 : 0;
  const radius = round === 1 ? 0.5 * e[0] : round === 0.5 ? 0.5 * Math.hypot(e[0], e[1]) : 0.5 * Math.hypot(e[0], e[1], e[2]);
  const tall = Math.min(e[1] / Math.max(e[0], e[2], 1e-4), 2) * 0.5;
  let hollow = 0;
  const volume = Math.max(1e-9, e[0] * e[1] * e[2]);
  if (form === 'open_box') hollow = (Math.max(0, e[0] - 0.03) * Math.max(0, e[1] - 0.015) * Math.max(0, e[2] - 0.015)) / volume;
  else if (form === 'bowl') hollow = (Math.PI * Math.max(0, 0.5 * e[0] - 0.01) ** 2 * Math.max(0, e[1] - 0.008)) / volume;
  const corners = form === 'cuboid' || form === 'open_box' ? 1 : form === 'wedge' ? 0.75 : 0;
  return [clamp01(radius / 0.5), round, clamp01(tall), clamp01(hollow), corners];
}

/**
 * A look for a toy of a kind from a colour ({h in turns, s, l}) and its size in metres. The first three
 * readings carry the colour the player picked; the room computes the shape's readings itself and these
 * follow the same code.
 */
export function lookFromColour(colour, kind, extent) {
  const angle = colour.h * 2 * Math.PI, sat = clamp01(colour.s);
  const e = extent || toyExtent(kind);
  return [
    0.5 + 0.5 * sat * Math.sin(angle), 0.5 + 0.5 * sat * Math.cos(angle), clamp01(colour.l),
    ...shapeReadings(FORM[toyKind(kind)] || 'cuboid', e),
  ].map(cut4);
}
/** The look of a stock thing of a kind. */
export function stockLook(kind) {
  const c = STOCK_COLOUR[kind] || STOCK_COLOUR.other;
  return lookFromColour({ h: c[0] / 360, s: c[1], l: c[2] }, kind, NATURAL[kind]);
}

/** The bounding radius in metres a look reports (cut at 0.5 m by the contract). */
export const lookRadius = look => 0.5 * clamp01(look && look[3]);

/** The size in metres of a thing along its own axes. */
export function thingExtent(thing) {
  const s = thing.scale;
  return s && s.length >= 3 ? s : NATURAL[thing.kind] || NATURAL.other;
}
/** The `scale` to send for a new toy of the toy box at a size factor (1 is the stock size). */
export function scaleForNew(kind, factor) {
  return toyExtent(kind).map(v => cut4(v * factor));
}

/** A flag of the scene (lying, air, speaking, held, down) as a number from 0 to 1. */
export function flag(v) {
  if (v === true) return 1;
  if (v === false || v == null) return 0;
  const n = Number(v);
  return Number.isFinite(n) ? Math.min(1, Math.max(0, n)) : 0;
}

/** A thing's `state` as one number from 0 to 1. */
export function stateNumber(state) {
  if (typeof state === 'number') return Math.min(1, Math.max(0, state));
  return state === true ? 1 : 0;
}

/** The moment's surprise and the usual one, whichever way `surprise` is written. */
export function surprisePair(surprise) {
  if (surprise == null) return [0, 0];
  if (typeof surprise === 'number') return [surprise, 0];
  if (Array.isArray(surprise)) return [Number(surprise[0]) || 0, Number(surprise[1]) || 0];
  return [Number(surprise.moment ?? surprise.now ?? surprise.value) || 0, Number(surprise.usual ?? surprise.mean) || 0];
}
