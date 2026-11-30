# GabeLogic: the plan

*Written 2026-11-30, before any code. Nothing here is built yet except the
Luau probe. The questions at the end need answers before coding starts.*

## What it is

A visual programming system for games in the spirit of **Quartz Composer**:

- **Live.** The patch is always running. There is no Play button for the
  patch itself, and you see each value on its wire as it changes.
- **Typed ports.** number, true/false, text, vector, colour, thing (an
  entity in the scene), event (a pulse). Wires only join ports that fit;
  some types convert on their own (number → text).
- **Sub-patches (macros).** A group of boxes becomes one box with the ports
  you publish. Open it to edit the inside; take it apart to get the boxes
  back.
- **Luau underneath.** Each patch compiles to **readable Luau**. Luau text
  reads back into a patch. Next to the canvas there is a **text view**,
  BlockMirror-style: edit the boxes or the code and the other side updates.
- References: Quartz Composer (live dataflow, patch execution modes, values
  on wires), PureData (hot and cold inlets, messages vs. signals), Sketch
  (a clean canvas, inspector), BlockMirror (two-way text and blocks). It
  is not jigsaw blocks.

It grows out of Gabe Engine's **Logic** tab and must plug back into it.

## What Gabe Engine has today (read 2026-11-30, commit 81489ef)

| Engine piece | What it does | What GabeLogic does with it |
|---|---|---|
| `logic.rs`: `Kind` (flow, number, text, flag, thing), `Port`, `BoxDef`, `Role` (Event / Action / Value), 71 built-in boxes | Each box is a **Lua template with holes** (`{in:x}`, `{out:then}`, `{id}`). `compile` stitches templates into `start` / `update` / `on_reaction` / `on_hit` / `on_snap` (the `FUNCTIONS` list) | Keep the template idea: it keeps every box open to anyone with a text editor. Add types (vector, colour, event), and a second way to run besides flow: **dataflow every frame** |
| `make_box` / `take_apart`, `Inside` | A chain becomes one box and can be taken apart again | The starting point for sub-patches. A sub-patch becomes a Luau `local function` |
| `box_from_lua` / `box_to_lua` | Boxes as `.lua` files in `boxes/` | The same, as `.luau` files with types |
| `compile_traced` + `gabe._ran` | The canvas lights up the boxes that ran | Extended to **values on wires**: each wire's value from the last frame |
| `recipes.rs`: 14 recipe kinds, 18 Library cards | A sentence → ordinary wired boxes | Keep them. A card becomes a saved patch (a preset) instead of Rust code, so anyone can add one |
| `scripting.rs`: the `gabe.*` API (42 calls), `self`, own environment per entity, instruction budget | What every box turns into | The API boxes call. Unchanged at first |
| `logic_canvas.rs`, `logic_view.rs` (egui 0.29) | The canvas, the Library, search, ×n usage, groups, Boxes \| Code tab | The new canvas is written for the same egui version, so the engine can host it |
| VISION D22, D27, D29 | Boxes are Lua; code is the same logic written out; "any Lua could become a noodle, BlockMirror's way" | GabeLogic is that last decision carried out |

**The big difference from Quartz Composer.** The engine's Logic is
**event → flow**: something happens, then do this, then this. Quartz
Composer is **dataflow**: values are pulled through every frame. Games need
both: *"the lamp's brightness follows the distance to the player"* is
dataflow, *"when E is pressed, open the door"* is an event. The proposal
(question 1) is one patch that holds both:

- **Value wires** (coloured) are evaluated every frame, in order, like
  Quartz Composer. A box only recomputes when its inputs changed.
