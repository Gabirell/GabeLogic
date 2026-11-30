-- Gabe Engine's built-in box "State becomes" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "state_becomes",
  name = "State becomes",
  category = "Events",
  role = "event",
  func = "update",
  help = "When the character's state machine (Logic → State machines) goes into this state, and when it leaves it.",
  inputs = {
    { id = "state", label = "state", kind = "text", value = "Fall" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
    { id = "left", label = "leaves", kind = "event", value = "" },
  },
  code = [[
local b{id} = gabe.state(self) == {in:state}
if b{id} and not self._b{id} then
{out:then}
elseif self._b{id} and not b{id} then
{out:left}
end
self._b{id} = b{id}]],
}
