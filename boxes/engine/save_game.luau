-- Gabe Engine's built-in box "Save the game" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "save_game",
  name = "Save the game",
  category = "Logic",
  role = "action",
  help = "Keeps the game in a slot: the scene play is in, the numbers (evidence found, score) and where the player stands. Kept on this computer (in the app's own folder), shared by the editor's Play and the exported game.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "slot", label = "slot", kind = "text", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.save_game({in:slot})
{out:then}]],
}