- **Event wires** (white, today's flow wire) carry a pulse. An event box
  fires, and the boxes on its wire run once, in order.
- Box kinds, using Quartz Composer's words: **providers** read the world
  (key held, time, position of, mouse), **processors** compute (maths,
  compare, mix colours) and **consumers** change the world (set position,
  show text, play sound). Today's events and actions fit in as event
  providers and event consumers.

## The Luau a patch becomes (draft, to agree on)

```luau
--!strict
-- Patch "Lamp follows player" (made in GabeLogic; edit here or in the boxes)

--@box 3 "Distance to" at 120,40
--@box 4 "Map range" at 320,40
--@box 5 "Set brightness" at 520,40
function update(self: gabe.Self, dt: number)
    local distance_3: number = gabe.distance(self, "#2" --[[Player]])
    local brightness_4: number = math.clamp(1 - distance_3 / 10, 0, 1)
    gabe.set_prop(self, "brightness", brightness_4)
end
```

- One `local` per box, named after the box, with its Luau type.
- Box ids and places in small `--@box` comments, so text → patch puts the
  boxes back where they were (question 2).
- Things by id with the name in a comment, as the engine does today, so a
  renamed thing never breaks a patch.
- Text that matches no box becomes a **Luau code** box holding that text
  (engine D29), so any Luau reads back without being lost.
- Reading Luau back uses **full_moon**, the existing Rust parser for Lua
  and Luau. It keeps comments and spacing. Writing our own parser is not
  the plan (Gabriel's "don't make it ourselves, find proven solutions"
  rule).

## Repo layout (proposed)

```
GabeLogic/
  README.md            what it is, docs map, status
  PLAN.md              this file
  GUIDE.md             how to use it, plain words, real screenshots (from M2)
  ROADMAP.md           ideas inbox + milestones; ideas are never deleted
  LOG.md               what was done each session, with commits
  Cargo.toml           Rust workspace
  crates/
    gabe-patch/        the patch model: boxes, ports, types, wires, sub-patches;
                       save/load (.gpatch JSON, versioned); no UI, no Lua VM
    gabe-patch-luau/   patch → readable Luau; Luau → patch (full_moon);
                       round-trip tests (patch → text → patch is the same)
    gabe-patch-run/    runs a patch live on Luau (mlua "luau", sandboxed,
                       instruction budget); wire values each frame; hot reload
    gabe-patch-ui/     egui 0.29 canvas + text view, as a widget the engine
                       can embed
  app/                 standalone GabeLogic editor (a binary) with a small 2D
                       test stage, so patches run without the engine
  boxes/               the box library as .luau files with a manifest
  examples/            saved patches that show something off
  probes/luau-compat/  Lua 5.4 vs Luau measurement (done)
  docs/shots/          screenshots for GUIDE.md
  tools/               screenshot and UI checks (like the engine's ui_checks)
```

## Milestones

| # | What | Done when (measured) |
|---|---|---|
| M0 | Read the engine; Luau probe; this plan | **Done 2026-11-30.** Probe: 89 of 89 engine scripts run on Luau; 1 real fix found |
| M1 | `gabe-patch` + `gabe-patch-luau` (patch → Luau) + `gabe-patch-run`, headless | A patch file runs for N frames; the wire values printed match a hand-written Luau script; tests pass |
| M2 | Canvas in the standalone app: boxes, typed wires, live values on wires, inspector, test stage | Screenshot of a running patch with values on its wires; GUIDE.md with pictures |
| M3 | Luau → patch, and the two-way text view | Round trip of every example and all 18 engine cards gives the same patch; editing either side updates the other |
| M4 | Sub-patches; box library from `.luau` files; import of the engine's `LogicGraph` and recipes | Every saved engine graph and card imports and gives the same commands as in the engine (the probe's method) |
| M5 | Plug into Gabe Engine (only after Gabriel decides how) | The engine's Logic tab shows the GabeLogic canvas; ui_checks pass |

Every step: commit and push, a line in LOG.md, measured results in the
docs, nothing deleted (old ways behind a switch).

## Plugging back into Gabe Engine

Gabe Engine is **read only** from this repo until Gabriel decides how the
two join. The engine changes needed for Luau are listed, measured, in
`probes/luau-compat/README.md` (three small code changes plus one thing to
check).

## Questions for Gabriel (answer before M1)

