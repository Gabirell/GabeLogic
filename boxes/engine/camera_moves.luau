-- Gabe Engine's built-in box "Camera moves" (crates/gabe-core/src/logic.rs), written by hand like the exported ones (2026-12-12).
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "camera_moves",
  name = "Camera moves",
  category = "Screen",
  role = "action",
  help = "How a fixed camera moves from now on: still (keeps its framing), pan (stays and turns to watch), zoom (turns and zooms, the character keeping its size) or follow (holds its shot, then glides along when the character nears the edge).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "camera", label = "camera", kind = "thing", value = "" },
    { id = "how", label = "how", kind = "text", value = "pan" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.camera_moves({in:camera}, {in:how})
{out:then}]],
}
