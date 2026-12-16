# Work log

## 2026-12-15 — The engine's new boxes (sync)

- 19 box files the engine added from 2026-12-11 to 12-15 come over as they
  are: Stepped on, Cut to camera, Camera moves, Burst of particles, Crack,
  Vertigo, Fade the screen, Show/Hide a bar, Show/Hide a picture,
  Show/Hide a menu, Menu choice, The choice, Quit the game, Change the
  language, Unlock / Has achievement.
- `prelude.luau` takes the engine's `gabe.*` again as it is
  (crates/gabe-core/src/scripting.rs), so they run here the same; GabeLogic's
  own additions after it are unchanged.
- The runner makes the same inner tables the engine does (`_got`, `_bars`,
  `_pics`, `_placed`, `_expects`, `_examining`, `_read`, `_expect_n`).
- Every box test passes (166 boxes).

## 2026-12-10 (5) — Measuring in the world (from the engine)

- The engine found that Logic measured a thing inside a folder from its
  position in the folder. Its host now gives each such thing `_ox/_oy/_oz`
  (where the folder puts it), and `gabe.distance`, `gabe.inside` and
  `gabe.sees` measure from `self.x + _ox` etc. The same change here; a
  host that gives no offsets behaves as before.

## 2026-12-10 (4) — A thing's own sound

- `tools/engine-export`: the engine's boxes *Start its sound*, *Stop its
  sound* and *Tape wear* (`gabe.sound_on`, `gabe.tape`). The prelude's
  stand-ins log them.

## 2026-12-10 (3) — Read a document

- `tools/engine-export`: the engine's box *Read a document* (`gabe.read`):
  a letter or page shown while the world waits, the chain going on once it
  is put down. The prelude's stand-in logs the text and goes on at once.

## 2026-12-10 (2) — Examine up close

- `tools/engine-export`: the engine's box *Examine up close*
  (`gabe.examine`): the thing held up in front of the camera to turn over,
  the world waiting, the chain going on once it is put down. The prelude's
  stand-in logs it and goes on at once (nothing to hold here); timers wait
  for an examine as the engine's do.

## 2026-12-10 — scenes, saved games, subtitles, carrying

- `tools/engine-export`: Gabe Engine's nine new boxes: *Go to scene*
  (`gabe.go_to`), *Save the game* / *Load the game* / *Has a saved game*
  (`gabe.save_game`, `load_game`, `has_save`), *Subtitles*
  (`gabe.subtitles`; a sound's `sounds/<name>.srt` shows line by line at the
  bottom while it plays), *Pick up* / *Is carried* / *Drop* / *Show what is
  carried* (`gabe.pick_up`, `carrying`, `drop`, `carried`, `show_carried`:
  carried things are shared numbers named `carrying: <name>`).
