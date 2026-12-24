-- Gabe Engine's built-in box "Back to the usual camera" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "camera_back",
  name = "Back to the usual camera",
  category = "Screen",
  role = "action",
  help = "The play camera goes back to its usual rule (the Main Camera following the player) after Cut to camera; with Camera glides before it, it glides back.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.cut_to()
{out:then}]],
}
