-- GabeLogic box: Size of.
box = {
  id = "abs",
  name = "Size of",
  category = "Maths",
  role = "value",
  help = "The number without its sign: −3 gives 3.",
  inputs = {
    { id = "v", label = "value", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "size of", kind = "number" },
  },
  code = [[math.abs({in:v})]],
}
