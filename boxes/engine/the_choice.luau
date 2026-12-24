-- Gabe Engine's built-in box "The choice" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "the_choice",
  name = "The choice",
  category = "Values",
  role = "value",
  help = "The menu choice made this moment (in a Menu choice box's chain); empty otherwise.",
  inputs = {

  },
  outputs = {
    { id = "value", label = "the choice", kind = "text", value = "" },
  },
  code = [[
gabe.choice()]],
}
