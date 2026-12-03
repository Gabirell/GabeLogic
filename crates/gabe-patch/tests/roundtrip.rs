//! Patch → Luau → patch gives the same patch, for every card exported from
//! Gabe Engine and for hand edits to the code.

use std::collections::BTreeSet;
use std::path::Path;

use gabe_patch::{engine, luau_in, luau_out, Library, Patch};

fn lib() -> Library {
    let l = Library::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../boxes"));
    assert!(l.problems.is_empty(), "{:?}", l.problems);
    l
}

fn cards() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../imports/engine-cards");
    let mut v: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    v.sort();
    v.into_iter().map(|p| (p.file_name().unwrap().to_string_lossy().to_string(), std::fs::read_to_string(p).unwrap())).collect()
}

/// What matters in a patch: boxes (kind, values, looks), wires, places.
fn shape(p: &Patch) -> (BTreeSet<String>, BTreeSet<String>) {
    let nodes = p.nodes.iter().map(|n| format!("{} {} {:?} {:?} {:?} {:?} {:?}", n.id, n.kind, n.values, n.pos, n.title, n.icon, n.note)).collect();
    let wires = p.wires.iter().map(|w| format!("{}.{}->{}.{}", w.from, w.output, w.to, w.input)).collect();
    (nodes, wires)
}

/// Values of inputs that are wired do not matter (they are not used).
fn used_values(p: &Patch, lib: &Library) -> Patch {
    let mut q = p.clone();
    for n in &mut q.nodes {
        let id = n.id;
        n.values.retain(|k, _| p.wire_into(id, k).is_none());
        if let Some(d) = lib.get(&n.kind) {
            n.values.retain(|k, _| d.input(k).is_some());
            // An input added to a box after a card was saved reads back at
            // its default (Play movement's *hold the last frame*).
            for i in &d.inputs {
                if i.ty != gabe_patch::types::Type::Event && p.wire_into(id, &i.id).is_none() {
                    n.values.entry(i.id.clone()).or_insert_with(|| i.value.clone());
                }
            }
        }
    }
    q
}

#[test]
fn all_engine_cards_round_trip() {
    let lib = lib();
    let cs = cards();
    assert_eq!(cs.len(), 18);
    for (file, json) in cs {
        let (patch, stage, _) = engine::import_card(&json).unwrap();
        let names = |id: u64| stage.name_of(id);
        let text = luau_out::compile(&patch, &lib, &names).unwrap_or_else(|e| panic!("{file}: {e}"));
        let r = luau_in::read(&text, &lib, &names, Some(&patch)).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert!(r.notes.is_empty(), "{file}: {:?}\n{text}", r.notes);
        assert!(r.exact, "{file} not exact:\n{text}\n---\n{}", luau_out::compile(&r.patch, &lib, &names).unwrap());
        assert_eq!(shape(&used_values(&r.patch, &lib)), shape(&used_values(&patch, &lib)), "{file}:\n{text}");
        // And without the patch before (a file opened cold).
        let cold = luau_in::read(&text, &lib, &names, None).unwrap();
        assert!(cold.exact, "{file} cold not exact");
    }
}

fn door() -> (Patch, gabe_patch::Stage) {
    let json = cards().into_iter().find(|(f, _)| f.contains("Door")).unwrap().1;
    let (p, s, _) = engine::import_card(&json).unwrap();
    (p, s)
}

#[test]
fn editing_a_number_in_the_code_changes_the_box() {
    let lib = lib();
    let (p, s) = door();
    let names = |id: u64| s.name_of(id);
    let text = luau_out::compile(&p, &lib, &names).unwrap();
    assert!(text.contains("<= 2"), "{text}");
    let edited = text.replace("<= 2", "<= 3.5");
    let r = luau_in::read(&edited, &lib, &names, Some(&p)).unwrap();
    assert!(r.exact && r.notes.is_empty(), "{:?}", r.notes);
    let near = r.patch.nodes.iter().find(|n| n.kind == "gets_near").unwrap();
    assert_eq!(near.values["distance"], "3.5");
}

