-- GabeLogic box: Choose.
box = {
  id = "choose",
  name = "Choose",
  category = "Values",
  role = "value",
  help = "One value or the other, by a true/false (Luau's if-expression).",
  inputs = {
    { id = "c", label = "if", kind = "bool", value = "true" },
    { id = "a", label = "yes", kind = "any", value = "1" },
    { id = "b", label = "no", kind = "any", value = "0" },
  },
  outputs = {
    { id = "value", label = "choose", kind = "any" },
  },
  code = [[(if {in:c} then {in:a} else {in:b})]],
}
