-- Gabe Engine's built-in box "Write to Console" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "log",
  name = "Write to Console",
  category = "Logic",
  role = "action",
  help = "A line in the Console.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "text", label = "text", kind = "text", value = "Hello" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.log({in:text})
{out:then}]],
}
