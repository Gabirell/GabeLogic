-- Gabe Engine's built-in box "Show a picture" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "show_picture",
  name = "Show a picture",
  category = "Screen",
  role = "action",
  help = "A picture on the game screen: a map, a photo found, a crosshair. picture: a PNG, JPEG or WebP beside the scene or in its pictures/ folder. where: middle, top, bottom, left, right, top left, top right, bottom left, bottom right. size: its height as a share of the screen's (0.5: half). seconds 0: until hidden.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "file", label = "picture", kind = "text", value = "map.png" },
    { id = "where", label = "where", kind = "text", value = "middle" },
    { id = "size", label = "size", kind = "number", value = "0.5" },
    { id = "seconds", label = "seconds", kind = "number", value = "0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.picture({in:file}, {in:where}, {in:size}, {in:seconds})
{out:then}]],
}
