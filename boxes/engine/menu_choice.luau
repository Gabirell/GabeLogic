-- Gabe Engine's built-in box "Menu choice" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "menu_choice",
  name = "Menu choice",
  category = "Events",
  role = "event",
  func = "update",
  help = "The moment that choice is made on a menu (Show a menu): New game, Continue, Quit… Empty: any choice (The choice gives which).",
  inputs = {
    { id = "choice", label = "choice", kind = "text", value = "New game" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
if gabe.chosen({in:choice}) then
{out:then}
end]],
}
