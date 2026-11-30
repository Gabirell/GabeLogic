-- Gabe Engine's built-in box "Number" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "number",
  name = "Number",
  category = "Values",
  role = "value",
  help = "What a number is now (0 until set).",
  inputs = {
    { id = "name", label = "number", kind = "text", value = "score" },
  },
  outputs = {
    { id = "value", label = "number", kind = "number", value = "" },
  },
  code = [[
gabe.get({in:name})]],
}
