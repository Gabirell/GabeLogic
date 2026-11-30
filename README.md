# GabeLogic

A live visual programming system for games, in the spirit of Quartz
Composer: typed ports, values flowing through wires every frame, sub-patches,
and the values shown on the wires as it runs. Each patch is readable
**Luau**, and Luau text reads back into a patch.

It grows out of the Logic tab of [Gabe Engine](https://github.com/Gabirell/gabeengine)
and will plug back into it.

## Status (2026-11-30)

**Planning. No editor code yet.** Done so far:

- Read the engine's Logic system (boxes, compiler, recipes, `gabe.*` API).
- **Measured** whether the engine's Lua runs on Luau: all 89 scripts run,
  and 1 real difference was found (`math.atan` with two arguments, used by
  *Turn to face*). See [probes/luau-compat](probes/luau-compat/README.md).
- Wrote [PLAN.md](PLAN.md): what it is, the repo layout, milestones and
  **five questions waiting for Gabriel**.

## Documentation map

| File | What it holds |
|---|---|
| [PLAN.md](PLAN.md) | The plan, repo layout, milestones, open questions |
| [LOG.md](LOG.md) | What was done each session, with commits |
| [probes/luau-compat/README.md](probes/luau-compat/README.md) | Lua 5.4 vs Luau, measured |
| GUIDE.md *(from M2)* | How to use it, with screenshots |
| ROADMAP.md *(from M1)* | Ideas inbox and milestones (ideas are never deleted) |

## Working rules (from Gabe Engine's memory)

Verify by measuring; keep everything (no deleting ideas or old code, use
switches); everything editable, saved and exportable; plain docs with
screenshots; commit and push after each step. Gabe Engine is read only from
here until Gabriel decides how the two connect.

## Build the probe

Needs Rust (on this Mac: `RUSTUP_HOME=/Volumes/Gabriel/rust/.rustup`,
`CARGO_HOME=/Volumes/Gabriel/rust/.cargo`) and the engine cloned next to
this repo (`../GabEngine`). Steps in the probe's README.
