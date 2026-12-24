-- Gabe Engine's built-in box "Repair car" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "repair_car",
  name = "Repair car",
  category = "Scene",
  role = "action",
  help = "Mend a car as new: its front, back, sides and roof, lamps, engine, steering and wheels; its dented pieces back in place (those fallen off stay off). Wire it to entering a pit or garage, or to a key.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "car", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.repair_car(self, {in:thing})
{out:then}]],
}
