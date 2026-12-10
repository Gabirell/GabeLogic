-- Gabe Engine's built-in box "Has a saved game" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "has_save",
  name = "Has a saved game",
  category = "Values",
  role = "value",
  help = "True when the slot holds a saved game (a Continue button).",
  inputs = {
    { id = "slot", label = "slot", kind = "text", value = "1" },
  },
  outputs = {
    { id = "value", label = "has a saved game", kind = "bool", value = "" },
  },
  code = [[
gabe.has_save({in:slot})]],
}
