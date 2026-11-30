-- Gabe Engine's built-in box "Is hit" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "is_hit",
  name = "Is hit",
  category = "Events",
  role = "event",
  func = "on_hit",
  help = "When this thing and another meet hard enough (a ball hits it, it hits a wall). On a character, the body part hit: head, chest, hips, left arm, right arm, left leg, right leg (\"leg\": either leg; empty: anywhere). What hit it: the value box What hit it.",
  inputs = {
    { id = "speed", label = "faster than m/s", kind = "number", value = "2" },
    { id = "part", label = "body part", kind = "text", value = "" },
  },
  outputs = {
    { id = "hit", label = "hit", kind = "event", value = "" },
  },
  code = [[
self.hit_by = other
self.hit_part = part
if speed >= {in:speed} and ({in:part} == "" or string.find(part, {in:part}, 1, true)) then
{out:hit}
end]],
}
