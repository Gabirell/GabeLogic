-- Gabe Engine's built-in box "Hide text" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "hide_text",
  name = "Hide text",
  category = "Screen",
  role = "action",
  help = "Take this thing's texts off the screen.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.hide_text(self.id)
{out:then}]],
}
