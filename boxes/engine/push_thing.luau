-- Gabe Engine's built-in box "Push thing" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "push_thing",
  name = "Push thing",
  category = "Scene",
  role = "action",
  help = "A sudden push on a thing with a Rigid Body that falls (in N s: 5 sends a 1 kg crate up at 5 m/s).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "x", label = "x", kind = "number", value = "0" },
    { id = "y", label = "y", kind = "number", value = "5" },
    { id = "z", label = "z", kind = "number", value = "0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.push({in:thing}, {in:x}, {in:y}, {in:z})
{out:then}]],
}
