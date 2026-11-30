-- Gabe Engine's built-in box "Can see" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "can_see",
  name = "Can see",
  category = "Values",
  role = "value",
  help = "True while it sees the thing: near enough, inside its view ahead, nothing solid in between.",
  inputs = {
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "range", label = "metres", kind = "number", value = "10" },
    { id = "angle", label = "view °", kind = "number", value = "120" },
  },
  outputs = {
    { id = "value", label = "can see", kind = "bool", value = "" },
  },
  code = [[
gabe.sees(self, {in:thing}, {in:range}, {in:angle})]],
}
