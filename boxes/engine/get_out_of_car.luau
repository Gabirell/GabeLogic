-- Gabe Engine's built-in box "Get out of the car" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "get_out_of_car",
  name = "Get out of the car",
  category = "Animation",
  role = "action",
  help = "The character driving gets out beside the driver's door and walks again; the keys walk it.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "who", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.drive(self, {in:thing}, "", "out", 0)
{out:then}]],
}
