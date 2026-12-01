//! Patches running live: they do what Gabe Engine's own Lua does, frame by
//! frame, and the canvas gets boxes that ran and values on wires.

use std::collections::HashSet;
use std::path::Path;

use gabe_patch::{engine, luau_out, Library, Stage};
use gabe_patch_run::Runner;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn lib() -> Library {
    Library::load(&root().join("boxes"))
}

fn card(prefix: &str) -> (gabe_patch::Patch, Stage) {
    let dir = root().join("imports/engine-cards");
    let f = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().starts_with(prefix)).unwrap();
    let (p, s, _) = engine::import_card(&std::fs::read_to_string(f).unwrap()).unwrap();
    (p, s)
}

/// Keys for frame `i` of 60 a second: walk right (towards the card's thing)
/// for 1.5 s, press E at 2 s, walk back left from 3 s to 5 s.
fn keys(i: usize) -> HashSet<String> {
    let mut k = HashSet::new();
    if i < 90 {
        k.insert("D".to_string());
    }
    if (120..123).contains(&i) {
        k.insert("E".to_string());
    }
    if (180..300).contains(&i) {
        k.insert("A".to_string());
    }
    k
}

/// Everything the world shows, rounded, for comparing two runs.
fn state(r: &Runner) -> String {
    let mut s: Vec<String> = r.stage.things.iter().map(|t| format!("{}:{} {:.2},{:.2},{:.2} yaw {:.1} vis {} col {:.2},{:.2},{:.2} size {:.2},{:.2},{:.2}", t.id, t.name, t.pos[0], t.pos[1], t.pos[2], t.yaw, t.visible, t.colour[0], t.colour[1], t.colour[2], t.size[0], t.size[1], t.size[2])).collect();
    s.push(format!("texts {:?}", r.texts));
    s.push(format!("vars {:?}", r.vars));
    s.join(" | ")
}

#[test]
fn every_card_runs_like_the_engines_own_lua() {
    let lib = lib();
    let mut checked = 0;
    let mut acted = Vec::new();
    for i in 0..18 {
        let prefix = format!("{i:02}-");
        let (patch, stage) = card(&prefix);
        let names = |id: u64| stage.name_of(id);
        let ours = luau_out::compile(&patch, &lib, &names).unwrap();
        // The engine's own Lua for the same card (probes/luau-compat), with
        // the one fix Luau needs (math.atan2 in Turn to face).
        let dir = root().join("probes/luau-compat/out/cards");
        let f = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).find(|p| p.file_name().unwrap().to_string_lossy().starts_with(&prefix)).unwrap();
        let theirs = std::fs::read_to_string(f).unwrap().replace("math.atan(", "math.atan2(");
        let mut a = Runner::new(stage.clone()).unwrap();
        let mut b = Runner::new(stage.clone()).unwrap();
        let before = state(&a);
        let mut changed = false;
        a.set_patch(1, &ours).unwrap();
        b.set_patch(1, &theirs).unwrap();
        for frame in 0..360 {
            let k = keys(frame);
            a.step(1.0 / 60.0, &k);
            b.step(1.0 / 60.0, &k);
            // Random numbers aside, every frame must match.
            // The card's own thing or the screen changed (the player always moves).
            let me = |r: &Runner| format!("{:?} {:?} {:?}", r.stage.things.iter().filter(|t| !t.player).collect::<Vec<_>>(), r.texts, r.vars);
            if me(&a) != me(&Runner::new(stage.clone()).unwrap()) || !a.console.is_empty() {
                changed = true;
            }
            let _ = &before;
            if !ours.contains("math.random") {
                assert_eq!(state(&a), state(&b), "card {prefix} differs at frame {frame}\n--- ours:\n{ours}\n--- engine:\n{theirs}");
            }
        }
        assert!(a.errors.is_empty(), "{prefix}: {:?}", a.errors);
        assert_eq!(a.console.iter().filter(|l| !l.contains("random")).collect::<Vec<_>>(), b.console.iter().filter(|l| !l.contains("random")).collect::<Vec<_>>(), "{prefix} console");
        if changed {
            acted.push(prefix.clone());
        }
        checked += 1;
    }
    assert_eq!(checked, 18);
    eprintln!("cards that visibly acted: {} of 18: {acted:?}", acted.len());
    assert!(acted.len() >= 14, "too few cards did anything: {acted:?}");
}

