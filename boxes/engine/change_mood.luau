-- Gabe Engine's built-in box "Change the mood" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "change_mood",
  name = "Change the mood",
  category = "Logic",
  role = "action",
  help = "The place's light, sky, fog and film look blend into a mood kept in World → Moods (keep the look you have as one there: Normal, Deterioration, Purgatorial…), over so many seconds. In the editor's Play, Stop puts the look back as it was.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "mood", label = "mood", kind = "text", value = "Deterioration" },
    { id = "seconds", label = "seconds", kind = "number", value = "4" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.mood({in:mood}, {in:seconds})
{out:then}]],
}
