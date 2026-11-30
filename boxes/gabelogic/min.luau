-- GabeLogic box: Smaller of.
box = {
  id = "min",
  name = "Smaller of",
  category = "Maths",
  role = "value",
  help = "The smaller one.",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "0" },
    { id = "b", label = "b", kind = "number", value = "1" },
  },
  outputs = {
    { id = "value", label = "smaller of", kind = "number" },
  },
  code = [[math.min({in:a}, {in:b})]],
}
