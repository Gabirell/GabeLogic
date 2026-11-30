-- Gabe Engine's built-in box "Show text on screen" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "show_text",
  name = "Show text on screen",
  category = "Screen",
  role = "action",
  help = "Text on the game screen for so many seconds (0: until hidden); where: top, middle or bottom. {score} in the text shows that number, kept up to date.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "text", label = "text", kind = "text", value = "Hello!" },
    { id = "seconds", label = "seconds", kind = "number", value = "3" },
    { id = "where", label = "where", kind = "text", value = "middle" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.show_text({in:text}, {in:seconds}, {in:where}, self.id)
{out:then}]],
}
