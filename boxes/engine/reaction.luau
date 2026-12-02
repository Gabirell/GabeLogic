-- Gabe Engine's built-in box "Reaction" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "reaction",
  name = "Reaction",
  category = "Events",
  role = "event",
  func = "on_reaction",
  help = "The character reacted to its surroundings; pick which: a hand on a wall, stepped over / onto / tripped over something low, played its movement, jumped a gap, stopped at an edge, fell, got up. The long ones (a hand on a wall) also say when they end.",
  inputs = {
    { id = "what", label = "what", kind = "text", value = "touch_wall", choices = { { "touch_wall", "a hand on a wall (while near)" }, { "step_over", "something low ahead (while near)" }, { "brush", "hands up through brush (while in)" }, { "stepped_over", "stepped over it" }, { "stepped_on", "stepped onto it" }, { "tripped", "tripped over it" }, { "played", "played its movement at it" }, { "jumped_gap", "jumped a gap" }, { "stopped_at_edge", "stopped at an edge" }, { "fell", "fell down" }, { "getting_up", "started getting up" }, { "got_up", "got up again" }, { "step", "a foot landed" } } },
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
