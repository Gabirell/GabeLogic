-- Gabe Engine's built-in box "Read a document" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "read_document",
  name = "Read a document",
  category = "Screen",
  role = "action",
  help = "A letter, a page of a diary, a note: shown on a dark page in the middle of the screen while the world waits; E, Esc or Enter puts it down and then what follows goes on. Write \\n for a new line, or give a .txt file of the project (letters/father.txt) for a long one.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "text", label = "text", kind = "text", value = "Dear Anna,\\nThe key is under the stairs." },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.read(self, {in:text}, function()
{out:then}
end)]],
}
