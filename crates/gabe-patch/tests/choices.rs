//! Inputs picked from a menu (`choices`), and the engine's *A character
//! meets it* box: a thing's own logic hearing it was tripped over
//! (Gabe Engine 2026-12-02, UX study direction C).

use std::path::Path;

use gabe_patch::{boxes, luau_in, luau_out, Library, Patch};

fn lib() -> Library {
    let l = Library::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../boxes"));
    assert!(l.problems.is_empty(), "{:?}", l.problems);
    l
}

#[test]
fn the_reaction_boxes_offer_their_words_as_a_menu_and_keep_them_when_written() {
    let lib = lib();
    for id in ["reaction", "reacted"] {
        let d = lib.get(id).unwrap_or_else(|| panic!("no box `{id}`"));
        let what = d.inputs.iter().find(|p| p.id == "what").unwrap();
        assert!(what.choices.iter().any(|c| c == &("tripped".to_string(), "tripped over it".to_string())), "{:?}", what.choices);
        // Written as a box file and read again: the same menu.
        let again = boxes::read_box(&boxes::write_box(d), "again.luau").unwrap();
        assert_eq!(again.inputs.iter().find(|p| p.id == "what").unwrap().choices, what.choices);
    }
    // A box with no choices has none; plain words work too.
    let src = r#"box = { name = "Pick", category = "Test", role = "action",
        inputs = { { id = "mood", kind = "text", value = "calm", choices = { "calm", { "angry", "very angry" } } }, { id = "n", kind = "number" } },
        code = [[gabe.log({in:mood})]] }"#;
    let d = boxes::read_box(src, "pick.luau").unwrap();
    let mood = d.inputs.iter().find(|p| p.id == "mood").unwrap();
    assert_eq!(mood.choices, vec![("calm".into(), "calm".into()), ("angry".into(), "very angry".into())]);
    assert!(d.inputs.iter().find(|p| p.id == "n").unwrap().choices.is_empty());
}

#[test]
fn a_character_meets_it_lives_in_on_reacted_and_reads_back() {
    let lib = lib();
    let mut p = Patch { name: "trunk".into(), owner: 1, ..Default::default() };
    let met = p.add(&lib, "reacted", [0.0, 0.0]);
    p.node_mut(met).unwrap().values.insert("what".into(), "tripped".into());
    let log = p.add(&lib, "log", [240.0, 0.0]);
    p.node_mut(log).unwrap().values.insert("text".into(), "ouch".into());
    p.connect(&lib, met, "started", log, "run").unwrap();
    let names = |_: u64| None;
    let code = luau_out::compile(&p, &lib, &names).unwrap();
    assert!(code.contains("function on_reacted(self, who, what, started)"), "{code}");
    let back = luau_in::read(&code, &lib, &names, Some(&p)).unwrap();
    assert!(back.exact && back.notes.is_empty(), "{:?}\n{code}", back.notes);
    assert_eq!(back.patch.node(met).unwrap().values.get("what").map(String::as_str), Some("tripped"));
}
