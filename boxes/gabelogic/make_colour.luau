-- GabeLogic box: Colour.
box = {
  id = "make_colour",
  name = "Colour",
  category = "Colours",
  role = "value",
  help = "A colour from red, green and blue (0 to 1).",
  inputs = {
    { id = "r", label = "red", kind = "number", value = "1" },
    { id = "g", label = "green", kind = "number", value = "0.5" },
    { id = "b", label = "blue", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "colour", kind = "colour" },
  },
  code = [[{ r = {in:r}, g = {in:g}, b = {in:b} }]],
}
