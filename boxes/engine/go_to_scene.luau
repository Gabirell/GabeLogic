-- Gabe Engine's built-in box "Go to scene" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "go_to_scene",
  name = "Go to scene",
  category = "Logic",
  role = "action",
  help = "Play goes on in another scene of the game (a door that leads to the next place): a scene file in the same folder as this one, by its file name (03-room-returns). In the editor's Play, Stop comes back to the scene you were building, as it was; in Gabe Player and an exported game the other scene starts.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "scene", label = "scene", kind = "text", value = "next scene" },
  },
  outputs = {

  },
  code = [[
gabe.go_to({in:scene})]],
}
