-- Gabe Engine's built-in box "Add to number" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "add_number",
  name = "Add to number",
  category = "Numbers",
  role = "action",
  help = "Add to a number (a coin: +1 score; a hit: −1 life). Numbers start at 0.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "name", label = "number", kind = "text", value = "score" },
    { id = "amount", label = "add", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.add({in:name}, {in:amount})
{out:then}]],
}
