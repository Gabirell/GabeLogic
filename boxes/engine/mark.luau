-- Gabe Engine's built-in box "Movement reaches a moment" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "mark",
  name = "Movement reaches a moment",
  category = "Events",
  role = "event",
  func = "update",
  help = "When the movement the character's state plays passes a named moment (set on the state: Logic → State machines → the state → Moments): the frame the hand lets the ball go, the foot lands, the sword hits.",
  inputs = {
    { id = "name", label = "moment", kind = "text", value = "release" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
if gabe.mark({in:name}, self) then
{out:then}
end]],
}
