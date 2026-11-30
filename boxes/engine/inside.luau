-- Gabe Engine's built-in box "Inside area" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "inside",
  name = "Inside area",
  category = "Values",
  role = "value",
  help = "True while inside it.",
  inputs = {
    { id = "area", label = "area", kind = "thing", value = "" },
  },
  outputs = {
    { id = "value", label = "inside area", kind = "bool", value = "" },
  },
  code = [[
gabe.inside(self, {in:area})]],
}
