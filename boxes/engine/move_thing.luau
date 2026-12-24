-- Gabe Engine's built-in box "Move thing by" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "move_thing",
  name = "Move thing by",
  category = "Scene",
  role = "action",
  help = "Move another thing by so many metres (a door sliding, a lift). The player moved this way takes the camera along in the same frame, so a jump does not show: the corridor that returns (walk out of its far end and you are back at its start).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "x", label = "x", kind = "number", value = "0" },
    { id = "y", label = "y", kind = "number", value = "1" },
    { id = "z", label = "z", kind = "number", value = "0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.move_by({in:thing}, {in:x}, {in:y}, {in:z})
{out:then}]],
}
