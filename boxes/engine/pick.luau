-- Gabe Engine's built-in box "Pick one at random" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "pick",
  name = "Pick one at random",
  category = "Logic",
  role = "action",
  help = "One of three ways, each as likely (step over / trip / jump).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
  },
  outputs = {
    { id = "a", label = "A", kind = "event", value = "" },
    { id = "b", label = "B", kind = "event", value = "" },
    { id = "c", label = "C", kind = "event", value = "" },
  },
  code = [[
local r{id} = math.random(3)
if r{id} == 1 then
{out:a}
elseif r{id} == 2 then
{out:b}
else
{out:c}
end]],
}
