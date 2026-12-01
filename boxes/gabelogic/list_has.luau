-- GabeLogic box: List has.
box = {
  id = "list_has",
  name = "List has",
  category = "Lists",
  role = "value",
  help = "True when the value is in the list (is the key in the bag?).",
  inputs = {
    { id = "list", label = "list", kind = "list", value = "red, green, blue" },
    { id = "value", label = "value", kind = "any", value = "green" },
  },
  outputs = {
    { id = "value", label = "list has", kind = "bool" },
  },
  code = [[gabe.has({in:list}, {in:value})]],
}