#[test]
fn renaming_a_box_in_the_code_and_back() {
    let lib = lib();
    let (mut p, s) = door();
    let names = |id: u64| s.name_of(id);
    let id = p.nodes.iter().find(|n| n.kind == "gets_near").unwrap().id;
    p.node_mut(id).unwrap().title = Some("Player at the door".into());
    p.node_mut(id).unwrap().icon = Some("🚪".into());
    p.node_mut(id).unwrap().note = Some("opens both ways".into());
    let text = luau_out::compile(&p, &lib, &names).unwrap();
    assert!(text.contains(&format!("-- Player at the door [{id}]")), "{text}");
    let r = luau_in::read(&text, &lib, &names, Some(&p)).unwrap();
    let n = r.patch.node(id).unwrap();
    assert_eq!(n.kind, "gets_near");
    assert_eq!(n.title.as_deref(), Some("Player at the door"));
    assert_eq!(n.icon.as_deref(), Some("🚪"));
    assert_eq!(n.note.as_deref(), Some("opens both ways"));
    // Renamed in the text.
    let r2 = luau_in::read(&text.replace("Player at the door", "Close enough"), &lib, &names, Some(&r.patch)).unwrap();
    assert_eq!(r2.patch.node(id).unwrap().title.as_deref(), Some("Close enough"));
}

#[test]
fn code_written_by_hand_is_kept_as_a_code_box() {
    let lib = lib();
    let (p, s) = door();
    let names = |id: u64| s.name_of(id);
    let text = luau_out::compile(&p, &lib, &names).unwrap();
    // Typed after the door sound, inside the chain.
    assert!(text.contains("gabe.sound(\"door\", 1)\n"), "{text}");
    let edited = text.replacen("gabe.sound(\"door\", 1)\n", "gabe.sound(\"door\", 1)\nif gabe.key(\"Q\") then\n    gabe.log(\"quit\")\nend\n", 1);
    let r = luau_in::read(&edited, &lib, &names, Some(&p)).unwrap();
    let code: Vec<_> = r.patch.nodes.iter().filter(|n| n.kind == "lua").collect();
    assert_eq!(code.len(), 1, "{:?}\n{edited}", r.patch.nodes);
    assert!(code[0].values["code"].contains("gabe.log(\"quit\")"));
    assert!(!code[0].values["code"].contains("gabe.sound"), "only the new lines: {:?}", code[0].values);
    // The door's own boxes are all still boxes.
    for k in ["gets_near", "turn_thing_over", "play_sound"] {
        assert!(r.patch.nodes.iter().any(|n| n.kind == k), "{k} lost");
    }
    // It reads back again unchanged.
    let again = luau_out::compile(&r.patch, &lib, &names).unwrap();
    let r2 = luau_in::read(&again, &lib, &names, Some(&r.patch)).unwrap();
    assert!(r2.exact, "{again}");
    assert_eq!(shape(&r2.patch), shape(&r.patch));
}

#[test]
fn plain_luau_with_no_markers_reads_into_boxes() {
    let lib = lib();
    let s = gabe_patch::Stage::default();
    let names = |id: u64| s.name_of(id);
    let text = "function update(self, dt)\n    self.yaw = self.yaw + 90 * dt\nend\n";
    let r = luau_in::read(text, &lib, &names, None).unwrap();
    let kinds: BTreeSet<_> = r.patch.nodes.iter().map(|n| n.kind.as_str()).collect();
    assert_eq!(kinds, ["every_frame", "lua"].into_iter().collect());
    let out = luau_out::compile(&r.patch, &lib, &names).unwrap();
    assert!(out.contains("self.yaw = self.yaw + 90 * dt"), "{out}");
}

