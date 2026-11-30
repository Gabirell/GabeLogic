-- Gabe Engine's built-in box "Add to its number" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "add_its_number",
  name = "Add to its number",
  category = "Numbers",
  role = "action",
  help = "Add to a thing's own number (a hit: −10 health; a leg hit: −60 balance). Text this thing shows fills {health} with its own number.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "of", kind = "thing", value = "self" },
    { id = "name", label = "number", kind = "text", value = "health" },
    { id = "amount", label = "add", kind = "number", value = "-10" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.add_its({in:thing}, {in:name}, {in:amount})
{out:then}]],
}
