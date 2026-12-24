-- Gabe Engine's built-in box "Hand to" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "hand_to",
  name = "Hand to",
  category = "Animation",
  role = "action",
  help = "Put a hand on a place for a few seconds while the character goes on with what it does: on a thing (its nearest side: a wall, a door handle, a cobweb), or, with the thing left at none, on a part of its own body (head, face, chest, belly, hips, left/right shoulder, arm or leg). Hand: left, right or either (the nearer one). Ease: seconds to reach and to let go. Who: this thing, the character who met it, or any character.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "hand", label = "hand", kind = "text", value = "either" },
    { id = "thing", label = "on thing", kind = "thing", value = "none" },
    { id = "part", label = "or body part", kind = "text", value = "head" },
    { id = "seconds", label = "seconds", kind = "number", value = "2" },
    { id = "ease", label = "ease", kind = "number", value = "0.3" },
    { id = "who", label = "who", kind = "thing", value = "self" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.hand_to(self, {in:hand}, {in:thing}, {in:part}, {in:seconds}, {in:ease}, {in:who})
{out:then}]],
}
