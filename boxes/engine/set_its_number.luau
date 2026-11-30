-- Gabe Engine's built-in box "Set its number" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "set_its_number",
  name = "Set its number",
  category = "Numbers",
  role = "action",
  help = "Give a thing a number of its own (health 100, balance 100): each guard has its own health, unlike Set number, which every thing shares.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "of", kind = "thing", value = "self" },
    { id = "name", label = "number", kind = "text", value = "health" },
    { id = "value", label = "to", kind = "number", value = "100" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.set_its({in:thing}, {in:name}, {in:value})
{out:then}]],
}
