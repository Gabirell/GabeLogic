-- GabeLogic box: Random item.
box = {
  id = "random_item",
  name = "Random item",
  category = "Lists",
  role = "value",
  help = "One item of the list at random (a new one each time it is read).",
  inputs = {
    { id = "list", label = "list", kind = "list", value = "red, green, blue" },
  },
  outputs = {
    { id = "value", label = "random item", kind = "any" },
  },
  code = [[gabe.any_item({in:list})]],
}
