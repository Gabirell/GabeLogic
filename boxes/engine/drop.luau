-- Gabe Engine's built-in box "Drop" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "drop",
  name = "Drop",
  category = "Scene",
  role = "action",
  help = "The player no longer carries the thing (a key used up); with put back, it shows again where it was.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "back", label = "put back", kind = "bool", value = "false" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.drop({in:thing}, {in:back})
{out:then}]],
}
