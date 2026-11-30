-- GabeLogic box: Show value.
box = {
  id = "show_value",
  name = "Show value",
  category = "Screen",
  role = "action",
  help = "A value on the screen, kept up to date (for trying things out): one line, replaced every time it runs.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "label", label = "label", kind = "text", value = "Value" },
    { id = "v", label = "value", kind = "any", value = "0" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event" },
  },
  code = [[gabe.hide_text("v" .. self.id .. ":{id}")
gabe.show_text({in:label} .. ": " .. tostring({in:v}), 0, "top", "v" .. self.id .. ":{id}")
{out:then}]],
}
