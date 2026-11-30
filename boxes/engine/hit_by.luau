-- Gabe Engine's built-in box "What hit it" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "hit_by",
  name = "What hit it",
  category = "Scene",
  role = "value",
  help = "The thing in the last hit this thing heard (Is hit): the ball, the wall, the character.",
  inputs = {

  },
  outputs = {
    { id = "value", label = "what hit it", kind = "thing", value = "" },
  },
  code = [[
self.hit_by]],
}
