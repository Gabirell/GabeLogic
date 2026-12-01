# Probe: can Gabe Engine's Lua run on Luau?

**Asked:** Gabe Engine uses Lua 5.4 (`mlua` feature `lua54`). GabeLogic wants
Luau. Does the engine's Lua need changes, and which ones?

**Answer (measured 2026-11-30): yes, it runs, with one real fix and one
API swap.**

## How it was measured

Two small programs. Neither one changes Gabe Engine; it is only read.

1. `dump/` builds against the engine's own `gabe-core` (Lua 5.4) and writes
   out every piece of Lua the engine runs or makes:
   - the `gabe.*` prelude from `scripting.rs` (255 lines),
   - the compiled Lua of all **18 Library cards** (`recipes.rs`),
   - each of the **71 built-in boxes** by itself, with its default values
     (`logic.rs`).
2. `check/` loads that Lua and runs each script the way `scripting.rs` does:
   its own environment that falls back to the globals, `start`, then 6
   frames of `update`, with E pressed on frame 2 and the player walking in.
   It prints everything each script asked the engine to do. It is built
   twice, once on **Lua 5.4** and once on **Luau**, and the two printouts
   are compared line by line.

```sh
cd probes/luau-compat/dump  && cargo run --release            # writes ../out/
cd ../check && cargo build --release --features luau  --target-dir target-luau
cd ../check && cargo build --release --features lua54 --target-dir target-lua54
cd .. && ./check/target-luau/release/check-luau  > out/run-luau.txt
cd .. && ./check/target-lua54/release/check-luau > out/run-lua54.txt
diff out/run-lua54.txt out/run-luau.txt
```

## Results

| | Lua 5.4 | Luau |
|---|---|---|
| Prelude loads | yes | yes |
| Scripts that ran | 89 of 89 | 89 of 89 |
| Endless loop stopped by the budget | yes | yes (needs `set_interrupt`, see below) |
| Same commands, variables, texts and `self` | | 84 of 89 identical |

The 5 lines that differ:

| Script | Lua 5.4 | Luau | Why | Matters? |
|---|---|---|---|---|
| Cards **Says hi** and **Greets on a key** (both use the box **Turn to face**) | yaw 60.26° (Says hi) | yaw 19.29° | Luau's `math.atan` takes **one** argument. The box writes `math.atan(dx, dz)`, so the second is ignored | **Yes: wrong angle.** Fix: `math.atan2(dx, dz)` in `logic.rs:307` |
| **Distance to**, **Time** printed with `gabe.log` | `6.5192024052026`, `0.0` | `6.519202405202649`, `0` | Numbers turn into text differently (Luau prints the shortest exact form, and has no separate integers) | Only how the Console shows a number |
| **Random number** | 0.72… | 0.46… | Random | No |

The first run showed 10 failures on **both** machines. Those were mistakes in
my harness (value boxes run outside a function, so `self` was nil; a counter
seeded with the wrong type), fixed before the run above.

## What the engine would change to switch (not done: the engine is read only for now)

1. `Cargo.toml` and `crates/gabe-core/Cargo.toml`: `features = ["lua54", "vendored"]` → `["luau", "vendored"]`.
2. `scripting.rs:233` and `addons_lua.rs:46`: `lua.set_hook(HookTriggers…every_nth_instruction)` does not exist on Luau → `lua.set_interrupt(...)`. Same budget idea (this probe does it, `check/src/main.rs`).
3. `logic.rs:307` (Turn to face): `math.atan(` → `math.atan2(`.
4. To check when it is done: `addons_lua.rs:264` hands Lua integers to Rhai as `int`; on Luau every number arrives as a float, so an addon knob of kind `int` may arrive as `12.0`. Not measured yet.
5. **Found later, in the engine (2026-11-30):** Luau keeps `require`
   (it reaches files), `loadstring`, `getfenv` and `setfenv` as globals,
   where Lua 5.4 without its package library has none. The engine's
   sandbox test caught it; both the engine and `gabe-patch-run` now
   switch them off. This probe did not look for it.
6. Nothing else found: no `goto`, `<const>`, `<close>`, `//`, bit operators or `math.type` in the engine's Lua, its addon (`addons/ring.lua`) or its example scenes.

Keep Lua 5.4 as a build switch (keep everything, VISION D32) until Luau has
been measured in the real editor.
