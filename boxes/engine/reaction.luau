-- Gabe Engine's built-in box "Reaction" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "reaction",
  name = "Reaction",
  category = "Events",
  role = "event",
  func = "on_reaction",
  help = "The character reacted to its surroundings; pick which: a hand on a wall, stepped over / onto / tripped over something low, played its movement, jumped a gap, stopped at an edge, fell, got up; a car crashed, broke a piece, changed gear, skidded, flew, landed, rolled over, hit someone; hit by a car, run over. The long ones (a hand on a wall) also say when they end.",
  inputs = {
    { id = "what", label = "what", kind = "text", value = "touch_wall", choices = { { "touch_wall", "a hand on a wall (while near)" }, { "step_over", "something low ahead (while near)" }, { "brush", "hands up through brush (while in)" }, { "stepped_over", "stepped over it" }, { "stepped_on", "stepped onto it" }, { "tripped", "tripped over it" }, { "played", "played its movement at it" }, { "jumped_gap", "jumped a gap" }, { "stopped_at_edge", "stopped at an edge" }, { "fell", "fell down" }, { "getting_up", "started getting up" }, { "got_up", "got up again" }, { "step", "a foot landed" }, { "crashed", "the car crashed (info: strength km/h)" }, { "part_broke", "a piece of the car broke (info: part, off)" }, { "damaged", "a side of the car looks worse (info: zone front/back/left/right/roof, state dented/crumpled/wrecked, health)" }, { "gear", "the car changed gear (info: gear)" }, { "skidding", "the car's tyres started sliding" }, { "took_off", "the car left the ground" }, { "landed", "the car landed (info: speed)" }, { "rolled_over", "the car rolled onto its side or roof" }, { "righted", "the car was put back on its wheels" }, { "hit_someone", "the car hit a person (info: who, speed, partial)" }, { "hit_by_car", "hit by a car (info: speed, partial, side)" }, { "run_over", "a car's wheel went over them" }, { "got_in_car", "got into a car to drive it" }, { "got_out_of_car", "got out of the car" } } },
  },
  outputs = {
    { id = "started", label = "started", kind = "event", value = "" },
    { id = "ended", label = "ended", kind = "event", value = "" },
  },
  code = [[
if what == {in:what} then
if started then
{out:started}
else
{out:ended}
end
end]],
}
