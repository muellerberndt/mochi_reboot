# The room

The physical room of Mochi 2.0 as a Rust crate on [Rapier 3D](https://rapier.rs): the body, the
walls, the toys, the senses the room owns, the needs and the pay. The crate holds no brain and no
learning. The body moves by physics and by the six answers the caller gives, and by nothing else.

One source builds two ways: a native library for the nursery (Rust API, or the C ABI through
`py/room.py`) and a WebAssembly module for the page (the same C ABI, no glue code, no imports).

The contract with the brain and the page is `../spec/interface.json`. The crate reads its numbers
from that file at build time (`src/spec.rs`) and refuses to start if a width in the file differs
from the width the code is built for.

## Files

| File | What it holds |
| --- | --- |
| `src/spec.rs` | The contract, read from `spec/interface.json` |
| `src/kinds.rs` | The 16 kinds, their shapes, masses and colours, the food kinds, the look of a thing |
| `src/world.rs` | The room: body, answers, mouth, hand, toys, needs, pay, events |
| `src/senses.rs` | `rays`, `touch`, `body`, `needs`, `since`, the things in view, the map cells in view |
| `src/scene.rs` | The scene for the page, the state hash, saving and loading |
| `src/message.rs` | The player's messages |
| `src/nursery.rs` | Furnished rooms by seed and the scripted player |
| `src/abi.rs` | The C ABI |
| `src/math.rs` | `libm` wrappers, the seeded random numbers, the hash |
| `tests/room.rs` | The tests |
| `examples/speed.rs` | The speed measurement |
| `examples/smoke.rs`, `check/wasm_smoke.mjs` | One fixed life of 600 moments on the native build and on the WebAssembly build |
| `py/room.py` | A `ctypes` wrapper with an example |

## Build and test

Rust 1.95 with the targets of the host and `wasm32-unknown-unknown`. No `wasm-bindgen`.

```sh
cd world
cargo test                                               # the tests
cargo build --release                                    # target/release/libmochi_world.{dylib,so}
RUSTFLAGS="--remap-path-prefix=$HOME=~" \
cargo build --release --target wasm32-unknown-unknown    # target/wasm32-unknown-unknown/release/mochi_world.wasm
cargo run --release --example smoke                      # one fixed life, two hashes
node check/wasm_smoke.mjs                                # the same life on the WebAssembly build
cargo run --release --example speed                      # steps and moments per second
python3 py/room.py                                       # a room driven from Python
```

`rapier3d` is pinned to 0.36.1 with `enhanced-determinism` and with no `parallel` and no `simd`
feature. Sines, exponentials and square roots go through `libm`. Random numbers come from a seeded
generator in `src/math.rs`. The module asks the host for nothing.

## Rust API

```rust
use mochi_world::{AddThing, Kind, World};

let mut room = World::new(1);                       // an empty room, Mochi in the middle
let ball = room.put(Kind::Ball, 2.0, 2.2);          // a stock thing on the floor
let answer = room.message(r#"{"add": {"kind": "block", "pos": [1.0, 0.0, 1.0]}}"#); // {"id":11}
room.act([2, 1, 0, 1, 0, 0]);                       // drive ahead; holds until the next act
room.set_head(0.4);                                 // the head turns toward 0.4 rad to the left
room.curiosity(0.1);                                // the caller's curiosity pay lowers boredom
let senses = room.moment();                         // six physics steps, then the senses
let frame = room.scene_json();                      // the scene for the page
let saved = room.save();                            // a compact description
let again = World::load(&saved).unwrap();
let nursery = World::furnished(7, 0.5);             // a furnished room by seed and difficulty
```

`step()` is one physics step of 1/60 s. `senses()` gives the senses with no step. `set_day(scale)`
sets how fast the needs' clock runs against physics time. `play(Some(seed))` starts the scripted
player of the nursery and `play(None)` stops it. `floor_in_view(x, z)` gives the view test for one
point of the floor, and `hash()` a hash over the exact bits of the room's state.

The six answers, in the contract's order: drive (0 back, 1 stay, 2 ahead), turn (0 right, 1 none,
2 left), hop (0 no, 1 hop), mouth (0 let go, 1 hold, 2 take), voice (0 quiet, 1 speak), lie (0 up,
1 down).

