-- Gabe Engine's built-in box "Show what is carried" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "show_carried",
  name = "Show what is carried",
  category = "Screen",
  role = "action",
  help = "\"You carry: Old key, Note.\" in the middle of the screen (put it after Key pressed: I).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "seconds", label = "for s", kind = "number", value = "4" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.show_carried({in:seconds})
{out:then}]],
}
