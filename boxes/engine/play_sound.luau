-- Gabe Engine's built-in box "Play sound" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "play_sound",
  name = "Play sound",
  category = "Sound",
  role = "action",
  help = "A sound: a file of that name in the project's sounds/ folder (.wav, .ogg, .mp3), or a made one: coin, beep, door, hit, win, lose, jump. Volume 1: as recorded.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "sound", label = "sound", kind = "text", value = "coin" },
    { id = "volume", label = "volume", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.sound({in:sound}, {in:volume})
{out:then}]],
}
