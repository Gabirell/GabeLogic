-- Gabe Engine's built-in box "Camera glides" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "camera_glide",
  name = "Camera glides",
  category = "Screen",
  role = "action",
  help = "The play camera's next change of shot (Cut to camera, or back to the usual camera) glides there over so many seconds instead of cutting.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "seconds", label = "over s", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.camera_glide({in:seconds})
{out:then}]],
}
