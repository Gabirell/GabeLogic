-- Gabe Engine's built-in box "Examine up close" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "examine",
  name = "Examine up close",
  category = "Screen",
  role = "action",
  help = "Holds the thing up in front of the camera, big, for the player to turn over (mouse, arrow keys or the right stick) and look at; the words show under it. The world waits. E, Esc or Enter (pad A or B) puts it back where it was, and then what follows goes on (Pick up after it, for evidence).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "words", label = "words", kind = "text", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.examine(self, {in:thing}, {in:words}, function()
{out:then}
end)]],
}
