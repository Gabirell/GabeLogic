-- GabeLogic box: Set colour.
box = {
  id = "set_colour",
  name = "Set colour",
  category = "Scene",
  role = "action",
  help = "Paint a thing this colour.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "c", label = "colour", kind = "colour", value = "1, 0.5, 0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[gabe.set_prop({in:thing}, "colour", ({in:c}).r, ({in:c}).g, ({in:c}).b)
{out:then}]],
}
