-- Gabe Engine's built-in box "Make a copy" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "make_copy",
  name = "Make a copy",
  category = "Scene",
  role = "action",
  help = "A copy of a thing, made while playing (a ball, a bullet, an enemy): at another thing, or at one of a character's body parts (right hand, left hand, head, chest, right foot…; empty: where that thing is). Gone again after so many seconds (0: stays). Keep the original hidden, out of the way: the copy shows. The copy made: the value box The copy made, for a Throw.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "of", kind = "thing", value = "" },
    { id = "at", label = "at", kind = "thing", value = "self" },
    { id = "part", label = "body part", kind = "text", value = "right hand" },
    { id = "life", label = "gone after s", kind = "number", value = "5" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.copy(self, {in:thing}, {in:at}, {in:part}, {in:life})
{out:then}]],
}
