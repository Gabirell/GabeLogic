-- GabeLogic box: Random whole number.
box = {
  id = "random_whole",
  name = "Random whole number",
  category = "Values",
  role = "value",
  help = "A whole number from the first to the second, both included (a die: 1 to 6).",
  inputs = {
    { id = "min", label = "from", kind = "number", value = "1" },
    { id = "max", label = "to", kind = "number", value = "6" },
  },
  outputs = {
    { id = "value", label = "random whole number", kind = "number" },
  },
  code = [[math.random(math.floor({in:min}), math.floor({in:max}))]],
}
