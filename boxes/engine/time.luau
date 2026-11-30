-- Gabe Engine's built-in box "Time" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "time",
  name = "Time",
  category = "Values",
  role = "value",
  help = "Seconds since play started.",
  inputs = {

  },
  outputs = {
    { id = "value", label = "time", kind = "number", value = "" },
  },
  code = [[
gabe.time()]],
}
