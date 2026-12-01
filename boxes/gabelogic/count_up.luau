-- GabeLogic box: Count up.
box = {
  id = "count_up",
  name = "Count up",
  category = "Memory",
  role = "action",
  help = "Adds to a number this thing remembers (starting at 0): how many times it was hit, which line of a list is next.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "name", label = "name", kind = "text", value = "count" },
    { id = "by", label = "by", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[gabe.remember(self, {in:name}, gabe.recall(self, {in:name}, 0) + {in:by})
{out:then}]],
}
