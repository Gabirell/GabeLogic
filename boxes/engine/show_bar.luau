-- Gabe Engine's built-in box "Show a bar" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "show_bar",
  name = "Show a bar",
  category = "Screen",
  role = "action",
  help = "A bar at the top left of the game screen showing how full a shared number is (Set number / Add to number): health, stamina, a lantern's oil. It follows the number as it changes, until hidden. colour: red, green, blue, yellow, white, grey or #RRGGBB.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "label", label = "label", kind = "text", value = "Health" },
    { id = "number", label = "number", kind = "text", value = "health" },
    { id = "max", label = "full at", kind = "number", value = "100" },
    { id = "colour", label = "colour", kind = "text", value = "red" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.bar({in:label}, {in:number}, {in:max}, {in:colour})
{out:then}]],
}
