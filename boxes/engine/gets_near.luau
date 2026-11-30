-- Gabe Engine's built-in box "Gets near" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "gets_near",
  name = "Gets near",
  category = "Events",
  role = "event",
  func = "update",
  help = "When this entity comes within so many metres of a thing's nearest side, and when it moves away.",
  inputs = {
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "distance", label = "metres", kind = "number", value = "1.2" },
  },
  outputs = {
    { id = "near", label = "near", kind = "event", value = "" },
    { id = "away", label = "away", kind = "event", value = "" },
  },
  code = [[
local n{id} = gabe.distance(self, {in:thing}) <= {in:distance}
if n{id} and not self._n{id} then
{out:near}
elseif self._n{id} and not n{id} then
{out:away}
end
self._n{id} = n{id}]],
}
