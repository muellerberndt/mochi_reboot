# The page of Mochi 2.0

This folder is the whole site: one page with Mochi's room, and a gallery of looks. It is made of static files. Any static host serves it as it is, and there is no build step.

The workflow `.github/workflows/pages.yml` publishes this folder to GitHub Pages on every push to `main` that changes it: https://floatingpragma.ai/mochi_reboot/

Mochi's room and Mochi's mind are WebAssembly modules that live in `wasm/`. The JavaScript here draws the room, takes the player's input, plays and records sound, and stores the pet. It holds no rules of the game and none of Mochi's behaviour.

## See it

```sh
cd web
python3 -m http.server 8000
```

- The room: <http://localhost:8000/>
- The room with the panels for work on Mochi: <http://localhost:8000/?dev=1>
- The gallery of looks: <http://localhost:8000/gallery.html>
- The renderer fixture: <http://localhost:8000/?fixture=1>

The page needs a server because browsers load modules and workers over http only.

## The files in `wasm/`

| File | What it is | Needed |
|---|---|---|
| `mochi_world.wasm` | the room: physics, senses, needs and pay | yes |
| `mochi_mind.wasm` | the mind | yes |
| `mochi_voice.wasm` | the ear and the voice | optional |
| `newborn.brain.gz` | the brain a new Mochi starts with (a state file of the brain core, `brain/export.py`, in gzip), read when the mind module asks for one and unpacked in the mind's worker | optional |

When a needed file is missing, the page names it and stops there.

The names the page calls inside each module are listed once: at the top of `js/sim-wasm.js` for the room and the mind, and at the top of `js/voice-wasm.js` for the ear and the voice. The same header describes the messages between the page and its two workers. The room runs in one worker at 60 steps a second, the mind in a second worker at 10 moments a second, and the room never waits for the mind.

Without `mochi_voice.wasm` the microphone reaches nobody, and its icon shows a stroke through it. The word chips of `?dev=1` send a stand-in code that carries no sound.

## The controls

The page shows the room, one big button and three small icons, and no text beside them. A new Mochi is in the room at the first visit.

- **Treat**, the big button or the space bar: gives Mochi a treat.
- **The pointer** is your hand in the room at all times. Move slowly over Mochi to stroke. Tap a thing to use it: a lever gives food, a bell rings, a lamp and a radio switch, a wind-up mouse runs. Press and move to carry: a toy follows the hand, a toy let go while the hand moves fast is thrown, and a bell shaken in the hand rings. The string from the toy box is a pom-pom on a string: press on the pom-pom or the handle and move, and the hand holds the string up and the pom-pom swings below it; let go, and the string drops to the floor. Press on Mochi and move, and the hand picks Mochi up and carries it; let go, and it is set down. Hold the hand at a thing to show it: while Mochi looks at the thing or at your hand, a soft light lies under the thing, and a word said in these moments is a name for it.
- **The toy box**, the first icon: pick a colour and a size, then drag a toy into the room, or tap a toy and tap the floor. To take a toy out of the room, carry it back onto the toy box. Escape puts the toy box away.
- **The microphone**, the second icon: one press turns it on, the next turns it off. The sound stays in your browser. A stroke through the icon means that the browser gave no microphone or that the page has no ear module. A word said at twice your usual level or more is a shout: it gives Mochi a fright, which stops what it was doing and costs trust as a rushing hand does. The page takes your usual level from the last words it heard and knows it from the third word on.
- **The brain**, the third icon or the key B: what Mochi's brain does, moment by moment, as a scan of a brain seen from the side, with the gold of dopamine where a moment brought more than it expected. On a desktop the scan is open from the first moment and stands where it hides the least of the room and of the controls, along a side of the page; on a phone or a tablet it starts closed. A press goes from off to a small brain beside Mochi, to the scan and back to off, and the page keeps the last choice.

