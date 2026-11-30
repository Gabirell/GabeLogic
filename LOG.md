# Work log

Newest first. Each entry: what was done, what was measured, the commit.

## 2026-11-30 (later): version 1.0

Gabriel's answers: recommendations 1–4; everything in Lua/Luau except the
engine core; both demos, chosen per case. Mid-way he asked for an intuitive,
modern look after Quartz Composer 4 (group colours, port compatibility,
rename, icon or text in the box) and then: "continue until a full V 1.0,
make tests before confirming".

Built (commits 1a3a6ee, 0dd6e6e, then this one, tag v1.0.0):
- `tools/engine-export`: the engine's 71 boxes as `.luau` files and its 18
  cards as graph JSON (Turn to face changed to `math.atan2`).
- `gabe-patch`: types, box files, patches with title/icon/note, patch →
  Luau (markers, typed locals, layout comment), Luau → patch (template
  matching, hand code kept as Lua code boxes), stage, engine import (cards,
  `.gabe` scenes), project folders.
- `gabe-patch-run`: live Luau runtime on the engine's `gabe.*` prelude,
  commands on a flat stage, boxes that ran, values on wires, budget.
- `gabe-patch-ui`: canvas, code view, inspector, stage view, style.
- `app` (`gabelogic` 1.0.0): the editor, examples builder, `--check`,
  screenshot mode. 28 GabeLogic boxes; 24 examples.

Measured:
- 23 tests pass; `gabelogic --check`: 24 of 24 examples fine.
- All 18 cards: the same world, texts and numbers every frame for 6 s as
  the engine's own Lua (14 visibly act on the flat stage; Guard, Thrower,
  two hit cards need facing or physics).
- All 99 boxes compile, run and read back.

Bugs the tests and screenshots found and fixed:
- Luau's `if … then … else` expression was counted as a block (box Choose).
- `nil` on a wire showed nothing (Hit by, The copy made).
- A `]]` inside a box file's code ended its long string (X of vector).
- Code holes took the least code, so a code box split on reading again.
- Symbols showed as □ (egui fonts): system symbol fonts are added as fallbacks.
- Show value stacked a new text every frame.
- Imported engine boxes overlapped (smaller in the engine): `untangle`.
- Canvas fitted before the panels had their size: it re-fits for 4 frames.

Not done (plainly): sub-patches; joining Gabe Engine; a 3D or physics
stage. All in ROADMAP.md. UI clicks were checked through screenshots and
the code, not by a person clicking.

## 2026-11-30: start, engine read, Luau probe, plan

- Cloned the empty repo (MIT licence, initial commit 3b12e1c).
- Read Gabe Engine (read only, at 81489ef): `logic.rs` (71 built-in boxes,
  Lua templates with holes, `FUNCTIONS`, make/take apart a box, boxes as
  `.lua` files), `recipes.rs` (14 recipe kinds, 18 Library cards),
  `scripting.rs` (42 `gabe.*` calls, own environment per entity,
  instruction budget), `logic_canvas.rs` / `logic_view.rs` (egui 0.29), and
  GUIDE §13 and VISION D22, D27, D29, D31.
- The engine is on Lua 5.4 (`mlua 0.12.3`, feature `lua54`).
- **Probe `probes/luau-compat`**, measured: the engine's prelude plus all 18
  cards and 71 boxes, run on Lua 5.4 and on Luau and compared line by line.
  89 of 89 scripts run on both. 84 of 89 give exactly the same result. The
  rest: `math.atan(y, x)` takes one argument on Luau (wrong angle in *Turn
  to face*, fix with `math.atan2`); number-to-text formatting; random
  numbers. Also needed: `set_hook` → `set_interrupt` (2 places).
- Wrote README.md and PLAN.md (layout, milestones M0–M5, five questions).
- Next: Gabriel answers the questions in PLAN.md, then M1.