- The prelude has the same functions as the engine's; patches here keep the
  asks (`_goto`, `_save`, `_load`), and on-screen texts wait for their
  `from` time (a subtitle's later line). 142 boxes (96 from the engine).

## 2026-12-09 — Expect

- `tools/engine-export`: Gabe Engine's new box *Expect* (`gabe.expect`): a
  check on the game's rules, with a yes/no wired into *that*, a name
  (*what*), and *holds*: every time (a rule) or by the end (something that
  has to happen). The Console says ✓ or ✗ when the answer changes; in the
  engine, Gabe Player's runs without a window list every check and end
  with an error when one failed. The prelude has a stand-in that logs the
  same lines. 133 boxes (87 from the engine).

## 2026-12-03 (3) — guides for everyone on GitHub

- **docs/GETTING-STARTED.md**: a first patch in 10 minutes (a lamp that
  pulses, then breathes colours, then the code edited), each step a project
  in `docs/tutorial/` to open and compare, screenshots made from them, and
  a table of what to do when something goes wrong.
- **CONTRIBUTING.md**, issue forms (*Something does not work*, *An idea*),
  and **CI** (`.github/workflows/ci.yml`): every push built on macOS and
  Linux, all tests, `--check`. README: CI badge and the links; GUIDE: a
  contents line, and the engine note brought up to date.
- `--project my-game` on a folder that is not a project yet now saves
  there (it used to save into `my-project/`).
- Checked as a newcomer would: a fresh clone from GitHub, built by the
  README's steps: all tests pass, `--check` 26/26.

## 2026-12-03 (2) — Camera focuses on, Camera focus back

- `tools/engine-export`: two boxes from Gabe Engine for dramatic focus,
  *Camera focuses on* (a thing, with a focus pull in seconds) and *Camera
  focus back* (`gabe.focus_on`; the prelude has a stand-in). With depth of
  field on, the lens stays sharp on the thing (where the player should go)
  and the player goes soft. 132 boxes (86 from the engine). Measured: all
  tests pass, `--check` 26/26.

## 2026-12-02 (4) — Toggle on or off

- Engine box *Toggle on or off* (`gabe.toggle_active`): switches a thing on
  if it is off, off if it is on (Gabe Engine's flashlight on the Flashlight
  action). The stage shows or hides the thing. Measured: `--check` 26/26.

## 2026-12-02 (3) — Player does, Action held

- `tools/engine-export`: two boxes from Gabe Engine's Controls tab,
  *Player does* (the moment an action starts: Interact, Inspect,
  Flashlight…) and *Action held*. They ask `gabe.key` for the action's
  name; the engine holds that name while any of its keys or pad buttons is
  down. Measured: `--check` 26/26, all tests pass.

## 2026-12-02 (2) — boxes from Gabe Engine: who plays, getting up

- `tools/engine-export` again: *Play movement* and *Stop movement* have a
  **who** input (this thing / the character who met it / any thing),
  *Fall down* has **gets up with**; the reaction menus have *started getting
  up*. The value `met` (the character who met it) becomes
  `(self.met_by or ("#" .. self.id))`, as in the engine.
- Three engine-card examples written again (Says hi, Falls when hit, Greets
  on a key). Measured: `--check` 26/26, all tests pass.


Newest first. Each entry: what was done, what was measured, the commit.

## 2026-12-02: 1.9, menus instead of typed words; A character meets it

From Gabe Engine's UX study (2026-12-02, direction C, "the thing knows"):
the fallen trunk could not be followed into boxes, and the *Reaction* box
needed `step_over` typed by hand.
- `PortDef.choices: Vec<(word, says)>`, read from a box file's
  `choices = { { "tripped", "tripped over it" }, "calm", ... }`, written
  back by `write_box`, carried by a group saved as a box; the inspector
  shows a menu for it.
- `FUNCTIONS` gains `on_reacted(self, who, what, started)` (between
  `on_reaction` and `on_hit`, as in the engine).
- `tools/engine-export` writes the engine's `logic::choices` into the box
  files: `boxes/engine/reaction.luau` has its menu, `reacted.luau` (*A
  character meets it*) is new.
- Measured: tests `the_reaction_boxes_offer_their_words_as_a_menu_and_keep_them_when_written`,
  `a_character_meets_it_lives_in_on_reacted_and_reads_back`; all tests
  pass; `--check` 26/26.

## 2026-12-01: 1.8, Save this group as a box

ROADMAP 1, the last part (a group used in several places).
- `boxes::make_own_group(lib, patch, group, name, names)`: the group's
  boxes alone (ids from 900001), stand-ins for what comes in (a Luau value
  box `{in:inN}` on each value wire) and goes out (a Lua code box
  `{out:exitN}` on each event wire), an event in front; compiled; the body
  kept without markers or the waits line; every far id becomes `{id}xN`
  (the copy's own id), so copies keep their own locals and remembered
  state. Refused, saying why, unless one event wire starts the group, or
  when a value goes out.
- The Save button (1.5) says *Save this group as a box…* for a picked
  group; hosts pass the thing names.
- Found on the way, by the engine's UI check 44 reading the saved file:
  the stand-ins got ids past the range that is renumbered (900501…), so
  two copies would have shared those names; the range is now 900001–
  900999 and the test checks no far id is left.
- Measured: tests `a_group_saved_as_a_box_does_what_the_group_did` (the
  box in place of the group gives the same colours, sizes and console
  lines over 4 s of the Player walking in and out; reads back exactly warm
  and cold; two copies have their own ids) and
  `a_group_that_is_no_chain_is_refused_with_why`; `--check` 26/26. In Gabe
  Engine: UI check 44; UI checks 103/103.

## 2026-12-01: 1.7, copy a group

- `Patch::duplicate(ids, by)`: boxes and groups (groups inside groups
  too) copied with fresh ids and the wires between them, `by` along, the
  copies in the same group as the originals; returns the new ids.
- Canvas: ⌘D on a picked group, or on several picked boxes, copies them
  (the copies are picked); the group menu has *Copy it, with everything
  inside*; Delete on several picked takes picked groups with their boxes.
- Measured: test `a_copied_group_is_a_whole_new_group` (3 new boxes, 2 new
  groups, the inside wires copied, no box shared, reads back exactly);
  `--check` 26/26. In Gabe Engine: UI check 43 (⌘G, ⌘D: a new group with
  2 new boxes; ⌘Z takes it back); UI checks 102/102.

## 2026-12-01: 1.6, a group inside a group

ROADMAP 1 (the half left).
- `gabe-patch`: a group's members are boxes or groups; `ancestors`,
  `leaves`; `make_group` takes boxes and groups side by side (same group or
  none; not all of a group's own); `take_apart` puts members into the
  group it was in; `remove` dissolves a group left with one member into its
  own; `edge_ports` from every box inside. Layout: members may be group
  ids; read back in any order; a group left with fewer than two goes.
- Canvas: `open` is the innermost open group, the open path its
  ancestors; each box or group shows as its outermost closed group
  (`visible`); frames round every open level; Esc and the menu close one
  level; band and Shift-click pick groups too; Enter opens the picked
  group (not Tab: egui moves focus with Tab, and the canvas then thinks
  you are typing).
- A double-click on the canvas counts only when both clicks were on the
  canvas at the same spot: egui counts any two clicks within 0.3 s,
  anywhere, so a click in the code then a quick click on a box opened the
  box's rename window, which took the typing. Found by UI check 41 failing
  only after check 39 (the clicks came a few fast frames apart).
- Inspector fields have ids of their own (box id + field): egui numbers
  unnamed fields by place, so as the panel changed height a field could
  inherit another's keyboard focus; typing a new box's name once went into
  the box's Name. The Save name line asks for the keyboard until it has it.
- Measured: test `a_group_inside_a_group_keeps_the_code_and_comes_back`
  (same code; back warm and cold; ancestors and leaves; across groups
  refused; taking apart inner and outer); `--check` 26/26. In Gabe Engine:
  UI check 42 (two levels by ⌘G, open each with Enter, Esc out level by
  level, code unchanged); UI checks 101/101, two runs in a row.

## 2026-12-01: 1.5, Save this box as…

ROADMAP 7.
- `gabe-patch::boxes`: `write_box` (a box file `read_box` reads back the
  same), `make_own` (from a node: typed values → starting values, note →
  help, `{lua:…}` holes filled with the typed code and dropped as inputs,
  id `my_<slug>`, never one the library has), `Library::with_own(dirs)`.
- `gabe-patch-ui::save_box`: the button and name line (`SaveOut`: the box
  made, an error, the button's place for UI checks). The app saves to
  `boxes/mine/` (read with the library, which reads sub-folders).
- Canvas: a click or drag on it lets go of the keyboard (a text field
  kept it: Delete or ⌘J after typing in the code went to the code). egui
  counts any focused widget as typing, so the canvas surrenders focus
  rather than taking it. Found by the engine's UI check 41, where typing
  a box's name went into the code still holding the keyboard and renamed
  the box through its marker line.
- Measured: test `a_box_saved_from_the_canvas_reads_back_and_runs_in_a_patch`
  (file reads back as the same box; a Luau value box's code, even with
  `]]` in it, becomes the box's; a second "Go green" is `my_go_green_2`; a
  patch using it reads back exactly, warm and cold); `--check` 26/26. In
  Gabe Engine: UI check 41.

## 2026-12-01: 1.4, search in the code; click the code to pick a box

ROADMAP 6.
- `code_view::code_panel` (with `CodeSearch`, `CodeOut`): a find line
  (matches marked by splitting the coloured pieces, the current one
  brighter, "n of m", Enter / ⏶ ⏷, not minding capitals); a click in the
  code picks the box whose lines it is in (`box_at`: a value box's own
  `local …_<id>` line, the marker on the line, else the nearest above);
  a box picked elsewhere scrolls the code to it (`marker_at`) and lights
  its marker. `CanvasState::reveal` picks a box (or its closed group) and
  brings it into view. `CodeOut` gives the search line, the current match
  and the visible code on screen, for a host's UI checks. `code_editor`
  stays as it was.
- Found on the way, in Gabe Engine: the code sat in a second scroll area
  with no height of its own, so it never scrolled (its column runs on
  under the Console): the engine now ends it where the canvas ends. And a
  whole search typed in one frame found nothing yet that frame (matches
  are found before the typing is read): the jump now waits for a match.
- Measured: tests `a_place_in_the_code_names_its_box`,
  `search_finds_every_place_not_minding_case` (marking keeps every byte in
  order); `--check` 26/26. In Gabe Engine: UI check 40 (type "Set size [",
  click the match: Set size is picked).

## 2026-12-01: 1.3, comment frames

ROADMAP 5.
- `gabe-patch`: `Patch.frames` (`Frame`: id from the same count as boxes
  and groups, title, place, size, colour), `add_frame` (never smaller
  than `FRAME_MIN`), `remove_frame`, `FRAME_COLOURS`. Layout comment line
  `@id frame x y {w, h, title, colour}`, read back (older readers skip it).
- Canvas: frames drawn behind everything (colour mixed into the canvas
  colour, not see-through, so glow and Gabe Engine's wgpu show the same
  shade: the first see-through try was twice as strong in the engine);
  title bar drags the frame and the boxes / closed groups whose middle is
  inside; corner resizes (snaps to 12); double-click the title to name it;
  right-click: name, six colours, delete (boxes stay); ⌘J or right-click
  → Put a frame round these; empty canvas → Add a frame here; undo for all.
  `Out.drawn` gives each frame's title bar (for a host's UI checks).
- Example `live/breathing-lamp` gains two frames; GUIDE "Comment frames
  (1.3)" with `docs/shots/frames.png`.
- Measured: test `a_frame_keeps_the_code_and_comes_back_from_it` (same
  code, back warm and cold even with `]]` in the title and a fractional
  size, fresh ids, smallest size); `--check` 26/26. In Gabe Engine:
  UI check 39 (Shift-click two boxes, ⌘J, name it, code unchanged, drag
  its bar: both boxes move, ⌘Z puts them back).

## 2026-12-01: 1.2, more boxes (time, memory, lists, mouse, gamepad)

Gabriel: "continue with the roadmap" (ROADMAP 4). Item 3 (3D stage through
the MCP) is mostly answered by running inside Gabe Engine.
- **Mouse and gamepad, the same as Gabe Engine's** (made there first,
  engine commit 2c04308): `GameInput`, `Runner::set_input`, `PAD_AXES`,
  `INPUT_BUTTONS`; prelude `gabe.mouse`, `gabe.mouse_thing`,
  `gabe.mouse_on`, `gabe.pad`; buttons are keys (MouseLeft, PadA...). The
  engine's boxes Clicked, Mouse on it, Mouse across, Mouse up, Gamepad
  stick come through `tools/engine-export` (76 engine boxes now; Turn to
  face now has the engine's own `(math.atan2 or math.atan)`, so two
  engine-card examples were written again). The app: the stage gives the
  mouse (`stage_view_mouse`: where, the thing under it, its buttons);
  gamepads with gilrs (`app/src/pad.rs`, as the engine's).
- **Type `List`** (violet, three bars): typed `apple, pear, 3` → `{
  "apple", "pear", 3 }` and back; shown on wires as `[apple, pear, 3]`
  (also in the engine's `show_value`).
- **18 boxes** (`boxes/gabelogic`): Time (One after another, Again and
  again, Not too often, Once after, Start timer, Seconds since), Memory
  (Remember, Remembered, Each time the other, Count up, Add to remembered
  list), Lists (List, Item of list, Size of list, Random item, List has),
  Random pick (weights), Random whole number. Prelude helpers
  `gabe.item`, `any_item`, `has`, `remember`, `recall`, `add_to`,
  `weighted` (also in the engine's prelude).
- Found on the way: the indenter counted words inside the layout comment
  (a box called `repeat` opened a block): long comments are now skipped,
  and the box is `again_and_again`. *One after another* began with its
  first output, so wired it could not be read back: its first part is now
  a `do ... end` block; the new tests read every wired patch back.
- Example `live/click-and-count`; GUIDE "Time, memory, lists, mouse and
  gamepad (1.2)" with `docs/shots/click-and-count.png`.
- Measured: tests 33 (new `tests/boxes_1_2.rs`: sequence timing 0.3/1.0/1.7
  s, cooldown 3 ticks in 2.5 s, once-after once, repeat 3, toggle on/off/on,
  list goes round red/green/blue/red, remembered bag has key and size 2,
  weights 1:0:0 → 300/0/0 and 3:1:0 → about 3:1, clicks only on itself
  and only on a new press, stick read); `--check` 26/26.

## 2026-11-30 (late night): 1.1, sub-patches

Gabriel: "Continue until finishing v1. After that continue working with
the next point in the roadmap" (ROADMAP 1: sub-patches).

- `gabe-patch`: `Patch.groups` (`Group`: id from the boxes' count, name,
  place, members, icon, note); `make_group`, `take_apart`, `group_of`,
  `edge_ports` (the wires crossing a group's edge); a deleted box leaves
  its group, a group of fewer than two goes. Written in the layout comment
  as `@id group x y {…}` (older readers skip it: no box has that kind),
  read back from it.
- `gabe-patch-ui` canvas: Shift-click / Shift-drag band to pick several;
  ⌘G or right-click → Make one box of these (name window starts empty);
  closed groups drawn as one stacked box (edge ports named "box · port",
  live values, glows when a box inside runs; 280 wide, labels sharing a
  row get half each); wires into a group end on its ports and connect to
  the real box; double-click opens (blue frame), Esc closes; right-click:
  rename, icon, note, take apart, delete with boxes. A quick second
  Shift-click is not a double-click. `Out.drawn` gives each box's place
  (for a host's UI checks).
- Example `live/grouped-lamp`; GUIDE "Sub-patches" with
  `docs/shots/sub-patch.png`.
- Measured: test `a_group_keeps_the_code_and_comes_back_from_it` (same
  code, group back from the code warm and cold, edge ports, take apart,
  fresh ids); `--check` 25/25; tests all pass. In Gabe Engine (synced):
  UI checks 94/94, among them grouping by Shift-click + ⌘G, the code
  unchanged, the lamp still breathing, double-click opens, Esc closes.

## 2026-11-30 (night): plugged into Gabe Engine

Gabriel: "check GabeLogic and see if we can add it to the engine", then
"yes, do it. Keep all functionality", then "GabeLogic must be updated if we
change something fundamental in its own repo. The other way round too".

In Gabe Engine (branch `luau-gabelogic`, not merged yet):
- The engine runs on Luau by default; Lua 5.4 stays a build switch.
- This repo's `crates/gabe-patch`, `crates/gabe-patch-ui`, `boxes/` and
  `imports/` are copied into the engine's `gabelogic/` (both repos are
  private, so a git dependency needs a login everywhere);
  `tools/sync_gabelogic.sh` there brings a newer GabeLogic in.
- The Logic workspace has a third tab, **✦ GabeLogic**: this canvas, the
  inspector and the two-way code, on a thing's, the scene's or a layer's
  Logic. A patch is kept beside the engine's boxes; *Run this patch in
  Play* runs it instead of them. Live values on wires come from the
  engine's own scripts (`gabe._w`, `take_wires`).
- The engine's prelude got `gabe.smooth`, `gabe.place`, `gabe.mix`.
- Measured there: engine 285 + 97 tests, these crates' 12, UI checks 90/90
  (the Breathing lamp breathes on a real Sphere, values on its wires).

Changed here too (the two kept in step):
- **Sandbox:** Luau keeps `require` (reaches files), `loadstring`,
  `getfenv`, `setfenv` as globals; the engine's sandbox test found it (the
  Luau probe had not looked). The runner now switches them off; test
  `patches_cannot_reach_files_or_load_code`.
- Port circles a little smaller (`DOT` 5.0 → 3.5, Gabriel: "more
  aesthetic"); the grab area is unchanged.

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
