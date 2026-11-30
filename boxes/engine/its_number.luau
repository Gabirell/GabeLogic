-- Gabe Engine's built-in box "Its number" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "its_number",
  name = "Its number",
  category = "Values",
  role = "value",
  help = "What a thing's own number is now (0 until given).",
  inputs = {
    { id = "thing", label = "of", kind = "thing", value = "self" },
    { id = "name", label = "number", kind = "text", value = "health" },
  },
  outputs = {
    { id = "value", label = "its number", kind = "number", value = "" },
  },
  code = [[
gabe.its({in:thing}, {in:name})]],
}
