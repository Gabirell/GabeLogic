-- Gabe Engine's built-in box "Turn thing over time" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "turn_thing_over",
  name = "Turn thing over time",
  category = "Scene",
  role = "action",
  help = "Turn another thing smoothly (a door swinging open).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "degrees", label = "degrees", kind = "number", value = "90" },
    { id = "seconds", label = "seconds", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.turn_over(self, {in:thing}, {in:degrees}, {in:seconds})
{out:then}]],
}
