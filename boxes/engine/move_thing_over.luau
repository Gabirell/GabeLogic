-- Gabe Engine's built-in box "Move thing over time" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "move_thing_over",
  name = "Move thing over time",
  category = "Scene",
  role = "action",
  help = "Move another thing smoothly, over so many seconds (a lift, a sliding door).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "x", label = "x", kind = "number", value = "0" },
    { id = "y", label = "y", kind = "number", value = "1" },
    { id = "z", label = "z", kind = "number", value = "0" },
    { id = "seconds", label = "seconds", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.move_over(self, {in:thing}, {in:x}, {in:y}, {in:z}, {in:seconds})
{out:then}]],
}
