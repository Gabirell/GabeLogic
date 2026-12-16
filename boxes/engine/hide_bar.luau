-- Gabe Engine's built-in box "Hide a bar" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "hide_bar",
  name = "Hide a bar",
  category = "Screen",
  role = "action",
  help = "Takes a bar off the screen, by its label (empty: every bar).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "label", label = "label", kind = "text", value = "Health" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.hide_bar({in:label})
{out:then}]],
}
