-- Gabe Engine's built-in box "Gamepad stick" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "pad_stick",
  name = "Gamepad stick",
  category = "Values",
  role = "value",
  help = "A gamepad's stick, -1 to 1 (left x, left y, right x, right y: right and up are more), or trigger, 0 to 1 (left trigger, right trigger). 0 with no gamepad.",
  inputs = {
    { id = "axis", label = "axis", kind = "text", value = "left x" },
  },
  outputs = {
    { id = "value", label = "gamepad stick", kind = "number", value = "" },
  },
  code = [[
gabe.pad({in:axis})]],
}
