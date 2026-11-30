-- Gabe Engine's built-in box "Not" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "not",
  name = "Not",
  category = "Values",
  role = "value",
  help = "The opposite.",
  inputs = {
    { id = "a", label = "", kind = "bool", value = "false" },
  },
  outputs = {
    { id = "value", label = "not", kind = "bool", value = "" },
  },
  code = [[
(not {in:a})]],
}
