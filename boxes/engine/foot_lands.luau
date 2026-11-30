-- Gabe Engine's built-in box "Foot lands near" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "foot_lands",
  name = "Foot lands near",
  category = "Events",
  role = "event",
  func = "on_reaction",
  help = "When this character's foot lands within so many metres of a thing (a spot on step 3, a creaky board): a footstep sound, a trap. Any thing can be the spot: an empty, a small Trigger Area, the step itself.",
  inputs = {
    { id = "thing", label = "near", kind = "thing", value = "" },
    { id = "distance", label = "within m", kind = "number", value = "0.4" },
  },
  outputs = {
    { id = "landed", label = "landed", kind = "event", value = "" },
  },
  code = [[
if what == "step" and started then
local s{id} = gabe._entities[{in:thing}]
if s{id} then
local dx{id}, dz{id} = info.x - s{id}.x, info.z - s{id}.z
if math.sqrt(dx{id} * dx{id} + dz{id} * dz{id}) <= {in:distance} and math.abs(info.y - s{id}.y) <= 0.6 then
{out:landed}
end
end
end]],
}