#[test]
fn deleting_a_box_in_the_code_deletes_it() {
    let lib = lib();
    let (p, s) = door();
    let names = |id: u64| s.name_of(id);
    let text = luau_out::compile(&p, &lib, &names).unwrap();
    // Take out the "close" action: its marker and its line.
    let lines: Vec<&str> = text.lines().collect();
    let away = lines.iter().position(|l| l.trim() == "elseif self._n1 and not n1 then").expect(&text);
    let mut kept: Vec<&str> = lines.clone();
    kept.drain(away + 1..away + 3);
    let r = luau_in::read(&kept.join("\n"), &lib, &names, Some(&p)).unwrap();
    assert_eq!(r.patch.nodes.len(), p.nodes.len() - 1, "{}", kept.join("\n"));
}

/// Sub-patches: boxes made into one group keep the same code; the group
/// (name, place, boxes, icon) goes through the code and back, also cold;
/// its ports are the wires crossing its edge; taken apart, the boxes stay.
#[test]
fn a_group_keeps_the_code_and_comes_back_from_it() {
    let lib = lib();
    let (mut p, s) = door();
    let names = |id: u64| s.name_of(id);
    let before = luau_out::compile(&p, &lib, &names).unwrap();
    // The two turns and the sound: what the door does.
    let members: Vec<u64> = p.nodes.iter().filter(|n| n.kind != "gets_near").map(|n| n.id).collect();
    assert!(members.len() >= 2);
    let g = p.make_group(&members, "Swing").unwrap();
    p.group_mut(g).unwrap().icon = Some("🚪".into());
    assert!(p.make_group(&members, "Again").is_err(), "a box in two groups");
    let text = luau_out::compile(&p, &lib, &names).unwrap();
    let code = |t: &str| t.split("--[[ GabeLogic layout").next().unwrap().to_string();
    assert_eq!(code(&text), code(&before), "grouping changed the code");
    assert!(text.contains("group"), "{text}");
    for prev in [Some(&p), None] {
        let r = luau_in::read(&text, &lib, &names, prev).unwrap();
        assert!(r.exact, "not exact");
        assert_eq!(r.patch.groups, p.groups, "the group did not come back");
    }
    // Its ports: the wires from Gets near (outside) into its boxes.
    let (ins, outs) = p.edge_ports(g);
    assert!(!ins.is_empty() && outs.is_empty(), "{ins:?} {outs:?}");
    // A new box takes a fresh id, never the group's.
    let n = p.add(&lib, "log", [0.0, 0.0]);
    assert_ne!(n, g);
    // Taken apart: the group goes, every box stays.
    let count = p.nodes.len();
    p.take_apart(g).unwrap();
    assert!(p.groups.is_empty() && p.nodes.len() == count);
    // A group whose boxes are deleted down to one goes too.
    let g2 = p.make_group(&members[..2], "Two").unwrap();
    p.remove(members[0]);
    assert!(p.group(g2).is_none());
}

/// A comment frame is only looks: the code is the same with it, and it
/// comes back from the layout comment (title, place, size, colour), warm
/// and cold; its id is never a box's.
#[test]
fn a_frame_keeps_the_code_and_comes_back_from_it() {
    let lib = lib();
    let (mut p, s) = door();
    let names = |id: u64| s.name_of(id);
    let before = luau_out::compile(&p, &lib, &names).unwrap();
    let f = p.add_frame("Opens when the player comes ]] near", [-40.0, -60.0], [700.5, 320.0], [220, 190, 80]);
    let text = luau_out::compile(&p, &lib, &names).unwrap();
    let code = |t: &str| t.split("--[[ GabeLogic layout").next().unwrap().to_string();
    assert_eq!(code(&text), code(&before), "a frame changed the code");
    assert!(text.contains(&format!("@{f} frame")), "{text}");
    for prev in [Some(&p), None] {
        let r = luau_in::read(&text, &lib, &names, prev).unwrap();
        assert!(r.exact, "not exact");
        assert_eq!(r.patch.frames, p.frames, "the frame did not come back");
    }
    let n = p.add(&lib, "log", [0.0, 0.0]);
    assert_ne!(n, f, "a box took the frame's id");
    // Too small is made the smallest a frame can be.
    let tiny = p.add_frame("", [0.0, 0.0], [1.0, 1.0], [0, 0, 0]);
    assert_eq!(p.frame(tiny).unwrap().size, gabe_patch::patch::FRAME_MIN);
    p.remove_frame(f);
    assert!(p.frame(f).is_none() && p.node(n).is_some());
}


