-- GabeLogic box: Mix colours.
box = {
  id = "mix_colours",
  name = "Mix colours",
  category = "Colours",
  role = "value",
  help = "Between two colours: 0 gives a, 1 gives b.",
  inputs = {
    { id = "a", label = "a", kind = "colour", value = "1, 0, 0" },
    { id = "b", label = "b", kind = "colour", value = "0, 0, 1" },
    { id = "t", label = "amount of b", kind = "number", value = "0.5" },
  },
  outputs = {
    { id = "value", label = "mix colours", kind = "colour" },
  },
  code = [[gabe.mix({in:a}, {in:b}, {in:t})]],
}
