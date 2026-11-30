-- Gabe Engine's built-in box "Start again" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "restart",
  name = "Start again",
  category = "Logic",
  role = "action",
  help = "Play starts again from the beginning (after winning or losing; put a Wait before it).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
  },
  outputs = {

  },
  code = [[
gabe.restart()]],
}