#[test]
fn the_door_opens_when_the_player_comes_and_closes_when_they_go() {
    let lib = lib();
    let (patch, stage) = card("00-");
    let names = |id: u64| stage.name_of(id);
    let mut r = Runner::new(stage.clone()).unwrap();
    r.set_patch(1, &luau_out::compile(&patch, &lib, &names).unwrap()).unwrap();
    let yaw = |r: &Runner| r.stage.thing(1).unwrap().yaw;
    for f in 0..150 {
        r.step(1.0 / 60.0, &keys(f));
    }
    assert!((yaw(&r) - 90.0).abs() < 0.01, "open: {}", yaw(&r));
    assert!(r.console.iter().any(|l| l.contains("door")), "{:?}", r.console);
    for f in 150..360 {
        r.step(1.0 / 60.0, &keys(f));
    }
    assert!(yaw(&r).abs() < 0.01, "closed again: {}", yaw(&r));
}

#[test]
fn traced_patch_lights_boxes_and_shows_values_on_wires() {
    let lib = lib();
    let (patch, stage) = card("13-"); // Follows you: If (2 < Distance to)
    let names = |id: u64| stage.name_of(id);
    let traced = luau_out::compile_traced(&patch, &lib, &names).unwrap();
    let mut r = Runner::new(stage.clone()).unwrap();
    r.set_patch(1, &traced).unwrap();
    for f in 0..30 {
        r.step(1.0 / 60.0, &keys(f));
    }
    let dist = patch.nodes.iter().find(|n| n.kind == "distance").unwrap().id;
    let shown = r.wires.get(&(1, dist)).expect("distance on its wire");
    let d: f64 = shown.parse().unwrap();
    assert!(d > 2.0 && d < 5.0, "{shown}");
    let ev = patch.nodes.iter().find(|n| n.kind == "every_frame").unwrap().id;
    assert!(r.ran.contains_key(&(1, ev)), "{:?}", r.ran);
}

#[test]
fn an_endless_loop_is_stopped_and_the_others_keep_going() {
    let mut stage = Stage::default();
    stage.things.push(gabe_patch::Thing::new(1, "Bad", [0.0; 3]));
    stage.things.push(gabe_patch::Thing::new(2, "Good", [0.0; 3]));
    let mut r = Runner::new(stage).unwrap();
    r.set_patch(1, "function update(self, dt) while true do end end").unwrap();
    r.set_patch(2, "function update(self, dt) self.x = self.x + 1 end").unwrap();
    for _ in 0..3 {
        r.step(0.1, &HashSet::new());
    }
    assert!(r.errors.get(&1).unwrap().contains("too long"));
    assert_eq!(r.stage.thing(2).unwrap().pos[0], 3.0);
}

#[test]
fn a_patch_with_an_error_says_where() {
    let mut stage = Stage::default();
    stage.things.push(gabe_patch::Thing::new(1, "Lamp", [0.0; 3]));
    let mut r = Runner::new(stage).unwrap();
    let e = r.set_patch(1, "function update(self, dt)\n  gabe.log(\n end").unwrap_err();
    assert!(e.contains("Lamp"), "{e}");
}

