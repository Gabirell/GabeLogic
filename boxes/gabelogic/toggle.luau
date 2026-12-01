-- GabeLogic box: Each time the other.
box = {
  id = "toggle",
  name = "Each time the other",
  category = "Memory",
  role = "action",
  help = "The first way, then the second, then the first again… (a switch: on, off, on; a door: open, close).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
  },
  outputs = {
    { id = "first", label = "first", kind = "event" },
    { id = "second", label = "second", kind = "event" },
  },
  code = [[self._tg{id} = not self._tg{id}
if self._tg{id} then
{out:first}
else
{out:second}
end]],
}
