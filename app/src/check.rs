//! `gabelogic --check`: every example opened, read back and run, with no
//! window. Prints one line per example; gives how many failed.

use std::collections::HashSet;
use std::path::Path;

use gabe_patch::project::Project;
use gabe_patch::{luau_in, luau_out, Library};
use gabe_patch_run::Runner;

pub fn run(lib: &Library, root: &Path) -> usize {
    let mut bad = 0;
    let list = crate::app::list_examples(root);
    for name in &list {
        let mut problems: Vec<String> = Vec::new();
        let p = match Project::load(&root.join(name), lib) {
            Ok(p) => p,
            Err(e) => {
                println!("✗ {name}: {e}");
                bad += 1;
                continue;
            }
        };
        problems.extend(p.notes.iter().cloned());
        let names = |id: u64| p.stage.name_of(id);
        let mut runner = Runner::new(p.stage.clone()).unwrap();
        let mut boxes = 0;
        for patch in &p.patches {
            boxes += patch.nodes.len();
            match luau_out::compile(patch, lib, &names) {
                Ok(text) => {
                    // The saved file is exactly what the patch writes.
                    let file = std::fs::read_to_string(p.dir.join(Project::file_name(patch))).unwrap_or_default();
                    if file != text {
                        problems.push(format!("{} is not what its patch writes (save it again)", Project::file_name(patch)));
                    }
                    match luau_in::read(&text, lib, &names, Some(patch)) {
                        Ok(r) if r.exact && r.patch.nodes.len() == patch.nodes.len() => {}
                        Ok(r) => problems.push(format!("{} reads back differently: {:?}", patch.name, r.notes)),
                        Err(e) => problems.push(format!("{}: {e}", patch.name)),
                    }
                }
                Err(e) => problems.push(format!("{}: {e}", patch.name)),
            }
            if let Err(e) = luau_out::compile_traced(patch, lib, &names).map_err(|e| e).and_then(|c| runner.set_patch(patch.owner, &c)) {
                problems.push(format!("{}: {e}", patch.name));
            }
        }
        // Six seconds: walk right, press E and Space, walk back.
        for f in 0..360u64 {
            let mut k = HashSet::new();
            if f < 90 {
                k.insert("D".to_string());
            }
            if (120..123).contains(&f) {
                k.insert("E".to_string());
                k.insert("Space".to_string());
            }
            if (180..300).contains(&f) {
                k.insert("A".to_string());
            }
            runner.step(1.0 / 60.0, &k);
        }
        for (o, e) in &runner.errors {
            problems.push(format!("running {}: {e}", p.stage.name_of(*o).unwrap_or_default()));
        }
        if problems.is_empty() {
            println!("✓ {name}: {} patches, {boxes} boxes, ran 6 s ({} console lines)", p.patches.len(), runner.console.len());
        } else {
            bad += 1;
            println!("✗ {name}:\n    {}", problems.join("\n    "));
        }
    }
    println!("{} of {} examples fine", list.len() - bad, list.len());
    bad
}
