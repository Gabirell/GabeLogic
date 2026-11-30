-- GabeLogic box: Smooth.
box = {
  id = "smooth",
  name = "Smooth",
  category = "Maths",
  role = "value",
  help = "Follows a value gently instead of jumping (Quartz Composer's Smooth): takes about so many seconds to catch up.",
  inputs = {
    { id = "target", label = "towards", kind = "number", value = "0" },
    { id = "secs", label = "seconds", kind = "number", value = "0.3" },
  },
  outputs = {
    { id = "value", label = "smooth", kind = "number" },
  },
  code = [[gabe.smooth(self, "{id}", {in:target}, {in:secs})]],
}
