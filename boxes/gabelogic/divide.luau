-- GabeLogic box: Divide.
box = {
  id = "divide",
  name = "Divide",
  category = "Maths",
  role = "value",
  help = "a ÷ b (dividing by 0 gives ∞).",
  inputs = {
    { id = "a", label = "a", kind = "number", value = "1" },
    { id = "b", label = "by", kind = "number", value = "2" },
  },
  outputs = {
    { id = "value", label = "divide", kind = "number" },
  },
  code = [[({in:a} / {in:b})]],
}
