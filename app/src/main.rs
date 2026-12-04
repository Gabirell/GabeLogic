//! GabeLogic: live visual programming for games, in Luau.
//!
//! ```text
//! gabelogic                         open the editor (the first example)
//! gabelogic --project DIR           open a project folder
//! gabelogic --build-examples        write examples/ from Gabe Engine and GabeLogic's own
//! gabelogic --check                 open every example, check and run it, no window
//! gabelogic --project DIR --frames 120 --keys D:0-90,E:100-103 \
//!           --select 3 --patch 1 --screenshot shot.png --size 1600x1000
//! ```

mod pad;
mod app;
mod check;
mod examples;

use std::path::PathBuf;

use gabe_patch::project::Project;
use gabe_patch::Library;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let lib = Library::standard();
    for p in &lib.problems {
        eprintln!("box library: {p}");
    }
    let boxes = Library::find_boxes_dir().unwrap_or_else(|| PathBuf::from("boxes"));
    let root = boxes.parent().map(|p| p.join("examples")).unwrap_or_else(|| PathBuf::from("examples"));

    if args.iter().any(|a| a == "--build-examples") {
        match examples::build(&lib, &root) {
            Ok(made) => {
                println!("{} examples written to {}", made.len(), root.display());
                for m in made {
                    println!("  {m}");
                }
            }
            Err(e) => {
                eprintln!("examples: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if args.iter().any(|a| a == "--check") {
        let bad = check::run(&lib, &root);
        std::process::exit(if bad == 0 { 0 } else { 1 });
    }

    let dir = arg(&args, "--project").map(PathBuf::from).unwrap_or_else(|| root.join(app::list_examples(&root).into_iter().find(|e| e.contains("glows")).unwrap_or_default()));
    // A folder that is not a project yet (`--project my-lamp`): an empty
    // project that saves there.
    let named = arg(&args, "--project").is_some();
    let project = Project::load(&dir, &lib).unwrap_or_else(|e| {
        eprintln!("{e}: starting empty");
        Project { dir: if named { dir.clone() } else { root.join("my-project") }, ..Default::default() }
    });
    let keys = arg(&args, "--keys")
        .map(|s| {
            s.split(',')
                .filter_map(|k| {
                    let (name, range) = k.split_once(':')?;
                    let (a, b) = range.split_once('-')?;
                    Some((name.to_string(), a.parse().ok()?, b.parse().ok()?))
                })
                .collect()
        })
        .unwrap_or_default();
    let plan = app::Plan {
        frames: arg(&args, "--frames").and_then(|s| s.parse().ok()).unwrap_or(30),
        keys,
        screenshot: arg(&args, "--screenshot").map(PathBuf::from),
        select: arg(&args, "--select").and_then(|s| s.parse().ok()),
        patch: arg(&args, "--patch").and_then(|s| s.parse().ok()),
        hide_code: args.iter().any(|a| a == "--no-code"),
    };
    let size = arg(&args, "--size").and_then(|s| {
        let (w, h) = s.split_once('x')?;
        Some([w.parse().ok()?, h.parse().ok()?])
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("GabeLogic").with_inner_size(size.unwrap_or([1560.0, 960.0])).with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "GabeLogic",
        options,
        Box::new(move |cc| {
            gabe_patch_ui::style::apply(&cc.egui_ctx);
            Ok(Box::new(app::App::new(lib, root, project, plan)))
        }),
    );
    if let Err(e) = result {
        eprintln!("GabeLogic could not open its window: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    /// Every example opens without notes, writes out the same code it was
    /// read from, and runs 6 seconds with no error (`gabelogic --check`).
    #[test]
    fn every_example_checks_out() {
        let lib = gabe_patch::Library::standard();
        let root = gabe_patch::Library::find_boxes_dir().unwrap().parent().unwrap().join("examples");
        assert!(super::app::list_examples(&root).len() >= 20, "build the examples first: gabelogic --build-examples");
        assert_eq!(super::check::run(&lib, &root), 0);
    }

    fn run(name: &str, frames: u64, keys: impl Fn(u64) -> Vec<&'static str>) -> gabe_patch_run::Runner {
        let lib = gabe_patch::Library::standard();
        let root = gabe_patch::Library::find_boxes_dir().unwrap().parent().unwrap().join("examples");
        let p = gabe_patch::project::Project::load(&root.join(name), &lib).unwrap();
        let names = |id: u64| p.stage.name_of(id);
        let mut r = gabe_patch_run::Runner::new(p.stage.clone()).unwrap();
        for patch in &p.patches {
            r.set_patch(patch.owner, &gabe_patch::luau_out::compile(patch, &lib, &names).unwrap()).unwrap();
        }
        for f in 0..frames {
            let k = keys(f).into_iter().map(String::from).collect();
            r.step(1.0 / 60.0, &k);
        }
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        r
    }

    #[test]
    fn breathing_lamp_changes_colour_and_size() {
        let a = run("live/breathing-lamp", 30, |_| vec![]);
        let b = run("live/breathing-lamp", 90, |_| vec![]);
        let (ta, tb) = (a.stage.thing(1).unwrap(), b.stage.thing(1).unwrap());
        assert!((ta.colour[0] - tb.colour[0]).abs() > 0.05, "{:?} {:?}", ta.colour, tb.colour);
        assert!((ta.size[0] - tb.size[0]).abs() > 0.02, "{:?} {:?}", ta.size, tb.size);
    }

    #[test]
    fn lamp_glows_as_the_player_comes_near() {
        let far = run("live/glows-when-near", 5, |_| vec![]);
        let near = run("live/glows-when-near", 90, |_| vec!["D"]);
        let (f, n) = (far.stage.thing(1).unwrap().colour, near.stage.thing(1).unwrap().colour);
        assert!(n[0] > f[0] + 0.3, "far {f:?} near {n:?}");
        // One line on the screen, replaced every frame (not one per value).
        assert_eq!(near.texts.iter().filter(|t| t.text.starts_with("metres to the lamp")).count(), 1, "{:?}", near.texts);
    }

    #[test]
    fn pet_glides_after_the_player_and_space_is_counted() {
        let r = run("live/follows-smoothly", 240, |f| if f < 60 { vec!["A"] } else if (100..103).contains(&f) || (130..133).contains(&f) { vec!["Space"] } else { vec![] });
        let (pet, pl) = (r.stage.thing(1).unwrap().pos, r.stage.thing(2).unwrap().pos);
        assert!((pet[0] - pl[0]).abs() < 0.3 && (pet[2] - pl[2]).abs() < 0.3, "pet {pet:?} player {pl:?}");
        assert_eq!(r.vars.get("jumps"), Some(&2.0));
        assert!(r.texts.iter().any(|t| t.text == "Space pressed 2 times"), "{:?}", r.texts);
    }

    #[test]
    fn gate_rises_while_the_player_stands_on_the_switch() {
        let shut = run("live/switch-and-gate", 30, |_| vec![]);
        // The player starts 4 m left of the switch: walk right for 1.33 s.
        let open = run("live/switch-and-gate", 200, |f| if f < 80 { vec!["D"] } else { vec![] });
        let (a, b) = (shut.stage.thing(3).unwrap().pos[1], open.stage.thing(3).unwrap().pos[1]);
        assert!(a < 1.1 && b > 2.7, "gate shut {a}, open {b}");
        assert!(open.stage.thing(1).unwrap().colour[1] > 0.9, "switch lit");
    }
}
