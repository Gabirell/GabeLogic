-- Gabe Engine's built-in box "Get in or out of a car" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "get_in_car",
  name = "Get in or out of a car",
  category = "Animation",
  role = "action",
  help = "A character gets into a car (the one wired in car, else the nearest within so many metres) or, if it is driving, gets out beside the door. In the car it sits (its sitting movement, or Stand Up (chair) held at its start), holds the wheel, its hands turn with the steering, reach for the gear lever at each change and it leans forward when braking; the keys drive the car and the camera follows it. Wire it to Key pressed (E).",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "who", kind = "thing", value = "self" },
    { id = "car", label = "car", kind = "thing", value = "" },
    { id = "near", label = "within m", kind = "number", value = "4" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.drive(self, {in:thing}, {in:car}, "toggle", {in:near})
{out:then}]],
}
