-- Gabe Engine's built-in box "State is" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "state_is",
  name = "State is",
  category = "Values",
  role = "value",
  help = "True while the character's state machine is in this state.",
  inputs = {
    { id = "state", label = "state", kind = "text", value = "Fall" },
  },
  outputs = {
    { id = "value", label = "state is", kind = "bool", value = "" },
  },
  code = [[
(gabe.state(self) == {in:state})]],
}
