-- Gabe Engine's built-in box "Same as" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "same",
  name = "Same as",
  category = "Values",
  role = "value",
  help = "True when a and b are the same.",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "0" },
    { id = "b", label = "b", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "same as", kind = "bool", value = "" },
  },
  code = [[
({in:a} == {in:b})]],
}
