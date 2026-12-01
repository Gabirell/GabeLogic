-- Gabe Engine's built-in box "Key held" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "key_held",
  name = "Key held",
  category = "Values",
  role = "value",
  help = "True while the key is down (mouse and gamepad buttons too: MouseLeft, PadA...).",
  inputs = {
    { id = "key", label = "key", kind = "text", value = "Shift" },
  },
  outputs = {
    { id = "value", label = "key held", kind = "bool", value = "" },
  },
  code = [[
gabe.key({in:key})]],
}
