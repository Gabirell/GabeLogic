-- Gabe Engine's built-in box "Fade the screen" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "fade_screen",
  name = "Fade the screen",
  category = "Screen",
  role = "action",
  help = "The game screen fades to a colour over some seconds (to 1: all of it; to 0: back in), from where it is now; texts stay on top (The end over black). colour: black, white, red, grey, blue or #RRGGBB.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "to", label = "to", kind = "number", value = "1" },
    { id = "seconds", label = "seconds", kind = "number", value = "1.5" },
    { id = "colour", label = "colour", kind = "text", value = "black" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.fade({in:to}, {in:seconds}, {in:colour})
{out:then}]],
}
