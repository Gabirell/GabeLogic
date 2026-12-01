-- Gabe Engine's built-in box "Mouse on it" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "mouse_on",
  name = "Mouse on it",
  category = "Values",
  role = "value",
  help = "True while the mouse points at the thing in the game (with the Follow camera: while it is in the middle of the view).",
  inputs = {
    { id = "thing", label = "thing", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "value", label = "mouse on it", kind = "bool", value = "" },
  },
  code = [[
gabe.mouse_on({in:thing})]],
}
