-- GabeLogic box: Bigger of.
box = {
  id = "max",
  name = "Bigger of",
  category = "Maths",
  role = "value",
  help = "The bigger one.",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "0" },
    { id = "b", label = "b", kind = "number", value = "1" },
  },
  outputs = {
    { id = "value", label = "bigger of", kind = "number" },
  },
  code = [[math.max({in:a}, {in:b})]],
}
