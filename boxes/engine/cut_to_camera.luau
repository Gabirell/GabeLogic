-- Gabe Engine's built-in box "Cut to camera" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "cut_to_camera",
  name = "Cut to camera",
  category = "Screen",
  role = "action",
  help = "The play camera cuts to this camera (a fixed camera you recorded or placed) and stays there until an activator or another cut takes over: a door opens and we see it from across the room. Empty: back to the usual camera.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "camera", label = "camera", kind = "thing", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.cut_to({in:camera})
{out:then}]],
}
