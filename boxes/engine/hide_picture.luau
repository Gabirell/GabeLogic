-- Gabe Engine's built-in box "Hide a picture" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "hide_picture",
  name = "Hide a picture",
  category = "Screen",
  role = "action",
  help = "Takes a picture off the screen, by its file (empty: every picture).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "file", label = "picture", kind = "text", value = "map.png" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.hide_picture({in:file})
{out:then}]],
}
