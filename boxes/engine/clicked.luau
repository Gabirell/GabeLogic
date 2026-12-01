-- Gabe Engine's built-in box "Clicked" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "clicked",
  name = "Clicked",
  category = "Events",
  role = "event",
  func = "update",
  help = "The moment this thing is clicked in the game (the mouse pointing at it). With the Follow camera holding the mouse, what is in the middle of the view is clicked: aim and click.",
  inputs = {
    { id = "button", label = "button", kind = "text", value = "MouseLeft" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
local down{id} = gabe.key({in:button}) and gabe.mouse_on("#" .. self.id)
if down{id} and not self._c{id} then
{out:then}
end
self._c{id} = gabe.key({in:button})]],
}
