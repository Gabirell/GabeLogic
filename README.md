# GabeLogic

A live visual programming system for games, in the spirit of Quartz
Composer: typed ports, values flowing through wires every frame (sub-patches next),
and the values shown on the wires as it runs. Each patch is readable
**Luau**, and Luau text reads back into a patch.

It grows out of the Logic tab of [Gabe Engine](https://github.com/Gabirell/gabeengine)
and will plug back into it.

## Status: version 1.8 (2026-12-01): save a group as a box (one box, used anywhere); 1.7 copy a group (⌘D); 1.6 groups inside groups; 1.5 Save this box as… (boxes of your own); 1.4 search in the code, click the code to pick a box; 1.3 comment frames; 1.2 time, memory, lists, mouse and gamepad; inside Gabe Engine

![GabeLogic](docs/shots/editor.png)

- **Editor**: canvas with typed wires and live values on them, boxes that
  glow as they run, renaming, icons and notes, box finder, inspector,
  undo, a stage seen from above, a console. See [GUIDE.md](GUIDE.md).
- **Luau both ways**: every patch is readable Luau; edit the code and the
  boxes follow. Hand-written code is kept as Lua code boxes, never lost.
- **122 boxes** (76 from Gabe Engine, among them the mouse and gamepad; 46
  GabeLogic's own: waves, smoothing, maths, vectors, colours, and in 1.2
  time, memory, lists and weighted random picks), each an editable
  `.luau` file in `boxes/`. Lists have their own wire type.
- **26 examples**: Gabe Engine's 18 Library cards and scenes, imported,
  plus live patches (1.2: *click-and-count*).
- **Tested**: `cargo test --workspace` (33 tests) and `gabelogic --check`.
  The engine's cards behave frame by frame the same here as with the
  engine's own Lua.
- **In Gabe Engine** (2026-11-30, engine branch `luau-gabelogic`): the
  Logic workspace's ✨ GabeLogic tab, patches beside the engine's boxes.
  The engine keeps a copy of `crates/gabe-patch`, `crates/gabe-patch-ui`,
  `boxes/` and `imports/` in its `gabelogic/`; changes go both ways.
- Not yet: sub-patches (see [ROADMAP.md](ROADMAP.md)).

```sh
cargo run --release -p gabelogic
```

## Documentation map

| File | What it holds |
|---|---|
| [PLAN.md](PLAN.md) | The plan, repo layout, milestones, open questions |
| [LOG.md](LOG.md) | What was done each session, with commits |
| [probes/luau-compat/README.md](probes/luau-compat/README.md) | Lua 5.4 vs Luau, measured |
| [GUIDE.md](GUIDE.md) | How to use it, with screenshots |
| [ROADMAP.md](ROADMAP.md) | What is next, and the ideas inbox (ideas are never deleted) |
| `crates/gabe-patch` | Patches, box files, patch ↔ Luau, stage, engine import, project folders |
| `crates/gabe-patch-run` | Runs patches live on Luau (the engine's `gabe.*` prelude) |
| `crates/gabe-patch-ui` | Canvas, code view, inspector, stage view, style (egui 0.29, for the engine too) |
| `app` | The `gabelogic` editor and its command line |
| `tools/engine-export` | Writes `boxes/engine` and `imports/engine-cards` from Gabe Engine |

## Working rules (from Gabe Engine's memory)

Verify by measuring; keep everything (no deleting ideas or old code, use
switches); everything editable, saved and exportable; plain docs with
screenshots; commit and push after each step. Gabe Engine is read only from
here until Gabriel decides how the two connect.

## Building

Needs Rust (on this Mac: `RUSTUP_HOME=/Volumes/Gabriel/rust/.rustup`,
`CARGO_HOME=/Volumes/Gabriel/rust/.cargo`). The editor needs nothing else.
`tools/engine-export`, `probes/` and `--build-examples` read Gabe Engine
cloned next to this repo (`../GabEngine`), without changing it.
