-- GabeLogic box: Set size.
box = {
  id = "set_size",
  name = "Set size",
  category = "Scene",
  role = "action",
  help = "Make a thing this big on every side (1: as it is).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "s", label = "size", kind = "number", value = "1" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[gabe.set_prop({in:thing}, "size", {in:s}, {in:s}, {in:s})
{out:then}]],
}
