-- Gabe Engine's built-in box "Wait" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "wait",
  name = "Wait",
  category = "Logic",
  role = "action",
  help = "Do what follows after so many seconds (the rest of the chain does not wait).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "seconds", label = "seconds", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.after(self, {in:seconds}, function()
{out:then}
end)]],
}
