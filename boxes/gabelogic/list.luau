-- GabeLogic box: List.
box = {
  id = "list",
  name = "List",
  category = "Lists",
  role = "value",
  help = "Several values in order, typed with commas: apple, pear, 3 (numbers and true/false stay numbers and true/false).",
  inputs = {
    { id = "items", label = "items", kind = "list", value = "red, green, blue" },
  },
  outputs = {
    { id = "value", label = "list", kind = "list" },
  },
  code = [[{in:items}]],
}
