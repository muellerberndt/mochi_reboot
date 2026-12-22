# Mochi 2.0

A virtual pet whose brain is a [Cadence](https://github.com/muellerberndt/cadence) neural network
(release 1.0.0rc1). Mochi lives in a small physical room that its player furnishes. It sees, hears,
keeps a map of where things are, remembers, rests, and learns from what its life pays.

The page runs no Python: the brain, the room and the mind between them are Rust compiled to
WebAssembly.

## Layout

| Folder | What it holds |
| --- | --- |
| `spec/` | `interface.json`, the contract between the room, the mind and the page: senses and their widths, the six action slots, needs, pay, the scene format |
| `brain/` | The Cadence brain's moment in Rust, checked against the Python library |
| `world/` | The room in Rust with Rapier 3D: body, toys, the senses the room owns, needs and pay |
| `web/` | The page: the room in three.js, the player's tools, storage |
| `nursery/` | Where a young Mochi is schooled before it reaches a player: the reference mind in Python, a mother that shows the basic habits, a keeper, and the test battery |

## The nursery

`nursery/` runs on the Python library (`pip install "cadence-net[fast]==1.0.0rc1"`).

```sh
python nursery/school.py --out runs/a --seed 0 --moments 50000 --wean 10000
python nursery/battery.py runs/a/brain.npz --out runs/a/battery.json
```

`school.py` gives a young Mochi a life in furnished rooms with a mother and a keeper and writes
its brain. `battery.py` counts what the schooled brain does alone in scripted scenes: eating when
hungry, walking back to food it saw, leaving food when fed, sleeping when tired, going to a new
toy, what it says of a named thing, and whether treats change how often it hops.

## Licence

GPL-3.0, as the Cadence library.
