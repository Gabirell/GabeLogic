-- Gabe Engine's built-in box "Unlock an achievement" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "unlock",
  name = "Unlock an achievement",
  category = "Logic",
  role = "action",
  help = "Unlocks an achievement of Settings → Achievements (its name): shown at the top of the game screen the first time, and kept on this computer, so it stays unlocked.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "name", label = "achievement", kind = "text", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.unlock({in:name})
{out:then}]],
}
