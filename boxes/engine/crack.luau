-- Gabe Engine's built-in box "Crack" (crates/gabe-core/src/logic.rs), written by hand like the exported ones (2026-12-12).
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "crack",
  name = "Crack",
  category = "Scene",
  role = "action",
  help = "Cracks grow in a pane (glass, a mirror) out from its middle, to so much (0 none, 1 to the corners) over so many seconds, with a crack heard: the first knock on a window, a mirror that knows. Break apart then shatters it.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "amount", label = "cracks", kind = "number", value = "0.5" },
    { id = "seconds", label = "over s", kind = "number", value = "0.4" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.crack({in:thing}, {in:amount}, {in:seconds})
{out:then}]],
}
