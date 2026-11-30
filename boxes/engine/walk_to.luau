-- Gabe Engine's built-in box "Walk to" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "walk_to",
  name = "Walk to",
  category = "Movement",
  role = "action",
  help = "Walk towards a thing (use it every frame); stops when there.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "speed", label = "m/s", kind = "number", value = "1.4" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.walk_to(self, {in:thing}, {in:speed})
{out:then}]],
}
