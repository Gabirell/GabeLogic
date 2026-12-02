//! Export Gabe Engine's Logic into GabeLogic (run from this folder:
//! `cargo run --release`). Gabe Engine is only read.
//!
//! Writes, relative to the GabeLogic repo:
//! - `boxes/engine/<id>.luau`: each of the engine's built-in boxes as a box
//!   file anyone can read and edit (the same `box = { ... }` table the engine
//!   reads from a project's `boxes/` folder, plus `id` and `func`).
//! - `imports/engine-cards/NN-<title>.json`: each Library card built as the
//!   engine builds it (on thing #1, set off by #2, aimed at #3), as the
//!   engine's own graph JSON, for GabeLogic's importer.
//!
//! One change is made on the way, measured in probes/luau-compat: Luau's
//! `math.atan` takes one argument, so *Turn to face* uses `math.atan2`.
use gabe_core::logic::{self, BoxDef, Kind, LogicGraph, Role};
use gabe_core::recipes;
use std::fs;

fn kind_word(k: Kind) -> &'static str {
    match k {
        Kind::Flow => "event",
        Kind::Number => "number",
        Kind::Text => "text",
        Kind::Flag => "bool",
        Kind::Thing => "thing",
    }
}

/// A Lua long string that is safe for any text.
fn long(text: &str) -> String {
    let mut eq = String::new();
    while text.contains(&format!("]{eq}]")) || text.ends_with(&format!("]{eq}")) {
        eq.push('=');
    }
    format!("[{eq}[\n{text}]{eq}]")
}

fn box_file(d: &BoxDef) -> String {
    let q = |s: &str| format!("{s:?}");
    let ports = |ps: &[logic::Port]| {
        ps.iter()
            .map(|p| {
                // A word picked from a list (which reaction): the menu too.
                let choices = logic::choices(&d.id, &p.id).map(|l| format!(", choices = {{ {} }}", l.iter().map(|(w, s)| format!("{{ {}, {} }}", q(w), q(s))).collect::<Vec<_>>().join(", "))).unwrap_or_default();
                format!("    {{ id = {}, label = {}, kind = {}, value = {}{choices} }},", q(&p.id), q(&p.label), q(kind_word(p.kind)), q(&p.value))
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (role, func) = match &d.role {
        Role::Event { func } => ("event", format!("  func = {},\n", q(func))),
        Role::Action => ("action", String::new()),
        Role::Value => ("value", String::new()),
    };
    let mut code = d.code.clone();
    if d.id == "face" {
        code = code.replace("math.atan(", "math.atan2(");
    }
    format!(
        "-- Gabe Engine's built-in box \"{}\" (crates/gabe-core/src/logic.rs), exported by tools/engine-export.\n\
         -- Edit freely: GabeLogic reads this file as the box.\n\
         box = {{\n  id = {},\n  name = {},\n  category = {},\n  role = \"{role}\",\n{func}  help = {},\n  inputs = {{\n{}\n  }},\n  outputs = {{\n{}\n  }},\n  code = {},\n}}\n",
        d.name, q(&d.id), q(&d.name), q(&d.category), q(&d.help), ports(&d.inputs), ports(&d.outputs), long(&code)
    )
}

fn main() {
    let root = std::path::Path::new("../..");
    let boxes = root.join("boxes/engine");
    let cards = root.join("imports/engine-cards");
    fs::create_dir_all(&boxes).unwrap();
    fs::create_dir_all(&cards).unwrap();
    let defs = logic::built_in();
    for d in &defs {
        fs::write(boxes.join(format!("{}.luau", d.id)), box_file(d)).unwrap();
    }
    let mut n = 0;
    for (i, c) in recipes::library().iter().enumerate() {
        let mut r = c.recipe.clone();
        if r.who.is_none() { r.who = Some(2); }
        if r.target.is_none() { r.target = Some(3); }
        let mut g = LogicGraph::default();
        match recipes::build(&r, 1, &mut g, &defs) {
            Ok(_) => {
                let j = serde_json::json!({ "group": c.group, "title": c.title, "help": c.help, "owner": 1, "who": 2, "target": 3, "graph": g });
                let name = c.title.replace(['/', ' '], "-").replace("--", "-");
                fs::write(cards.join(format!("{i:02}-{name}.json")), serde_json::to_string_pretty(&j).unwrap()).unwrap();
                n += 1;
            }
            Err(e) => eprintln!("card {}: {e}", c.title),
        }
    }
    println!("{} boxes, {n} cards written", defs.len());
}