Sound starts with the first press of the pointer or of a key. The gadgets make their own sounds: a radio that is on plays a little music-box tune, a phrase every 2 s and the whole song in 16 s; a wind-up mouse winds up and its clockwork ticks and whirrs while it runs; the lamp and the radio click when they switch; food from the lever plinks as it lands, and Mochi munches as it eats. The radio's tune leaves the microphone listening, and the browser's echo cancelling takes it out of what the microphone picks up.

Mochi works the things of the room itself as well. Its mouth eats food and carries a toy of up to 0.35 kg. A hop at a thing within reach in front of it is a paw: a ball, a block, a bell or a light box is kicked along the way Mochi faces, a bell rings, a wind-up mouse runs off that way, a radio and a lamp switch on or off, and a lever gives food. Lying down on the bed is its sleep. A kick goes where Mochi faces, so a treat each time the ball reaches the bowl can teach it to kick the ball there. The rules of the room, with their numbers, are in `world/README.md`.

What Mochi's mind holds shows in the room and nowhere else. Its mood and its trust are in its body: the step, the ears, the lids, how it holds itself before your hand. A fright, a stroke, a treat, a word it knows and a trick that was bound each have a move of their own. While a word it hears names a thing, a small cloud above its head shows that thing.

### The panels of `?dev=1`

With `?dev=1` in the address the page adds the panels for work on Mochi: the name plate with the keepsake file, the saved days and the diary; a tool bar with the light dot (L), the closer look (Z, or the mouse wheel) and the switch for the page's sounds; the word chips (a press says the word to Mochi's ear, and with the shift key down the word is shouted); the "Mochi's mind" panel with its switches for the marks in the room (believed places, focus, thought bubble, chips of pay); and a line of timings from the two workers. Under the flag H gives the hand back and T opens the toy box.

## What is stored

One Mochi lives in the browser's own storage (IndexedDB). The page saves without a word: every half minute, when Mochi lies down and when the tab is hidden. At the first visit of a new day it keeps the day before as a saved day, and it holds the last five. The keepsake is one `.mochi` file with the look, the room, the brain and the diary, and it opens on any device with this page. The keepsake file, the saved days and the diary are reached with `?dev=1`.

The page asks for no files but its own. It loads no fonts and no trackers.

## Address flags

- `?dev=1` adds the panels described above. It combines with the fixture: `?fixture=1&dev=1`.
- `?fixture=1` runs the renderer fixture: a canned stream of scenes for work on the drawing code. There is no pet and no brain in it, it stores nothing, and the page labels it for as long as it runs. It loads with this flag only.
- `?fixture=1&hz=20` sends the fixture's scenes at another rate, to check the blending between scenes.
- `?fixture=1&seed=7` draws the look of another seed.
- `gallery.html?start=25&n=48&cols=8` chooses the seeds of the gallery, and `&pose=tired`, `lying`, `speak` or `turn` chooses a pose.
- `?bridge=1` takes the mind from a local process in place of `mochi_mind.wasm`, as the next section describes. It combines with `?dev=1`.

## The bridge, a tool for work on the interactions

`nursery/bridge.py` runs the mind in a local Python process: the reference mind of the nursery with a brain of the library. It serves this folder and answers the room of the page moment by moment, so the page has a living pet in its own room, with the room's physics, and without `mochi_mind.wasm`. The page of a visitor never uses it. The process needs the Python library the nursery runs on, which the README of the repository names.

```sh
python nursery/compose.py brain.npz --size small        # a brain; keep the file outside the repository
python nursery/bridge.py --brain brain.npz              # the brain moves the body
python nursery/bridge.py --brain brain.npz --mother     # the mother of the nursery moves it, and the brain watches
```

- The room with the bridge: <http://127.0.0.1:8777/?bridge=1>
- The same with the panels: <http://127.0.0.1:8777/?bridge=1&dev=1>

With `?bridge=1` in the address the page starts `js/sim-bridge.worker.js` in the mind worker's place. It needs `wasm/mochi_world.wasm` and a bridge that answers, and it says so when none answers. From the first moment on, a label at the top of the page names who moves the body: the brain, or with `--mother` the mother. The mind panel of `?dev=1` names the same with the habit the mother shows, and it gives mood and trust as two numbers.

