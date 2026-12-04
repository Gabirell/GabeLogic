# GabeLogic guide

GabeLogic is for building what things in a game do, with boxes and wires,
while the game runs. Each patch is also plain **Luau** code, shown beside
the boxes: change either one and the other follows.

![The editor](docs/shots/editor.png)

**First time?** Follow [Getting started](docs/GETTING-STARTED.md) (10
minutes, a lamp that pulses and breathes colours). This guide is the full
reference:

[Start it](#start-it) · [The window](#the-window) · [Boxes](#boxes) ·
[Doing things on the canvas](#doing-things-on-the-canvas) · [The code](#the-code) ·
[Examples](#examples--in-the-top-bar) · [Your own boxes](#your-own-boxes) ·
[Groups](#a-group-inside-a-group-16-copying-groups-17) ·
[Save this box as…](#boxes-of-your-own-save-this-box-as-15) ·
[Search in the code](#finding-things-in-the-code-14) ·
[Comment frames](#comment-frames-13) ·
[Time, memory, lists, mouse, gamepad](#time-memory-lists-mouse-and-gamepad-12) ·
[Sub-patches](#sub-patches-several-boxes-as-one-11) ·
[Saving and importing](#saving-and-importing) · [Command line](#command-line) ·
[Not yet](#what-this-version-does-not-do-yet-plain)

## Start it

```sh
cargo run --release -p gabelogic                              # opens "Glows when near"
cargo run --release -p gabelogic -- --project examples/live/breathing-lamp
cargo run --release -p gabelogic -- --project my-game          # a new, empty project in my-game/
```

(Needs Rust, and on Linux a few window libraries: see [Build and run](README.md#build-and-run).)

## The window

| Part | What it is |
|---|---|
| **Top bar** | 📁 the project (open an example, import a Gabe Engine scene) · 💾 Save · one tab per thing that has logic · ⏸ Pause / ⏵ Run · ⟲ Start again · ↶ ↷ Undo, Redo |
| **Left: Boxes** | Every box, in coloured groups (Events, Logic, Movement, Scene, Maths...). Type in 🔍 to find one. **Drag a box onto the canvas**, or double-click it |
| **Left: Stage** | The things on the stage. A thing with logic is bold: click it to open its patch. **＋ logic** gives a thing a patch; **＋ Thing** adds a thing |
| **Middle: canvas** | The boxes and wires of the patch you are editing. It is always running |
| **Right: inspector** | The box you picked: its name, icon, note, what it does, and each input as a control that suits it (a number to drag, a tick, a list of things, a colour) |
| **Right: Code (Luau)** | The same patch as Luau. Edit it and the boxes change |
| **Bottom: Stage** | The stage seen from above. **W A S D** (or the arrows) moves the Player, Shift runs. Texts the game shows appear on top. Click a thing to open its patch |
| **Bottom: Console** | What the patches say: logs, sounds 🔊, movements 🏃, errors ⚠, and shared numbers (score = 2) |

## Boxes

A box's **colour** is its group. Its **shape** says what kind of box it is:

| Shape | Kind | Example |
|---|---|---|
| Rounded "hat" on top, ⚡ | **Event**: starts a chain when something happens | Every frame, Gets near, Key pressed |
| Plain, ▶ | **Action**: does something, then passes on | Set colour, Play sound, Turn thing |
| Rounded right side, ◆ | **Value**: gives a value | Distance to, Wave, Mix colours |

Each **port** has a colour and a shape for its type, so you can see what
fits where:

| Port | Type |
|---|---|
| ▶ white | event ("then do this") |
| ● blue | number |
| ◆ red | true / false |
| ■ pink | text |
| ⬢ orange | thing on the stage |
| ◉ green | vector (x, y, z) |
| three dots | colour |
| ○ grey | anything |
| ≡ violet | list (1.2): several values in order, typed `apple, pear, 3` |

**Values on the wires.** While the patch runs, every value wire shows what
is flowing through it (`0.7`, `rgb(0.9, 0.8, 0.3)`). A box glows green when
it runs; a white dot runs along an event wire when it fires.

![A live patch: a wave drives colour and size](docs/shots/breathing-lamp.png)

## Doing things on the canvas

| To | Do |
|---|---|
| Look around | Drag the background (or with the middle button) |
| Zoom | Scroll, or pinch |
| See everything | Press **F**, or right-click → Show everything |
| Add a box | Drag it from the left, or **double-click** the canvas, or **Space**: the box finder opens; type, pick with ↑ ↓ and Enter |
| Wire | Drag from a port's dot to another dot. While you hold a wire, the ports it fits light up and the others fade |
| Wire into a new box | Let a wire go on empty canvas: the finder shows only boxes that fit it, and wires the one you pick |
| Take a wire off | Drag it away from the input it goes into |
| Move a box | Drag it (it snaps to a grid; hold Alt to place freely) |
| Rename a box | Double-click it, or right-click → ✎ Rename, or type in the inspector's Name |
| Icon or text in the middle | Right-click → ☺ Icon (pick one, or type a word), or the inspector's Icon |
| A note under it | Right-click → 🗒 Note, or the inspector's Note |
| Copy / delete | Right-click, or **Ctrl/⌘+D** / **Delete** |
| Undo / redo | **Ctrl/⌘+Z** / **Ctrl/⌘+Shift+Z**, or ↶ ↷ |
| Save | **Ctrl/⌘+S**, or 💾 |

Renaming a box changes only what it is called (on the canvas and in its
code marker); the box still does the same thing.

## The code

Every patch is readable Luau:

```lua
-- Patch: Door
function update(self, dt)
    -- Waits come due, moves over time
    gabe.run_timers(self)

    -- Gets near [1]
    local n1 = gabe.distance(self, "#2" --[[Player]]) <= 2
    if n1 and not self._n1 then
        -- Turn thing over time [2]
        gabe.turn_over(self, "#1" --[[Door]], 90, 0.8)
        -- Play sound [4]
        gabe.sound("door", 1)
    elseif self._n1 and not n1 then
        -- Turn thing over time [3]
        gabe.turn_over(self, "#1" --[[Door]], -90, 0.8)
    end
    self._n1 = n1
end
```

- `-- Gets near [1]` is a **marker**: box number 1 starts here. Change its
  name and the box is renamed.
- Each value box is one line, `local distance_to_2: number = ...`, with
  its type.
- Things are written by number with their name beside them
  (`"#2" --[[Player]]`), so renaming a thing never breaks a patch.
- At the end, a `--[[ GabeLogic layout ... ]]` comment says where each
  box sits on the canvas, plus icons and notes.

**Editing the code.** Change a number, a text or a thing and the box
changes. Delete a box's lines and the box goes. Type your own Luau
anywhere in a chain and it becomes a **Lua code** box in that place, so
nothing you write is ever lost. Plain Luau with no markers at all reads
in too (as an event box with a code box). The line above the code says
**✓ boxes and code match**, or what was kept as code. When you leave the
code panel, it is written out again in the boxes' own form.

![An imported Gabe Engine card: the door](docs/shots/door.png)

## Examples (📁 in the top bar)

| Folder | What it shows |
|---|---|
| `live/glows-when-near` | A lamp lights up as the Player comes near: Distance to → Map range → Mix colours → Set colour, every frame; the distance on screen |
| `live/breathing-lamp` | A **Wave** (Quartz Composer's LFO) drives a lamp's colour and size |
| `live/follows-smoothly` | A pet glides after the Player (**Smooth**), and Space is counted on screen |
| `live/switch-and-gate` | Two patches: stand on the switch and the gate slides up; they share the number *open* |
| `live/click-and-count` | 1.2: click the **Lamp** (it counts, says the next line of a **list** and grows); a **traffic light** (Once, after → Again and again → One after another); a **die** (R or a gamepad's A rolls it, T switches its colour) |
| `engine-cards/…` | All 18 cards of Gabe Engine's Library (Door, Lift, Coin, Lava, Guard...), imported |
| `engine-scenes/…` | Gabe Engine's bridge scenes with their logic |

Try `live/glows-when-near`: walk right with **D** and watch the numbers on
the wires change and the lamp brighten.

## Your own boxes

Every box is a `.luau` file in `boxes/` (`boxes/engine/` came from Gabe
Engine, `boxes/gabelogic/` are GabeLogic's own). Copy one, change it, and
it is in the library the next time GabeLogic starts:

```lua
box = {
  id = "wave", name = "Wave", category = "Maths", role = "value",
  help = "Goes up and down smoothly forever.",
  inputs  = { { id = "speed", label = "per second", kind = "number", value = "0.5" } },
  outputs = { { id = "value", kind = "number" } },
  code = [[math.sin(gabe.time() * math.pi * 2 * {in:speed})]],
}
```

`{in:speed}` is filled with what is typed in, or with the box wired into
it; `{out:then}` (in actions and events) is where the next boxes go;
`{id}` is the box's own number.

**A menu instead of typing (1.9).** An input can list the words it may be;
the inspector then shows a menu saying what each means, and nothing has to
be typed or remembered:

```lua
inputs = { { id = "what", kind = "text", value = "tripped",
             choices = { { "stepped_over", "stepped over it" }, { "tripped", "tripped over it" } } } },
```

A choice can also be a plain word (`choices = { "calm", "angry" }`).
Gabe Engine's *Reaction* and *A character meets it* boxes use this for
which reaction: a hand on a wall, stepped over / onto / tripped over
something low, played its movement, jumped a gap, stopped at an edge, fell,
got up. *A character meets it* lives on the thing met (the fallen trunk),
in `function on_reacted(self, who, what, started)`: the trunk's own logic
hears that it was tripped over.

## A group inside a group (1.6), copying groups (1.7)

Groups can hold groups: pick a closed group and other boxes beside it
(Shift-click) and press **⌘G**. Open the outer one (double-click, or pick
it and press **Enter**): the inner one shows as a closed box among the
others; open it too and its boxes show, in a frame inside the outer
frame. **Esc** closes one level at a time. *Take apart* an inner group and
its boxes go into the outer one; take the outer apart and the inner stays
as it is. The ports of a group are the wires crossing its edge from any
box inside it, however deep. As always, the code is the same with or
without groups.

**Copy a group** (1.7): pick it and press **⌘D** (or right-click → *Copy
it, with everything inside*): a new group with copies of its boxes and
the wires between them, beside the first. Several picked boxes copy the
same way. Each copy is its own: changing one does not change the other
(to share one in several places, save it as a box: below).

**Save this group as a box** (1.8): pick a group and press **💾 Save this
group as a box…**, name it. The whole group becomes one box of your own
under *My boxes*: place it in as many patches, as many times, as you
like; it is one `.luau` file, so changing that file changes every place
it is used. Wires coming into the group become the box's inputs (a
colour, a size…), event wires going out become its outputs (with none, a
*then* after it all). It needs one event wire starting the group: a chain
of things to do. Each copy keeps its own remembered state.

## Boxes of your own: Save this box as… (1.5)

![Save this box as…: naming a box of one's own](docs/shots/save-box.png)

Pick a box set up the way you like it and press **💾 Save this box as…**
(under the box's settings), type a name, Enter. It becomes a box of your
own under **My boxes**, for any patch:

- what is typed into it now becomes its starting values; its note becomes
  its help;
- a **Luau code** or **Luau value** box's code becomes the box's own code,
  so code written once by hand is a box from then on;
- it is a `.luau` box file you can open and edit: in GabeLogic in
  `boxes/mine/`, in Gabe Engine in the project's `boxes/gabelogic/`;
- a second box of the same name gets a new id (`my_go_green_2`), so a
  patch that uses the first keeps it.

## Finding things in the code (1.4)

![Search in the code: clicking the found line picks Mix colours on the canvas](docs/shots/code-search.png)

- **Search:** type in the line above the code (🔍 *find in the code*).
  Every place it is found is marked, the current one brighter; it says
  "2 of 5". **Enter** or **⏷** goes to the next, **⏶** to the one before;
  the code scrolls there. Capital letters do not matter.
- **Click the code to pick a box:** click a box's marker line (`-- Set
  colour [6]`) or a line under it and that box is picked on the canvas and
  brought into view (a box inside a closed group: the group). A value
  box's own line (`local mix_colours_5 = …`) picks that value box.
- **Pick a box to find its code:** pick a box on the canvas and the code
  scrolls to its lines; its marker lights up.

## Comment frames (1.3)

![Two comment frames on the Breathing lamp](docs/shots/frames.png)

A **frame** is a coloured area with a title behind some boxes, saying
what that part of the patch is for (Quartz Composer's notes, Blender's
frames). Only looks: the code is the same with or without it.

- **Make one:** pick boxes (click, Shift-click, or Shift-drag a band) and
  press **⌘J** (Ctrl+J; Blender's "join in new frame"), or right-click one
  → *Put a frame round these*. Right-click the empty canvas → *Add a frame
  here*. Type its title and press Enter.
- **Move it:** drag its title bar; the boxes inside it go with it.
- **Resize it:** drag its bottom-right corner.
- **Rename it:** double-click its title. **Colour** or **delete** it (the
  boxes stay): right-click it.
- Saved in the code's layout comment (`@id frame x y {w, h, title,
  colour}`), so a file written by an older GabeLogic still reads, and a
  newer one simply keeps it.

## Time, memory, lists, mouse and gamepad (1.2)

![Click and count: a traffic light made of Once, after → Again and again → One after another](docs/shots/click-and-count.png)

**Time.** *One after another* does three things in turn with waits
between (a light: red, amber, green); *Again and again* does what follows
so many times, one every so many seconds; *Not too often* lets a chain go
on at most once every so many seconds (a gun's rate of fire); *Once,
after* fires once, so many seconds after play starts; *Start timer* and
*Seconds since* time anything.

**Memory.** A thing can *Remember* any value under a name (which door is
open, the last thing hit, a list) and give it back with *Remembered*.
*Count up* adds to a remembered number; *Each time the other* goes the
first way, then the second, then the first again (a switch); *Add to
remembered list* builds a bag of things picked up.

**Lists** have their own violet wires. Type one with commas (`red, green,
blue`; numbers and true/false stay what they are). *Item of list* takes
the item at a place (1 is the first) and starts again past the end, so a
counter goes round and round; *Size of list*, *Random item*, *List has*.

**Random.** *Random pick* goes one of three ways by weight (2, 1, 1: the
first half the time; 0: never); *Random whole number* is a die.

**Mouse and gamepad** (from Gabe Engine, the same there): *Clicked* fires
the moment this thing is clicked in the game; *Mouse on it*, *Mouse
across*, *Mouse up* (0 to 1), *Gamepad stick* (left x, left y, right x,
right y: -1 to 1; left / right trigger: 0 to 1). Their buttons are keys:
*MouseLeft*, *MouseRight*, *PadA*, *PadB*, *PadX*, *PadY*, *PadStart*,
*PadUp*... in *Key pressed* or *Key held*. On the stage the mouse is the
pointer over it (clicking a thing also opens its patch); the first
gamepad connected is read.

## Sub-patches: several boxes as one (1.1)

A group of boxes can become **one box**, as Quartz Composer's macro patches
do: a patch stays readable as it grows.

![The lamp's three colour boxes as one: Colour](docs/shots/sub-patch.png)

1. **Pick the boxes**: Shift-click each, or hold Shift and drag a band
   round them (picked boxes have a blue outline; drag one and the others
   come with it).
2. **⌘G** (Ctrl+G), or right-click one of them → **▣ Make one box of
   these**. Type its name and press Enter (empty: "Group").
3. The group is **one box with a stacked look**. Its ports are the wires
   that cross its edge, named after their box and port (*Mix colours ·
   amount of b*); wire to them as to any box, and they show their values
   as the patch runs. It glows when any box inside runs.
4. **Double-click** it to **open** it: its boxes show in place, in a blue
   frame with its name; edit them as usual. **Esc** (or right-click →
   *Close the group*) closes it.
5. Right-click it: rename, icon, note, **⇲ Take apart** (the group goes,
   the boxes stay), or delete it with its boxes.

The code is **exactly the same** grouped or not: a group only says how the
canvas shows its boxes. It is kept in the layout comment at the end of the
code (`@20 group 240 470 {"name":"Colour","members":[3,4,5],…}`), so it
comes back when the code is read again. Example: **Grouped lamp**
(📁 → live/grouped-lamp).

Not yet: a group inside a group, and using one group in several places
(each group is its own boxes).

## Saving and importing

- **💾 Save** writes the project folder: `stage.json` and one
  `<thing>-<name>.luau` per patch. All of it is plain text: open the
  `.luau` in any editor, change it, and GabeLogic reads it back. A patch
  file that no longer belongs is moved to `old/`, never deleted.
- **📁 → Import a Gabe Engine scene** reads any `.gabe` file: its things
  become the stage and its Logic becomes patches (saved under
  `examples/imported/`).

## Command line

```sh
gabelogic --build-examples     # write examples/ again (from Gabe Engine and GabeLogic's own)
gabelogic --check              # open, read back and run every example, no window
gabelogic --project DIR --frames 100 --keys D:0-80 --select 3 \
          --screenshot shot.png --size 1600x1000   # the screenshots in this guide
```

## What this version does not do yet (plain)

- **Sub-patches** are in 1.1, groups inside groups in 1.6; a group is not
  yet reused in several places (ROADMAP).
- The stage is a **flat test stage**, seen from above. It has no physics,
  so *Is hit*, *Falls when hit* and *Limps when hit* never fire here (they
  do in Gabe Engine). Movements are only named in the Console.
- A frame does not hold boxes: moving one takes the boxes whose middle is
  inside it at that moment.
- A list typed into a box cannot hold an item with a comma in it (write
  that list in the code, or build it with *Add to remembered list*).
- The gamepad was not tried with a real pad while 1.2 was made: the logic
  side is tested, the reading is gilrs's.
- In Gabe Engine, GabeLogic is the Logic workspace's **✨ GabeLogic** tab
  (in the engine's main since 2026-12-03; the engine is not public yet).
- Code typed **in the middle of a box's own lines** (not between boxes)
  turns that whole box into a Lua code box. It still runs the same; it is
  just no longer separate boxes.
