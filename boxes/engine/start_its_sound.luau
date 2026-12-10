-- Gabe Engine's built-in box "Start its sound" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "start_its_sound",
  name = "Start its sound",
  category = "Sound",
  role = "action",
  help = "Starts the thing's own sound (its Sound Component, with Starts with play off): a tape recorder pressed into life, a radio switched on. Played where the thing is, as when it starts with play; its subtitles show.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.sound_on({in:thing}, true)
{out:then}]],
}
