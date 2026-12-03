-- Gabe Engine's built-in box "Camera focus back" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "focus_back",
  name = "Camera focus back",
  category = "Screen",
  role = "action",
  help = "The play camera's lens goes back to its own focus (the character, or Focus on in the Camera Component), over so many seconds.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "seconds", label = "pull s", kind = "number", value = "0.6" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.focus_on("", {in:seconds})
{out:then}]],
}
