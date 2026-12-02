//! A patch written out as readable Luau.
//!
//! ```lua
//! -- Patch: Lamp
//! function update(self, dt)
//!     -- Every frame [1]
//!     -- Set property [2]
//!     local wave_3: number = math.sin(gabe.time() * 2)
//!     gabe.set_prop("#1" --[[Lamp]], "position", 0, wave_3, 0)
//! end
//! ```
//!
//! - Each event and action box starts with a marker comment: its name and
//!   its number, `-- Set property [2]`.
//! - Each value box is one `local` named after the box and its number, with
//!   its Luau type, just before the box that uses it. A value used in a
//!   chain under *Every frame* is worked out again every frame.
//! - Things are written by id with their name in a comment, so a renamed
//!   thing never breaks the patch.
//! - At the end, a `--[[ GabeLogic layout ]]` comment says where each box
//!   sits on the canvas. The code above it is the whole logic: delete the
//!   layout and the patch still reads back, with boxes laid out afresh.
//!
//! [`crate::luau_in`] reads this text back into the same patch.

use std::cell::RefCell;
use std::collections::BTreeSet;

use crate::boxes::{BoxDef, Library, Role, FUNCTIONS};
use crate::lex;
use crate::patch::{Node, Patch};
use crate::types::Type;

/// Turns a thing's id into its name now (for the comment beside it).
pub type Names<'a> = &'a dyn Fn(u64) -> Option<String>;

/// The deepest a chain may go before it counts as a circle.
const DEEPEST: usize = 64;

pub const LAYOUT_START: &str = "--[[ GabeLogic layout: where each box sits on the canvas (the code above is the whole logic)";
pub const WAITS_COMMENT: &str = "-- Waits come due, moves over time";
pub const WAITS_LINE: &str = "gabe.run_timers(self)";
pub const LOOSE_START: &str = "-- Not wired into anything yet:";
/// The kind written for a group (sub-patch) in the layout comment; no box
/// has it, so older readers skip the line.
pub const GROUP_KIND: &str = "group";
/// A comment frame's line in the layout comment: `@id frame x y {w, h, title, colour}`.
pub const FRAME_KIND: &str = "frame";

/// The `local` a value box is written as: `distance_to_3`.
pub fn local_name(def: &BoxDef, id: u64) -> String {
    format!("{}_{id}", lex::slug(&def.name))
}

/// The marker comment above an event or action box: its own title when it
/// was renamed, else the box's name.
pub fn marker(def: &BoxDef, node: &Node) -> String {
    format!("-- {} [{}]", node.shown_name(&def.name).replace('\n', " "), node.id)
}

/// Luau for a value typed into an input of type `ty`.
pub fn literal(ty: Type, text: &str, names: Names) -> Result<String, String> {
    let t = text.trim();
    Ok(match ty {
        Type::Number => {
            let n: f64 = t.parse().map_err(|_| format!("`{text}` is not a number"))?;
            // As typed when it is already a plain number (2, 0.5), so the
            // text keeps the person's own way of writing it.
            if t.parse::<f64>().is_ok() && !t.contains(['e', 'E', '+']) && !t.starts_with('.') && !t.ends_with('.') {
                t.trim_start_matches('+').to_string()
            } else {
                format!("{n}")
            }
        }
        Type::Bool => match t {
            "true" | "yes" | "1" | "on" => "true".into(),
            _ => "false".into(),
        },
        Type::Text => lex::write_string(text),
        Type::Thing => {
            if t.is_empty() {
                return Err("a thing input is empty: pick something from the stage".into());
            }
            if t == "self" || t == "this" {
                return Ok("(\"#\" .. self.id)".into());
            }
            // The character who met this thing (A character meets it), as
            // in Gabe Engine.
            if t == "met" {
                return Ok("(self.met_by or (\"#\" .. self.id))".into());
            }
            match t.strip_prefix('#').and_then(|n| n.parse::<u64>().ok()) {
                Some(id) => {
                    let name = names(id).ok_or(format!("the thing #{id} is not on the stage"))?;
                    format!("\"#{id}\" --[[{}]]", name.replace("]]", "] ]"))
                }
                None => lex::write_string(t),
            }
        }
        Type::Vector => {
            let v = numbers(t, 3)?;
            format!("{{ x = {}, y = {}, z = {} }}", v[0], v[1], v[2])
        }
        Type::Colour => {
            let v = numbers(t, 3)?;
            format!("{{ r = {}, g = {}, b = {} }}", v[0], v[1], v[2])
        }
        Type::Any => {
            if t.parse::<f64>().is_ok() || t == "true" || t == "false" || t == "nil" {
                t.to_string()
            } else {
                lex::write_string(text)
            }
        }
        Type::Event => String::new(),
        Type::List => {
            let items: Vec<String> = list_items(t).iter().map(|i| item_literal(i)).collect();
            if items.is_empty() {
                "{}".into()
            } else {
                format!("{{ {} }}", items.join(", "))
            }
        }
    })
}