/// "Save this box as…": a box as it is set up becomes a box file that reads
/// back as the same box, with its values as starting values; a Luau code
/// box's code becomes its own; a patch using it reads back exactly.
#[test]
fn a_box_saved_from_the_canvas_reads_back_and_runs_in_a_patch() {
    let mut lib = lib();
    let mut p = Patch { name: "own".into(), owner: 1, ..Default::default() };
    let n = p.add(&lib, "set_colour", [0.0, 0.0]);
    p.node_mut(n).unwrap().values.insert("c".into(), "0.1, 0.9, 0.3".into());
    p.node_mut(n).unwrap().note = Some("Turns it green".into());
    let d = gabe_patch::boxes::make_own(&lib, p.node(n).unwrap(), "Go green").unwrap();
    assert_eq!((d.id.as_str(), d.category.as_str(), d.help.as_str()), ("my_go_green", "My boxes", "Turns it green"));
    assert_eq!(d.input("c").unwrap().value, "0.1, 0.9, 0.3");
    let text = gabe_patch::boxes::write_box(&d);
    let back = gabe_patch::boxes::read_box(&text, "my_go_green.luau").unwrap();
    assert_eq!((back.id.clone(), back.inputs.clone(), back.outputs.clone(), back.code.trim().to_string(), back.role.clone()), (d.id.clone(), d.inputs.clone(), d.outputs.clone(), d.code.trim().to_string(), d.role.clone()));
    // A Luau code box: its code becomes the box's.
    let c = p.add(&lib, "luau_value", [0.0, 200.0]);
    p.node_mut(c).unwrap().values.insert("code".into(), "gabe.time() * 2 -- ]] tricky".into());
    let twice = gabe_patch::boxes::make_own(&lib, p.node(c).unwrap(), "Twice the time").unwrap();
    assert!(twice.inputs.is_empty() && twice.code.contains("gabe.time() * 2"), "{twice:?}");
    let twice_back = gabe_patch::boxes::read_box(&gabe_patch::boxes::write_box(&twice), "t.luau").unwrap();
    assert_eq!(twice_back.code.trim(), twice.code.trim());
    // The same name again: a new id.
    lib.put(back.clone());
    assert_eq!(gabe_patch::boxes::make_own(&lib, p.node(n).unwrap(), "Go green").unwrap().id, "my_go_green_2");
    // Used in a patch, it compiles and reads back as itself.
    lib.put(twice_back);
    let mut q = Patch { name: "uses".into(), owner: 1, ..Default::default() };
    let e = q.add(&lib, "every_frame", [0.0, 0.0]);
    let g = q.add(&lib, "my_go_green", [300.0, 0.0]);
    q.connect(&lib, e, "then", g, "run").unwrap();
    let names = |_: u64| Some("Lamp".to_string());
    let code = luau_out::compile(&q, &lib, &names).unwrap();
    assert!(code.contains("0.9"), "{code}");
    for prev in [Some(&q), None] {
        let r = luau_in::read(&code, &lib, &names, prev).unwrap();
        assert!(r.exact && r.patch.nodes.iter().any(|n| n.kind == "my_go_green"), "{:?}\n{code}", r.notes);
    }
}


