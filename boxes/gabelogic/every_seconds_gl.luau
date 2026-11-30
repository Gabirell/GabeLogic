-- GabeLogic box: Counter.
box = {
  id = "every_seconds_gl",
  name = "Counter",
  category = "Values",
  role = "value",
  help = "Counts up: 0, 1, 2… so many times a second.",
  inputs = {
    { id = "speed", label = "per second", kind = "number", value = "1" },
  },
  outputs = {
    { id = "value", label = "counter", kind = "number" },
  },
  code = [[math.floor(gabe.time() * {in:speed})]],
}
