-- Gabe Engine's built-in box "Switch on or off" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "switch_thing",
  name = "Switch on or off",
  category = "Scene",
  role = "action",
  help = "Switch another thing on or off (off: gone from the game until switched on).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "on", label = "on", kind = "bool", value = "false" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.set_active({in:thing}, {in:on})
{out:then}]],
}
