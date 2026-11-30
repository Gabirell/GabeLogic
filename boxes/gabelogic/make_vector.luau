-- GabeLogic box: Vector.
box = {
  id = "make_vector",
  name = "Vector",
  category = "Vectors",
  role = "value",
  help = "Three numbers as one place or direction.",
  inputs = {
    { id = "x", label = "x", kind = "number", value = "0" },
    { id = "y", label = "y", kind = "number", value = "0" },
    { id = "z", label = "z", kind = "number", value = "0" },
  },
  outputs = {
    { id = "value", label = "vector", kind = "vector" },
  },
  code = [[{ x = {in:x}, y = {in:y}, z = {in:z} }]],
}
