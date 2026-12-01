-- Gabe Engine's built-in box "Mouse up" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "mouse_up",
  name = "Mouse up",
  category = "Values",
  role = "value",
  help = "Where the mouse is over the game view, from the bottom (0) to the top (1).",
  inputs = {

  },
  outputs = {
    { id = "value", label = "mouse up", kind = "number", value = "" },
  },
  code = [[
select(2, gabe.mouse())]],
}
