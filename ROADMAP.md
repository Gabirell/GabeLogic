# Roadmap

Ideas are never deleted: answered ones keep their answer.

## Done

| Version | What | When |
|---|---|---|
| 0.1 | Engine read, Luau probe, plan | 2026-11-30 |
| **1.0** | Patch model, patch ↔ Luau both ways, live Luau runtime, editor (canvas, inspector, code, stage, console), 99 boxes, 24 examples, guide | 2026-11-30 |
| **1.1** | Inside Gabe Engine (its ✨ GabeLogic tab); **sub-patches** (Shift-pick, ⌘G, one box with edge ports, open in place, take apart; kept in the layout comment, code unchanged); sandbox fix; smaller port circles | 2026-11-30 |
| **1.2** | **More boxes** (ROADMAP 4): time (one after another, again and again, not too often, once after, timers), memory (remember, count up, each time the other, remembered lists), **lists** (a wire type of their own), weighted random pick, **mouse and gamepad** (the same as Gabe Engine's: Clicked, Mouse on it, Gamepad stick, buttons as keys); example click-and-count | 2026-12-01 |
| **1.3** | **Comment frames** (ROADMAP 5): coloured areas with a title behind boxes; ⌘J or right-click to make one round picked boxes; title bar drags it with its boxes, corner resizes, colours; kept in the layout comment; example breathing-lamp has two | 2026-12-01 |
| **1.4** | **Search inside the code** (ROADMAP 6): find line with every match marked, "n of m", Enter / ⏶⏷; click a marker or a box's line to pick it on the canvas (value boxes by their own line); a box picked on the canvas scrolls the code to it | 2026-12-01 |
| **1.5** | **Box files written from the editor** (ROADMAP 7): Save this box as… (values become its starting values, note its help, a Luau code box's code its own code), `boxes/mine/`; clicking the canvas lets go of the keyboard | 2026-12-01 |
| **1.6** | **A group inside a group** (ROADMAP 1): groups hold groups, open a level at a time (double-click or Enter, Esc out), ports from any box inside; inspector fields with ids of their own | 2026-12-01 |
| **1.7** | **Copy a group** (⌘D, menu): a new group with copies of everything inside and the wires between them; several picked boxes the same; Delete takes picked groups with their boxes | 2026-12-01 |
| **1.8** | **Save this group as a box** (ROADMAP 1, the last part): a group that is an action chain becomes one box file (outside values → inputs, event wires out → outputs, each copy its own state); the same box in many places, one file to change | 2026-12-01 |
| **1.9** | **Menus instead of typed words**: a box input can list its `choices` (word, what it says), shown as a menu in the inspector and kept when a box is saved or a group becomes a box; the engine's *Reaction* and new *A character meets it* boxes (`on_reacted`: the thing met hears it, e.g. the trunk tripped over) | 2026-12-02 |

## Next

1. **Sub-patches (macros)** — **done in 1.1** as groups shown as one box
   (the code is unchanged, so they cannot break a patch). A group inside
   a group: **done in 1.6**. Still to come: one group used in several
   places (a Luau `local function` then, as first planned).
   Copies of a group (each its own, not linked): **done in 1.7**. One
   group used in several places: **done in 1.8** as *Save this group as a
   box* (one box file, placed anywhere), for groups that are action
   chains; value-only groups and a group's own canvas inside the box are
   still to come. *The plan it followed:* "Save this group as a box" on
   top of 1.5's Save this box as…. Allowed when the group has exactly one
   event input (an action chain) or none and one value output (a value
   box). Compile the group alone with stand-in boxes: a Luau value box
   `{in:inN}` on each value wire coming in, a Luau code box `{out:exitN}`
   on each event wire going out, an event in front; keep the body; drop
   the markers. Two things make it fragile and need tests first: each
   member's locals (`wave_2`) and remembered state (`self._c1`) carry the
   member's id and must become `…_{id}` so two copies in one patch do not
   share them; and the reader must match the box's long template exactly.
   The engine's own "Make a box of this chain" (`logic::make_box`) solves
   the same for its boxes and is the place to start.
2. **Plug into Gabe Engine** — **built 2026-11-30** on the engine's branch
   `luau-gabelogic` (see LOG.md): Luau by default, Lua 5.4 a build switch,
   the prelude helpers, `gabe-patch-ui` in the Logic workspace's GabeLogic
   tab, patches kept beside the boxes. Waiting for Gabriel to try it
   before it is merged into the engine's main.
3. **3D stage through the engine's MCP** (127.0.0.1:4747) for patches that
   need real physics and movements (hits, falls, ragdolls). *Mostly
   answered by 1.1: inside Gabe Engine a patch runs on the real 3D scene
   (✨ GabeLogic tab). Kept for GabeLogic on its own.*
4. **More boxes**: timers and sequences (A then wait then B as one box),
   lists, random choice, a state box ("remember which"), mouse, gamepad.
   **Done in 1.2.** Still open: lists of colours or vectors typed in a
   box; a real gamepad tried by hand.
5. **Comment frames**: coloured areas behind a group of boxes with a
   title (Quartz Composer's notes). **Done in 1.3.**
6. **Search inside the code** and click a marker to pick its box.
   **Done in 1.4.**
7. **Box files written from the editor** ("Save this box as…").
   **Done in 1.5.** Still open: a whole group saved as one box (a group
   used in several places, item 1).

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
