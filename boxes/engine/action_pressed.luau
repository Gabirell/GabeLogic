-- Gabe Engine's built-in box "Player does" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "action_pressed",
  name = "Player does",
  category = "Events",
  role = "event",
  func = "update",
  help = "The moment the player does an action (Interact, Inspect, Flashlight, Jump…), whichever key or gamepad button does it: they are set on the Controls tab (Scene workspace, right panel).",
  inputs = {
    { id = "action", label = "action", kind = "text", value = "Interact" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
local down{id} = gabe.key({in:action})
if down{id} and not self._k{id} then
{out:then}
end
self._k{id} = down{id}]],
}
