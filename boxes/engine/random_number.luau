-- Gabe Engine's built-in box "Random number" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "random_number",
  name = "Random number",
  category = "Values",
  role = "value",
  help = "A number between the two.",
  inputs = {
    { id = "min", label = "min", kind = "number", value = "0" },
    { id = "max", label = "max", kind = "number", value = "1" },
  },
  outputs = {
    { id = "value", label = "random number", kind = "number", value = "" },
  },
  code = [[
({in:min} + math.random() * ({in:max} - {in:min}))]],
}
