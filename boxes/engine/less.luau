-- Gabe Engine's built-in box "Less than" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "less",
  name = "Less than",
  category = "Values",
  role = "value",
  help = "True when a is less than b.",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "0" },
    { id = "b", label = "b", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "less than", kind = "bool", value = "" },
  },
  code = [[
({in:a} < {in:b})]],
}
