-- Gabe Engine's built-in box "Throw" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "throw",
  name = "Throw",
  category = "Scene",
  role = "action",
  help = "Throw a thing so it lands on another after so many seconds in the air (a moving character: where it will be then); on a character, at one of its body parts (right leg, head…; empty: its middle). It flies and falls with physics; a thing without a Rigid Body flies as a 1 kg ball.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "" },
    { id = "at", label = "at", kind = "thing", value = "" },
    { id = "seconds", label = "in the air s", kind = "number", value = "0.8" },
    { id = "part", label = "body part", kind = "text", value = "" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.throw(self, {in:thing}, {in:at}, {in:seconds}, {in:part})
{out:then}]],
}
