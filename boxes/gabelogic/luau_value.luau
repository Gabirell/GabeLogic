-- GabeLogic: a value written in Luau by hand. Code that reads back into no
-- other value box is kept in one of these, so nothing is lost.
box = {
  id = "luau_value",
  name = "Luau value",
  category = "Code",
  role = "value",
  help = "Any Luau expression: self is this thing. Whatever it gives goes out on the wire.",
  inputs = {
    { id = "code", label = "code", kind = "text", value = "0" },
  },
  outputs = {
    { id = "value", label = "value", kind = "any" },
  },
  code = [[{lua:code}]],
}
