-- Gabe Engine's built-in box "Sees" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "sees",
  name = "Sees",
  category = "Events",
  role = "event",
  func = "update",
  help = "When this thing starts seeing a thing (within so many metres, inside its view ahead, nothing solid in between), and when it loses sight of it.",
  inputs = {
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "range", label = "metres", kind = "number", value = "10" },
    { id = "angle", label = "view °", kind = "number", value = "120" },
  },
  outputs = {
    { id = "seen", label = "sees", kind = "event", value = "" },
    { id = "lost", label = "loses", kind = "event", value = "" },
  },
  code = [[
local s{id} = gabe.sees(self, {in:thing}, {in:range}, {in:angle})
if s{id} and not self._s{id} then
{out:seen}
elseif self._s{id} and not s{id} then
{out:lost}
end
self._s{id} = s{id}]],
}
