-- Gabe Engine's built-in box "Distance to" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "distance",
  name = "Distance to",
  category = "Values",
  role = "value",
  help = "Metres to the nearest side of a thing.",
  inputs = {
    { id = "thing", label = "thing", kind = "thing", value = "" },
  },
  outputs = {
    { id = "value", label = "distance to", kind = "number", value = "" },
  },
  code = [[
gabe.distance(self, {in:thing})]],
}
