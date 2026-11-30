-- Gabe Engine's built-in box "Tell the states" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "signal",
  name = "Tell the states",
  category = "Animation",
  role = "action",
  help = "Say a word to the character's state machine: its arrows with the rule \"Logic says <word>\" are taken (hit → Stagger → Fall). How boxes and animation states work together.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "word", label = "word", kind = "text", value = "hit" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.signal({in:word}, self)
{out:then}]],
}