/// Every box in the library, alone with its default values: it becomes
/// Luau, runs without an error, and its text reads back to the same patch.
#[test]
fn every_box_compiles_runs_and_reads_back() {
    let lib = lib();
    assert!(lib.problems.is_empty(), "{:?}", lib.problems);
    let mut stage = Stage::default();
    for (id, name) in [(1, "Me"), (2, "Player"), (3, "Lamp")] {
        stage.things.push(gabe_patch::Thing::new(id, name, [id as f32, 0.5, 0.0]));
    }
    stage.things[1].player = true;
    let names = |id: u64| stage.name_of(id);
    let mut failures = Vec::new();
    for d in &lib.boxes {
        let mut p = gabe_patch::Patch { name: d.name.clone(), owner: 1, ..Default::default() };
        let n = p.add(&lib, &d.id, [300.0, 0.0]);
        for port in d.inputs.iter().filter(|p| p.ty == gabe_patch::Type::Thing) {
            p.node_mut(n).unwrap().values.insert(port.id.clone(), "#3".into());
        }
        match &d.role {
            gabe_patch::Role::Event { .. } => {}
            gabe_patch::Role::Action => {
                let s = p.add(&lib, "on_start", [0.0, 0.0]);
                let e = p.add(&lib, "every_frame", [0.0, 200.0]);
                let inp = d.inputs.iter().find(|p| p.ty == gabe_patch::Type::Event).unwrap().id.clone();
                p.connect(&lib, if d.id == "wait" { s } else { e }, "then", n, &inp).unwrap();
            }
            gabe_patch::Role::Value => {
                let e = p.add(&lib, "every_frame", [0.0, 0.0]);
                let show = p.add(&lib, "show_value", [600.0, 0.0]);
                p.connect(&lib, e, "then", show, "run").unwrap();
                p.connect(&lib, n, "value", show, "v").unwrap_or_else(|err| panic!("{}: {err}", d.id));
            }
        }
        let text = match luau_out::compile(&p, &lib, &names) {
            Ok(t) => t,
            Err(e) => {
                failures.push(format!("{}: compile: {e}", d.id));
                continue;
            }
        };
        let back = match gabe_patch::luau_in::read(&text, &lib, &names, Some(&p)) {
            Ok(b) => b,
            Err(e) => {
                failures.push(format!("{}: read: {e}", d.id));
                continue;
            }
        };
        if !back.exact || !back.notes.is_empty() || back.patch.nodes.len() != p.nodes.len() {
            failures.push(format!("{}: reads back differently {:?}\n{text}", d.id, back.notes));
        }
        let mut r = Runner::new(stage.clone()).unwrap();
        if let Err(e) = r.set_patch(1, &luau_out::compile_traced(&p, &lib, &names).unwrap()) {
            failures.push(format!("{}: load: {e}", d.id));
            continue;
        }
        for f in 0..5 {
            r.step(1.0 / 60.0, &keys(f));
        }
        if let Some(e) = r.errors.get(&1) {
            failures.push(format!("{}: run: {e}", d.id));
        }
        if d.role == gabe_patch::Role::Value && !r.wires.contains_key(&(1, n)) {
            failures.push(format!("{}: no value on its wire", d.id));
        }
    }
    eprintln!("boxes checked: {}", lib.boxes.len());
    assert!(failures.is_empty(), "{} of {} boxes failed:\n{}", failures.len(), lib.boxes.len(), failures.join("\n"));
}

/// A patch reaches no files or code loaders: Luau's `require`, `loadstring`,
/// `getfenv` and `setfenv` are switched off, as in Gabe Engine.
#[test]
fn patches_cannot_reach_files_or_load_code() {
    let stage = Stage { name: "s".into(), things: vec![gabe_patch::Thing::new(1, "Probe", [0.0, 0.0, 0.0])] };
    let mut r = Runner::new(stage).unwrap();
    r.set_patch(1, "function update(self) gabe.log(tostring(require == nil and loadstring == nil and getfenv == nil and setfenv == nil and io == nil and os == nil)) end").unwrap();
    r.step(1.0 / 60.0, &HashSet::new());
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert!(r.console.iter().any(|l| l.contains("true")), "{:?}", r.console);
}
