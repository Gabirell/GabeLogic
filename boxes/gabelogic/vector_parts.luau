-- GabeLogic box: X of vector.
box = {
  id = "vector_parts",
  name = "X of vector",
  category = "Vectors",
  role = "value",
  help = "One of a vector's numbers.",
  inputs = {
    { id = "v", label = "vector", kind = "vector", value = "0, 0, 0" },
    { id = "axis", label = "axis (x, y, z)", kind = "text", value = "x" },
  },
  outputs = {
    { id = "value", label = "x of vector", kind = "number" },
  },
  code = [=[({in:v})[{in:axis}]]=],
}
