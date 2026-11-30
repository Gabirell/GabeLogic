-- Gabe Engine's built-in box "On start" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "on_start",
  name = "On start",
  category = "Events",
  role = "event",
  func = "start",
  help = "Once, when play starts.",
  inputs = {

  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
{out:then}]],
}
