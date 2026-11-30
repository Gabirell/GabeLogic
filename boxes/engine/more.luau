-- Gabe Engine's built-in box "More than" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "more",
  name = "More than",
  category = "Values",
  role = "value",
  help = "True when a is more than b.",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "0" },
    { id = "b", label = "b", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "more than", kind = "bool", value = "" },
  },
  code = [[
({in:a} > {in:b})]],
}
