-- GabeLogic box: Set place.
box = {
  id = "set_place",
  name = "Set place",
  category = "Scene",
  role = "action",
  help = "Put a thing at a place (a vector).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "v", label = "place", kind = "vector", value = "0, 0, 0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[gabe.set_prop({in:thing}, "position", ({in:v}).x, ({in:v}).y, ({in:v}).z)
{out:then}]],
}
