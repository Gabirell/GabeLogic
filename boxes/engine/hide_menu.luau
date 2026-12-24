-- Gabe Engine's built-in box "Hide the menu" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "hide_menu",
  name = "Hide the menu",
  category = "Screen",
  role = "action",
  help = "Takes the menu off the screen without a choice.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.hide_menu()
{out:then}]],
}
