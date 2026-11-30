-- GabeLogic box: Keep between.
box = {
  id = "clamp",
  name = "Keep between",
  category = "Maths",
  role = "value",
  help = "The value, kept between min and max.",
  inputs = {
    { id = "v", label = "value", kind = "number", value = "0" },
    { id = "lo", label = "min", kind = "number", value = "0" },
    { id = "hi", label = "max", kind = "number", value = "1" },
  },
  outputs = {
    { id = "value", label = "keep between", kind = "number" },
  },
  code = [[math.clamp({in:v}, {in:lo}, {in:hi})]],
}
