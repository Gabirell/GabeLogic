-- Gabe Engine's built-in box "Stop walking" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "stop_walking",
  name = "Stop walking",
  category = "Movement",
  role = "action",
  help = "Stand still.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
self.move = nil
{out:then}]],
}
