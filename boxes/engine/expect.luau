-- Gabe Engine's built-in box "Expect" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "expect",
  name = "Expect",
  category = "Logic",
  role = "action",
  help = "A check on the game's rules: when the chain reaches it, is \"that\" true? Holds every time: a rule (the player never falls through the floor); by the end: something that has to happen (the door is open by the end). Wire a yes/no into it (More than, Less than, Same as, State is). The Console says ✓ or ✗ when the answer changes, and Gabe Player's runs without a window (--headless) list every check with how often it held and failed, and end with an error when one failed: rules checked in seconds, by people or an AI.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "check", label = "that", kind = "bool", value = "true" },
    { id = "what", label = "what", kind = "text", value = "the door opens" },
    { id = "when", label = "holds", kind = "text", value = "always", choices = { { "always", "every time" }, { "end", "by the end" } } },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.expect({in:check}, {in:what}, {in:when})
{out:then}]],
}
