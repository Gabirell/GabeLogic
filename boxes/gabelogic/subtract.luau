-- GabeLogic box: Subtract.
box = {
  id = "subtract",
  name = "Subtract",
  category = "Maths",
  role = "value",
  help = "a − b.",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "1" },
    { id = "b", label = "b", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "subtract", kind = "number" },
  },
  code = [[({in:a} - {in:b})]],
}
