-- GabeLogic box: Random pick.
box = {
  id = "random_pick",
  name = "Random pick",
  category = "Logic",
  role = "action",
  help = "One of three ways at random, each as often as its weight says (2, 1, 1: the first half the time). A weight of 0: never.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "wa", label = "first weight", kind = "number", value = "1" },
    { id = "wb", label = "second weight", kind = "number", value = "1" },
    { id = "wc", label = "third weight", kind = "number", value = "1" },
  },
  outputs = {
    { id = "a", label = "first", kind = "event" },
    { id = "b", label = "second", kind = "event" },
    { id = "c", label = "third", kind = "event" },
  },
  code = [[local r{id} = gabe.weighted({in:wa}, {in:wb}, {in:wc})
if r{id} == 1 then
{out:a}
elseif r{id} == 2 then
{out:b}
else
{out:c}
end]],
}
