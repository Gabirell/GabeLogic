//! The examples folder, built from Gabe Engine (its 18 Library cards and its
//! example scenes) and GabeLogic's own live patches. `gabelogic
//! --build-examples` writes them; every one is plain files, editable.

use std::path::Path;

use gabe_patch::project::Project;
use gabe_patch::{engine, Library, Patch, Stage, Thing};

fn thing(id: u64, name: &str, pos: [f32; 3], colour: [f32; 3], shape: &str) -> Thing {
    let mut t = Thing::new(id, name, pos);
    t.colour = colour;
    t.shape = shape.into();
    t
}

fn player(id: u64, pos: [f32; 3]) -> Thing {
    let mut t = thing(id, "Player", pos, [0.35, 0.65, 1.0], "Capsule");
    t.size = [0.6, 1.8, 0.6];
    t.player = true;
    t
}

/// A small helper for building patches in code.
struct B<'a> {
    lib: &'a Library,
    p: Patch,
}

impl B<'_> {
    fn add(&mut self, kind: &str, x: f32, y: f32, values: &[(&str, &str)]) -> u64 {
        assert!(self.lib.get(kind).is_some(), "no box {kind}");
        let id = self.p.add(self.lib, kind, [x, y]);
        for (k, v) in values {
            self.p.node_mut(id).unwrap().values.insert(k.to_string(), v.to_string());
        }
        id
    }
    fn wire(&mut self, a: u64, o: &str, b: u64, i: &str) {
        self.p.connect(self.lib, a, o, b, i).unwrap_or_else(|e| panic!("{a}.{o} -> {b}.{i}: {e}"));
    }
    fn look(&mut self, id: u64, title: Option<&str>, icon: Option<&str>, note: Option<&str>) {
        let n = self.p.node_mut(id).unwrap();
        n.title = title.map(str::to_string);
        n.icon = icon.map(str::to_string);
        n.note = note.map(str::to_string);
    }
}

fn own(lib: &Library, root: &Path, name: &str, stage: Stage, mut patches: Vec<Patch>) -> Result<(), String> {
    // Boxes made for Gabe Engine's smaller canvas, or placed by hand: none on another.
    for p in &mut patches {
        gabe_patch_ui::canvas::untangle(p, lib);
    }
    let pr = Project { dir: root.join(name), stage, patches, notes: vec![] };
    pr.save(lib)
}

