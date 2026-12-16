-- Gabe Engine's built-in box "Vertigo (dolly zoom)" (crates/gabe-core/src/logic.rs), written by hand like the exported ones (2026-12-12).
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "vertigo",
  name = "Vertigo (dolly zoom)",
  category = "Screen",
  role = "action",
  help = "The play camera's lens widens so many times (below 1: narrows) over so many seconds while it moves in (or out), so the character stays the same size and the room behind it stretches away (or closes in): the shot from Vertigo and Jaws, for a realisation, a fright. It stays so until the next Vertigo; 1 goes back as it was.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "amount", label = "lens ×", kind = "number", value = "1.8" },
    { id = "seconds", label = "over s", kind = "number", value = "1.5" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.vertigo({in:amount}, {in:seconds})
{out:then}]],
}
