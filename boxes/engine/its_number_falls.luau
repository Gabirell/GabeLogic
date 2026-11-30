-- Gabe Engine's built-in box "Its number falls to" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "its_number_falls",
  name = "Its number falls to",
  category = "Events",
  role = "event",
  func = "update",
  help = "When a thing's own number (its health, its balance) gets down to so much or less. Not before it is given one.",
  inputs = {
    { id = "thing", label = "of", kind = "thing", value = "self" },
    { id = "name", label = "number", kind = "text", value = "health" },
    { id = "amount", label = "at most", kind = "number", value = "0" },
  },
  outputs = {
    { id = "fallen", label = "fallen", kind = "event", value = "" },
  },
  code = [[
if gabe.has_its({in:thing}, {in:name}) then
local f{id} = gabe.its({in:thing}, {in:name}) <= {in:amount}
if f{id} and not self._f{id} then
{out:fallen}
end
self._f{id} = f{id}
end]],
}
