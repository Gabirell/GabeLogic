-- GabeLogic box: Remembered.
box = {
  id = "remembered",
  name = "Remembered",
  category = "Memory",
  role = "value",
  help = "What this thing remembers under that name, or the value given until it remembers one.",
  inputs = {
    { id = "name", label = "name", kind = "text", value = "door" },
    { id = "default", label = "until then", kind = "any", value = "closed" },
  },
  outputs = {
    { id = "value", label = "remembered", kind = "any" },
  },
  code = [[gabe.recall(self, {in:name}, {in:default})]],
}
