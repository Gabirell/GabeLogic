-- Gabe Engine's built-in box "Thing" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "thing",
  name = "Thing",
  category = "Scene",
  role = "value",
  help = "Something in the scene, held by reference: renaming it does not break the wires.",
  inputs = {
    { id = "thing", label = "", kind = "thing", value = "" },
  },
  outputs = {
    { id = "value", label = "", kind = "thing", value = "" },
  },
  code = [[
{in:thing}]],
}
