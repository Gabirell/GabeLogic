-- Gabe Engine's built-in box "Quit the game" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "quit_game",
  name = "Quit the game",
  category = "Logic",
  role = "action",
  help = "The game ends: Gabe Player (and an exported game) closes; in the editor, Play stops. For a title screen's Quit.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
  },
  outputs = {

  },
  code = [[
gabe.quit()]],
}
