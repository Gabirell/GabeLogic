-- Gabe Engine's built-in box "Enters area" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "enters_area",
  name = "Enters area",
  category = "Events",
  role = "event",
  func = "update",
  help = "When this entity goes into a Trigger Area (or a thing's box), and when it comes out.",
  inputs = {
    { id = "area", label = "area", kind = "thing", value = "" },
  },
  outputs = {
    { id = "entered", label = "entered", kind = "event", value = "" },
    { id = "left", label = "left", kind = "event", value = "" },
  },
  code = [[
local in{id} = gabe.inside(self, {in:area})
if in{id} and not self._in{id} then
{out:entered}
elseif self._in{id} and not in{id} then
{out:left}
end
self._in{id} = in{id}]],
}
