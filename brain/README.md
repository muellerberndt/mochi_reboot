# cadence-core: a brain's moment in Rust

This crate runs a whole brain of the Cadence neural-network library in Rust. A brain is
composed and raised with the library in Python; its state crosses to this crate as one file of
named arrays; from there every moment of its life (the map's moment, the lived moment with its
learning, what it says, a rest) runs here, natively or in WebAssembly, with no Python in the
moment. The library's Python is the reference: each part of a moment computes what its Python
computes, and the checks in `check/` hold the two side by side.

The crate starts no thread. A moment runs on the thread that calls it.

## Where it came from

The Cadence library (`cadence-net`, GPL-3.0). The crate is the Rust core of the library's
research lane at commit `c38c001e`, carried from release 0.104.3 to release 1.0.0rc1, with the
whole brain's moment on top of its parts and a typed API for Rust callers. The crate is under
GPL-3.0-only, as the library is.

## The files

| path | what it holds |
|---|---|
| `src/lib.rs` | the crate's root: the C ABI (`core_*`), the probes of the primitives |
| `src/api.rs` | the typed API for Rust callers: `Animal` and the types of a moment |
| `src/state.rs` | named arrays (`CAD1`): the one format a state, a call's arguments and its answer cross in |
| `src/parts/` | the parts of a brain, one module each; `brain.rs` is the whole brain and its calls by name |
| `src/kernels/` | the compiled kernels of the settle, the lesson, the map and the bound records |
| `src/np.rs`, `src/rng.rs`, `src/ziggurat.rs` | NumPy's arithmetic and its generator, order for order and draw for draw |
| `py/cadence_core/` | the Python side: `pack` and `unpack` of named arrays, `Core` (the shared library through `ctypes`), and a twin of each part that takes its state from the library's object |
| `compose.py`, `export.py` | compose the pet's brain with the library, or take a brain the library saved, and write its state file |
| `check/` | the checks against the library, the WebAssembly host, the timings |
| `tests/` | Rust tests of the typed API and of malformed input |
| `adapters/mind_port.rs` | the port of a mind crate to `Animal` (a file the crate does not compile) |

## Building

    cargo build --release                                    # target/release: the shared library and the rlib
    cargo build --release --target wasm32-unknown-unknown    # target/wasm32-unknown-unknown/release/cadence_core.wasm

Both build with no warning on Rust 1.95. The WebAssembly target comes with
`rustup target add wasm32-unknown-unknown`. `.cargo/config.toml` builds that target with
128-bit SIMD (`+simd128`), on whose lanes the kernels are written; cargo reads the file when it
is run in the crate's folder. A build without the flag gives the same bits and takes half as
long again for a lived moment of the tests' small brain.

The module imports nothing and brings its own memory. It is about 1.7 MB and exports
`memory`, the nine functions of the C ABI below, the kernels (`settle_rows`, `map_settle`,
`bound_recall` and 24 more, each `#[no_mangle]`), and the linker's `__data_end` and
`__heap_base`. `node check/wasm_host.mjs MODULE --exports` lists them.

A release build ends the process at a panic (`panic = "abort"`); in WebAssembly that is a
trap. `cargo build --profile quick` is a quicker build with the same arithmetic.

## Composing and saving a state file

    python compose.py --out mochi.cad1                        # the pet's brain, standard size
    python compose.py --size large --seed 3 --out large.cad1
    python compose.py --modules 32,16,16 --code 64 --bound 64 --out tiny.cad1
    python export.py brain.npz --out mochi.cad1               # a brain the library saved
    python check/composed.py --size tiny --out target/test/tiny.cad1

`python` is an interpreter with `cadence-net` 1.0.0rc1 installed. `compose.py` composes the
pet's brain with the library: the senses in the order and at the widths of the contract
(`../spec/interface.json`, its `brain_senses`; `--spec` names another file), the eyes as the
fields of the look, a map of the room, the action slots and the pet's options. `--size` is
`small`, `standard` or `large`; `--modules`, `--code` and `--bound` give the three widths of a
size on their own; `--genes` lays options of `Brain.compose` over the pet's and `--retune`
changes settings after composing, each as JSON. `export.py` takes a brain the library saved
with `Brain.save`. Both write the brain's whole state as named arrays, and both refuse a brain
with a part the core holds no port of, with the reason. `check/composed.py` composes by a
size's name for the Rust tests and the timings.

