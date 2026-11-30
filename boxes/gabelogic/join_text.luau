-- GabeLogic box: Join text.
box = {
  id = "join_text",
  name = "Join text",
  category = "Text",
  role = "value",
  help = "Two texts one after the other. A number wired in becomes text.",
  inputs = {
    { id = "a", label = "a", kind = "text", value = "Score: " },
    { id = "b", label = "b", kind = "text", value = "0" },
  },
  outputs = {
    { id = "value", label = "join text", kind = "text" },
  },
  code = [[({in:a} .. {in:b})]],
}
