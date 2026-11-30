-- Gabe Engine's built-in box "If" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "if",
  name = "If",
  category = "Logic",
  role = "action",
  help = "One way or the other.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "condition", label = "if", kind = "bool", value = "true" },
  },
  outputs = {
    { id = "yes", label = "yes", kind = "event", value = "" },
    { id = "no", label = "no", kind = "event", value = "" },
  },
  code = [[
if {in:condition} then
{out:yes}
else
{out:no}
end]],
}
