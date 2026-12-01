-- Gabe Engine's built-in box "Key pressed" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "key_pressed",
  name = "Key pressed",
  category = "Events",
  role = "event",
  func = "update",
  help = "The moment a key goes down (W, Space, E...; a mouse button: MouseLeft, MouseRight; a gamepad's: PadA, PadB, PadX, PadY, PadStart, PadUp...).",
  inputs = {
    { id = "key", label = "key", kind = "text", value = "E" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
local down{id} = gabe.key({in:key})
if down{id} and not self._k{id} then
{out:then}
end
self._k{id} = down{id}]],
}
