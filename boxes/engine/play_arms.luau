-- Gabe Engine's built-in box "Play movement on the arms" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "play_arms",
  name = "Play movement on the arms",
  category = "Animation",
  role = "action",
  help = "Play one of a character's movements on its arms only (shoulders, arms, hands, fingers) while its legs and body go on with what they do: a wave while walking, a hand over the eyes, arms crossed. Loop: round and round until Stop movement. Who: this thing, the character who met it, or any character.",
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
gabe.play_arms(self, {in:movement}, {in:loop}, {in:who})
{out:then}]],
}
