-- GabeLogic box: Once, after.
box = {
  id = "after_seconds",
  name = "Once, after",
  category = "Time",
  role = "event",
  func = "update",
  help = "Once, so many seconds after play starts (a message after 3 s, the doors open at 10 s).",
  inputs = {
    { id = "secs", label = "after s", kind = "number", value = "3" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[if not self._af{id} and gabe.time() >= {in:secs} then
self._af{id} = true
{out:then}
end]],
}
