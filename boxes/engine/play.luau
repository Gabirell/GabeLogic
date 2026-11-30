-- Gabe Engine's built-in box "Play movement" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "play",
  name = "Play movement",
  category = "Animation",
  role = "action",
  help = "Play one of the character's movements over walking about (a kind works too: walk, idle, jump).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "movement", label = "movement", kind = "text", value = "Wave" },
    { id = "loop", label = "loop", kind = "bool", value = "false" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.play(self, {in:movement}, {in:loop})
{out:then}]],
}
