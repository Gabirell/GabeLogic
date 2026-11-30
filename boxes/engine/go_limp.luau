-- Gabe Engine's built-in box "Go limp" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "go_limp",
  name = "Go limp",
  category = "Animation",
  role = "action",
  help = "A character's arm or leg goes limp (a partial ragdoll): physics swings it, hanging from the hips or shoulder, pushed the way the last hit came; after so many seconds it blends back into the movement in 0.4 s. Body part: left leg, right leg, left arm, right arm (wire Part hit in: the part the ball hit).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "who", kind = "thing", value = "self" },
    { id = "part", label = "body part", kind = "text", value = "right leg" },
    { id = "seconds", label = "limp for s", kind = "number", value = "0.3" },
    { id = "push", label = "push N s", kind = "number", value = "20" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.limp(self, {in:thing}, {in:part}, {in:seconds}, {in:push})
{out:then}]],
}
