-- Gabe Engine's built-in box "Pick up" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "pick_up",
  name = "Pick up",
  category = "Scene",
  role = "action",
  help = "The thing goes from the scene into what the player carries (evidence, a key, a note). What is carried goes with Go to scene and into saved games.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.pick_up({in:thing})
{out:then}]],
}
