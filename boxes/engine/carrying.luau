-- Gabe Engine's built-in box "Is carried" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "carrying",
  name = "Is carried",
  category = "Values",
  role = "value",
  help = "True when the player carries that thing (picked up): a door that opens only with its key.",
  inputs = {
    { id = "thing", label = "thing", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "value", label = "is carried", kind = "bool", value = "" },
  },
  code = [[
gabe.carrying({in:thing})]],
}
