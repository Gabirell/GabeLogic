-- Gabe Engine's built-in box "Show a place" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "show_place",
  name = "Show a place",
  category = "Screen",
  role = "action",
  help = "The camera glides to another camera to show the player something (what is coming, a door that opened, a monster waking), holds there, then glides back to the usual camera; the chain goes on once it is back. The game keeps running meanwhile.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "camera", label = "camera", kind = "thing", value = "" },
    { id = "glide", label = "glide s", kind = "number", value = "1.2" },
    { id = "hold", label = "hold s", kind = "number", value = "2.5" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.camera_glide({in:glide})
gabe.cut_to({in:camera})
gabe.after(self, ({in:glide}) + ({in:hold}), function()
  gabe.camera_glide({in:glide})
  gabe.cut_to()
  gabe.after(self, {in:glide}, function()
{out:then}
  end)
end)]],
}
