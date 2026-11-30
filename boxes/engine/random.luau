-- Gabe Engine's built-in box "Random" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "random",
  name = "Random",
  category = "Logic",
  role = "action",
  help = "Yes this often (0 to 1), else no.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "chance", label = "chance", kind = "number", value = "0.5" },
  },
  outputs = {
    { id = "yes", label = "yes", kind = "event", value = "" },
    { id = "no", label = "no", kind = "event", value = "" },
  },
  code = [[
if math.random() < {in:chance} then
{out:yes}
else
{out:no}
end]],
}
