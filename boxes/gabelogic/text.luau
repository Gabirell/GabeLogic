-- GabeLogic box: Text.
box = {
  id = "text",
  name = "Text",
  category = "Text",
  role = "value",
  help = "A text, typed once and wired into many boxes.",
  inputs = {
    { id = "t", label = "text", kind = "text", value = "Hello" },
  },
  outputs = {
    { id = "value", label = "text", kind = "text" },
  },
  code = [[{in:t}]],
}
