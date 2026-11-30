-- GabeLogic box: Map range.
box = {
  id = "map_range",
  name = "Map range",
  category = "Maths",
  role = "value",
  help = "Turns a value in one range into another: 0–10 m into 1–0 brightness.",
  inputs = {
    { id = "v", label = "value", kind = "number", value = "0" },
    { id = "a", label = "from min", kind = "number", value = "0" },
    { id = "b", label = "from max", kind = "number", value = "10" },
    { id = "c", label = "to min", kind = "number", value = "1" },
    { id = "d", label = "to max", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "map range", kind = "number" },
  },
  code = [[({in:c} + ({in:v} - {in:a}) / ({in:b} - {in:a}) * ({in:d} - {in:c}))]],
}
