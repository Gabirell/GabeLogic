-- GabeLogic box: Add.
box = {
  id = "add",
  name = "Add",
  category = "Maths",
  role = "value",
  help = "a + b.",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "0" },
    { id = "b", label = "b", kind = "number", value = "1" },
  },
  outputs = {
    { id = "value", label = "add", kind = "number" },
  },
  code = [[({in:a} + {in:b})]],
}
