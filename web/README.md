# The page of Mochi 2.0

This folder is the whole site: one page with Mochi's room, and a gallery of looks. It is made of static files. Any static host serves it as it is, and there is no build step.

Mochi's room and Mochi's mind are WebAssembly modules that live in `wasm/`. The JavaScript here draws the room, takes the player's input, plays and records sound, and stores the pet. It holds no rules of the game and none of Mochi's behaviour.

## See it

```sh
cd web
python3 -m http.server 8000
```

- The room: <http://localhost:8000/>
- The gallery of looks: <http://localhost:8000/gallery.html>
- The renderer fixture: <http://localhost:8000/?fixture=1>

The page needs a server because browsers load modules and workers over http only.

## The files in `wasm/`

| File | What it is | Needed |
|---|---|---|
| `mochi_world.wasm` | the room: physics, senses, needs and pay | yes |
| `mochi_mind.wasm` | the mind | yes |
| `mochi_voice.wasm` | the ear and the voice | optional |
| `newborn.brain` | the brain a new Mochi starts with, read when the mind module asks for one | optional |

When a needed file is missing, the page names it and stops there.

The names the page calls inside each module are listed once: at the top of `js/sim-wasm.js` for the room and the mind, and at the top of `js/voice-wasm.js` for the ear and the voice. The same header describes the messages between the page and its two workers. The room runs in one worker at 60 steps a second, the mind in a second worker at 10 moments a second, and the room never waits for the mind.

Without `mochi_voice.wasm` the word chips send a stand-in code that carries no sound, and the microphone reaches nobody. The page says so beside the microphone switch.

## The controls

- **Treat**, the big button or the space bar: gives Mochi a treat.
- **Hand** (H): the pointer is your hand in the room. Drag a toy to carry it. Move slowly over Mochi to stroke.
- **Light dot** (L): a dot of light on the floor that follows the pointer.
- **Toy box** (T): pick a colour and a size, then drag a toy into the room, or tap a toy and tap the floor. Drag a toy onto the bin to take it out.
- **Closer** (Z, or the mouse wheel): a closer look that stays with Mochi. The angle of the camera is fixed.
- **Voice**: the microphone. It is off until you turn it on, and the sound stays in your browser.
- **Word chips**: tap a word to say it to Mochi. The last chip adds a word of your own.
- **Mochi's mind**: the five needs, what each moment paid, and five switches for the marks in the room (beliefs, focus, thoughts, pay, needs).
- **The name plate**: the keepsake file, the saved days and the diary.

## What is stored

One Mochi lives in the browser's own storage (IndexedDB). The page saves every half minute, when Mochi lies down, when the tab is hidden and when you keep a day by hand. It keeps the last five saved days. The keepsake is one `.mochi` file with the look, the room, the brain and the diary. It opens on any device with this page.

The page asks for no files but its own. It loads no fonts and no trackers.

## Address flags

- `?fixture=1` runs the renderer fixture: a canned stream of scenes for work on the drawing code. There is no pet and no brain in it, it stores nothing, and the page labels it for as long as it runs. It loads with this flag only.
- `?fixture=1&hz=20` sends the fixture's scenes at another rate, to check the blending between scenes.
- `?fixture=1&seed=7` draws the look of another seed, and `&firstrun=1` shows the hatching panel.
- `?stats=1` shows the step times of the two workers.
- `gallery.html?start=25&n=48&cols=8` chooses the seeds of the gallery, and `&pose=tired`, `lying`, `speak` or `turn` chooses a pose.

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
| `js/main.js` | wires the page together: tools, treat, voice, storage, start |
| `js/contract.js` | the names and numbers of the contract in `spec/interface.json`, and the frames the room uses |
| `js/sim.js` | the seam to the simulation: `start`, `send`, `onScene`, `onMind`, `save` |
| `js/sim-wasm.js` | the two workers, the export names and the messages |
| `js/sim-world.worker.js`, `js/sim-mind.worker.js` | the room at 60 steps a second, the mind at 10 moments a second |
| `js/wasm-abi.js` | loads a module and moves bytes in and out of its memory |
| `js/sim-fixture.js` | the renderer fixture |
| `js/voice-wasm.js` | the ear and the voice module |
| `js/room.js` | the dollhouse: floor, walls, light, camera |
| `js/view.js` | draws scenes, blended between the room's steps |
| `js/things.js` | a mesh for every kind of thing, built in code |
| `js/look.js` | a Mochi's look from its seed, its mesh and its poses |
| `js/thumbs.js` | small pictures of things for the toy box and the thought bubble |
| `js/input.js` | hand, light dot, carrying and placing toys |
| `js/overlays.js` | the mind panel and the marks in the room |
| `js/ui.js` | treat button, toy box, word chips, panels |
| `js/audio.js`, `js/ear-worklet.js` | the page's small sounds and the microphone |
| `js/storage.js` | the stored pet, saved days and the keepsake file |
| `js/hooks.js` | where a module plugs in |
| `vendor/three/` | three.js 0.188.0, unchanged, with its licence and a note on its source |

Everything on the page is drawn by code. There are no model or audio files, and the one picture file is the icon of the tab, `favicon.svg`.

## Licence

GPL-3.0, as the repository. three.js in `vendor/three/` is under the MIT licence.
