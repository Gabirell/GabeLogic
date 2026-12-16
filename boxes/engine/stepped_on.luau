-- Gabe Engine's built-in box "Stepped on" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "stepped_on",
  name = "Stepped on",
  category = "Events",
  role = "event",
  func = "update",
  help = "On an activator (or any Trigger Area): the moment someone steps onto it (by: a character's name, or anyone), and when they step off. A plane laid at any angle counts: over stairs, a roof, in a doorway.",
  inputs = {
    { id = "who", label = "by", kind = "text", value = "anyone" },
  },
  outputs = {
    { id = "on", label = "on", kind = "event", value = "" },
    { id = "off", label = "off", kind = "event", value = "" },
  },
  code = [[
local s{id} = gabe.stepped_on(self, {in:who})
if s{id} and not self._s{id} then
{out:on}
elseif self._s{id} and not s{id} then
{out:off}
end
self._s{id} = s{id}]],
}
