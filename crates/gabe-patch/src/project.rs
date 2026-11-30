//! A project folder: `stage.json` and one `.luau` file per patch, named
//! `<thing id>-<name>.luau`. Every file is plain text, editable by hand,
//! and the `.luau` files are the patches themselves (layout comment and all).

use std::path::{Path, PathBuf};

use crate::boxes::Library;
use crate::lex;
use crate::luau_in;
use crate::luau_out;
use crate::patch::Patch;
use crate::stage::Stage;

#[derive(Clone, Debug, Default)]
pub struct Project {
    pub dir: PathBuf,
    pub stage: Stage,
    pub patches: Vec<Patch>,
    /// What could not be read, plainly.
    pub notes: Vec<String>,
}

impl Project {
    pub fn load(dir: &Path, lib: &Library) -> Result<Project, String> {
        let stage: Stage = serde_json::from_str(&std::fs::read_to_string(dir.join("stage.json")).map_err(|e| format!("{}: {e}", dir.join("stage.json").display()))?).map_err(|e| format!("stage.json: {e}"))?;
        let mut p = Project { dir: dir.to_path_buf(), stage, ..Default::default() };
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|x| x == "luau")).collect();
        files.sort();
        for f in files {
            let text = std::fs::read_to_string(&f).map_err(|e| e.to_string())?;
            let owner: u64 = f.file_stem().and_then(|s| s.to_str()).and_then(|s| s.split('-').next()).and_then(|n| n.parse().ok()).unwrap_or(0);
            let st = p.stage.clone();
            let names = move |id: u64| st.name_of(id);
            let seed = Patch { owner, ..Default::default() };
            match luau_in::read(&text, lib, &names, Some(&seed)) {
                Ok(r) => {
                    let mut patch = r.patch;
                    patch.owner = owner;
                    p.notes.extend(r.notes.into_iter().map(|n| format!("{}: {n}", f.display())));
                    p.patches.push(patch);
                }
                Err(e) => p.notes.push(format!("{}: {e}", f.display())),
            }
        }
        Ok(p)
    }

    pub fn file_name(patch: &Patch) -> String {
        format!("{}-{}.luau", patch.owner, lex::slug(if patch.name.is_empty() { "patch" } else { &patch.name }))
    }

    /// Write the folder. Old patch files that no longer belong are moved to
    /// `old/` (never deleted).
    pub fn save(&self, lib: &Library) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        std::fs::write(self.dir.join("stage.json"), serde_json::to_string_pretty(&self.stage).unwrap()).map_err(|e| e.to_string())?;
        let names = |id: u64| self.stage.name_of(id);
        let mut written = Vec::new();
        for patch in &self.patches {
            let text = luau_out::compile(patch, lib, &names)?;
            let name = Self::file_name(patch);
            std::fs::write(self.dir.join(&name), text).map_err(|e| e.to_string())?;
            written.push(name);
        }
        for e in std::fs::read_dir(&self.dir).map_err(|e| e.to_string())?.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with(".luau") && !written.contains(&n) {
                let old = self.dir.join("old");
                let _ = std::fs::create_dir_all(&old);
                let _ = std::fs::rename(e.path(), old.join(&n));
            }
        }
        Ok(())
    }
}