Axes: x to the right, y up, z toward the viewer. Heading 0 faces +z and grows to the left
(counter-clockwise seen from above). A bearing is an angle in the body's frame, in radians,
positive to the left.

## C ABI

Every function takes plain numbers and pointers. A room is a handle. Text goes in and out through
buffers of the library.

| Function | What it does |
| --- | --- |
| `world_buffer(len) -> ptr` | A buffer of `len` bytes to write a message or a save into |
| `world_buffer_len(ptr) -> len` | The length of a buffer the library gave |
| `world_release(ptr)` | Frees a buffer |
| `world_new(seed: u32) -> room` | An empty room |
| `world_furnished(seed: u32, difficulty: f32) -> room` | A furnished room |
| `world_load(ptr, len) -> room` | A room from a save, or null |
| `world_drop(room)` | Gives a room back |
| `world_message(room, ptr, len) -> text` | One player message; the answer is JSON (`{"id": n}` for `add` and `treat`) |
| `world_act(room, drive, turn, hop, mouth, voice, lie)` | The six answers as `u32` |
| `world_set_head(room, bearing: f32)` | The bearing the head turns to |
| `world_curiosity(room, amount: f32)` | The curiosity pay of the moment |
| `world_set_day(room, scale: f32)` | The speed of the needs' clock |
| `world_set_needs(room, hunger, tiredness, boredom, loneliness, pain)` | Sets the five needs |
| `world_place(room, x, z, heading)` | Puts Mochi on the floor at rest (for scenes of the nursery) |
| `world_play(room, seed: u32, on: u32)` | Starts or stops the scripted player |
| `world_step(room)` | One physics step |
| `world_moment(room)` | Six physics steps, then the senses |
| `world_sense(room)` | The senses with no step |
| `world_senses(room, out: *f32, cap) -> n` | The sense floats of the last moment |
| `world_seen(room, out: *f32, cap) -> things` | The things in view, 14 floats each |
| `world_lit(room, out: *u8, cap) -> n` | The map cells in view, 104 bytes |
| `world_events(room, out: *f32, cap) -> events` | The events of the last moment, 3 floats each |
| `world_scene(room) -> text` | The scene for the page |
| `world_save(room) -> text` | The room as a compact description |
| `world_hash(room, part: u32) -> u32` | The low (`part` 0) or high (`part` 1) half of the state hash |
| `world_layout() -> text` | The layout of every buffer and the stock things, as JSON |

A function that gives text gives a buffer: read `world_buffer_len` bytes of UTF-8, then call
`world_release`. In WebAssembly the pointers are offsets into the exported `memory`.

## The sense buffer

`world_senses` writes 106 floats. The first 88 are the room's five senses in the contract's order,
each value from 0 to 1. `world_layout()` gives the same table as JSON.

| At | Width | Name | Content |
| --- | --- | --- | --- |
| 0 | 16 | `rays` | Nearness `exp(-distance / 1 m)` of the nearest wall or thing along 16 bearings of 22.5 degrees, ray 0 straight ahead, counted to the left. Two rays per bearing, 0.025 m and 0.10 m above the feet; the nearer hit counts. Distance from the body's middle. 0 with no hit. |
| 16 | 12 | `touch` | Contact in 8 sectors of 45 degrees since the last moment (sector 0 ahead, counted to the left), feet on the ground, a thing in the mouth, a stroke of the hand, a hard hit |
| 28 | 16 | `body` | Speed ahead, speed to the left, turn rate to the left, speed upward, each as `0.5 + 0.5 * clip(q / m, -1, 1)` with m = 0.9 m/s, 0.9 m/s, 3.2 rad/s, 3 m/s; in the air; lying; mouth empty, holding, biting; sine and cosine of the heading as `0.5 + 0.5 s`; x and z over the floor's size; the last drive and turn answers as 0, 0.5, 1; the last voice answer as 0 or 1 |
| 44 | 20 | `needs` | Hunger, tiredness, boredom, loneliness, pain, each on 4 units with bell-shaped fields `exp(-((v - c) / (1/3))^2 / 2)` centred at 0, 1/3, 2/3, 1 |
| 64 | 24 | `since` | Seconds since it ate, heard a voice, got a treat, was stroked, saw a new thing, woke, each on 4 units with bell-shaped fields of width 1 over `log10(seconds)` centred at 0, 1, 2, 3. The seconds are held between 0.1 and 10000. |
| 88 | 5 | `pay` | The pay of the moment by component: meal, treat, stroke, sleep, hit |
| 93 | 5 | `raw_needs` | The five needs as plain values from 0 to 1 |
| 98 | 1 | `time` | Seconds of this life |
| 99 | 1 | `heading` | The body's heading in the room, radians |
| 100 | 1 | `head` | The head's turn from the heading, radians to the left |
| 101 | 1 | `seen_count` | The number of things in view |
| 102 | 1 | `event_count` | The number of events of the moment |
| 103 | 3 | `place` | The body's middle: x, y, z |

