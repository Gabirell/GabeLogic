-- Gabe Engine's built-in box "Back to start" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "back_to_start",
  name = "Back to start",
  category = "Scene",
  role = "action",
  help = "Put a thing back where it was when play started.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.put_at({in:thing})
{out:then}]],
}
