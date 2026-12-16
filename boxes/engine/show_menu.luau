-- Gabe Engine's built-in box "Show a menu" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "show_menu",
  name = "Show a menu",
  category = "Screen",
  role = "action",
  help = "A title over buttons, one a choice (split with |): a title screen, a choice in a dialogue. Up / Down (W / S) light one, Enter or Space or a click chooses it; then the menu goes and Menu choice boxes for it run.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "title", label = "title", kind = "text", value = "" },
    { id = "choices", label = "choices", kind = "text", value = "New game|Continue|Quit" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.menu({in:title}, {in:choices})
{out:then}]],
}