pub fn build(lib: &Library, root: &Path) -> Result<Vec<String>, String> {
    let mut made = Vec::new();
    // 1. Gabe Engine's Library cards.
    let cards = root.join("../imports/engine-cards");
    let mut files: Vec<_> = std::fs::read_dir(&cards).map_err(|e| format!("{}: {e}", cards.display()))?.flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files {
        let (patch, stage, _help) = engine::import_card(&std::fs::read_to_string(&f).map_err(|e| e.to_string())?)?;
        let name = format!("engine-cards/{}", f.file_stem().unwrap().to_string_lossy());
        own(lib, root, &name, stage, vec![patch])?;
        made.push(name);
    }
    // 2. Gabe Engine's example scenes that have Logic.
    for scene in ["breaking-bridge", "fraying-bridge"] {
        let f = root.join(format!("../../GabEngine/examples/{scene}.gabe"));
        if let Ok(text) = std::fs::read_to_string(&f) {
            let (stage, patches) = engine::import_scene(&text)?;
            let name = format!("engine-scenes/{scene}");
            own(lib, root, &name, stage, patches)?;
            made.push(name);
        }
    }
    // 3. GabeLogic's own: live patches, values flowing every frame.
    {
        // Breathing lamp: its colour and size follow a wave.
        let mut b = B { lib, p: Patch { name: "Breathing lamp".into(), owner: 1, ..Default::default() } };
        let ev = b.add("every_frame", 0.0, 60.0, &[]);
        let wave = b.add("wave", 0.0, 200.0, &[("speed", "0.4"), ("size", "0.5"), ("middle", "0.5")]);
        let cold = b.add("make_colour", 0.0, 420.0, &[("r", "0.2"), ("g", "0.4"), ("b", "1")]);
        let warm = b.add("make_colour", 0.0, 580.0, &[("r", "1"), ("g", "0.6"), ("b", "0.1")]);
        let mix = b.add("mix_colours", 280.0, 470.0, &[]);
        let paint = b.add("set_colour", 520.0, 60.0, &[("thing", "self")]);
        let grow = b.add("set_size", 780.0, 60.0, &[("thing", "self")]);
        let size = b.add("map_range", 520.0, 260.0, &[("a", "0"), ("b", "1"), ("c", "0.8"), ("d", "1.4")]);
        b.wire(ev, "then", paint, "run");
        b.wire(paint, "then", grow, "run");
        b.wire(cold, "value", mix, "a");
        b.wire(warm, "value", mix, "b");
        b.wire(wave, "value", mix, "t");
        b.wire(mix, "value", paint, "c");
        b.wire(wave, "value", size, "v");
        b.wire(size, "value", grow, "s");
        b.look(wave, Some("Breath"), Some("🌊"), Some("0 to 1 and back, every 2.5 s"));
        b.look(paint, None, Some("💡"), None);
        let mut stage = Stage { name: "Breathing lamp".into(), things: vec![thing(1, "Lamp", [0.0, 0.5, 0.0], [1.0, 0.8, 0.3], "Sphere"), player(2, [-4.0, 0.9, 0.0])] };
        stage.things[0].size = [1.2, 1.2, 1.2];
        // Comment frames (1.3): what each part is for.
        b.p.add_frame("Two colours, mixed by the breath", [-24.0, 368.0], [528.0, 340.0], [90, 190, 120]);
        b.p.add_frame("What it changes on the lamp", [496.0, 8.0], [508.0, 226.0], [230, 140, 70]);
        own(lib, root, "live/breathing-lamp", stage, vec![b.p])?;
        made.push("live/breathing-lamp".into());
    }
    {
        // A lamp that glows as the player comes near; the distance on screen.
        let mut b = B { lib, p: Patch { name: "Glows when near".into(), owner: 1, ..Default::default() } };
        let ev = b.add("every_frame", 0.0, 60.0, &[]);
        let dist = b.add("distance", 0.0, 230.0, &[("thing", "#2")]);
        let map = b.add("map_range", 250.0, 230.0, &[("a", "0"), ("b", "6"), ("c", "1"), ("d", "0")]);
        let keep = b.add("clamp", 500.0, 230.0, &[("lo", "0"), ("hi", "1")]);
        let dark = b.add("make_colour", 250.0, 450.0, &[("r", "0.15"), ("g", "0.15"), ("b", "0.2")]);
        let lit = b.add("make_colour", 250.0, 590.0, &[("r", "1"), ("g", "0.9"), ("b", "0.3")]);
        let mix = b.add("mix_colours", 750.0, 330.0, &[]);
        let paint = b.add("set_colour", 1000.0, 60.0, &[("thing", "self")]);
        let show = b.add("show_value", 1250.0, 60.0, &[("label", "metres to the lamp")]);
        let round = b.add("round", 1250.0, 260.0, &[]);
        b.wire(ev, "then", paint, "run");
        b.wire(paint, "then", show, "run");
        b.wire(dist, "value", map, "v");
        b.wire(map, "value", keep, "v");
        b.wire(dark, "value", mix, "a");
        b.wire(lit, "value", mix, "b");
        b.wire(keep, "value", mix, "t");
        b.wire(mix, "value", paint, "c");
        b.wire(dist, "value", round, "v");
        b.wire(round, "value", show, "v");
        b.look(map, Some("Near means bright"), None, Some("0 m → 1, 6 m → 0"));
        let stage = Stage { name: "Glows when near".into(), things: vec![thing(1, "Lamp", [0.0, 0.5, 0.0], [0.15, 0.15, 0.2], "Sphere"), player(2, [-5.0, 0.9, 0.0])] };
        own(lib, root, "live/glows-when-near", stage, vec![b.p])?;
        made.push("live/glows-when-near".into());
    }
    {
        // A follower that glides after the player (Smooth), and a counter on Space.
        let mut b = B { lib, p: Patch { name: "Follows smoothly".into(), owner: 1, ..Default::default() } };
        let ev = b.add("every_frame", 0.0, 60.0, &[]);
        let place = b.add("place_of", 0.0, 230.0, &[("thing", "#2")]);
        let px = b.add("vector_parts", 230.0, 200.0, &[("axis", "x")]);
        let pz = b.add("vector_parts", 230.0, 380.0, &[("axis", "z")]);
        let sx = b.add("smooth", 480.0, 200.0, &[("secs", "0.8")]);
        let sz = b.add("smooth", 480.0, 380.0, &[("secs", "0.8")]);
        let v = b.add("make_vector", 730.0, 260.0, &[("y", "0.5")]);
        let put = b.add("set_place", 980.0, 60.0, &[("thing", "self")]);
        b.wire(ev, "then", put, "run");
        b.wire(place, "value", px, "v");
        b.wire(place, "value", pz, "v");
        b.wire(px, "value", sx, "target");
        b.wire(pz, "value", sz, "target");
        b.wire(sx, "value", v, "x");
        b.wire(sz, "value", v, "z");
        b.wire(v, "value", put, "v");
        b.look(put, Some("Glide after the player"), Some("🐾"), None);
        let key = b.add("key_pressed", 0.0, 560.0, &[("key", "Space")]);
        let add = b.add("add_number", 260.0, 560.0, &[("name", "jumps"), ("amount", "1")]);
        let show = b.add("show_text", 520.0, 560.0, &[("text", "Space pressed {jumps} times"), ("seconds", "0"), ("where", "top")]);
        b.wire(key, "then", add, "run");
        b.wire(add, "then", show, "run");
        b.look(key, None, Some("⌨"), None);
        let stage = Stage { name: "Follows smoothly".into(), things: vec![thing(1, "Pet", [3.0, 0.5, 2.0], [0.6, 0.9, 0.5], "Sphere"), player(2, [0.0, 0.9, 0.0])] };
        own(lib, root, "live/follows-smoothly", stage, vec![b.p])?;
        made.push("live/follows-smoothly".into());
    }
    {
        // Two things with logic: a switch and a door it opens (Logic code box too).
        let mut sw = B { lib, p: Patch { name: "Switch".into(), owner: 1, ..Default::default() } };
        let near = sw.add("gets_near", 0.0, 60.0, &[("thing", "#2"), ("distance", "1.2")]);
        let set = sw.add("set_number", 280.0, 20.0, &[("name", "open"), ("value", "1")]);
        let unset = sw.add("set_number", 280.0, 200.0, &[("name", "open"), ("value", "0")]);
        let red = sw.add("set_property", 540.0, 20.0, &[("thing", "self"), ("prop", "colour"), ("x", "0.2"), ("y", "1"), ("z", "0.4")]);
        let grey = sw.add("set_property", 540.0, 220.0, &[("thing", "self"), ("prop", "colour"), ("x", "0.6"), ("y", "0.6"), ("z", "0.6")]);
        sw.wire(near, "near", set, "run");
        sw.wire(near, "away", unset, "run");
        sw.wire(set, "then", red, "run");
        sw.wire(unset, "then", grey, "run");
        sw.look(near, Some("Stand on the switch"), Some("🔘"), None);
        let mut door = B { lib, p: Patch { name: "Door".into(), owner: 3, ..Default::default() } };
        let ev = door.add("every_frame", 0.0, 60.0, &[]);
        let num = door.add("number", 0.0, 230.0, &[("name", "open")]);
        let height = door.add("map_range", 240.0, 230.0, &[("a", "0"), ("b", "1"), ("c", "1"), ("d", "3")]);
        let smooth = door.add("smooth", 480.0, 230.0, &[("secs", "0.5")]);
        let v = door.add("make_vector", 720.0, 230.0, &[("x", "0"), ("z", "4")]);
        let put = door.add("set_place", 960.0, 60.0, &[("thing", "self")]);
        door.wire(ev, "then", put, "run");
        door.wire(num, "value", height, "v");
        door.wire(height, "value", smooth, "target");
        door.wire(smooth, "value", v, "y");
        door.wire(v, "value", put, "v");
        door.look(put, Some("Slide up when open"), Some("🚪"), Some("reads the shared number 'open' the switch sets"));
        let mut gate = thing(3, "Gate", [0.0, 1.0, 4.0], [0.55, 0.4, 0.3], "Cube");
        gate.size = [3.0, 2.0, 0.3];
        gate.solid = true;
        let stage = Stage { name: "Switch and gate".into(), things: vec![thing(1, "Switch", [0.0, 0.05, 0.0], [0.6, 0.6, 0.6], "Cube"), player(2, [-4.0, 0.9, 0.0]), gate] };
        own(lib, root, "live/switch-and-gate", stage, vec![sw.p, door.p])?;
        made.push("live/switch-and-gate".into());
    }
    {
        // GabeLogic 1.2: the mouse, lists, remembering, timers, a die.
        // Lamp: click it; it counts, says the next line of a list and grows.
        let mut a = B { lib, p: Patch { name: "Lamp".into(), owner: 1, ..Default::default() } };
        let c = a.add("clicked", 0.0, 40.0, &[]);
        a.look(c, None, Some("🖱"), Some("click the Lamp on the stage"));
        let up = a.add("count_up", 260.0, 40.0, &[("name", "clicks")]);
        let say = a.add("show_text", 520.0, 40.0, &[("seconds", "2"), ("where", "top")]);
        let lines = a.add("list_item", 260.0, 240.0, &[("list", "Hello!, Again?, Stop it!, Fine. Bigger it is.")]);
        let n = a.add("remembered", 0.0, 300.0, &[("name", "clicks"), ("default", "0")]);
        a.wire(c, "then", up, "run");
        a.wire(up, "then", say, "run");
        a.wire(n, "value", lines, "n");
        a.wire(lines, "value", say, "text");
        let e = a.add("every_frame", 0.0, 480.0, &[]);
        let grow = a.add("set_size", 520.0, 480.0, &[]);
        let sizes = a.add("list_item", 260.0, 560.0, &[("list", "1, 1.2, 1.4, 1.7")]);
        let sm = a.add("smooth", 400.0, 640.0, &[("secs", "0.3")]);
        let n2 = a.add("remembered", 0.0, 620.0, &[("name", "clicks"), ("default", "0")]);
        a.wire(e, "then", grow, "run");
        a.wire(n2, "value", sizes, "n");
        a.wire(sizes, "value", sm, "target");
        a.wire(sm, "value", grow, "s");
        a.look(grow, None, Some("📏"), Some("each click a size further along the list, smoothly; past the end it starts again"));
        // Traffic light: red, amber, green, again and again.
        let mut b = B { lib, p: Patch { name: "Traffic light".into(), owner: 3, ..Default::default() } };
        let s = b.add("after_seconds", 0.0, 40.0, &[("secs", "0.5")]);
        let rep = b.add("again_and_again", 260.0, 40.0, &[("times", "100"), ("every", "3")]);
        let seq = b.add("sequence", 520.0, 40.0, &[("wait1", "1"), ("wait2", "1")]);
        b.look(seq, None, Some("🚦"), None);
        let red = b.add("set_colour", 800.0, -60.0, &[("c", "1, 0.15, 0.1")]);
        let amber = b.add("set_colour", 800.0, 120.0, &[("c", "1, 0.65, 0")]);
        let green = b.add("set_colour", 800.0, 300.0, &[("c", "0.1, 0.9, 0.3")]);
        b.wire(s, "then", rep, "run");
        b.wire(rep, "then", seq, "run");
        b.wire(seq, "first", red, "run");
        b.wire(seq, "second", amber, "run");
        b.wire(seq, "third", green, "run");
        // Die: R (or a gamepad's A) rolls it; T switches its colour.
        let mut d = B { lib, p: Patch { name: "Die".into(), owner: 4, ..Default::default() } };
        let r = d.add("key_pressed", 0.0, 40.0, &[("key", "R")]);
        let pa = d.add("key_pressed", 0.0, 160.0, &[("key", "PadA")]);
        d.look(pa, None, Some("🎮"), Some("a gamepad's A button"));
        let show = d.add("show_text", 520.0, 40.0, &[("seconds", "2"), ("where", "middle")]);
        let show2 = d.add("show_text", 520.0, 200.0, &[("seconds", "2"), ("where", "middle")]);
        let join = d.add("join_text", 260.0, 300.0, &[("a", "Rolled a ")]);
        let roll = d.add("random_whole", 0.0, 340.0, &[("min", "1"), ("max", "6")]);
        d.wire(r, "then", show, "run");
        d.wire(pa, "then", show2, "run");
        d.wire(roll, "value", join, "b");
        d.wire(join, "value", show, "text");
        d.wire(join, "value", show2, "text");
        let k = d.add("key_pressed", 0.0, 520.0, &[("key", "T")]);
        let tg = d.add("toggle", 260.0, 520.0, &[]);
        let gold = d.add("set_colour", 520.0, 460.0, &[("c", "1, 0.8, 0.2")]);
        let grey = d.add("set_colour", 520.0, 620.0, &[("c", "0.9, 0.9, 0.9")]);
        d.wire(k, "then", tg, "run");
        d.wire(tg, "first", gold, "run");
        d.wire(tg, "second", grey, "run");
        let mut lamp = thing(1, "Lamp", [0.0, 1.0, 0.0], [1.0, 0.85, 0.4], "Sphere");
        lamp.size = [1.0, 1.0, 1.0];
        let mut light = thing(3, "Traffic light", [3.0, 1.5, 2.0], [0.2, 0.2, 0.2], "Cube");
        light.size = [0.6, 1.6, 0.6];
        let mut die = thing(4, "Die", [-2.0, 0.4, 3.0], [0.9, 0.9, 0.9], "Cube");
        die.size = [0.8, 0.8, 0.8];
        let stage = Stage { name: "Click and count".into(), things: vec![lamp, player(2, [-4.0, 0.9, 0.0]), light, die] };
        own(lib, root, "live/click-and-count", stage, vec![a.p, b.p, d.p])?;
        made.push("live/click-and-count".into());
    }
    Ok(made)
}
