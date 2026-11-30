-- Gabe Engine's built-in box "Put at" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "put_at",
  name = "Put at",
  category = "Scene",
  role = "action",
  help = "Move a thing to where another is (a checkpoint: an empty, a flag).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "place", label = "at", kind = "thing", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.put_at({in:thing}, {in:place})
{out:then}]],
}
