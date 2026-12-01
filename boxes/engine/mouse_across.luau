-- Gabe Engine's built-in box "Mouse across" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "mouse_across",
  name = "Mouse across",
  category = "Values",
  role = "value",
  help = "Where the mouse is over the game view, from left (0) to right (1).",
  inputs = {

  },
  outputs = {
    { id = "value", label = "mouse across", kind = "number", value = "" },
  },
  code = [[
(gabe.mouse())]],
}