1. **How patches run.** Value wires evaluated every frame (Quartz
   Composer) *plus* event wires (today's white flow wire), in one patch?
   *(Recommended.)* Or pure dataflow only, with events as pulses on value
   wires?
2. **Where the layout lives.** Box places in `--@box` comments inside the
   `.luau` file, so one file holds everything *(recommended)*? Or a
   separate `.gpatch` file next to clean Luau with no layout comments?
3. **How it joins the engine.** GabeLogic as Rust crates the engine uses,
   with its canvas inside the Logic tab, plus the standalone app for
   working on it *(recommended)*? Or a separate app that talks to the
   running editor over its MCP server (127.0.0.1:4747)?
4. **Luau for the whole engine.** When it plugs in, does all of the engine
   switch to Luau (entity scripts and Lua addons too), with Lua 5.4 kept
   as a build switch? Or only the Logic patches?
5. **The first live demo.** A 2D test stage inside GabeLogic (fast, no
   engine needed), or straight into the engine's 3D scene through MCP?

**Answers (Gabriel, 2026-11-30):** 1–4 as recommended; "everything should
use Lua or Luau, except the main Gabe Engine core"; 5: both, choosing per
case. *Chosen for 1.0: the 2D test stage inside GabeLogic (fast, no physics);
the 3D stage through MCP is in ROADMAP.md.*

## As built in 1.0 (2026-11-30)

What changed from the plan above, and why (the plan is kept as written):

- **No `gabe-patch-luau` crate.** Writing and reading Luau live in
  `gabe-patch` (`luau_out.rs`, `luau_in.rs`). They share the box templates
  and are small.
- **No full_moon.** Reading Luau back matches each box's own template
  against the text between its markers (holes filled by balanced
  expressions or whole blocks), then checks by writing the patch out again
  and comparing. A full parser was not needed for that, and full_moon
  would not have known which box a piece of code is. Anything that does
  not match is kept as a Lua code box, so no Luau is ever refused.
- **Saved as `.luau`, not `.gpatch`.** The `.luau` file is the patch
  (decision 2). A project folder is `stage.json` plus one `.luau` per thing.
- **Boxes have a title, an icon and a note** (Gabriel's request mid-way). The
  title is the name in the code marker; icon and note live in the layout
  comment.

| # | Status |
|---|---|
| M0 | Done |
| M1 | Done: model, Luau out, runtime. All 18 engine cards behave frame by frame like the engine's own Lua (14 visibly act on the flat stage; the other 4 need hits or a guard facing the player) |
| M2 | Done: editor with live values on wires, inspector, stage, console, undo, save. Screenshots in GUIDE.md |
| M3 | Done: Luau → patch and the two-way code panel; every card and example round trips exactly |
| M4 | Partly: box library from `.luau` files and engine import (cards and `.gabe` scenes) done; **sub-patches not done** (ROADMAP item 1) |
| M5 | Not started: needs Gabriel's go-ahead to edit Gabe Engine |

Tests (2026-11-30): 23 in total (`cargo test --workspace`, then
`gabelogic --check` for the 24 examples). They cover round trips, code
edits (number, rename, delete, hand code, plain Luau), engine equivalence,
every one of the 99 boxes compiling, running and reading back, the four
live examples' behaviour, the endless-loop stop, and box untangling.

## Rust or Luau, where (advice asked by Gabriel, 2026-11-30)

**Keep the split by what changes and who writes it, not by language
loyalty.**

| Layer | Language | Why |
|---|---|---|
| Rendering, physics (Rapier), animation, motion matching, file formats, the editor | **Rust** | Hot loops over thousands of things every frame; Rust is 10–50× faster than any interpreted language there, with no garbage-collector pauses. Bugs here crash the engine, so they want the compiler's checks |
| The Luau host itself (sandbox, budget, `gabe.*` API) | **Rust** | It is the security boundary: what a script may touch is decided here, not in Luau |
| Game logic: what things do, rules, recipes, boxes, addons, mods | **Luau** | Changes all the time, written by non-programmers and players, must reload while running and must be safe to share. Luau is built for this: sandboxed, fast for a script language, typed when you want |

How to decide later, by measuring rather than guessing:

1. **Performance.** When a patch or script shows up as slow (measure it
   per frame), move *that one operation* into Rust as a new `gabe.*` call
   and keep the logic in Luau. Example: `gabe.sees` (line of sight) is in
   Luau today; if a crowd of guards makes it slow, it becomes a Rust call.
   Moving the core *into* Luau would make it slower, never faster.
2. **Stability.** Rust is the more stable place for code that rarely
   changes; Luau is the safer place for code that changes daily (an error
   there stops one patch, not the engine, as the endless-loop test shows).
3. **Security.** Untrusted code (mods, shared patches) must only ever be
   Luau, run with no file, network or OS access (GabeLogic gives scripts
   only table, string, math, utf8 and coroutine) and with an instruction
   budget. Never let shared content run Rust.

So: no big conversion either way. Rust stays the engine; Luau is
everything a game maker touches; things cross the line one measured call
at a time.
