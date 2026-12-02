-- Gabe Engine's built-in box "Toggle on or off" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "toggle_thing",
  name = "Toggle on or off",
  category = "Scene",
  role = "action",
  help = "Switch a thing on if it is off, off if it is on: a flashlight on the Flashlight action, a lamp on a switch.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.toggle_active({in:thing})
{out:then}]],
}
