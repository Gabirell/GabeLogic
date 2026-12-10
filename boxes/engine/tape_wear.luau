-- Gabe Engine's built-in box "Tape wear" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "tape_wear",
  name = "Tape wear",
  category = "Sound",
  role = "action",
  help = "How worn the tape is that the thing's own sound plays through: 0 clean .. 1 a worn cassette (hiss, wobble, dropouts). Eased in over half a second, even while it plays.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "amount", label = "worn", kind = "number", value = "0.6" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.tape({in:thing}, {in:amount})
{out:then}]],
}
