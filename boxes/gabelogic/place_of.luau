-- GabeLogic box: Place of.
box = {
  id = "place_of",
  name = "Place of",
  category = "Vectors",
  role = "value",
  help = "Where a thing is, as a vector.",
  inputs = {
    { id = "thing", label = "thing", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "value", label = "place of", kind = "vector" },
  },
  code = [[gabe.place({in:thing})]],
}
