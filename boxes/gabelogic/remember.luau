-- GabeLogic box: Remember.
box = {
  id = "remember",
  name = "Remember",
  category = "Memory",
  role = "action",
  help = "This thing remembers a value under a name (which door is open, the last thing hit, a colour): Remembered gives it back. Any value: a number, text, a thing, a list.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "name", label = "name", kind = "text", value = "door" },
    { id = "value", label = "value", kind = "any", value = "open" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[gabe.remember(self, {in:name}, {in:value})
{out:then}]],
}
