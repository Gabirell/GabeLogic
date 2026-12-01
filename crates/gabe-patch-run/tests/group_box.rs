//! "Save this group as a box": a group made into one box of one's own does
//! what the group did, frame for frame, and two copies of it in one patch
//! keep their own state.

use std::collections::HashSet;
use std::path::Path;

use gabe_patch::{boxes, luau_in, luau_out, Library, Patch, Stage, Thing};
use gabe_patch_run::Runner;

fn lib() -> Library {
    Library::load(&Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join("boxes"))
}

fn stage() -> Stage {
    let mut s = Stage::default();
    for (id, name) in [(1, "Lamp"), (2, "Player")] {
        s.things.push(Thing::new(id, name, [id as f32 * 3.0, 0.5, 0.0]));
    }
    s.things[1].player = true;
    s
}

/// Every frame: if the Player is nearer than `near` (a number from outside
/// the group), paint the lamp, else grow it; then a line in the console.
fn chain(lib: &Library) -> (Patch, u64, u64) {
    let mut p = Patch { name: "lamp".into(), owner: 1, ..Default::default() };
    let e = p.add(lib, "every_frame", [0.0, 0.0]);
    let i = p.add(lib, "if", [200.0, 0.0]);
    let less = p.add(lib, "less", [0.0, 200.0]);
    let d = p.add(lib, "distance", [-200.0, 200.0]);
    p.node_mut(d).unwrap().values.insert("thing".into(), "#2".into());
    let near = p.add(lib, "number_value", [-200.0, 400.0]);
    p.node_mut(near).unwrap().values.insert("v".into(), "2.5".into());
    let paint = p.add(lib, "set_colour", [400.0, -100.0]);
    p.node_mut(paint).unwrap().values.insert("c".into(), "1, 0, 0".into());
    let grow = p.add(lib, "set_size", [400.0, 100.0]);
    p.node_mut(grow).unwrap().values.insert("s".into(), "1.5".into());
    let log = p.add(lib, "log", [700.0, 100.0]);
    p.node_mut(log).unwrap().values.insert("text".into(), "grown".into());
    for (a, o, b, inp) in [(e, "then", i, "run"), (d, "value", less, "a"), (near, "value", less, "b"), (less, "value", i, "condition"), (i, "yes", paint, "run"), (i, "no", grow, "run"), (grow, "then", log, "run")] {
        p.connect(lib, a, o, b, inp).unwrap_or_else(|err| panic!("{a}.{o} -> {b}.{inp}: {err}"));
    }
    let g = p.make_group(&[i, less, d, paint, grow], "Glow").unwrap();
    (p, g, near)
}

fn run(code: &str, keys: impl Fn(usize) -> Vec<&'static str>) -> Runner {
    let mut r = Runner::new(stage()).unwrap();
    r.set_patch(1, code).unwrap_or_else(|e| panic!("{e}\n{code}"));
    for f in 0..240 {
        let k: HashSet<String> = keys(f).into_iter().map(String::from).collect();
        r.step(1.0 / 60.0, &k);
    }
    assert!(r.errors.is_empty(), "{:?}\n{code}", r.errors);
    r
}

fn look(r: &Runner) -> String {
    let t = r.stage.thing(1).unwrap();
    format!("{:.2} {:.2} {:.2} | {:.2} | {:?}", t.colour[0], t.colour[1], t.colour[2], t.size[0], r.console.iter().filter(|l| l.contains("grown")).count())
}

#[test]
fn a_group_saved_as_a_box_does_what_the_group_did() {
    let mut lib = lib();
    let st = stage();
    let names = |id: u64| st.name_of(id);
    let (p, g, near) = chain(&lib);
    let d = boxes::make_own_group(&lib, &p, g, "Glow when near", &names).unwrap();
    assert_eq!(d.inputs.len(), 2, "run and the number from outside: {:?}", d.inputs);
    assert_eq!(d.outputs.len(), 1, "{:?}", d.outputs);
    // Every id inside (boxes and the stand-ins for what comes in) is the
    // copy's own.
    assert!(!d.code.contains("9005") && !d.code.contains("9000"), "{}", d.code);
    assert!(d.code.contains("luau_value_{id}x"), "{}", d.code);
    let back = boxes::read_box(&boxes::write_box(&d), "glow.luau").unwrap();
    assert_eq!((back.code.trim(), &back.inputs, &back.outputs), (d.code.trim(), &d.inputs, &d.outputs));
    lib.put(back);
    // The same lamp with the box in place of the group.
    let mut q = Patch { name: "lamp".into(), owner: 1, ..Default::default() };
    let e = q.add(&lib, "every_frame", [0.0, 0.0]);
    let b = q.add(&lib, &d.id, [200.0, 0.0]);
    let n = q.add(&lib, "number_value", [0.0, 200.0]);
    q.node_mut(n).unwrap().values.insert("v".into(), "2.5".into());
    let log = q.add(&lib, "log", [500.0, 0.0]);
    q.node_mut(log).unwrap().values.insert("text".into(), "grown".into());
    q.connect(&lib, e, "then", b, "run").unwrap();
    q.connect(&lib, n, "value", b, "in1").unwrap();
    q.connect(&lib, b, &d.outputs[0].id.clone(), log, "run").unwrap();
    let _ = near;
    let original = luau_out::compile(&p, &lib, &names).unwrap();
    let boxed = luau_out::compile(&q, &lib, &names).unwrap();
    for prev in [Some(&q), None] {
        let r = luau_in::read(&boxed, &lib, &names, prev).unwrap();
        assert!(r.exact && r.patch.nodes.iter().any(|x| x.kind == d.id), "{:?}\n{boxed}", r.notes);
    }
    // Walk the Player in (D) and out (A): the same colours, sizes, lines.
    let keys = |f: usize| if f < 60 { vec![] } else if f < 120 { vec!["A"] } else { vec!["D"] };
    let (a, b2) = (run(&original, keys), run(&boxed, keys));
    assert_eq!(look(&a), look(&b2), "\n{original}\n{boxed}");
    // Two copies in one patch: each its own locals.
    let c2 = q.add(&lib, &d.id, [200.0, 300.0]);
    q.connect(&lib, e, "then", c2, "run").unwrap();
    let two = luau_out::compile(&q, &lib, &names).unwrap();
    assert!(two.contains(&format!("{b}x")) && two.contains(&format!("{c2}x")), "{two}");
    run(&two, keys);
}

#[test]
fn a_group_that_is_no_chain_is_refused_with_why() {
    let lib = lib();
    let st = stage();
    let names = |id: u64| st.name_of(id);
    let (mut p, _, _) = chain(&lib);
    let two = p.add(&lib, "number_value", [0.0, 600.0]);
    let three = p.add(&lib, "number_value", [0.0, 700.0]);
    let g = p.make_group(&[two, three], "Numbers").unwrap();
    let e = boxes::make_own_group(&lib, &p, g, "Numbers", &names).unwrap_err();
    assert!(e.contains("one event wire"), "{e}");
}
