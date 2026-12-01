-- GabeLogic box: Item of list.
box = {
  id = "list_item",
  name = "Item of list",
  category = "Lists",
  role = "value",
  help = "The item at a place in the list (1 is the first). Past the end it starts again from the first, so a counter goes round and round.",
  inputs = {
    { id = "list", label = "list", kind = "list", value = "red, green, blue" },
    { id = "n", label = "number", kind = "number", value = "1" },
  },
  outputs = {
    { id = "value", label = "item", kind = "any" },
  },
  code = [[gabe.item({in:list}, {in:n})]],
}