A living brain's state is saved by `Animal::save` (Rust), by `core_brain_export` (the C ABI),
or by `Core.brain_state` with `pack` (Python); what is saved loads again with `Animal::load`
or `core_brain_new`.

## What the core holds and refuses

A state file holds the parts of the pet's composition and of the school's: the arousal, the
sparse code, the working memory, the history, the recall memory, the place records
(`hippocampus`), the episodic records, the bound records, the surprise and the orienting, the
map, the graph, the hearing, the learner, and the actor with its critic.

The episodic records (`memory_choice`) are those the school composes with
(`compose.SCHOOL_MEMORY`): the place records vote on the choice, the vote is keyed in a
temporal context (`memory_context`), and a store of direct payments extinguishes a vote that
stopped paying (`memory_extinction`). The trust in each read crosses as the brain holds it,
learned or the plain mean. The calls of a pet's life run them: the vote at every choice and at
the brain's own best guess, the outcome of a paid act with the replay of its path, the outcome
that wakes a calm brain, the demonstration a lesson shows (`record_demo`), the fading of the
eligibility, `reset`, `Animal::save` and `Animal::load`. A lesson that keeps a demonstration
labels every slot of its rows; a row with an open slot is refused, as the library refuses it.
`check/life_check.py --school` composes such a brain, `--brain FILE` lives on a brain the
library saved.

`compose.py`, `export.py` and `cadence_core.parts.brain.state_of` refuse, with the reason, a
brain with a learned code, fields, ports, an efference copy, a message, long-term records
beside the bound ones, the moment of the host's parts (`compiled_moment`), no sparse code or no
arousal, and one that stands between `act` or `wait` and what follows them; and episodic
records with a hold (`memory_context_hold`), without a temporal context, without an
extinction threshold, or keyed with a separator. In a call the core refuses what it holds no
port of, where the library goes on: the end of an attempt (`done`), a lesson of targets or of
weights other than one, `live`'s `lesson=` and a `bootstrap`.

The core takes one argument the library's `live` does not: `slot_heat`, a factor a motor slot on
the temperatures an aroused moment draws its answers at. The pet's mind draws its lie slot so
(`mind.posture` of the contract); on the library's side the mind gives the same factors to the
brain's choice (`nursery/mind.py`, `Mind._posture`). `check/life_check.py --slot-heat` lives both
sides with the factors: on 150 moments of the small pet, 119 of them aroused, every answer and
every entry of the state came out to the bit or within 1e-9.

## The typed API (`cadence_core::api`)

For a Rust caller that uses the crate as a library: a native runner, or the module of a page.
Each function packs its arguments as named arrays, makes one call by name on the brain
(`parts::brain::Brain::call`) and unpacks the answer into plain types. It holds no arithmetic
of its own, so the path the checks hold against the library is the path a caller runs.

    let mut animal = Animal::load(&bytes)?;                 // the bytes of a state file
    let mut seen = Observation::new();
    seen.sense("ring", &ring).field("eyes", "hue_a", &hue);  // a sense left out is silent
    animal.map_moment(&reports, &[], Some(&lit))?;           // the map's moment
    let answers = animal.live(&seen, Some(pay), false)?;     // one answer for each action slot
    let bytes = animal.save();

`Answer<T>` is `Result<T, Failure>`. A `Failure` holds a text and whether it is a refusal of
the brain (the library's `ValueError` or `RuntimeError`, in the library's words) or a fault
(named with its call). `Animal` is `Send` and `Clone`; a clone lives on its own.

