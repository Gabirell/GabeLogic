# Getting started: your first patch in 10 minutes

You will make a lamp that **pulses** (grows and shrinks), then **breathes
colours** (blue to orange and back), and see the Luau code GabeLogic writes
for it. No coding needed. The finished steps are in
[`docs/tutorial/`](tutorial/), so you can open them and compare.

## 0. Install and open

1. Install Rust: <https://rustup.rs>. On Linux, also the window libraries
   (see the [README](../README.md#build-and-run)).
2. Get GabeLogic and start it with a new, empty project called `my-lamp`:

```sh
git clone https://github.com/Gabirell/GabeLogic.git
cd GabeLogic
cargo run --release -p gabelogic -- --project my-lamp
```

The first build takes a few minutes. The window opens on an empty project.

**Check it works:** `cargo run --release -p gabelogic -- --check` should end
with `26 of 26 examples fine`.

## 1. A thing on the stage, with logic

1. On the left, click the **Stage** tab.
2. At the bottom of that list, type `Lamp` in *new thing's name* and press
   **＋ Thing**. The lamp appears on the stage (bottom of the window).
3. Press **＋ logic** next to *Lamp*. The canvas in the middle is now the
   lamp's patch: its logic. It is always running.

## 2. Make it pulse

You need four boxes. To add one, **double-click the canvas** (or press
**Space**), type its name, and press **Enter**:

| Box | What it does | Set its inputs to |
|---|---|---|
| **Every frame** (Events) | starts the chain, 60 times a second | (nothing) |
| **Set size** (Scene) | changes a thing's size | *thing*: this thing |
| **Wave** (Maths) | a number that goes up and down | *per second* `0.4`, *size* `0.5`, *middle* `0.5` (so it goes from 0 to 1) |
| **Map range** (Maths) | turns 0–1 into another range | *from min* `0`, *from max* `1`, *to min* `0.8`, *to max* `1.4` |

To set an input, click the box and change it in the **inspector** on the
right.

Now the wires. **Drag from a dot to another dot**: the dots it can go to
light up.

- *Every frame* **then ▶** → *Set size* **▶** (the white event wire: "then do this").
- *Wave* **wave ●** → *Map range* **value ●**.
- *Map range* **map range ●** → *Set size* **size ●**.

The lamp on the stage starts pulsing. Each wire shows the value flowing
through it (`0.189`, `0.914`…), and the code on the right says **✓ boxes
and code match**.

![Step 2: the pulsing lamp](shots/tutorial-1-pulsing-lamp.png)

*Compare:* `cargo run --release -p gabelogic -- --project docs/tutorial/1-pulsing-lamp`

## 3. Make it breathe colours

Add four more boxes:

| Box | Set its inputs to |
|---|---|
| **Colour** (Colours) | red `0.2`, green `0.4`, blue `1` (blue) |
| **Colour** (a second one) | red `1`, green `0.6`, blue `0.1` (orange) |
| **Mix colours** (Colours) | (wired below) |
| **Set colour** (Scene) | *thing*: this thing |

Wires:

- *Every frame* **then ▶** → *Set colour* **▶**, and *Set colour* **then ▶** → *Set size* **▶**
  (to put Set colour in the chain, drag the old wire off *Set size* first).
- The blue *Colour* → *Mix colours* **a**; the orange one → **b**.
- *Wave* **wave ●** → *Mix colours* **amount of b** (one output can feed many inputs).
- *Mix colours* → *Set colour* **colour**.

The lamp now breathes from blue to orange as it grows.

![Step 3: the breathing colours](shots/tutorial-2-breathing-colours.png)

*Compare:* `cargo run --release -p gabelogic -- --project docs/tutorial/2-breathing-colours`

## 4. Edit the code, and the boxes follow

In the **Code (Luau)** panel on the right, find `0.4` (the wave's speed) and
change it to `1.5`. The lamp breathes faster, and the *Wave* box now shows
`1.5`. That is the point of GabeLogic: the boxes and the code are the same
thing, and you can work in either.

## 5. Save

Press **💾 Save** (⌘S / Ctrl+S). The `my-lamp/` folder now holds
`stage.json` and a `.luau` file for the lamp's patch: plain text you can
read, change in any editor, or put in git.

## Next

- Open the **examples** (📁 in the top bar): 18 game cards (a door, a lift,
  a coin, a guard…), 2 scenes and 6 live patches. *Breathing lamp* is this
  tutorial with comment frames.
- The [GUIDE](../GUIDE.md) explains every part: groups, your own boxes,
  frames, search in the code, mouse and gamepad.

## If something goes wrong

| What you see | What to do |
|---|---|
| `error: linker` or missing `X11`/`xkbcommon` on Linux | Install the window libraries from the README, then build again |
| The first build is very slow | Normal: it builds Luau and the UI once (a few minutes). Later builds take seconds |
| A wire will not connect | The two dots are different types (the colour and shape of a dot is its type: ● number, ◆ true/false, ■ text, ⬢ thing, three dots colour). The dots that fit light up while you drag |
| The code says something other than *boxes and code match* | The code you typed is kept as a **Lua code box** where it could not become boxes. It still runs |

Found a bug, or have an idea? [Open an issue](https://github.com/Gabirell/GabeLogic/issues/new/choose).