/// A list as typed ("apple, pear, 3") → its items, trimmed (empty: none).
pub fn list_items(t: &str) -> Vec<String> {
    t.split(',').map(|i| i.trim().to_string()).filter(|i| !i.is_empty()).collect()
}

/// One item of a typed list: a number or true/false as it is, else text.
fn item_literal(i: &str) -> String {
    if i.parse::<f64>().is_ok() || i == "true" || i == "false" {
        i.to_string()
    } else {
        lex::write_string(i)
    }
}

/// "1, 2, 3" → three numbers as typed.
fn numbers(t: &str, n: usize) -> Result<Vec<String>, String> {
    let v: Vec<String> = t.split([',', ' ']).filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
    if v.len() != n || v.iter().any(|s| s.parse::<f64>().is_err()) {
        return Err(format!("`{t}` should be {n} numbers, like 0, 1, 0"));
    }
    Ok(v)
}

struct Ctx<'a> {
    p: &'a Patch,
    lib: &'a Library,
    names: Names<'a>,
    traced: bool,
    reached: RefCell<BTreeSet<u64>>,
}

impl Ctx<'_> {
    fn def(&self, n: &Node) -> Result<&BoxDef, String> {
        self.lib.get(&n.kind).ok_or(format!("box [{}] is a `{}`, which the box library does not have", n.id, n.kind))
    }

    /// An event or action box with what is wired into it and after it: its
    /// marker, the `local`s of the values it uses, its code.
    fn region(&self, n: &Node, depth: usize) -> Result<String, String> {
        let d = self.def(n)?;
        let mut pre = Vec::new();
        let mut done = BTreeSet::new();
        let body = self.fill(n, d, &mut pre, &mut done, depth)?;
        let mut lines = vec![marker(d, n)];
        lines.extend(pre);
        if !body.trim().is_empty() {
            lines.push(body);
        }
        Ok(lines.join("\n"))
    }

    fn fill(&self, n: &Node, d: &BoxDef, pre: &mut Vec<String>, done: &mut BTreeSet<u64>, depth: usize) -> Result<String, String> {
        if depth > DEEPEST {
            return Err("the wires go round in a circle".into());
        }
        self.reached.borrow_mut().insert(n.id);
        let mut code = d.code.replace("{id}", &n.id.to_string());
        for p in &d.inputs {
            let hole = format!("{{lua:{}}}", p.id);
            if code.contains(&hole) {
                code = code.replace(&hole, n.values.get(&p.id).unwrap_or(&p.value));
            }
        }
        for p in d.inputs.iter().filter(|p| p.ty != Type::Event) {
            let hole = format!("{{in:{}}}", p.id);
            if !code.contains(&hole) {
                continue;
            }
            let expr = match self.p.wire_into(n.id, &p.id) {
                Some(w) => {
                    let from = self.p.node(w.from).ok_or("a wire comes from a box that is gone")?;
                    let fd = self.def(from)?;
                    if fd.role != Role::Value {
                        return Err(format!("{}: only value boxes can feed an input", d.name));
                    }
                    let name = self.value_local(from, fd, pre, done, depth + 1)?;
                    if p.ty == Type::Text && matches!(fd.value_type(), Type::Number | Type::Bool) {
                        format!("tostring({name})")
                    } else {
                        name
                    }
                }
                None => literal(p.ty, n.values.get(&p.id).unwrap_or(&p.value), self.names).map_err(|e| format!("{} [{}]: {e}", d.name, n.id))?,
            };
            code = code.replace(&hole, &expr);
        }
        for p in d.outputs.iter().filter(|p| p.ty == Type::Event) {
            let hole = format!("{{out:{}}}", p.id);
            let mut next: Vec<&Node> = self.p.wires.iter().filter(|w| w.from == n.id && w.output == p.id).filter_map(|w| self.p.node(w.to)).collect();
            next.sort_by(|a, b| a.pos[1].total_cmp(&b.pos[1]).then(a.pos[0].total_cmp(&b.pos[0])));
            let mut parts = Vec::new();
            for m in next {
                parts.push(self.region(m, depth + 1)?);
            }
            if self.traced && d.is_event() && !parts.is_empty() {
                parts.insert(0, format!("gabe._ran(self, {})", n.id));
            }
            code = code.replace(&hole, &parts.join("\n"));
        }
        if self.traced && d.role == Role::Action {
            code = format!("gabe._ran(self, {})\n{code}", n.id);
        }
        Ok(code.lines().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n"))
    }

    /// Write a value box's `local` (once per box using it) and give its name.
    fn value_local(&self, n: &Node, d: &BoxDef, pre: &mut Vec<String>, done: &mut BTreeSet<u64>, depth: usize) -> Result<String, String> {
        let name = local_name(d, n.id);
        if done.contains(&n.id) {
            return Ok(name);
        }
        let expr = self.fill(n, d, pre, done, depth)?;
        let expr = if self.traced { format!("gabe._w(self, {}, {expr})", n.id) } else { expr };
        pre.push(format!("local {name}: {} = {expr}", d.value_type().luau()));
        done.insert(n.id);
        Ok(name)
    }
}