| function of `Animal` | what it gives |
|---|---|
| `load(bytes) -> Answer<Animal>`, `save() -> Vec<u8>`, `state() -> Named` | a brain from a state file, and its state back |
| `layout() -> &Layout`, `senses()`, `sense(name)`, `slots()`, `map_centers()` | the senses with their columns and fields, the action slots, the map |
| `live(&Observation, pay: Option<f64>, rest: bool) -> Answer<Vec<i64>>` | one lived moment: the answer of each slot |
| `lesson(&[Observation], &[Vec<i64>]) -> Answer<Vec<(String, f64)>>` | a lesson with shown answers (`OPEN` for a slot left open): the teaching report |
| `say(&Observation) -> Answer<Said>` | what the bound records say, with where the sound came from |
| `reset() -> Answer<()>` | every stream afresh |
| `status() -> Answer<Status>` | a pending act, the temperature, the arousal's level and threshold, whether records are held, the recall memory's consolidation |
| `retune(temperature)`, `retune_settings(&[(&str, f64)])` | the choice's temperature; settings by the library's names, all or none |
| `set_slot_heat(Option<Vec<f64>>)` | a factor a motor slot on the temperature where `live` draws its answers (the pet's `mind.posture`), None for the brain's own; no part of the state |
| `set_arousal(level)` | the arousal's level |
| `surprise() -> Answer<Vec<f64>>`, `focus() -> Answer<Option<Focus>>` | the brain's surprise, the one place attended |
| `view() -> Answer<Option<BrainView>>` | what the page's brain view reads after a moment: the settled activation of every neuron, the mean of the latest dopamine, and whether an outcome set it since the view before (`dopamine_new`, with the count `dopamine_set`); None before the first moment |
| `populations() -> Vec<(String, Range<usize>)>`, `sense_neurons() -> Vec<(String, Vec<usize>)>` | the neurons of each population of the connectome by name; the observation neurons of each sense |
| `gains(&[[f64; 2]]) -> Answer<Vec<f64>>`, `bearing([f64; 2]) -> Answer<Option<f64>>` | the orienting's gain at places, the direction to the focus |
| `map_moment(seen: &[Report], heard: &[Report], lit: Option<&[bool]>)` | one moment of the map |
| `things() -> Answer<Vec<Thing>>` | every thing the map holds |
| `where_is(kind)`, `where_is_value(group, value) -> Answer<Vec<[f64; 2]>>` | the places of a kind, of a value |
| `what_is_at(Kept) -> Answer<Option<usize>>`, `thing_at(Kept, body, heading) -> Answer<Option<ThingAt>>` | the thing on the cells kept (`Kept::Near` or `Kept::Cells`) |
| `map_read()`, `map_reset()`, `map_surprise() -> Answer<Option<&[f64]>>` | the map's read, its emptying, its surprise at each cell |
| `call(name, &Named) -> Answer<Named>` | any call by name, on named arrays |

The senses are those the brain was composed on, in the order of the observation's columns.
The sense `space` is the map's read and the brain's own: a caller leaves it out. A brain with a
voice hears what it says under the sense `voice`. In a life the brain refuses a pay with no
act awaiting one, and it refuses a lesson until `reset`.

The readings (`things`, `focus`, `gains`, `bearing`, `surprise`, `status`, `view`,
`map_read`, `map_surprise`) leave the brain as it is.

`view` gives what the page's brain view reads (`nursery/brainview.py`, `BrainReading`): the
settled activation of the actor's state, one number a neuron of the connectome, and the
actor-critic's latest dopamine, the prediction error of the latest outcome that learned.
`Animal` keeps the count of outcomes it saw, so `dopamine_new` holds at the first view after
the outcome that set the dopamine and at no later one. The regions are the populations of the
connectome (`layout` gives each as `population.<name>`, its neurons' start and stop; a state
file holds them as `spine.population.<name>`) and the senses' neurons of the population
`observation`, which starts at the observation's first column (`sense_neurons`). `python
check/brain_view.py 120 --brain FILE --lessons` reads the core's numbers with the page's own
reading beside the library's brain over a pet's life. The map's questions (`where_is`, `where_is_value`,
`what_is_at`, `thing_at`) count as the map's work and take `&mut self`.

## The C ABI

For a host outside Rust: the shared library through `ctypes` (`py/cadence_core`), or the
WebAssembly module through its exports (`check/wasm_host.mjs`).

| function | what it does |
|---|---|
| `core_version() -> u32` | the version a caller checks first (1) |
| `core_buffer(n) -> *mut u8` | room of `n` bytes for the caller's input; null where no room is held |
| `core_release(p, n)` | releases room of `core_buffer`, or an output, with the length it was given |
| `core_brain_new(state, len) -> i64` | a brain from a state file: its handle (0 or more) |
| `core_brain_call(handle, method, len, args, len, out, out_len) -> i32` | one call by name on named arguments |
| `core_brain_export(handle, out, out_len) -> i32` | the brain's whole state |
| `core_brain_drop(handle)` | lets the brain go |
| `core_call(part, len, method, len, state, len, args, len, out, out_len) -> i32` | one call of one part on its state, for the replay checks |
| `core_probe(name, len, input, len, out, out_len) -> i32` | one primitive on named arrays, for the check against NumPy |

An output is written to room of the core's, its address and length given through the two
cells `out` and `out_len`; the caller copies it and calls `core_release`. The codes: 0 an
answer, -1 a name that is no UTF-8 or a null cell for the output, -2 bytes that are no named
arrays, -3 a fault, -4 a handle that holds no brain, -5 a refusal of the brain. A handle names
its brain alone: after `core_brain_drop` it names nothing, also when another brain takes its
place in the table.

In WebAssembly an address and a length are 32 bits. The module's memory may grow in any call,
and a grown memory is another buffer: a host takes its view of the memory anew after every
call and checks each address and length against the memory's size. A dimension of a named
array beyond 32 bits is refused as bytes that are no named arrays.

Named arrays (`CAD1`) are little-endian: the magic, the count of entries (u32), then for each
entry its name's length (u16) and name, its type (u8: 1 float64, 2 int64, 3 bool, 4 uint64),
its count of dimensions (u8) and its dimensions (u64 each), and its data, padded to a multiple
of eight bytes.

## The calls by name

`Animal::call`, `core_brain_call` and `Core.brain_call` take these. Observations cross by
sense: `senses.<name>` (float64, rows by the sense's width), and for a sense given by its
fields the mark `senses.<name>/` (empty) followed by each `senses.<name>/<field>`. A sense left
out is silent.

| name | arguments | answer |
|---|---|---|
| `live` | observations (one row), optional `reward` float64 (1), `rest` (any entry), `slot_heat` float64 (slots) | `action` int64 (1, slots) |
| `lesson` | observations, `labels` int64 (rows, slots; -1 an open slot), optional `record_demo` bool (false: the episodic records keep no demonstration of the lesson) or `record_demo.rows` bool (rows) | the teaching report, a float64 a reading |
| `say` | observations | `said` float64 (rows, the voice's width) |
| `bound.said_from` | none | `said_from` int64 (streams; -1 nothing, 0 said, 1 heard, 2 babble) |
| `reset` | none | none |
| `status` | none | `pending` bool, `temperature` float64, `arousal.level` and `arousal.threshold` float64 (with an arousal), `records` bool, `recall.consolidation` float64 (with a recall memory) |
| `retune` | settings by the library's names, a float64 of one entry each: `temperature`, `recall_consolidation`, `actor_eta`, `actor_eta_bias`, `actor_eta_critic`, `actor_entropy`, `arousal_threshold`, `arousal_heat`, `memory_rate`, `memory_amplitude` | none |
| `arousal.set` | `level` float64 | none |
| `surprise.moment` | none | `moment` float64 (streams) |
| `view` | none | `activation` float64 (neurons; absent before the first moment), `dopamine` float64 (streams) and `dopamine.mean` float64 (absent before the first outcome that learned), `dopamine.set` int64 (the outcomes that set it since the brain was made from its state) |
| `focus` | none | `focused` bool, `focus.place` float64 (2), `focus.sense`, `focus.index`, `focus.held` int64, `focus.salience` float64, `focus.turned` bool |
| `orienting.gains` | `places` float64 (k, 2) | `gains` float64 (k) |
| `orienting.bearing` | `origin` float64 (2) | `found` bool, `bearing` float64 |
| `layout` | none | `senses.<name>` and `senses.<name>/<field>` int64 (start, stop), `inputs`, `sensory`, `slots`, `population.<name>` int64 (start, stop), `map.cells`, `map.units`, `map.width`, `map.value.<name>` int64 (start, stop), `map.centers` float64 (cells, 2) |
| `map.moment` | `reports.kind` int64 (r), `reports.place` float64 (r, 2), `reports.sense` int64 (r; 0 seen, 1 heard, 2 felt), `reports.values` float64 (r, v), `reports.named` bool (r, v), `lit.kind` int64 (0 nothing said, 1 flags), `lit.flags` bool (cells) | none |
| `map.things` | none | `things.kind`, `things.state`, `things.since` int64 (n), `things.place` float64 (n, 2), `things.cells`, `things.cell_bounds`, `things.pieces`, `things.piece_sizes` int64, `things.moving` bool (n), `things.velocity` float64 (n, 2), `things.values` int64 (n, groups) |
| `map.thing_at` | `body` float64 (2), `heading` float64, and `place` float64 (2) with optional `within`, or `cells` bool (cells) | `found` bool; where found `kind`, `values`, `place`, `bearing`, `distance` |
| `map.where_is` | `kind` int64 | `places` float64 (k, 2) |
| `map.where_is_value` | `group` int64, `value` int64 | `places` float64 (k, 2) |
| `map.what_is_at` | `place` float64 (2) with optional `within`, or `cells` bool (cells) | `kind` int64 (-1 nothing) |
| `map.observation` | none | `observation` float64 (the width of the sense `space`) |
| `map.surprise` | none | `last` float64 (cells), absent for a map with no surprise |
| `map.reset` | none | none |

The brain holds further calls for the checks (`learn`, `rest`, `places`, `last_rest`,
`map.sheet`, `map.forecast`, `map.moves`, and `_observations`, `_settled`, `_surprised`,
`_choose` into the middle of a moment); `src/parts/brain.rs` states them.

## The checks

The checks run the library beside the core. `python` is an interpreter with `cadence-net`
1.0.0rc1; the shared library is the one `CADENCE_CORE` names (`target/release` of this crate
without it); Node is the program `node`, or the one `NODE` names. With `CADENCE_CORE_TRACE`
set the shared library says on the standard error why a call was refused or a state was not
taken.

    python check/primitives.py            # the generator, the sums, the selection against NumPy, bit for bit
    python check/replay.py map 30         # each call of one part in a life of 30 moments, replayed in the core
    python check/life_check.py 120        # a life of 120 moments on the library's brain and in the core
    python check/map_life.py              # the map on a life that teaches its physics
    python check/inorder.py check/life_check.py 120    # a check beside the library with its products summed in order (macOS)
    python check/timing.py                # the time of a moment (below)
    python check/brain_view.py 120        # the page's brain view read from the core beside the library's

`check/inorder.py` starts a check with a small library inserted that sums the products of the
platform's BLAS in order, as the core sums them; its head gives the one command that builds
`check/inorder/inorder.c`.

Each of `primitives.py`, `replay.py` and `life_check.py` takes the WebAssembly module in the
place of the shared library, run through Node:

    python check/life_check.py 120 --wasm target/wasm32-unknown-unknown/release/cadence_core.wasm
    python check/life_check.py 120 --wasm both:target/wasm32-unknown-unknown/release/cadence_core.wasm

With `both:` every call is made on the shared library and on the module and the two answers
are held against each other bit for bit; the check reads the shared library's answers, and a
last line says how many calls the two builds answered with the same bits.

The Rust tests need a state file, which the first command composes (large test data is kept
out of the crate; with no file the tests say so and pass without a brain):

    python check/composed.py --size tiny --out target/test/tiny.cad1
    cargo test --profile quick

`tests/api.rs` holds the typed calls against the same calls by name, bit for bit, over a life,
a lesson, the map's questions and a saved state. `tests/bad_input.rs` gives every call its
arguments changed in every way a caller can get them wrong and names each case that ends in a
panic; two of its tests are marked as failing with the reason, and run with `-- --ignored`.
`CADENCE_CORE_STATE` names another state file.

## Native beside WebAssembly

The two builds follow the arithmetic of the Python on their platform, so that each is held
against its own reference. They differ in three places, each in the last places of a number:

* `c + a * b` in the generator's `normal` and `uniform` is one fused rounding on macOS on ARM,
  as in NumPy's build there, and two roundings elsewhere, as in NumPy on Linux and under
  Pyodide (`muladd` in `src/rng.rs`);
* `exp`, `log`, `log1p`, `tanh`, `pow` and the other functions of the C library are the
  platform's natively and musl's in the module, as the `libm` crate carries it (`src/np.rs`);
* `np.tanh` of an array is NumPy's own routine on ARM and on x86 with AVX2 and FMA, and the C
  library's `tanh` in the module (`tanh_ufunc` in `src/np.rs`).

On an Apple M4 the two builds answered 2075 of the 2101 probes of `primitives.py` with the same
bits, and four in five of the calls of a life of 120 moments. Where two numbers of such a life
differ, they differ by less than 1e-9: the largest gaps met in two lives were 1.1e-10 and
2.5e-13, each in the state at the life's end. Held against the library on that machine, the
answers and the state of either build lie within 1e-9 of the library's over such a life.
`primitives.py` passes for the shared library there. For the module it names as apart the
generator's `normal` and `uniform`, three in a million draws of `standard_normal`, and the two
`tanh` lines: the three places above.

## Timings

Milliseconds inside the core's exported function, release builds, one thread, an Apple M4
with other work running beside (two runs of one build differed by up to a quarter), Node 25.8.
A brain that has lived 30 moments, then 100 moments timed. The senses hold a number on every
unit, three things are seen with their looks, two fifths of the map are in view. The time
holds the reading of the arguments from their named arrays, the call and the writing of the
answer; it holds neither the packing in Python nor the copies into and out of the module's
memory. `python check/timing.py` (with `--wasm MODULE` for the module) gives the table.

| brain | build | `live` with pay: mean, median, slowest | the whole moment of a page: mean, median, slowest | a rest, once |
|---|---|---|---|---|
| standard (modules 128, 64, 64; code 256; bound 256) | native | 66.7, 62.4, 110.9 | 73.4, 68.4, 120.7 | 127.2 |
| standard | WebAssembly | 55.5, 55.6, 76.3 | 61.1, 61.0, 85.9 | 163.8 |
| large (modules 256, 128, 128; code 512; bound 512) | native | 89.4, 87.7, 113.1 | 95.0, 93.5, 119.2 | 105.8 |
| large | WebAssembly | 87.9, 85.3, 120.8 | 93.3, 90.0, 127.7 | 96.0 |

The whole moment of a page is the map's moment (5 to 6 ms), `map.things` (0.4 ms),
`orienting.gains`, `focus`, `live`, and the readings after it (under 0.05 ms together).

In a sampled run of the standard brain about three fifths of a lived moment went to the one
question its surprise asks the map (`thing_at`, a settle of the map, a quarter of the moment
in the C library's `exp`), a fifth to the learning from the pay, and a twentieth to the
brain's own settle. The map is the same for every size of brain, so a brain of narrow modules
lives a moment little faster.

The standard brain's state file is 33,195,944 bytes and loads in 30 to 70 ms natively and in
57 to 97 ms in the module; the large one is 100,462,792 bytes and loads in 85 to 115 ms and
in 140 to 230 ms. After the load, 131 moments and one save, the module's memory stood at
222,035,968 bytes for the standard brain and at 549,584,896 bytes for the large one; a
WebAssembly memory does not shrink.

## Parity

Runs on an Apple M4 against `cadence-net` 1.0.0rc1, on a school's brain (`compose.SCHOOL` with
`compose.SCHOOL_MEMORY`, schooled and saved by the library, `--brain FILE`) living the pet's
life with lessons (`--lessons`). A float apart by more than 1e-9 fails a check; every run
below holds none.

| part | calls | largest gap |
|---|---|---|
| `episodic` (`replay.py episodic 40 --stream`) | 762 | 4.4e-16 |
| `synaptic`, the place records (`replay.py synaptic 40 --stream`) | 724 | 3.3e-16 |
| the whole brain, natively (`life_check.py 240`, a session at moment 200) | 240 moments, 8674 answers, the state at 7 checks | 6.6e-14 in the answers, 2.4e-11 in the state |
| the whole brain with rests and its own consolidation (`life_check.py 220 --rests`) | 220 moments, 7969 answers | 1.4e-13 in the answers, 2.3e-11 in the state |
| the whole brain, native beside WebAssembly (`life_check.py 120 --wasm both:`) | 1246 calls of the core, 999 with the same bits in both builds | 1.5e-11 between the builds, 5.5e-14 in the answers and 2.4e-11 in the state against the library |
| `view` with the page's reading (`brain_view.py 120`) | 120 readings, 108 with a new dopamine | 3.2e-14 |
| a brain with an observer region (`life_check.py 12 --school --genes '{"observers": [64]}'`) | 12 moments, 469 answers | 0 in the answers, 1.4e-14 in the state |

The largest gap of the state in these runs lies in the actor's consolidated shares
(`basal_ganglia.consolidated.scale`).

## License

GPL-3.0-only.
