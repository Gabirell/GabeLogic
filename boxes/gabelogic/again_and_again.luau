-- GabeLogic box: Again and again.
box = {
  id = "again_and_again",
  name = "Again and again",
  category = "Time",
  role = "action",
  help = "Does what follows so many times, one every so many seconds (three beeps, a burst of five shots).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "times", label = "times", kind = "number", value = "3" },
    { id = "every", label = "every s", kind = "number", value = "0.5" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[for i{id} = 0, {in:times} - 1 do
gabe.after(self, i{id} * {in:every}, function()
{out:then}
end)
end]],
}
