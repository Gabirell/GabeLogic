-- Gabe Engine's built-in box "Camera focuses on" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "focus_on",
  name = "Camera focuses on",
  category = "Screen",
  role = "action",
  help = "The play camera's lens focuses on a thing (where the player should go, who speaks), the change taking so many seconds (a focus pull; 0 cuts). With Blur out of focus on (Camera Component → Lens), the rest goes soft, the player too.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "thing", kind = "thing", value = "self" },
    { id = "seconds", label = "pull s", kind = "number", value = "0.6" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.focus_on({in:thing}, {in:seconds})
{out:then}]],
}
