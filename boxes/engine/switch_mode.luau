-- Gabe Engine's built-in box "Switch game mode" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "switch_mode",
  name = "Switch game mode",
  category = "Screen",
  role = "action",
  help = "The game changes how it is played: first person, third person, top-down, isometric, side-on (2D), side-on in depth (2.5D), drive (gets into the car named in car, or with nearest the nearest within 4 m) or walk (gets out). A mode the game cannot be in now is refused and said in the log (first person in a 2D game, drive with no car near); the game goes on as it was. Wire it to Key pressed (V for the view, E for the car) or to entering a place.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "who", kind = "thing", value = "self" },
    { id = "mode", label = "mode", kind = "text", value = "first_person", choices = { { "third_person", "Third person: the camera behind the character" }, { "first_person", "First person: the camera is the character's eyes" }, { "top_down", "Top-down: seen from above" }, { "isometric", "Isometric: from above at an angle, no perspective" }, { "side_on", "Side-on: from the side, flat (a side-scroller)" }, { "side_depth", "Side-on in depth: from the side with perspective (2.5D)" }, { "drive", "Drive: get into the car (named, else the nearest) and drive" }, { "walk", "Walk: get out of the car and walk" } } },
    { id = "car", label = "car", kind = "text", value = "nearest" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.switch_mode(self, {in:thing}, {in:mode}, {in:car})
{out:then}]],
}
