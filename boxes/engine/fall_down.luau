-- Gabe Engine's built-in box "Fall down" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "fall_down",
  name = "Fall down",
  category = "Animation",
  role = "action",
  help = "The whole body falls with physics (a ragdoll), pushed the way the last hit came; it lies so many seconds (0: until play stops), then gets up with a movement: the one named in gets up with, else its own for how it lies (Reactions → How it gets up), else it blends back up where it fell.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "who", kind = "thing", value = "self" },
    { id = "seconds", label = "stay down s", kind = "number", value = "2" },
    { id = "push", label = "push N s", kind = "number", value = "40" },
    { id = "get_up", label = "gets up with", kind = "text", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.fall(self, {in:thing}, {in:seconds}, {in:push}, {in:get_up})
{out:then}]],
}
