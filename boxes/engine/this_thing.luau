-- Gabe Engine's built-in box "This thing" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "this_thing",
  name = "This thing",
  category = "Scene",
  role = "value",
  help = "The thing this logic belongs to. In a layer's logic: each thing on the layer, itself (every coin switching itself off). Typing `self` in a thing input does the same.",
  inputs = {

  },
  outputs = {
    { id = "value", label = "this thing", kind = "thing", value = "" },
  },
  code = [[
("#" .. self.id)]],
}
