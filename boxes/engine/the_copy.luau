-- Gabe Engine's built-in box "The copy made" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "the_copy",
  name = "The copy made",
  category = "Scene",
  role = "value",
  help = "The last copy this thing's Make a copy made (for a Throw, a Move, Show or hide…).",
  inputs = {

  },
  outputs = {
    { id = "value", label = "the copy made", kind = "thing", value = "" },
  },
  code = [[
self.copy]],
}
