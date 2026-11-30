-- Gabe Engine's built-in box "Every so often" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "every_seconds",
  name = "Every so often",
  category = "Events",
  role = "event",
  func = "update",
  help = "Again and again, every so many seconds (a lift that keeps going, a light that blinks, enemies every 10 s); at start too: the first time as play starts.",
  inputs = {
    { id = "seconds", label = "every s", kind = "number", value = "2" },
    { id = "now", label = "at start too", kind = "bool", value = "true" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
if self._t{id} == nil then self._t{id} = {in:now} and {in:seconds} or 0 end
self._t{id} = self._t{id} + dt
if self._t{id} >= {in:seconds} then
self._t{id} = self._t{id} - {in:seconds}
{out:then}
end]],
}
