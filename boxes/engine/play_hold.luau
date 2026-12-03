-- Gabe Engine's built-in box "Play movement and hold" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "play_hold",
  name = "Play movement and hold",
  category = "Animation",
  role = "action",
  help = "Play one of a character's movements once and keep it on its last frame (sat down, lying, a pose) until Stop movement. Who: this thing, the character who met it, or any character.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "movement", label = "movement", kind = "text", value = "Sit" },
    { id = "who", label = "who", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.play(self, {in:movement}, false, {in:who}, true)
{out:then}]],
}
