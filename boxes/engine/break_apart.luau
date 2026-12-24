-- Gabe Engine's built-in box "Break apart" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "break_apart",
  name = "Break apart",
  category = "Scene",
  role = "action",
  help = "Its pieces come loose and fall, each a box of its own size, pushed out from the middle (push: m/s). A PMB breakable wall or collapsible floor, or any thing with parts inside.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "push", label = "push", kind = "number", value = "2" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.break_apart({in:thing}, {in:push})
{out:then}]],
}
