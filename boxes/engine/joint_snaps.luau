-- Gabe Engine's built-in box "Joint snaps" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "joint_snaps",
  name = "Joint snaps",
  category = "Events",
  role = "event",
  func = "on_snap",
  help = "When one of this thing's joints snaps (pulled past its Breaks at, or cut with Cut joints), or one tied to it. other: what it was tied to (empty: the world); pull: how hard, in kg.",
  inputs = {

  },
  outputs = {
    { id = "snapped", label = "snapped", kind = "event", value = "" },
  },
  code = [[
self.snapped_from = other
{out:snapped}]],
}
