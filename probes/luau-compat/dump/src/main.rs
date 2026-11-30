//! Part 1 of the Luau compatibility probe (see ../README.md).
//!
//! Uses Gabe Engine's own `gabe-core` (Lua 5.4 build) to write out every
//! piece of Lua the engine runs or makes, so part 2 can load it under Luau:
//! - the `gabe.*` prelude from scripting.rs,
//! - the compiled Lua of every Library card (recipes.rs),
//! - every built-in box alone, with its default values (logic.rs).
use gabe_core::logic::{self, LogicGraph, Role};
use gabe_core::recipes;
use std::fs;

fn main() {
    let out = std::path::Path::new("../out");
    let _ = fs::remove_dir_all(out);
    fs::create_dir_all(out.join("cards")).unwrap();
    fs::create_dir_all(out.join("boxes")).unwrap();

    // The prelude: the one r#"..."# block loaded after the gabe table is made.
    let src = fs::read_to_string("../../../../GabEngine/crates/gabe-core/src/scripting.rs").unwrap();
    let start = src.find("lua.load(\n            r#\"").expect("prelude start") + "lua.load(\n            r#\"".len();
    let end = start + src[start..].find("\"#").expect("prelude end");
    fs::write(out.join("prelude.lua"), &src[start..end]).unwrap();

    let defs = logic::built_in();
    let thing = |id: u64| Some(format!("Thing {id}"));
    let (mut cards, mut card_err) = (0, 0);
    for (i, c) in recipes::library().iter().enumerate() {
        let mut r = c.recipe.clone();
        if r.who.is_none() { r.who = Some(2); }
        if r.target.is_none() { r.target = Some(3); }
        let mut g = LogicGraph::default();
        match recipes::build(&r, 1, &mut g, &defs).and_then(|_| logic::compile(&g, &defs, &thing)) {
            Ok(lua) => { fs::write(out.join(format!("cards/{i:02}-{}.lua", c.title.replace(['/', ' '], "_"))), lua).unwrap(); cards += 1 }
            Err(e) => { eprintln!("card {}: {e}", c.title); card_err += 1 }
        }
    }
    let (mut boxes, mut box_err) = (0, 0);
    let on_start = defs.iter().find(|d| d.id == "on_start").unwrap().clone();
    let log = defs.iter().find(|d| d.id == "log").cloned();
    for d in &defs {
        let mut g = LogicGraph::default();
        let n = g.add(d, [0.0, 0.0]);
        // Empty thing inputs would refuse to compile: point them at a thing.
        for p in d.inputs.iter().filter(|p| p.kind == logic::Kind::Thing) {
            g.nodes.last_mut().unwrap().values.entry(p.id.clone()).and_modify(|v| if v.is_empty() { *v = "#7".into() });
        }
        let r = match &d.role {
            Role::Event { .. } => logic::compile(&g, &defs, &thing),
            Role::Action => { let s = g.add(&on_start, [0.0, -100.0]); g.connect(&defs, s, "then", n, "run").and_then(|_| logic::compile(&g, &defs, &thing)) }
            Role::Value => match &log {
                Some(l) => { let s = g.add(&on_start, [0.0, -100.0]); let w = g.add(l, [0.0, 100.0]); 
                    let inp = l.inputs.iter().find(|p| Some(p.kind) == d.outputs.first().map(|o| o.kind)).map(|p| p.id.clone());
                    let _ = g.connect(&defs, s, "then", w, "run");
                    match inp { Some(i) => { let _ = g.connect(&defs, n, &d.outputs[0].id, w, &i); } None => {} }
                    logic::box_lua(&g, &defs, n, &thing).map(|e| format!("function start(self)\n    gabe.log(\"value:\", ({e}))\nend\n")) }
                None => logic::box_lua(&g, &defs, n, &thing).map(|e| format!("function start(self)\n    gabe.log(\"value:\", ({e}))\nend\n")),
            },
        };
        match r { Ok(lua) => { fs::write(out.join(format!("boxes/{}.lua", d.id)), lua).unwrap(); boxes += 1 } Err(e) => { eprintln!("box {}: {e}", d.id); box_err += 1 } }
    }
    println!("prelude: {} bytes; cards: {cards} written, {card_err} failed; boxes: {boxes} written, {box_err} failed", end - start);
}
