-- Gabe Engine's built-in box "Reaction" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "reaction",
  name = "Reaction",
  category = "Events",
  role = "event",
  func = "on_reaction",
  help = "The character reacted to its surroundings: touch_wall, step_over, brush.",
  inputs = {
    { id = "what", label = "what", kind = "text", value = "touch_wall" },
  },
  outputs = {
    { id = "started", label = "started", kind = "event", value = "" },
    { id = "ended", label = "ended", kind = "event", value = "" },
  },
  code = [[
if what == {in:what} then
if started then
{out:started}
else
{out:ended}
end
end]],
}
