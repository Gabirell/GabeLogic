-- Gabe Engine's built-in box "And" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "and",
  name = "And",
  category = "Values",
  role = "value",
  help = "True when both are.",
  inputs = {
    { id = "a", label = "a", kind = "bool", value = "true" },
    { id = "b", label = "b", kind = "bool", value = "true" },
  },
  outputs = {
    { id = "value", label = "and", kind = "bool", value = "" },
  },
  code = [[
({in:a} and {in:b})]],
}
