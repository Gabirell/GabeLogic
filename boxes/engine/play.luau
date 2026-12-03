-- Gabe Engine's built-in box "Play movement" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "play",
  name = "Play movement",
  category = "Animation",
  role = "action",
  help = "Play one of a character's movements over walking about (a kind works too: walk, idle, jump). Who: this thing, the character who met it (on a thing a character meets), or any character. Played once, it goes back to walking about at its end (Play movement and hold keeps it on its last frame).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "movement", label = "movement", kind = "text", value = "Wave" },
    { id = "loop", label = "loop", kind = "bool", value = "false" },
    { id = "who", label = "who", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.play(self, {in:movement}, {in:loop}, {in:who})
{out:then}]],
}
