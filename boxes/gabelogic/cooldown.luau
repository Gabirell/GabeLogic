-- GabeLogic box: Not too often.
box = {
  id = "cooldown",
  name = "Not too often",
  category = "Time",
  role = "action",
  help = "Lets the chain go on at most once every so many seconds (a gun that fires twice a second, a jump pad that rests).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "secs", label = "every s at most", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[if self._cd{id} == nil or gabe.time() - self._cd{id} >= {in:secs} then
self._cd{id} = gabe.time()
{out:then}
end]],
}
