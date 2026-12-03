-- Gabe Engine's built-in box "A player does" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "player_does",
  name = "A player does",
  category = "Events",
  role = "event",
  func = "update",
  help = "The moment one player (1–4, local multiplayer) does an action: player 1 by the keyboard and the first gamepad, player 2 by the second gamepad, and so on. The Player of a character is on its Character Component.",
  inputs = {
    { id = "action", label = "action", kind = "text", value = "Interact" },
    { id = "player", label = "player", kind = "number", value = "2" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
local down{id} = gabe.key("P" .. math.floor({in:player}) .. ":" .. {in:action})
if down{id} and not self._k{id} then
{out:then}
end
self._k{id} = down{id}]],
}
