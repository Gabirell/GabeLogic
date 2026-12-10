# GabeLogic

[![CI](https://github.com/Gabirell/GabeLogic/actions/workflows/ci.yml/badge.svg)](https://github.com/Gabirell/GabeLogic/actions/workflows/ci.yml)

**A live visual programming tool for games.** Wire boxes together, watch the values flow through the wires as
it runs, and get readable **Luau** code out of it. Edit the code and the boxes follow.

In the spirit of Quartz Composer: typed ports, values flowing every frame, and boxes that glow while they run.

![GabeLogic](docs/shots/editor.png)

> **Status: early but working (version 1.9, December 2026).** It builds on macOS and Linux, all 43 tests pass and
> the 26 examples run. Expect changes while it grows. Made by [Gabriel Netto](https://gabrielnetto.com).

## See it

| | |
|---|---|
| ![A live patch: a wave drives colour and size](docs/shots/breathing-lamp.png) | ![An imported Gabe Engine card: the door](docs/shots/door.png) |
| **A live patch**: a wave drives a lamp's colour and size | **A game card**: the door, imported from Gabe Engine |
| ![Click and count: a traffic light](docs/shots/click-and-count.png) | ![Several boxes as one group](docs/shots/sub-patch.png) |
| **Time and memory boxes**: a traffic light, click to count | **Groups**: three colour boxes become one |
| ![Comment frames on the Breathing lamp](docs/shots/frames.png) | ![Search in the code picks the box on the canvas](docs/shots/code-search.png) |
| **Comment frames** to keep big patches readable | **Search in the code**: the found line picks its box |

**New here? [Getting started: your first patch in 10 minutes](docs/GETTING-STARTED.md).** Everything else is in the [guide](GUIDE.md).

## What it does

- **Editor**: canvas with typed wires and live values on them, boxes that glow as they run, renaming, icons and
  notes, box finder, inspector, undo, a stage seen from above, and a console. See [GUIDE.md](GUIDE.md).
- **Luau both ways**: every patch is readable Luau. Edit the code and the boxes follow. Hand-written code is kept
  as Luau code boxes and never lost.
- **133 boxes**: 87 from Gabe Engine (events, values, movement, scene, mouse and gamepad) and 46 of GabeLogic's
  own (waves, smoothing, maths, vectors, colours, time, memory, lists, weighted random picks). Each box is an
  editable `.luau` file in `boxes/`.
- **Groups**: several boxes become one (⌘G), groups inside groups, copy a group (⌘D), and
  **save a group as a box** to use it anywhere.
- **Your own boxes**: *Save this box as…* writes a box file of your own (`boxes/mine/`).
- **Comment frames**, **search in the code**, and **menus** for box inputs that have a fixed list of choices.
- **26 examples**: 18 game "cards" (door, lift, coin, guard…), 2 scenes, and 6 live patches.

## Build and run

1. Install Rust: <https://rustup.rs>
2. On Linux, also install the window libraries (Debian/Ubuntu):
   `sudo apt install pkg-config libxkbcommon-dev libgl1-mesa-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libudev-dev`
3. Run it:

```sh
git clone https://github.com/Gabirell/GabeLogic.git
cd GabeLogic
cargo run --release -p gabelogic
```

Check everything works: `cargo test --workspace` and `cargo run --release -p gabelogic -- --check`.

## Gabe Engine

GabeLogic grows out of the Logic tab of **Gabe Engine**, Gabriel's game engine (not public yet), and plugs back
into it. The engine's boxes and example cards are included here as files, so GabeLogic works on its own.
`tools/engine-export`, `probes/` and `--build-examples` need the engine and are only for its development.

## Inside the repo

| Where | What |
|---|---|
| [docs/GETTING-STARTED.md](docs/GETTING-STARTED.md) | Your first patch, step by step (the steps are in `docs/tutorial/`) |
| [GUIDE.md](GUIDE.md) | How to use it, with screenshots |
| [ROADMAP.md](ROADMAP.md) | What is next, and the ideas inbox |
| [PLAN.md](PLAN.md) · [LOG.md](LOG.md) | The plan, and what was done each session |
| `crates/gabe-patch` | Patches, box files, patch ↔ Luau, stage, engine import, project folders |
| `crates/gabe-patch-run` | Runs patches live on Luau |
| `crates/gabe-patch-ui` | Canvas, code view, inspector, stage view, style (egui 0.29) |
| `app` | The `gabelogic` editor and its command line |

## Contributing

Ideas, bug reports and pull requests are welcome: [open an issue](https://github.com/Gabirell/GabeLogic/issues/new/choose), or see [CONTRIBUTING.md](CONTRIBUTING.md). Every push is built and tested on macOS and Linux (the CI badge above).

## License

[MIT](LICENSE) © 2026 Gabriel Netto · **More tools, games and art: [gabrielnetto.com](https://gabrielnetto.com)**

