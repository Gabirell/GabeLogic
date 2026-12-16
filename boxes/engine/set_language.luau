-- Gabe Engine's built-in box "Change the language" (crates/gabe-core/src/logic.rs), written by hand 2026-12-15 in the engine-export format.
-- Edit freely: GabeLogic reads this file as the box.
box = {
  id = "set_language",
  name = "Change the language",
  category = "Screen",
  role = "action",
  help = "The game's texts and subtitles from now on in another language: its file in the project's languages/ folder (pt for languages/pt.txt; empty: as written). Settings → Game language starts a file with every text of the scene.",
  inputs = {
    { id = "run", label = "", kind = "event", value = "" },
    { id = "code", label = "language", kind = "text", value = "pt" },
  },
  outputs = {
    { id = "then", label = "then", kind = "event", value = "" },
  },
  code = [[
gabe.set_language({in:code})
{out:then}]],
}
