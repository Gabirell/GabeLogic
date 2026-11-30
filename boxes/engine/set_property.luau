-- Gabe Engine's built-in box "Set property" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "set_property",
  name = "Set property",
  category = "Scene",
  role = "action",
  help = "Change any property of a thing while playing: position, rotation (degrees), size (x, y, z); colour (red, green, blue, each 0 to 1); visible, active, shadow (x: 1 on, 0 off). One box for all of them.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "prop", label = "property", kind = "text", value = "colour" },
    { id = "x", label = "x / red / on", kind = "number", value = "1" },
    { id = "y", label = "y / green", kind = "number", value = "0" },
    { id = "z", label = "z / blue", kind = "number", value = "0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.set_prop({in:thing}, {in:prop}, {in:x}, {in:y}, {in:z})
{out:then}]],
}
