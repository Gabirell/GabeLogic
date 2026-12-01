-- GabeLogic box: Start timer.
box = {
  id = "start_timer",
  name = "Start timer",
  category = "Time",
  role = "action",
  help = "Starts (or starts again) a timer of this thing's, by name: Seconds since reads it (how long the lever has been down, a lap time).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "name", label = "timer", kind = "text", value = "timer" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[gabe.remember(self, {in:name}, gabe.time())
{out:then}]],
}
