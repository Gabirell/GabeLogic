-- GabeLogic box: Size of list.
box = {
  id = "list_size",
  name = "Size of list",
  category = "Lists",
  role = "value",
  help = "How many items are in the list.",
  inputs = {
    { id = "list", label = "list", kind = "list", value = "red, green, blue" },
  },
  outputs = {
    { id = "value", label = "size", kind = "number" },
  },
  code = [[#({in:list})]],
}
