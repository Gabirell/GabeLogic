-- Gabe Engine's built-in box "A character meets it" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "reacted",
  name = "A character meets it",
  category = "Events",
  role = "event",
  func = "on_reacted",
  help = "On a thing (the fallen trunk, a wall, brush): a character reacted to it — stepped over it, tripped over it, put a hand on it… Who it was: self.met_by.",
  inputs = {
    { id = "what", label = "what", kind = "text", value = "stepped_over", choices = { { "touch_wall", "a hand on a wall (while near)" }, { "step_over", "something low ahead (while near)" }, { "brush", "hands up through brush (while in)" }, { "stepped_over", "stepped over it" }, { "stepped_on", "stepped onto it" }, { "tripped", "tripped over it" }, { "played", "played its movement at it" }, { "jumped_gap", "jumped a gap" }, { "stopped_at_edge", "stopped at an edge" }, { "fell", "fell down" }, { "getting_up", "started getting up" }, { "got_up", "got up again" }, { "step", "a foot landed" } } },
  },
  outputs = {
    { id = "started", label = "started", kind = "event", value = "" },
    { id = "ended", label = "ended", kind = "event", value = "" },
  },
  code = [[
if what == {in:what} then
self.met_by = who
if started then
{out:started}
else
{out:ended}
end
end]],
}
