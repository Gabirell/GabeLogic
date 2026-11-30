# Roadmap

Ideas are never deleted: answered ones keep their answer.

## Done

| Version | What | When |
|---|---|---|
| 0.1 | Engine read, Luau probe, plan | 2026-11-30 |
| **1.0** | Patch model, patch ↔ Luau both ways, live Luau runtime, editor (canvas, inspector, code, stage, console), 99 boxes, 24 examples, guide | 2026-11-30 |

## Next

1. **Sub-patches (macros).** Select boxes → *Make a box of these* → one
   box with the ports you publish; open it to edit inside; take it apart
   again. In Luau: a `local function`. The engine already has
   `make_box` / `take_apart` to learn from.
2. **Plug into Gabe Engine** (decided 2026-11-30: GabeLogic crates inside
   the engine, its canvas in the Logic tab). Steps: the engine switches to
   Luau with the three measured fixes (probes/luau-compat), keeps Lua 5.4
   behind a build switch, adds GabeLogic's prelude helpers (`smooth`,
   `place`, `mix`), and hosts `gabe-patch-ui`. Needs Gabriel's go-ahead,
   since that edits the engine repo.
3. **3D stage through the engine's MCP** (127.0.0.1:4747) for patches that
   need real physics and movements (hits, falls, ragdolls).
4. **More boxes**: timers and sequences (A then wait then B as one box),
   lists, random choice, a state box ("remember which"), mouse, gamepad.
5. **Comment frames**: coloured areas behind a group of boxes with a
   title (Quartz Composer's notes).
6. **Search inside the code** and click a marker to pick its box.
7. **Box files written from the editor** ("Save this box as…").

## Ideas inbox

- Gabriel, 2026-11-30: "make it as easy as possible for non-programmers,
  with everything in the boxes also in the code panel". *Answer: 1.0
  writes every box to the code (loose boxes are listed by name and kept in
  the layout comment), and every code edit comes back to the boxes.*
- Gabriel, 2026-11-30: "rename boxes, add an icon or text in the middle,
  group colours, compatibilities". *Answer: done in 1.0 (title, icon, note;
  colours per group; colours and shapes per port type; ports that fit
  light up while wiring).*
- Gabriel, 2026-11-30: "maybe convert everything to Lua(u) or to Rust
  later, by stability, security and performance". *Advice in PLAN.md,
  "Rust or Luau, where".*
