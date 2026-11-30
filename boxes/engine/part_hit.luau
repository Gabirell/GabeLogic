-- Gabe Engine's built-in box "Part hit" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "part_hit",
  name = "Part hit",
  category = "Scene",
  role = "value",
  help = "The body part of the last hit this character heard (Is hit): head, chest, hips, left arm, right arm, left leg, right leg.",
  inputs = {

  },
  outputs = {
    { id = "value", label = "part hit", kind = "text", value = "" },
  },
  code = [[
(self.hit_part or "")]],
}
