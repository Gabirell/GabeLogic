-- Gabe Engine's built-in box "Load the game" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "load_game",
  name = "Load the game",
  category = "Logic",
  role = "action",
  help = "Goes back to a saved game: its scene opens, its numbers come back and the player stands where it stood. Nothing happens (but a line in the Console) when the slot is empty.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "slot", label = "slot", kind = "text", value = "1" },
  },
  outputs = {

  },
  code = [[
gabe.load_game({in:slot})]],
}