`world_seen` writes 14 floats per thing in view: `id`, `kind` (index into the contract's kinds),
`x`, `z`, the 8 readings of the look (`hue_a`, `hue_b`, `light`, `size`, `round`, `tall`, `hollow`,
`corners`, each from 0 to 1), `distance` on the floor in metres, `bearing` in the body's frame in
radians. A room holds at most 64 things; the hand (id 1), the light dot (id 2) and a treat in the
hand (id 3) come on top, so 68 rows are enough. The ids of things begin at 10 and are never given
twice.

`world_lit` writes 104 bytes: the 32 x 26 map cells, cell (i, j) is bit `i + 32 j`, byte
`bit >> 3`, mask `1 << (bit & 7)`. Cell (i, j) covers x from `i / 8` m and z from `j * 3.2 / 26` m.

`world_events` writes 3 floats per event: the index into the event names, the id of the thing
(0 for none), a value. The names: `ate`, `took`, `dropped`, `hopped`, `landed`, `hit`, `rang`,
`pressed`, `treat`, `stroke`, `slept`, `woke`, `said`, `heard`, `sound`, `switched`, `ran`,
`lifted`.

## What counts as in view

A thing is in view when the middle of its bounding box lies within half the field of view
(75 degrees) of the head's direction, within the sight range on the floor, and a ray from the eye
(0.14 m above the feet) reaches the middle or the top of the thing with nothing in between. The
head's direction is the body's heading plus the head's turn. The hand, the light dot and a treat
count as things. A thing in the mouth is always given, at the mouth. A map cell is in view by the
same test on its centre on the floor.

## Things

`scale` holds full extents in metres along the thing's own x, y, z. A colour is hue in degrees,
saturation, lightness.

| Kind | Shape | Extents (m) | Mass (kg) | Colour | What it does |
| --- | --- | --- | --- | --- | --- |
| food | by food kind | | 0.02 | | Eaten with "take": hunger falls by `0.25 * taste` |
| bowl | flat dish with a rim | 0.20, 0.03, 0.20 | 0.6 | 210, 0.5, 0.55 | Holds food |
| bed | flat cuboid | 0.60, 0.03, 0.45 | 2.0 | 280, 0.35, 0.7 | Lying on it lowers tiredness at the full sleep rate |
| ball | ball | 0.14 across | 0.08 | 0, 0.85, 0.5 | Rolls, bounces (0.6); a paw kicks it |
| block | cuboid | 0.10, 0.10, 0.10 | 0.15 | 55, 0.85, 0.55 | Carried, stacked, kicked by a paw |
| box | hollow box, open on one side and below | 0.44, 0.26, 0.40 | 3.0 | 35, 0.45, 0.6 | Entered through the open side, hopped onto |
| ramp | wedge rising along its x | 0.60, 0.20, 0.40 | 4.0 | 160, 0.5, 0.5 | Climbed |
| bell | cylinder | 0.10, 0.08, 0.10 | 0.2 | 45, 1, 0.7 | Rings when hit (`rang`, the value is the speed); a paw rings it and kicks it |
| mouse | cuboid | 0.06, 0.05, 0.10 | 0.12 | 0, 0.05, 0.55 | A wind-up toy: bumped, it runs a wobbly path at 0.6 m/s for 2.5 to 4 s (`ran`); pawed, it runs off along Mochi's heading |
| lamp | cylinder | 0.12, 0.30, 0.12 | 1.5 | 50, 0.5, 0.3 | A bump or a paw switches it; lit, its lightness is 0.95 (`switched`) |
| lever | cuboid | 0.16, 0.05, 0.12 | 2.0 | 310, 0.7, 0.5 | A push or a paw drops one piece of food beside it, then 5 s of cool-down (`pressed`) |
| radio | cuboid | 0.20, 0.12, 0.08 | 0.8 | 185, 0.6, 0.4 | A poke, `switch` or a paw switches it, and a bump of the body does not; on, it gives a `sound` event every 2 s with a pattern id from 0 to 7 |
| hand | ball | 0.12 across | kinematic | 25, 0.5, 0.7 | The player's hand: shows, strokes, holds a treat; pressed down it pushes things |
| light | disc on the floor | 0.08 across | no body | 60, 1, 0.9 | The light dot |
| treat | ball | 0.05 across | 0.02 | 340, 0.9, 0.65 | Pays 2.0 when it is given by the button or taken with the mouth |
| other | cuboid by default | 0.20, 0.20, 0.20 | 300 kg/m^3 | 0, 0, 0.5 | A thing the player defines by `scale` and `look` |

Food kinds: kibble (cylinder 0.04 across, 0.024 high, colour 30, 0.6, 0.4, taste 1.0), berry (ball
0.04 across, colour 320, 0.8, 0.45, taste 1.5), leaf (cuboid 0.06, 0.012, 0.04, colour 110, 0.6,
0.45, taste 0.5).

The look of a thing comes from its shape and colour alone: `hue_a = 0.5 + 0.5 * saturation *
sin(hue)`, `hue_b = 0.5 + 0.5 * saturation * cos(hue)`, lightness, bounding radius over 0.5 m,
roundness (1 ball and disc, 0.5 cylinder and bowl, 0 otherwise), height over width cut at 2 and
halved, hollowness (the open empty share of the bounding box), corners over 8.

## Messages

`message` takes one JSON object, either `{"add": {...}}` or `{"type": "add", ...}`.

| Message | Fields | Answer |
| --- | --- | --- |
| `hand` | `pos [x, y, z]`, `down`, optional `treat`; `null` takes the hand away | `{"ok": true}` |
| `treat` | none: the reward button | `{"id": n}` |
| `stroke` | none | `{"ok": true}` |
| `light` | `at [x, z]` or `at: null` | `{"ok": true}` |
| `add` | `kind` (name or index), `pos [x, y, z]` or `[x, z]`, optional `scale`, `look`, `color [hue, saturation, lightness]`, `variety`, `taste`, `mass`, `yaw`, `on`, `string` (true ties a string to a ball), `length` (of the string, metres) | `{"id": n}` |
| `move` | `id`, `pos` | `{"ok": true}` |
| `swing` | `id`, `pos [x, y, z]`: the hand holds the end of a ball's string there; `null` lets go | `{"ok": true}` |
| `lift` | `pos [x, y, z]`: the hand carries Mochi's middle there; `null` sets Mochi down | `{"ok": true}` |
| `toss` | `id`, `vel [x, y, z]` in m/s: a thing leaves the hand | `{"ok": true}` |
| `poke` | `id`: a touch of the hand's finger on a thing | `{"ok": true}` |
| `remove` | `id` | `{"ok": true}` |
| `heard` | `code`: a voice was heard; the room resets the timer and lowers loneliness | `{"ok": true}` |
| `switch` | `id`, optional `on`: a lamp or a radio | `{"ok": true}` |
| `day` | `scale` | `{"ok": true}` |

A message the room cannot read gives `{"error": "..."}`.

## Rules the room adds where the contract is silent

- **Drive.** The body is a ball of radius 0.12 m with roll and pitch locked. Drive pulls the speed
  along the heading toward 0.9 m/s ahead or 0.45 m/s back at 12 m/s^2 on the ground and half of
  that in the air. Turn pulls the turn rate toward 3.2 rad/s.
- **Hop.** From the ground only. The upward speed is set so that the top of the flight is 0.28 m.
- **Paw.** A hop at a thing within reach is a paw. As a hop leaves the floor, the nearest thing
  in front that a paw works or moves takes it: over the floor its middle lies nearer to the
  body's middle than the body's radius plus the radius of its footprint plus `reach` (0.12 m +
  r + 0.22 m), its bearing lies within `paw_cone_deg` (45 degrees) of the body's heading, and its
  height overlaps the body's, which leaves out the thing the body stands on. The nearest is the
  one whose footprint lies nearest. A radio and a lamp switch (`switched`), a lever is pressed
  (`pressed`, with its cool-down of 5 s), a bell rings (`rang`, the value is the paw's speed),
  and a wind-up mouse that stands runs along the heading (`ran`); a running mouse turns to the
  heading. A ball, a block, a bell, a mouse, a box, a ramp or an `other` thing no heavier than
  the body (`mass`, 1 kg) leaves along the body's heading at `paw_speed` times the smaller of 1
  and `paw_mass` over its mass: 1.8 m/s for the ball and anything of 0.1 kg or less, 1.2 m/s for
  the block, 0.9 m/s for the bell, 0.18 m/s at 1 kg. A ball rolls from the start and goes about
  3 m. The stock box (3 kg) and ramp (4 kg) stand. Food, a treat, the bowl and the bed take no
  paw. The way of a kick comes from the body's heading alone, so a ball pawed while Mochi faces
  the bowl rolls to the bowl. Each hop paws once: the paw comes as the hop leaves the floor, and
  the body's touch of the pawed thing works nothing more until its feet are down again. Lying,
  in the hand and in the air there is no hop, and so no paw. A bump of the body works a lamp, a
  lever, a bell and a mouse, and no radio.
- **Mouth.** "take" closes on the nearest thing whose nearest point lies within 0.22 m of the
  body's middle and within 50 degrees of the head's direction, at most once in 0.5 s. Food is
  eaten. A thing of at most 0.35 kg is carried at the mouth until "let go". A treat pays 2.0.
- **Lying.** Lying stops driving and turning. Tiredness falls at 3.0 per hour on the bed and at
  half of that elsewhere, and does not rise while lying.
- **Hits.** A landing or a strike faster than 2.85 m/s adds pain of 0.5 per m/s above that speed
  and pays -2 times the pain added. A hop on level ground lands at about 2.4 m/s and driving off
  the 0.26 m box at about 2.3 m/s; a hop off the box lands at about 3.2 m/s.
- **Stroke.** The hand moving slowly (0.03 to 1.5 m/s) on top of Mochi for 0.3 s is a stroke. A
  stroke counts at most once a second. It lowers loneliness by 0.15 and pays 4 times that fall:
  0.6 at a loneliness of 0.15 or more, and nothing where Mochi is not lonely. The event's value
  is the pay.
- **The hand.** The hand closes on the place it is given at 4 m/s at most. Held up (`down`
  false) it touches nothing: it passes through toys and through Mochi, and it shows, strokes
  and keeps company all the same. Pressed down it is a solid ball that pushes toys, and a fast
  strike of it on Mochi is a hit.
- **Carried.** `lift` takes Mochi off the floor. Its middle follows the place the hand gives at
  3 m/s at most, inside the room. In the hand it neither walks nor hops nor lies, it turns as it
  answers, and the hand on it is no stroke. The first `lift` gives the event `lifted` with the
  height as its value, and `woke` before it where Mochi lay. `lift` with `null` sets it down:
  it sinks at 0.8 m/s onto what is under it, which is no hit, and walks again from there. A hand
  that gives no place for 2 s sets it down as well. The scene's `mochi.lifted` holds from the
  first `lift` until its feet are down. A save holds no lift: a Mochi saved in the hand falls
  from where it was held.
- **Thrown.** `toss` gives a thing a velocity, 5 m/s at most. The hand throws what the mouth can
  carry: a thing heavier than 0.35 kg, a thing in the mouth and a treat in the hand stay where
  they are, and the answer is an error. A thrown thing that strikes the body is no hit.
- **Shaken.** A bell the hand carries by `move` rings when it is shaken. The room reads the
  velocity over the floor between two `move`s of the bell by its own steps. A stroke runs while
  the carry keeps its direction; the carry turning back by more than a right angle ends it. A
  stroke of 0.8 m/s or more (`SHAKE_SPEED`) and 3 cm or more (`SHAKE_REACH`) rings the bell as
  the hand turns it back, as a bump of the hand does: once in 0.3 s at most, `rang` with the
  stroke's fastest speed as its value. An unhurried carry moves a toy at 0.2 to 0.5 m/s; a shake
  of 5 to 10 cm at 3 to 5 turns a second reaches 1 to 3 m/s, and the page throws a toy let go
  at 1.2 m/s. Speeds under 0.1 m/s are rests and turn nothing, a twitch shorter than 3 cm rings
  nothing, and a pause of 0.5 s between two `move`s begins a new carry.
- **String.** `add` with `string` true ties a string to a ball, `length` metres from its end to
  the ball's surface: 0.35 m when absent, held between 0.1 and 0.8 m. The end lies on the floor
  beside the ball, 0.8 of the string toward the viewer. It is a kinematic body with no collider;
  the senses see the ball alone, a thing of kind `ball`. `swing` with a place holds the end there
  (inside the room, 0.01 m to 1.18 m high): it closes on the place as the hand does, 4 m/s at
  most, and a rope joint from it to the ball's middle keeps the ball within the string and a
  radius of it, so the ball hangs below the hand, lags behind it and swings past it. `swing`
  with `null` lets go: the rope goes and the end falls to the floor, where it lies. A ball that
  goes farther than its string from an end that lies drags the end along the floor behind it;
  a string that lies never holds the ball back. A hand that gives no place for 2 s lets go.
  Mochi taking the ball in its mouth takes it from the hand: the string drops, and a `swing`
  of a ball in the mouth is refused until Mochi lets it go. A ball moved by `move` or thrown by
  `toss` leaves the hand's string as well. `remove` takes the ball, its string's end and the
  rope. The scene gives a ball on a string `tether`, the middle of the end, and `string`, the
  length. A save holds the end and the length and no hand on the string: a string saved in the
  hand falls from where it was held.
- **Poked.** `poke` is a touch of the hand's finger: a lever drops its piece of food, a bell
  rings, a lamp and a radio switch, a wind-up mouse starts. Other things take no notice.
- **Needs.** Hunger, tiredness, boredom and loneliness rise on the needs' clock (`set_day`). Pain
  decays in physics time. Curiosity lowers boredom by a quarter of its amount. A voice lowers
  loneliness by 0.10, and the hand within 0.5 m lowers it by 0.02 per second.
- **Timers.** The `since` timers run in physics seconds and start at 1000 s, the timer of waking
  at 0.

## The nursery

`World::furnished(seed, difficulty)` draws a room from the seed: Mochi's place, heading and needs,
a bowl with 3 to 5 pieces of food, a bed, and 2 to 10 toys. With difficulty the bowl may stand
farther from Mochi, the toys grow in number and the food is mixed.

`play(Some(seed))` starts a scripted player that does what a player could do: the light dot
wanders, the hand comes and strokes or offers a treat, a toy appears, the bowl moves with its food
and is filled. The script moves the hand, the light and toys. It never moves Mochi.

## Saving

`save()` gives JSON with the things, their poses and speeds, Mochi's pose, the needs, the timers,
the hand, the light, the random state and the script. It holds no state of the physics engine.
`load()` builds the bodies again from that description. A loaded room goes on with the same
things at the same poses with the same needs; later steps are close to those of the saved room and
need not be equal bit for bit.

## Measured

On an Apple M4, one thread, release build (`cargo run --release --example speed`), a furnished
room of 15 things with the scripted player and answers that change at random every moment:

| What | Per processor second | Against real time |
| --- | --- | --- |
| Physics steps, no senses | 129,000 | 2,150 times |
| Moments (six steps, then the senses with `seen` and `lit`) | 5,200 | 520 times |

The WebAssembly module is 2,517,106 bytes (931,433 bytes after `gzip -9`), built with the local
home path mapped away (`RUSTFLAGS="--remap-path-prefix=$HOME=~"`), so the module holds no path of
the machine it was built on. It has no imports.

`cargo run --release --example smoke` and `node check/wasm_smoke.mjs` run the same 600 moments of
a furnished room with the scripted player. The native build (aarch64) and the WebAssembly build
(node 25) print the same hash of the scene text and the same hash of the exact state:
`scene 2f4680a50bead2da`, `state 95c9f0ca07ca3bee`.
