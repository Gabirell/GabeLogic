//! GabeLogic 1.2's boxes do what their help says, run live: timers and
//! sequences, remembering, lists, weighted random picks, and the mouse and
//! gamepad (the same `gabe.*` as Gabe Engine's).

use std::collections::HashSet;
use std::path::Path;

use gabe_patch::{luau_out, Library, Patch, Stage, Thing};
use gabe_patch_run::{GameInput, Runner};

fn lib() -> Library {
    Library::load(&Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join("boxes"))
}

fn stage() -> Stage {
    let mut s = Stage::default();
    for (id, name) in [(1, "Me"), (2, "Player"), (3, "Lamp")] {
        s.things.push(Thing::new(id, name, [id as f32 * 2.0, 0.5, 0.0]));
    }
    s.things[1].player = true;
    s
}

/// A patch on thing 1, built box by box.
struct Build<'a> {
    lib: &'a Library,
    p: Patch,
}

impl<'a> Build<'a> {
    fn new(lib: &'a Library) -> Self {
        Build { lib, p: Patch { name: "test".into(), owner: 1, ..Default::default() } }
    }
    fn add(&mut self, kind: &str, values: &[(&str, &str)]) -> u64 {
        let n = self.p.nodes.len() as f32;
        let id = self.p.add(self.lib, kind, [n * 200.0, 0.0]);
        assert!(self.p.node(id).is_some(), "no box `{kind}`");
        for (k, v) in values {
            self.p.node_mut(id).unwrap().values.insert(k.to_string(), v.to_string());
        }
        id
    }
    fn wire(&mut self, from: u64, out: &str, to: u64, inp: &str) {
        self.p.connect(self.lib, from, out, to, inp).unwrap_or_else(|e| panic!("{from}.{out} → {to}.{inp}: {e}"));
    }
    /// The Luau, run for so many seconds (60 frames a second), keys held
    /// by frame.
    fn run(&self, secs: f64, keys: impl Fn(usize) -> Vec<&'static str>) -> Runner {
        let st = stage();
        let names = |id: u64| st.name_of(id);
        let code = luau_out::compile(&self.p, self.lib, &names).unwrap();
        // Wired as it is, it reads back as the same boxes.
        let back = gabe_patch::luau_in::read(&code, self.lib, &names, Some(&self.p)).unwrap();
        assert!(back.exact && back.notes.is_empty() && back.patch.nodes.len() == self.p.nodes.len(), "reads back differently: {:?}\n{code}", back.notes);
        let mut r = Runner::new(st.clone()).unwrap();
        r.set_patch(1, &code).unwrap_or_else(|e| panic!("{e}\n{code}"));
        for f in 0..(secs * 60.0).round() as usize {
            let k: HashSet<String> = keys(f).into_iter().map(String::from).collect();
            r.step(1.0 / 60.0, &k);
        }
        assert!(r.errors.is_empty(), "{:?}\n{code}", r.errors);
        r
    }
}

fn lines(r: &Runner, word: &str) -> usize {
    r.console.iter().filter(|l| l.trim() == word).count()
}

fn none(_: usize) -> Vec<&'static str> {
    vec![]
}

#[test]
fn one_after_another_waits_between_its_three() {
    let lib = lib();
    let mut b = Build::new(&lib);
    let s = b.add("on_start", &[]);
    let q = b.add("sequence", &[("wait1", "0.5"), ("wait2", "1")]);
    b.wire(s, "then", q, "run");
    for (out, word) in [("first", "a"), ("second", "b"), ("third", "c")] {
        let l = b.add("log", &[("text", word)]);
        b.wire(q, out, l, "run");
    }
    let at = |secs| {
        let r = b.run(secs, none);
        (lines(&r, "a"), lines(&r, "b"), lines(&r, "c"))
    };
    assert_eq!(at(0.3), (1, 0, 0));
    assert_eq!(at(1.0), (1, 1, 0));
    assert_eq!(at(1.7), (1, 1, 1));
}

