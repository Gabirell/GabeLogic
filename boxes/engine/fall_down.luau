-- Gabe Engine's built-in box "Fall down" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "fall_down",
  name = "Fall down",
  category = "Animation",
  role = "action",
  help = "The whole body falls with physics (a ragdoll), pushed the way the last hit came; it lies so many seconds (0: until play stops), then blends back up where it fell (a stand-in until a get-up movement is chosen).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "who", kind = "thing", value = "self" },
    { id = "seconds", label = "stay down s", kind = "number", value = "2" },
    { id = "push", label = "push N s", kind = "number", value = "40" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.fall(self, {in:thing}, {in:seconds}, {in:push})
{out:then}]],
}
