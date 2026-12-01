-- GabeLogic box: One after another.
box = {
  id = "sequence",
  name = "One after another",
  category = "Time",
  role = "action",
  help = "Does three things in turn: the first at once, the second after a wait, the third after another (a door that unlocks, opens, then closes; a countdown). Leave an output unwired to skip it.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "wait1", label = "then wait s", kind = "number", value = "1" },
    { id = "wait2", label = "then wait s", kind = "number", value = "1" },
  },
  outputs = {
    { id = "first", label = "first", kind = "event" },
    { id = "second", label = "second", kind = "event" },
    { id = "third", label = "third", kind = "event" },
  },
  code = [[do
{out:first}
end
gabe.after(self, {in:wait1}, function()
{out:second}
gabe.after(self, {in:wait2}, function()
{out:third}
end)
end)]],
}