/// A group inside a group: still only looks (the code is the same); both
/// come back from the layout, warm and cold; the outer one's ports are the
/// wires crossing its edge from any box inside, however deep; taking the
/// outer apart leaves the inner one; taking the inner apart puts its boxes
/// in the outer.
#[test]
fn a_group_inside_a_group_keeps_the_code_and_comes_back() {
    let lib = lib();
    let (mut p, s) = door();
    let names = |id: u64| s.name_of(id);
    let before = luau_out::compile(&p, &lib, &names).unwrap();
    let all: Vec<u64> = p.nodes.iter().filter(|n| n.kind != "gets_near").map(|n| n.id).collect();
    assert!(all.len() >= 3, "{all:?}");
    let inner = p.make_group(&all[..2], "Inner").unwrap();
    let outer = p.make_group(&[inner, all[2]], "Outer").unwrap();
    assert_eq!(p.group_of(inner).map(|g| g.id), Some(outer));
    assert_eq!(p.ancestors(all[0]), vec![inner, outer]);
    assert_eq!(p.leaves(outer).len(), 3);
    assert!(p.make_group(&[all[0], all[2]], "Across").is_err(), "boxes in different groups");
    let text = luau_out::compile(&p, &lib, &names).unwrap();
    let code = |t: &str| t.split("--[[ GabeLogic layout").next().unwrap().to_string();
    assert_eq!(code(&text), code(&before));
    for prev in [Some(&p), None] {
        let r = luau_in::read(&text, &lib, &names, prev).unwrap();
        assert!(r.exact);
        let mut a = r.patch.groups.clone();
        let mut b = p.groups.clone();
        a.sort_by_key(|g| g.id);
        b.sort_by_key(|g| g.id);
        assert_eq!(a, b, "the groups did not come back");
    }
    let (ins, _) = p.edge_ports(outer);
    assert!(!ins.is_empty() && ins.iter().all(|e| all.contains(&e.member)), "{ins:?}");
    // The inner taken apart: its boxes are in the outer now.
    let mut q = p.clone();
    q.take_apart(inner);
    assert_eq!(q.group(outer).unwrap().members.len(), 3);
    // The outer taken apart: the inner stays, on its own.
    p.take_apart(outer);
    assert!(p.group(inner).is_some() && p.group_of(inner).is_none());
}


/// Copying a group (⌘D): a new group with copies of its boxes and the
/// wires between them; the patch still compiles and reads back exactly.
#[test]
fn a_copied_group_is_a_whole_new_group() {
    let lib = lib();
    let (mut p, s) = door();
    let names = |id: u64| s.name_of(id);
    let all: Vec<u64> = p.nodes.iter().filter(|n| n.kind != "gets_near").map(|n| n.id).collect();
    let inner = p.make_group(&all[..2], "Inner").unwrap();
    let outer = p.make_group(&[inner, all[2]], "Outer").unwrap();
    let (boxes, groups, wires) = (p.nodes.len(), p.groups.len(), p.wires.len());
    let inside_wires = p.wires.iter().filter(|w| p.leaves(outer).contains(&w.from) && p.leaves(outer).contains(&w.to)).count();
    let new = p.duplicate(&[outer], [40.0, 300.0]);
    assert_eq!(new.len(), 1);
    let copy = new[0];
    assert_eq!(p.nodes.len(), boxes + 3);
    assert_eq!(p.groups.len(), groups + 2);
    assert_eq!(p.wires.len(), wires + inside_wires);
    assert_eq!(p.leaves(copy).len(), 3);
    assert!(p.leaves(copy).iter().all(|l| !p.leaves(outer).contains(l)), "the copy shares no box");
    let text = luau_out::compile(&p, &lib, &names).unwrap();
    let r = luau_in::read(&text, &lib, &names, None).unwrap();
    assert!(r.exact && r.patch.groups.len() == p.groups.len(), "{:?}", r.notes);
}
