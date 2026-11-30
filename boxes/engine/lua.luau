-- Gabe Engine's built-in box "Lua code" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "lua",
  name = "Lua code",
  category = "Logic",
  role = "action",
  help = "Lua written by hand, run as it is, in its place in the chain: for anything the boxes cannot say yet. Code that cannot become boxes when read back stays in one of these.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "code", label = "code", kind = "text", value = "-- any Lua: self is this thing\ngabe.log(self.name)" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
{lua:code}
{out:then}]],
}
