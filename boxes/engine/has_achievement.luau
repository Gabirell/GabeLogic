-- Gabe Engine's built-in box "Has the achievement" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "has_achievement",
  name = "Has the achievement",
  category = "Values",
  role = "value",
  help = "True once that achievement is unlocked (in this play or an earlier one).",
  inputs = {
    { id = "name", label = "achievement", kind = "text", value = "" },
  },
  outputs = {
    { id = "value", label = "has the achievement", kind = "bool", value = "" },
  },
  code = [[
gabe.has_achievement({in:name})]],
}
