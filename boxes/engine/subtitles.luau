-- Gabe Engine's built-in box "Subtitles" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "subtitles",
  name = "Subtitles",
  category = "Sound",
  role = "action",
  help = "Shows or hides the subtitles of sounds (on at the start). A sound's subtitles are a file beside it in the sounds folder with the same name: elias-01.srt (from any subtitle tool or voice service) or elias-01.txt (shown as long as it takes to read).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "on", label = "on", kind = "bool", value = "true" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.subtitles({in:on})
{out:then}]],
}