- `--mode alone` lets the brain learn from its pay, and `--save brain.npz` writes the brain at the page's saves and when the bridge stops. Without `--mode alone` the brain acts and learns nothing.
- Mood, trust, the memory of heard words and the map live in the bridge and begin afresh at every load of the page. The page stores the pet and its room. In the brain's place it stores a few bytes that say "bridge", and a brain stored before stays as it is. Browsers keep storage by address, so the pet of another address is not touched.
- The room never waits. When the bridge takes longer than a tenth of a second for a moment, the mind misses the moments in between, and the line of timings of `?dev=1` counts them. The mind reads the hand's speed over the time the room ran between two moments it was given, so a missed moment makes a calm hand no faster. `&pace=0.5` runs the room at half its speed, for a brain that takes up to a fifth of a second.
- The bridge serves one page at a time and listens on this machine only. `--port` chooses another port.
- `python nursery/bridge.py --check` proves the adapter between the room of the nursery and the room of the page, and prints the table of the conventions. It reads the room from its native library, which `cargo build --release` in `world/` builds.

## Where a module plugs in

`js/hooks.js` holds the places where sound code meets the page:

- `hooks.onUtterance(pcm, sampleRate)` gets every utterance the microphone caught, as mono `Float32Array`.
- `hooks.utteranceCode(pcm, sampleRate)` and `hooks.wordCode(text)` give the 208 numbers of an ear code.
- `hooks.voice(code, source)` gets a sound Mochi says.
- `hooks.showRecalled(recalled)` gets a memory the mind read back.

`js/voice-wasm.js` fills them from `mochi_voice.wasm`. `window.mochi` gives the same objects to the browser console.

## The code

| File | What it does |
|---|---|
| `index.html`, `css/style.css` | the page and its looks |
| `gallery.html`, `js/gallery.js` | the gallery of looks |
| `js/main.js` | wires the page together: treat, toy box, microphone, storage, start |
| `js/dev.js`, `css/dev.css` | the panels of `?dev=1`, loaded with the flag only: name plate, tool bar, mind panel, word chips, timings |
| `js/contract.js` | the names and numbers of the contract in `spec/interface.json`, and the frames the room uses |
| `js/sim.js` | the seam to the simulation: `start`, `send`, `onScene`, `onMind`, `save` |
| `js/sim-wasm.js` | the two workers, the export names and the messages |
| `js/sim-world.worker.js`, `js/sim-mind.worker.js` | the room at 60 steps a second, the mind at 10 moments a second |
| `js/sim-bridge.worker.js` | stands in the mind worker's place with `?bridge=1`: the mind in a local process |
| `js/wasm-abi.js` | loads a module and moves bytes in and out of its memory |
| `js/sim-fixture.js` | the renderer fixture |
| `js/voice-wasm.js` | the ear and the voice module |
| `js/room.js` | the dollhouse: floor, walls, light, camera |
| `js/view.js` | draws scenes, blended between the room's steps |
| `js/things.js` | a mesh for every kind of thing, built in code |
| `js/look.js` | a Mochi's look from its seed, its mesh and its poses |
| `js/thumbs.js` | small pictures of things for the toy box, the thought bubble and the name plate |
| `js/input.js` | the hand: tapping, carrying and throwing toys, carrying Mochi, placing toys, and the light dot of `?dev=1` |
| `js/overlays.js` | the mind panel and the marks in the room, for `?dev=1` |
| `js/ui.js` | treat button, toy box, and the message when the room cannot open |
| `js/audio.js`, `js/ear-worklet.js` | the page's small sounds, the gadgets' sounds and the microphone |
| `js/storage.js` | the stored pet, saved days and the keepsake file |
| `js/hooks.js` | where a module plugs in |
| `vendor/three/` | three.js 0.188.0, unchanged, with its licence and a note on its source |

Everything on the page is drawn by code. There are no model or audio files, and the one picture file is the icon of the tab, `favicon.svg`.

## Licence

GPL-3.0, as the repository. three.js in `vendor/three/` is under the MIT licence.
