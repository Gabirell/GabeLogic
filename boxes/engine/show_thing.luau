-- Gabe Engine's built-in box "Show or hide" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "show_thing",
  name = "Show or hide",
  category = "Scene",
  role = "action",
  help = "Show or hide another thing.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "visible", label = "visible", kind = "bool", value = "false" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.set_visible({in:thing}, {in:visible})
{out:then}]],
}
