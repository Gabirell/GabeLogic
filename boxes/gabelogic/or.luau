-- GabeLogic box: Or.
box = {
  id = "or",
  name = "Or",
  category = "Values",
  role = "value",
  help = "True when either is.",
  inputs = {
    { id = "a", label = "a", kind = "bool", value = "false" },
    { id = "b", label = "b", kind = "bool", value = "false" },
  },
  outputs = {
    { id = "value", label = "or", kind = "bool" },
  },
  code = [[({in:a} or {in:b})]],
}
