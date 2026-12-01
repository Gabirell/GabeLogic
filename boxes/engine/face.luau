-- Gabe Engine's built-in box "Turn to face" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "face",
  name = "Turn to face",
  category = "Movement",
  role = "action",
  help = "Face a thing at once.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
local t{id} = gabe.find({in:thing})
if t{id} then self.yaw = math.deg((math.atan2 or math.atan)(t{id}.x - self.x, t{id}.z - self.z)) end
{out:then}]],
}
