# Work log

Newest first. Each entry: what was done, what was measured, the commit.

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
