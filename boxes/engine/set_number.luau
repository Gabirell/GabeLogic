-- Gabe Engine's built-in box "Set number" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "set_number",
  name = "Set number",
  category = "Numbers",
  role = "action",
  help = "Give a number (the score, lives, \"is it open\": 1 or 0) a value. Every thing's logic shares it.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "name", label = "number", kind = "text", value = "score" },
    { id = "value", label = "to", kind = "number", value = "0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.set({in:name}, {in:value})
{out:then}]],
}
