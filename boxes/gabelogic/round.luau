-- GabeLogic box: Round.
box = {
  id = "round",
  name = "Round",
  category = "Maths",
  role = "value",
  help = "The nearest whole number.",
  inputs = {
    { id = "v", label = "value", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "round", kind = "number" },
  },
  code = [[math.round({in:v})]],
}
