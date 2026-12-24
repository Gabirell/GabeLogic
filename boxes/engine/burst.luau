-- Gabe Engine's built-in box "Burst of particles" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "burst",
  name = "Burst of particles",
  category = "Scene",
  role = "action",
  help = "A puff of particles where a thing is, once: sparks where something hit, dust where something landed, smoke. look: Dust, Smoke, Sparks, Embers, Drips, Rain, Snow or Ash.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "thing", label = "at", kind = "thing", value = "self" },
    { id = "look", label = "look", kind = "text", value = "Sparks", choices = { { "Sparks", "Sparks" }, { "Dust", "Dust" }, { "Smoke", "Smoke" }, { "Embers", "Embers" }, { "Drips", "Drips" }, { "Rain", "Rain" }, { "Snow", "Snow" }, { "Ash", "Ash" }, { "Spray", "Spray" }, { "Mist", "Mist" } } },
    { id = "count", label = "how many", kind = "number", value = "30" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.burst({in:thing}, {in:look}, {in:count})
{out:then}]],
}
