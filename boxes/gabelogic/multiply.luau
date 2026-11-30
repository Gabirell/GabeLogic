-- GabeLogic box: Multiply.
box = {
  id = "multiply",
  name = "Multiply",
  category = "Maths",
  role = "value",
  help = "a × b.",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "1" },
    { id = "b", label = "b", kind = "number", value = "2" },
  },
  outputs = {
    { id = "value", label = "multiply", kind = "number" },
  },
  code = [[({in:a} * {in:b})]],
}
