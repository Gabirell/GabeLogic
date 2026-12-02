-- Gabe Engine's built-in box "Action held" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "action_held",
  name = "Action held",
  category = "Values",
  role = "value",
  help = "True while the player does an action (Run, Interact…), by any of its keys or gamepad buttons (Controls tab).",
  inputs = {
    { id = "action", label = "action", kind = "text", value = "Run" },
  },
  outputs = {
    { id = "value", label = "action held", kind = "bool", value = "" },
  },
  code = [[
gabe.key({in:action})]],
}