#[test]
fn not_too_often_once_after_and_again_and_again() {
    let lib = lib();
    let mut b = Build::new(&lib);
    let e = b.add("every_frame", &[]);
    let cd = b.add("cooldown", &[("secs", "1")]);
    let tick = b.add("log", &[("text", "tick")]);
    b.wire(e, "then", cd, "run");
    b.wire(cd, "then", tick, "run");
    let late = b.add("after_seconds", &[("secs", "1")]);
    let l = b.add("log", &[("text", "late")]);
    b.wire(late, "then", l, "run");
    let s = b.add("on_start", &[]);
    let rep = b.add("again_and_again", &[("times", "3"), ("every", "0.5")]);
    let beep = b.add("log", &[("text", "beep")]);
    b.wire(s, "then", rep, "run");
    b.wire(rep, "then", beep, "run");
    let r = b.run(0.9, none);
    assert_eq!((lines(&r, "tick"), lines(&r, "late"), lines(&r, "beep")), (1, 0, 2));
    let r = b.run(2.5, none);
    // Ticks at 0, 1 and 2 s; late once; three beeps and no more.
    assert_eq!((lines(&r, "tick"), lines(&r, "late"), lines(&r, "beep")), (3, 1, 3));
}

#[test]
fn each_time_the_other_switches_on_off_on() {
    let lib = lib();
    let mut b = Build::new(&lib);
    let k = b.add("key_pressed", &[("key", "E")]);
    let t = b.add("toggle", &[]);
    let on = b.add("log", &[("text", "on")]);
    let off = b.add("log", &[("text", "off")]);
    b.wire(k, "then", t, "run");
    b.wire(t, "first", on, "run");
    b.wire(t, "second", off, "run");
    // E pressed three times.
    let r = b.run(2.0, |f| if f % 30 < 3 && f < 90 { vec!["E"] } else { vec![] });
    let said: Vec<&str> = r.console.iter().map(|l| l.trim()).filter(|l| *l == "on" || *l == "off").collect();
    assert_eq!(said, ["on", "off", "on"]);
}

#[test]
fn remembering_counting_and_lists_go_round() {
    let lib = lib();
    let mut b = Build::new(&lib);
    // Every second: count up, then say the item of the list at the count.
    let e = b.add("every_frame", &[]);
    let cd = b.add("cooldown", &[("secs", "1")]);
    let up = b.add("count_up", &[("name", "i")]);
    let say = b.add("log", &[]);
    let item = b.add("list_item", &[("list", "red, green, blue")]);
    let got = b.add("remembered", &[("name", "i"), ("default", "0")]);
    b.wire(e, "then", cd, "run");
    b.wire(cd, "then", up, "run");
    b.wire(up, "then", say, "run");
    b.wire(got, "value", item, "n");
    b.wire(item, "value", say, "text");
    let r = b.run(3.5, none);
    let said: Vec<&str> = r.console.iter().map(|l| l.trim()).collect();
    // Counts 1, 2, 3, 4: past the end it starts again.
    assert_eq!(said, ["red", "green", "blue", "red"], "{:?}", r.console);
}

#[test]
fn a_remembered_list_grows_and_is_searched() {
    let lib = lib();
    let mut b = Build::new(&lib);
    let s = b.add("on_start", &[]);
    let a1 = b.add("add_to_list", &[("name", "bag"), ("value", "coin")]);
    let a2 = b.add("add_to_list", &[("name", "bag"), ("value", "key")]);
    let say_has = b.add("log", &[]);
    let say_size = b.add("log", &[]);
    let bag1 = b.add("remembered", &[("name", "bag"), ("default", "")]);
    let bag2 = b.add("remembered", &[("name", "bag"), ("default", "")]);
    let has = b.add("list_has", &[("value", "key")]);
    let size = b.add("list_size", &[]);
    b.wire(s, "then", a1, "run");
    b.wire(a1, "then", a2, "run");
    b.wire(a2, "then", say_has, "run");
    b.wire(say_has, "then", say_size, "run");
    b.wire(bag1, "value", has, "list");
    b.wire(has, "value", say_has, "text");
    b.wire(bag2, "value", size, "list");
    b.wire(size, "value", say_size, "text");
    let r = b.run(0.2, none);
    let said: Vec<&str> = r.console.iter().map(|l| l.trim()).collect();
    assert_eq!(said, ["true", "2"], "{:?}", r.console);
}

