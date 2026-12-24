-- Gabe Engine's built-in box "Bring in a prefab" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "bring_prefab",
  name = "Bring in a prefab",
  category = "Scene",
  role = "action",
  help = "A copy of one of this project's prefabs (Scene Graph → right-click → Make Prefab), brought into play where a thing is: a bridge that appears when a lever is pulled, a crate dropped in. Whole, with its physics and joints; it runs its own logic. Gone again after so many seconds (0: stays). The copy made: the value box The copy made.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "prefab", label = "prefab", kind = "text", value = "Rope bridge" },
    { id = "at", label = "at", kind = "thing", value = "self" },
    { id = "life", label = "gone after s", kind = "number", value = "0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.bring(self, {in:prefab}, {in:at}, {in:life})
{out:then}]],
}
