-- Gabe Engine's built-in box "Cut joints" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "snap_joints",
  name = "Cut joints",
  category = "Scene",
  role = "action",
  help = "Cuts every joint of a thing, and the ones tied to it: a rope cut through, a chain shot, a bridge's last plank let go.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.snap({in:thing})
{out:then}]],
}
