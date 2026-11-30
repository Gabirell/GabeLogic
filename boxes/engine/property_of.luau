-- Gabe Engine's built-in box "Property of" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "property_of",
  name = "Property of",
  category = "Values",
  role = "value",
  help = "What a thing is now: x, y or z (its place, metres) or turn (degrees).",
  inputs = {
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "prop", label = "property", kind = "text", value = "y" },
  },
  outputs = {
    { id = "value", label = "property of", kind = "number", value = "" },
  },
  code = [[
gabe.prop({in:thing}, {in:prop})]],
}
