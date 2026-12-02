-- Gabe Engine's built-in box "Stop movement" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "stop_movement",
  name = "Stop movement",
  category = "Animation",
  role = "action",
  help = "Back to walking about as usual. Who: this thing, the character who met it, or any character.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "who", label = "who", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.stop_movement(self, {in:who})
{out:then}]],
}
