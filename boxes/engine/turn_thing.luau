-- Gabe Engine's built-in box "Turn thing by" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "turn_thing",
  name = "Turn thing by",
  category = "Scene",
  role = "action",
  help = "Turn another thing about the up axis (a door opening).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "degrees", label = "degrees", kind = "number", value = "90" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.turn_by({in:thing}, {in:degrees})
{out:then}]],
}