/// The patch as Luau, with its layout comment: what the code panel shows and
/// what is saved.
pub fn compile(p: &Patch, lib: &Library, names: Names) -> Result<String, String> {
    write(p, lib, names, false)
}

/// The same for running in the editor: each box notes when it runs
/// (`gabe._ran`) and each value box what it gave (`gabe._w`), so the canvas
/// can light boxes up and show values on the wires.
pub fn compile_traced(p: &Patch, lib: &Library, names: Names) -> Result<String, String> {
    write(p, lib, names, true)
}

fn write(p: &Patch, lib: &Library, names: Names, traced: bool) -> Result<String, String> {
    let ctx = Ctx { p, lib, names, traced, reached: RefCell::new(BTreeSet::new()) };
    let mut bodies: Vec<(&str, Vec<String>)> = FUNCTIONS.iter().map(|(f, _)| (*f, Vec::new())).collect();
    for n in p.events(lib) {
        let d = ctx.def(n)?;
        let Role::Event { func } = &d.role else { continue };
        let slot = bodies.iter_mut().find(|(f, _)| f == func).ok_or(format!("`{}` lives in `{func}`, which is not one of the script's functions", d.name))?;
        slot.1.push(ctx.region(n, 0)?);
    }
    let waits = bodies.iter().flat_map(|(_, b)| b).any(|b| ["gabe.after(", "gabe.move_over(", "gabe.turn_over("].iter().any(|f| b.contains(f)));
    if waits {
        if let Some((_, b)) = bodies.iter_mut().find(|(f, _)| *f == "update") {
            b.insert(0, format!("{WAITS_COMMENT}\n{WAITS_LINE}"));
        }
    }
    let mut out = format!("-- Patch: {}\n", if p.name.is_empty() { "untitled" } else { &p.name });
    if !traced {
        out.push_str("-- Made with GabeLogic. Change the boxes or this text: each one changes the other.\n");
    }
    for (func, parts) in &bodies {
        if parts.is_empty() {
            continue;
        }
        let params = FUNCTIONS.iter().find(|(f, _)| f == func).map(|(_, p)| *p).unwrap_or("self");
        out.push_str(&format!("\nfunction {func}({params})\n{}\nend\n", parts.join("\n\n")));
    }
    let reached = ctx.reached.borrow();
    let loose: Vec<&Node> = p.nodes.iter().filter(|n| !reached.contains(&n.id)).collect();
    if !traced {
        if !loose.is_empty() {
            let list: Vec<String> = loose.iter().map(|n| format!("{} [{}]", n.shown_name(lib.get(&n.kind).map(|d| d.name.as_str()).unwrap_or(&n.kind)), n.id)).collect();
            out.push_str(&format!("\n{LOOSE_START} {}\n", list.join(", ")));
        }
        out.push_str(&format!("\n{LAYOUT_START}\n"));
        let mut nodes: Vec<&Node> = p.nodes.iter().collect();
        nodes.sort_by_key(|n| n.id);
        for n in nodes {
            let mut line = format!("@{} {} {} {}", n.id, n.kind, num(n.pos[0]), num(n.pos[1]));
            // What the code does not say: a loose box's typed values, an
            // icon, a note, the title of a value box (it has no marker).
            let mut extra = serde_json::Map::new();
            if !reached.contains(&n.id) && !n.values.is_empty() {
                extra.insert("values".into(), serde_json::to_value(&n.values).unwrap_or_default());
            }
            let is_value = lib.get(&n.kind).is_some_and(|d| d.role == Role::Value);
            if let (true, Some(t)) = (is_value || !reached.contains(&n.id), &n.title) {
                extra.insert("title".into(), t.clone().into());
            }
            if let Some(i) = &n.icon {
                extra.insert("icon".into(), i.clone().into());
            }
            if let Some(t) = &n.note {
                extra.insert("note".into(), t.clone().into());
            }
            if !extra.is_empty() {
                line.push(' ');
                line.push_str(&serde_json::Value::Object(extra).to_string().replace("]]", "] ]"));
            }
            out.push_str(&line);
            out.push('\n');
        }
        // Groups (sub-patches): `@id group x y {name, members, icon, note}`.
        let mut groups: Vec<&crate::patch::Group> = p.groups.iter().collect();
        groups.sort_by_key(|g| g.id);
        for g in groups {
            let mut extra = serde_json::Map::new();
            extra.insert("name".into(), g.name.clone().into());
            extra.insert("members".into(), serde_json::to_value(&g.members).unwrap_or_default());
            if let Some(i) = &g.icon {
                extra.insert("icon".into(), i.clone().into());
            }
            if let Some(t) = &g.note {
                extra.insert("note".into(), t.clone().into());
            }
            out.push_str(&format!("@{} {GROUP_KIND} {} {} {}\n", g.id, num(g.pos[0]), num(g.pos[1]), serde_json::Value::Object(extra).to_string().replace("]]", "] ]")));
        }
        // Comment frames: `@id frame x y {w, h, title, colour}`.
        let mut frames: Vec<&crate::patch::Frame> = p.frames.iter().collect();
        frames.sort_by_key(|f| f.id);
        for f in frames {
            let extra = serde_json::json!({"w": num(f.size[0]), "h": num(f.size[1]), "title": f.title, "colour": f.colour});
            out.push_str(&format!("@{} {FRAME_KIND} {} {} {}\n", f.id, num(f.pos[0]), num(f.pos[1]), extra.to_string().replace("]]", "] ]")));
        }
        out.push_str("]]\n");
    }
    Ok(lex::indent(&out, 0))
}

fn num(x: f32) -> String {
    let r = (x * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{}", r as i64)
    } else {
        format!("{r}")
    }
}
