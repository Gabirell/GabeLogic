-- GabeLogic box: Number value.
box = {
  id = "number_value",
  name = "Number value",
  category = "Values",
  role = "value",
  help = "A number, typed once and wired into many boxes.",
  inputs = {
    { id = "n", label = "number", kind = "number", value = "1" },
  },
  outputs = {
    { id = "value", label = "number value", kind = "number" },
  },
  code = [[{in:n}]],
}
