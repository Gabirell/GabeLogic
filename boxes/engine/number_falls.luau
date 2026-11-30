-- Gabe Engine's built-in box "Number falls to" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "number_falls",
  name = "Number falls to",
  category = "Events",
  role = "event",
  func = "update",
  help = "When a number (lives, health…) gets down to so much or less (not at the start, when it is 0 before being set).",
  inputs = {
    { id = "name", label = "number", kind = "text", value = "lives" },
    { id = "amount", label = "at most", kind = "number", value = "0" },
  },
  outputs = {
    { id = "fallen", label = "fallen", kind = "event", value = "" },
  },
  code = [[
local f{id} = gabe.get({in:name}) <= {in:amount}
if f{id} and self._f{id} == false then
{out:fallen}
end
self._f{id} = f{id}]],
}
