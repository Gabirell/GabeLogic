-- Gabe Engine's built-in box "A player holds" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "player_holds",
  name = "A player holds",
  category = "Values",
  role = "value",
  help = "True while one player (1–4, local multiplayer) does an action, by their own keys or gamepad.",
  inputs = {
    { id = "action", label = "action", kind = "text", value = "Run" },
    { id = "player", label = "player", kind = "number", value = "2" },
  },
  outputs = {
    { id = "value", label = "a player holds", kind = "bool", value = "" },
  },
  code = [[
gabe.key("P" .. math.floor({in:player}) .. ":" .. {in:action})]],
}
