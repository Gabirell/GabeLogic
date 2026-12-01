-- GabeLogic box: Seconds since.
box = {
  id = "seconds_since",
  name = "Seconds since",
  category = "Time",
  role = "value",
  help = "Seconds since the timer of that name was started (0 until it is).",
  inputs = {
    { id = "name", label = "timer", kind = "text", value = "timer" },
  },
  outputs = {
    { id = "value", label = "seconds since", kind = "number" },
  },
  code = [[(gabe.time() - gabe.recall(self, {in:name}, gabe.time()))]],
}
