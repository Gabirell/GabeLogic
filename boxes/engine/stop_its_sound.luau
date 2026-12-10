-- Gabe Engine's built-in box "Stop its sound" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "stop_its_sound",
  name = "Stop its sound",
  category = "Sound",
  role = "action",
  help = "Stops the thing's own sound (its Sound Component).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.sound_on({in:thing}, false)
{out:then}]],
}
