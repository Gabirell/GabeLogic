-- Gabe Engine's built-in box "Every frame" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "every_frame",
  name = "Every frame",
  category = "Events",
  role = "event",
  func = "update",
  help = "Every frame while playing.",
  inputs = {

  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
{out:then}]],
}
