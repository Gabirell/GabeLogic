-- Gabe Engine's built-in box "Sprite frames" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "sprite_frames",
  name = "Sprite frames",
  category = "2D",
  role = "action",
  help = "Which frames of a sprite sheet play on a picture card (Properties → Mesh Component → Frames): from the first (0 is the top left, counting across then down), so many, so many a second (0: stays on the first); turned round faces the other way. Walk: first 4, how many 4; stand: how many 1.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "first", label = "first frame", kind = "number", value = "0" },
    { id = "count", label = "how many", kind = "number", value = "4" },
    { id = "fps", label = "a second", kind = "number", value = "8" },
    { id = "flip", label = "turned round", kind = "bool", value = "false" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.frames({in:thing}, {in:first}, {in:count}, {in:fps}, {in:flip})
{out:then}]],
}
