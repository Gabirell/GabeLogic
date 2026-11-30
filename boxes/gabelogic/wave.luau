-- GabeLogic box: Wave.
box = {
  id = "wave",
  name = "Wave",
  category = "Maths",
  role = "value",
  help = "Goes up and down smoothly forever (a sine wave): so many times a second, this far either side of the middle. Quartz Composer's LFO.",
  inputs = {
    { id = "speed", label = "per second", kind = "number", value = "0.5" },
    { id = "size", label = "size", kind = "number", value = "1" },
    { id = "middle", label = "middle", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "wave", kind = "number" },
  },
  code = [[({in:middle} + math.sin(gabe.time() * math.pi * 2 * {in:speed}) * {in:size})]],
}
