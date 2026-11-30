-- Gabe Engine's built-in box "Number reaches" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "number_reaches",
  name = "Number reaches",
  category = "Events",
  role = "event",
  func = "update",
  help = "When a number (the score, lives…) gets to so much or more.",
  inputs = {
    { id = "name", label = "number", kind = "text", value = "score" },
    { id = "amount", label = "at least", kind = "number", value = "10" },
  },
  outputs = {
    { id = "reached", label = "reached", kind = "event", value = "" },
  },
  code = [[
local r{id} = gabe.get({in:name}) >= {in:amount}
if r{id} and not self._r{id} then
{out:reached}
end
self._r{id} = r{id}]],
}
