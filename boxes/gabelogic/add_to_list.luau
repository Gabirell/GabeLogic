-- GabeLogic box: Add to remembered list.
box = {
  id = "add_to_list",
  name = "Add to remembered list",
  category = "Memory",
  role = "action",
  help = "Puts a value at the end of a list this thing remembers (a bag of things picked up, the order levers were pulled). Remembered gives the list.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "name", label = "list", kind = "text", value = "bag" },
    { id = "value", label = "value", kind = "any", value = "coin" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[gabe.add_to(self, {in:name}, {in:value})
{out:then}]],
}