#[test]
fn random_pick_follows_its_weights() {
    let lib = lib();
    let count = |w: [&str; 3]| {
        let mut b = Build::new(&lib);
        let e = b.add("every_frame", &[]);
        let p = b.add("random_pick", &[("wa", w[0]), ("wb", w[1]), ("wc", w[2])]);
        b.wire(e, "then", p, "run");
        for (out, word) in [("a", "A"), ("b", "B"), ("c", "C")] {
            let l = b.add("log", &[("text", word)]);
            b.wire(p, out, l, "run");
        }
        let r = b.run(5.0, none);
        [lines(&r, "A"), lines(&r, "B"), lines(&r, "C")]
    };
    assert_eq!(count(["1", "0", "0"]), [300, 0, 0]);
    assert_eq!(count(["0", "0", "1"]), [0, 0, 300]);
    // 3 : 1 : 0 over 300 picks (the console keeps 500 lines): about 225
    // and 75.
    let [a, b, c] = count(["3", "1", "0"]);
    assert!(c == 0 && (190..=260).contains(&a) && a + b == 300, "{a} {b} {c}");
}

#[test]
fn the_mouse_clicks_things_and_the_stick_is_read() {
    let lib = lib();
    let mut b = Build::new(&lib);
    let c = b.add("clicked", &[]);
    let l = b.add("log", &[("text", "clicked")]);
    b.wire(c, "then", l, "run");
    let e = b.add("every_frame", &[]);
    let i = b.add("if", &[]);
    let more = b.add("more", &[("b", "0.5")]);
    let stick = b.add("pad_stick", &[("axis", "right y")]);
    let l2 = b.add("log", &[("text", "up")]);
    b.wire(e, "then", i, "run");
    b.wire(stick, "value", more, "a");
    b.wire(more, "value", i, "condition");
    b.wire(i, "yes", l2, "run");
    let st = stage();
    let names = |id: u64| st.name_of(id);
    let code = luau_out::compile(&b.p, &lib, &names).unwrap();
    let back = gabe_patch::luau_in::read(&code, &lib, &names, Some(&b.p)).unwrap();
    assert!(back.exact && back.notes.is_empty(), "{:?}\n{code}", back.notes);
    let mut r = Runner::new(st.clone()).unwrap();
    r.set_patch(1, &code).unwrap();
    let click: HashSet<String> = ["MouseLeft".to_string()].into_iter().collect();
    let free = HashSet::new();
    // Pointing at the Lamp and clicking: not this thing.
    r.set_input(GameInput { mouse_over: true, mouse_thing: Some(3), ..Default::default() });
    for _ in 0..10 {
        r.step(1.0 / 60.0, &click);
    }
    // Still held, moved onto itself: no new click. Let go and click (held
    // a while: once), let go, click again.
    r.set_input(GameInput { mouse_over: true, mouse_thing: Some(1), pad: [0.0, 0.0, 0.0, 0.9, 0.0, 0.0], ..Default::default() });
    for keys in [&click, &free, &click, &free, &click] {
        for _ in 0..10 {
            r.step(1.0 / 60.0, keys);
        }
    }
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert_eq!(lines(&r, "clicked"), 2, "{:?}", r.console);
    assert_eq!(lines(&r, "up"), 50);
}
