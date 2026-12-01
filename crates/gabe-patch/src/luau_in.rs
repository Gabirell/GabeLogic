//! Luau text read back into a patch (BlockMirror's way: the code and the
//! boxes are two views of one thing).
//!
//! It reads what [`crate::luau_out`] writes, and hand edits to it:
//!
//! - each `-- Name [12]` marker starts a box; its code is matched against
//!   that box's template, and what fills each hole becomes a typed value,
//!   a wire (a `local` of a value box) or the boxes after it;
//! - each `local name_12: type = ...` line is a value box;
//! - a changed number, text or thing in the code changes that box's value;
//!   a new `local` or marker makes a new box; deleting a box's lines deletes it;
//! - anything that matches no box (code written by hand) becomes a
//!   **Luau code** box holding that text, in its place in the chain, so
//!   nothing is ever lost;
//! - the layout comment at the end puts boxes back where they were; boxes
//!   new in the text are placed beside the box they follow.
//!
//! Lines in a row after an event or an action read as a chain (A then B
//! then C), unless the patch before the edit had them side by side under
//! one output; both give the same code.

use std::collections::{BTreeMap, HashMap, VecDeque};

use crate::boxes::{BoxDef, Library, Role};
use crate::lex;
use crate::luau_out::{self, Names, LAYOUT_START, LOOSE_START, WAITS_COMMENT, WAITS_LINE};
use crate::patch::Patch;
use crate::types::Type;

/// What reading gave.
#[derive(Clone, Debug)]
pub struct Read {
    pub patch: Patch,
    /// Plain notes on what was not read as boxes, or was guessed.
    pub notes: Vec<String>,
    /// Whether the patch writes out exactly this code again (spacing and
    /// comments aside).
    pub exact: bool,
}

/// The box that holds code written by hand (Gabe Engine's *Lua code*).
pub const CODE_BOX: &str = "lua";
/// The value box that holds an expression written by hand.
pub const CODE_VALUE: &str = "luau_value";

struct LayoutEntry {
    kind: String,
    pos: [f32; 2],
    values: Option<BTreeMap<String, String>>,
    title: Option<String>,
    icon: Option<String>,
    note: Option<String>,
    /// A group's: its name and boxes.
    name: Option<String>,
    members: Option<Vec<u64>>,
    /// A frame's: its size and colour (its title is `title`).
    size: Option<[f32; 2]>,
    colour: Option<[u8; 3]>,
}

enum Item {
    Region { name: String, id: u64, lines: Vec<String> },
    Loose(Vec<String>),
}

struct Reader<'a> {
    lib: &'a Library,
    prev: Option<&'a Patch>,
    layout: BTreeMap<u64, LayoutEntry>,
    patch: Patch,
    locals: HashMap<String, u64>,
    notes: Vec<String>,
    /// How many boxes have been placed after each box (for laying out new ones).
    placed: HashMap<u64, usize>,
}

/// Read Luau text into a patch. `prev` is the patch before the edit (it
/// keeps chains and side-by-side boxes as they were); `names` names things
/// for the exactness check.
pub fn read(text: &str, lib: &Library, names: Names, prev: Option<&Patch>) -> Result<Read, String> {
    let mut layout = BTreeMap::new();
    let mut code: Vec<String> = Vec::new();
    let mut in_layout = false;
    let mut name = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if in_layout {
            if line.starts_with("]]") {
                in_layout = false;
            } else if let Some(rest) = line.strip_prefix('@') {
                let mut parts = rest.splitn(5, ' ');
                let id = parts.next().and_then(|s| s.parse::<u64>().ok());
                let kind = parts.next().map(str::to_string);
                let x = parts.next().and_then(|s| s.parse::<f32>().ok());
                let y = parts.next().and_then(|s| s.parse::<f32>().ok());
                let extra: serde_json::Value = parts.next().and_then(|s| serde_json::from_str(&s.replace("] ]", "]]")).ok()).unwrap_or_default();
                let text = |k: &str| extra.get(k).and_then(|v| v.as_str()).map(str::to_string);
                let values = extra.get("values").and_then(|v| serde_json::from_value(v.clone()).ok());
                if let (Some(id), Some(kind), Some(x), Some(y)) = (id, kind, x, y) {
                    let members = extra.get("members").and_then(|v| serde_json::from_value(v.clone()).ok());
                    let num = |k: &str| extra.get(k).and_then(|v| v.as_str().and_then(|s| s.parse::<f32>().ok()).or_else(|| v.as_f64().map(|f| f as f32)));
                    let size = num("w").zip(num("h")).map(|(w, h)| [w, h]);
                    let colour = extra.get("colour").and_then(|v| serde_json::from_value(v.clone()).ok());
                    layout.insert(id, LayoutEntry { kind, pos: [x, y], values, title: text("title"), icon: text("icon"), note: text("note"), name: text("name"), members, size, colour });
                }
            }
            continue;
        }
        if line.starts_with("--[[ GabeLogic layout") || line.starts_with(&LAYOUT_START[..20]) && line.contains("layout") {
            in_layout = true;
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if let Some(n) = line.strip_prefix("-- Patch:") {
            if name.is_empty() {
                name = n.trim().to_string();
            }
            continue;
        }
        code.push(line.to_string());
    }
    let mut r = Reader { lib, prev, layout, patch: Patch { name, owner: prev.map(|p| p.owner).unwrap_or(0), ..Default::default() }, locals: HashMap::new(), notes: Vec::new(), placed: HashMap::new() };
    r.top(&code)?;
    // Loose boxes (wired into nothing) live only in the layout: bring them back.
    let ids: Vec<u64> = r.layout.keys().copied().collect();
    for id in ids {
        if r.patch.node(id).is_none() {
            let e = &r.layout[&id];
            if (e.values.is_some() || r.loose_listed(text, id)) && r.lib.get(&e.kind).is_some() {
                let (kind, vals) = (e.kind.clone(), e.values.clone());
                r.add(&kind, id, None, false);
                if let Some(v) = vals {
                    r.patch.node_mut(id).unwrap().values = v;
                }
            }
        }
    }
    // Groups (sub-patches), from the layout: their boxes that are still
    // here; a group left with fewer than two goes.
    // A group's members are boxes or other groups (a group inside a group).
    let group_ids: Vec<u64> = r.layout.iter().filter(|(_, e)| e.kind == luau_out::GROUP_KIND).map(|(id, _)| *id).collect();
    let mut taken: Vec<u64> = Vec::new();
    for (id, e) in &r.layout {
        if e.kind != luau_out::GROUP_KIND {
            continue;
        }
        let members: Vec<u64> = e.members.clone().unwrap_or_default().into_iter().filter(|m| (r.patch.node(*m).is_some() || group_ids.contains(m)) && m != id && !taken.contains(m)).collect();
        taken.extend(members.iter().copied());
        r.patch.groups.push(crate::patch::Group { id: *id, name: e.name.clone().unwrap_or_else(|| "Group".into()), pos: e.pos, members, icon: e.icon.clone(), note: e.note.clone() });
        r.patch.next_id = r.patch.next_id.max(*id);
    }
    // A group left with fewer than two goes (its one member stays).
    while let Some(g) = r.patch.groups.iter().find(|g| g.members.iter().filter(|m| r.patch.node(**m).is_some() || r.patch.group(**m).is_some()).count() < 2).map(|g| g.id) {
        r.patch.take_apart(g);
    }
    // Comment frames, from the layout.
    for (id, e) in &r.layout {
        if e.kind == luau_out::FRAME_KIND {
            r.patch.frames.push(crate::patch::Frame { id: *id, title: e.title.clone().unwrap_or_default(), pos: e.pos, size: e.size.unwrap_or([320.0, 200.0]), colour: e.colour.unwrap_or([90, 140, 230]) });
            r.patch.next_id = r.patch.next_id.max(*id);
        }
    }
    let again = luau_out::compile(&r.patch, lib, names).unwrap_or_default();
    let exact = bare(&again) == bare(text);
    Ok(Read { patch: r.patch, notes: r.notes, exact })
}

/// Code with comments and spacing taken out, for comparing.
fn bare(s: &str) -> String {
    let mut out = String::new();
    let mut in_layout = false;
    for l in s.lines() {
        let l = l.trim();
        if l.starts_with("--[[ GabeLogic layout") {
            in_layout = true;
        }
        if in_layout {
            if l.starts_with("]]") {
                in_layout = false;
            }
            continue;
        }
        let c = lex::code_only(l);
        // code_only blanks strings; keep them for the comparison instead.
        let keep = if c.contains("\"\"") { strip_comment(l) } else { c };
        out.extend(keep.chars().filter(|c| !c.is_whitespace()));
    }
    out
}

fn strip_comment(l: &str) -> String {
    let mut s = l.to_string();
    while let Some(a) = s.find("--[[") {
        match s[a..].find("]]") {
            Some(b) => s.replace_range(a..a + b + 2, ""),
            None => break,
        }
    }
    // A `--` outside strings ends the line.
    let mut in_str: Option<char> = None;
    let cs: Vec<char> = s.chars().collect();
    for i in 0..cs.len() {
        match in_str {
            Some(q) if cs[i] == q && (i == 0 || cs[i - 1] != '\\') => in_str = None,
            Some(_) => {}
            None if cs[i] == '"' || cs[i] == '\'' => in_str = Some(cs[i]),
            None if cs[i] == '-' && i + 1 < cs.len() && cs[i + 1] == '-' => return cs[..i].iter().collect(),
            None => {}
        }
    }
    s
}

/// `-- Gets near [3]` → ("Gets near", 3).
fn marker(line: &str) -> Option<(String, u64)> {
    let l = line.trim();
    if !l.starts_with("--") || l.starts_with("--[[") || !l.ends_with(']') {
        return None;
    }
    let open = l.rfind('[')?;
    let id: u64 = l[open + 1..l.len() - 1].trim().parse().ok()?;
    let name = l[2..open].trim();
    if name.is_empty() {
        return None;
    }
    Some((name.to_string(), id))
}

/// `local name_3: number = expr` → ("name_3", expr).
fn local_line(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("local ")?;
    let eq = rest.find('=')?;
    if rest[eq + 1..].starts_with('=') {
        return None;
    }
    let left = rest[..eq].trim();
    let name = left.split(':').next()?.trim();
    if !lex::is_name(name) {
        return None;
    }
    Some((name.to_string(), rest[eq + 1..].trim().to_string()))
}

/// The pieces of a box's code: text, and holes.
#[derive(Clone, Debug, PartialEq)]
enum Piece {
    Lit(String),
    In(String),
    Out(String),
    Lua(String),
}

fn pieces(template: &str) -> Vec<Piece> {
    let mut v = Vec::new();
    let mut rest = template;
    while let Some(a) = rest.find('{') {
        let after = &rest[a + 1..];
        let hole = ["in:", "out:", "lua:"].iter().find(|p| after.starts_with(**p)).copied();
        let close = after.find('}');
        match (hole, close) {
            (Some(h), Some(c)) if after[h.len()..c].chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') => {
                if a > 0 {
                    v.push(Piece::Lit(rest[..a].to_string()));
                }
                let name = after[h.len()..c].to_string();
                v.push(match h {
                    "in:" => Piece::In(name),
                    "out:" => Piece::Out(name),
                    _ => Piece::Lua(name),
                });
                rest = &after[c + 1..];
            }
            _ => {
                v.push(Piece::Lit(rest[..a + 1].to_string()));
                rest = &rest[a + 1..];
            }
        }
    }
    if !rest.is_empty() {
        v.push(Piece::Lit(rest.to_string()));
    }
    // Join neighbouring text pieces.
    let mut out: Vec<Piece> = Vec::new();
    for p in v {
        if let (Some(Piece::Lit(a)), Piece::Lit(b)) = (out.last_mut(), &p) {
            a.push_str(b);
            continue;
        }
        out.push(p);
    }
    out
}

fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Match a box's code (holes and all) against text. Gives what fills each
/// hole, or nothing when the text is not that box.
fn match_template(template: &str, text: &str) -> Option<Vec<(Piece, String)>> {
    let ps = pieces(&lex::normalize(template));
    let t: Vec<char> = lex::normalize(text).chars().collect();
    let mut caps = Vec::new();
    let mut budget = 200_000usize;
    if go(&ps, 0, &t, 0, &mut caps, &mut budget) {
        Some(caps)
    } else {
        None
    }
}

fn skip_ws(t: &[char], mut i: usize) -> usize {
    while i < t.len() && t[i].is_whitespace() {
        i += 1;
    }
    i
}

fn lit(l: &str, t: &[char], mut ti: usize) -> Option<usize> {
    let mut prev: Option<char> = None;
    for c in l.chars() {
        if c.is_whitespace() {
            ti = skip_ws(t, ti);
            prev = Some(' ');
            continue;
        }
        // Spaces may be added anywhere except inside a word.
        if !(prev.is_some_and(word) && word(c)) {
            ti = skip_ws(t, ti);
        }
        if ti >= t.len() || t[ti] != c {
            return None;
        }
        ti += 1;
        prev = Some(c);
    }
    Some(ti)
}

fn go(ps: &[Piece], pi: usize, t: &[char], ti: usize, caps: &mut Vec<(Piece, String)>, budget: &mut usize) -> bool {
    if *budget == 0 {
        return false;
    }
    *budget -= 1;
    if pi == ps.len() {
        return skip_ws(t, ti) == t.len();
    }
    match &ps[pi] {
        Piece::Lit(l) => match lit(l, t, ti) {
            Some(n) => go(ps, pi + 1, t, n, caps, budget),
            None => false,
        },
        hole => {
            // Where the next text piece could start.
            let next_first = match ps.get(pi + 1) {
                Some(Piece::Lit(l)) => l.chars().find(|c| !c.is_whitespace()),
                _ => None,
            };
            // Shortest first, except hand-written code, which takes all it can.
            let mut ends: Vec<usize> = if pi + 1 == ps.len() { vec![t.len()] } else { (ti..=t.len()).collect() };
            if matches!(hole, Piece::Lua(_)) {
                ends.reverse();
            }
            for end in ends {
                if let Some(c0) = next_first {
                    let k = skip_ws(t, end);
                    if k >= t.len() || t[k] != c0 {
                        continue;
                    }
                }
                let cap: String = t[ti..end].iter().collect();
                let cap = cap.trim().to_string();
                let ok = match hole {
                    Piece::In(_) => !cap.is_empty() && lex::balanced(&cap),
                    Piece::Out(_) | Piece::Lua(_) => cap.is_empty() || lex::whole_block(&cap),
                    Piece::Lit(_) => false,
                };
                if !ok {
                    continue;
                }
                // The same hole twice must hold the same thing.
                if let Some((_, before)) = caps.iter().find(|(p, _)| p == hole) {
                    if lex::normalize(before).replace(' ', "") != cap.replace(' ', "") {
                        continue;
                    }
                }
                caps.push((hole.clone(), cap));
                if go(ps, pi + 1, t, end, caps, budget) {
                    return true;
                }
                caps.pop();
            }
            false
        }
    }
}

/// The event output a box's code ends with (`{out:then}` last): the box
/// that follows it in the text may be chained after it.
fn trailing_out(d: &BoxDef) -> Option<String> {
    match pieces(&lex::normalize(&d.code)).last() {
        Some(Piece::Out(o)) => Some(o.clone()),
        _ => None,
    }
}

impl Reader<'_> {
    fn note(&mut self, s: String) {
        if !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }

    fn loose_listed(&self, text: &str, id: u64) -> bool {
        text.lines().any(|l| l.trim().starts_with(LOOSE_START) && l.contains(&format!("[{id}]")))
    }

    fn def_of(&self, id: u64) -> Option<&BoxDef> {
        self.patch.node(id).and_then(|n| self.lib.get(&n.kind))
    }

    /// An id for a box from the text: its own unless already taken.
    fn take_id(&mut self, wanted: u64) -> u64 {
        if wanted != 0 && self.patch.node(wanted).is_none() {
            wanted
        } else {
            self.patch.nodes.iter().map(|n| n.id).max().unwrap_or(0).max(self.patch.next_id).max(self.layout.keys().max().copied().unwrap_or(0)) + 1
        }
    }

    /// Where a new box goes: its place in the layout, or beside `near`.
    fn place(&mut self, id: u64, near: Option<u64>, left: bool) -> [f32; 2] {
        if let Some(e) = self.layout.get(&id) {
            return e.pos;
        }
        let base = near.and_then(|n| self.patch.node(n)).map(|n| n.pos).unwrap_or([40.0, 40.0 + 140.0 * self.patch.nodes.len() as f32]);
        let k = near.map(|n| {
            let c = self.placed.entry(n).or_insert(0);
            *c += 1;
            *c
        });
        let k = k.unwrap_or(0) as f32;
        if left {
            [base[0] - 220.0, base[1] + 70.0 * (k - 1.0)]
        } else {
            [base[0] + 230.0, base[1] + 100.0 * (k - 1.0).max(0.0)]
        }
    }

    fn add(&mut self, kind: &str, id: u64, near: Option<u64>, left: bool) -> u64 {
        let pos = self.place(id, near, left);
        self.patch.add_with_id(self.lib, kind, pos, id);
        if let (Some(e), Some(n)) = (self.layout.get(&id).filter(|e| e.kind == kind), self.patch.nodes.iter_mut().find(|n| n.id == id)) {
            n.title = e.title.clone();
            n.icon = e.icon.clone();
            n.note = e.note.clone();
        }
        id
    }

    /// The whole text: functions, and code outside them.
    fn top(&mut self, lines: &[String]) -> Result<(), String> {
        let mut i = 0;
        while i < lines.len() {
            let l = &lines[i];
            if let Some(func) = l.strip_prefix("function ").and_then(|r| r.split('(').next()).map(|s| s.trim().to_string()) {
                let mut depth = 0;
                let mut end = None;
                for (k, line) in lines.iter().enumerate().skip(i) {
                    depth += lex::block_delta(line);
                    if depth == 0 {
                        end = Some(k);
                        break;
                    }
                }
                let end = end.ok_or(format!("`function {func}` has no `end`"))?;
                if crate::boxes::FUNCTIONS.iter().all(|(f, _)| *f != func) {
                    self.note(format!("`function {func}` is not one the engine calls; kept as Luau code under On start"));
                    self.code_under_event("start", &lines[i..=end])?;
                } else {
                    let body: Vec<String> = lines[i + 1..end].iter().filter(|l| !(func == "update" && (l.as_str() == WAITS_COMMENT || l.as_str() == WAITS_LINE))).cloned().collect();
                    self.block(&body, None, &func)?;
                }
                i = end + 1;
                continue;
            }
            if l.starts_with("--") {
                i += 1;
                continue;
            }
            // Code outside any function: runs once as the script loads.
            let mut depth = 0;
            let mut k = i;
            while k < lines.len() {
                depth += lex::block_delta(&lines[k]);
                k += 1;
                if depth <= 0 && (k >= lines.len() || lines[k].starts_with("function ")) {
                    break;
                }
            }
            self.note("code outside the functions is kept as a Luau code box under On start".into());
            self.code_under_event("start", &lines[i..k])?;
            i = k;
        }
        Ok(())
    }

    fn default_event(&self, func: &str) -> Option<String> {
        match func {
            "start" => Some("on_start".into()),
            "update" => Some("every_frame".into()),
            f => self.lib.boxes.iter().find(|d| matches!(&d.role, Role::Event { func } if func == f)).map(|d| d.id.clone()),
        }
    }

    fn code_under_event(&mut self, func: &str, lines: &[String]) -> Result<(), String> {
        let ev = self.default_event(func).ok_or("no event box for that function")?;
        let e = self.take_id(0);
        self.add(&ev, e, None, false);
        let c = self.code_box(lines, Some(e));
        self.wire_flow(e, &self.first_event_out(e), c);
        Ok(())
    }

    fn first_event_out(&self, id: u64) -> String {
        self.def_of(id).and_then(|d| d.outputs.iter().find(|p| p.ty == Type::Event)).map(|p| p.id.clone()).unwrap_or_else(|| "then".into())
    }

    fn flow_in(&self, id: u64) -> Option<String> {
        self.def_of(id).and_then(|d| d.inputs.iter().find(|p| p.ty == Type::Event)).map(|p| p.id.clone())
    }

    fn wire_flow(&mut self, from: u64, out: &str, to: u64) {
        let Some(inp) = self.flow_in(to) else { return };
        if let Err(e) = self.patch.connect(self.lib, from, out, to, &inp) {
            self.note(format!("could not wire [{from}] to [{to}]: {e}"));
        }
    }

    /// A Luau code box holding these lines.
    fn code_box(&mut self, lines: &[String], near: Option<u64>) -> u64 {
        let id = self.take_id(0);
        self.add(CODE_BOX, id, near, false);
        let code = lex::indent(&lines.join("\n"), 0);
        self.patch.node_mut(id).unwrap().values.insert("code".into(), code);
        id
    }

    /// Split a run of lines into boxes (marker to marker, at the same depth)
    /// and code between them.
    fn items(lines: &[String]) -> Vec<Item> {
        let mut out = Vec::new();
        let mut cur: Option<Item> = None;
        let mut depth = 0;
        for l in lines {
            if depth == 0 {
                if let Some((name, id)) = marker(l) {
                    if let Some(c) = cur.take() {
                        out.push(c);
                    }
                    cur = Some(Item::Region { name, id, lines: Vec::new() });
                    continue;
                }
            }
            match &mut cur {
                Some(Item::Region { lines, .. }) | Some(Item::Loose(lines)) => lines.push(l.clone()),
                None => cur = Some(Item::Loose(vec![l.clone()])),
            }
            depth += lex::block_delta(l);
        }
        if let Some(c) = cur {
            out.push(c);
        }
        out
    }

    /// A run of boxes: at the top of a function (`parent` none), or what an
    /// event output leads to.
    fn block(&mut self, lines: &[String], parent: Option<(u64, String)>, func: &str) -> Result<(), String> {
        let mut queue: VecDeque<Item> = Self::items(lines).into();
        let mut prev: Option<u64> = None;
        while let Some(item) = queue.pop_front() {
            let id = match item {
                Item::Region { name, id, lines } => {
                    let (nid, left) = self.region(&name, id, &lines, prev.or(parent.as_ref().map(|p| p.0)))?;
                    if let Some(l) = left {
                        queue.push_front(Item::Loose(l));
                    }
                    nid
                }
                Item::Loose(ls) => {
                    if ls.iter().all(|l| l.starts_with("--") && !l.starts_with("--[[")) && parent.is_none() && prev.is_none() {
                        continue; // comments at the top of a function
                    }
                    self.code_box(&ls, prev.or(parent.as_ref().map(|p| p.0)))
                }
            };
            self.attach(id, prev, parent.as_ref(), func);
            if self.def_of(id).is_some_and(|d| d.role != Role::Value) {
                prev = Some(id);
            }
        }
        Ok(())
    }

    /// Wire a box into the run it sits in: after the box before it, or
    /// under the output the run hangs from, or (at the top of a function)
    /// under a new event box for that function.
    fn attach(&mut self, id: u64, prev: Option<u64>, parent: Option<&(u64, String)>, func: &str) {
        let Some(d) = self.def_of(id).cloned() else { return };
        if d.is_event() {
            if parent.is_some() {
                self.note(format!("{} [{id}] is an event inside a chain: left unwired", d.name));
            } else if !matches!(&d.role, Role::Event { func: f } if f == func) {
                self.note(format!("{} [{id}] belongs in `{}`, not `{func}`: it moves there", d.name, match &d.role { Role::Event { func } => func.as_str(), _ => "" }));
            }
            return;
        }
        if let Some(a) = prev {
            if let Some(out) = self.def_of(a).and_then(trailing_out) {
                let was = |from: u64, o: &str| self.prev.is_some_and(|p| p.wires.iter().any(|w| w.from == from && w.output == o && w.to == id));
                let chain = was(a, &out);
                let side = parent.is_some_and(|(p, o)| was(*p, o));
                if chain || !side {
                    self.wire_flow(a, &out, id);
                    return;
                }
            }
        }
        match parent {
            Some((p, o)) => self.wire_flow(*p, o, id),
            None => {
                if let Some(ev) = self.default_event(func) {
                    let e = self.take_id(0);
                    self.add(&ev, e, Some(id), true);
                    let out = self.first_event_out(e);
                    self.wire_flow(e, &out, id);
                }
            }
        }
    }

    /// The box a marker names.
    fn region_def(&self, name: &str, id: u64) -> Option<BoxDef> {
        let by_layout = self.layout.get(&id).and_then(|e| self.lib.get(&e.kind));
        let by_name = self.lib.by_name(name);
        match (by_layout, by_name) {
            // The name of another box: the person changed which box it is.
            (Some(l), Some(n)) if l.name.to_lowercase() != name.to_lowercase() && l.role != Role::Value => Some(n.clone()),
            (Some(l), _) => Some(l.clone()),
            (None, Some(n)) => Some(n.clone()),
            _ => None,
        }
        .filter(|d| d.role != Role::Value)
    }

    /// One marked box: its value lines, then its code. Gives its id and any
    /// lines after it that are not part of it.
    fn region(&mut self, name: &str, wanted: u64, lines: &[String], near: Option<u64>) -> Result<(u64, Option<Vec<String>>), String> {
        let Some(d) = self.region_def(name, wanted) else {
            self.note(format!("no box is called \"{name}\": its code is kept as a Luau code box"));
            return Ok((self.code_box(lines, near), None));
        };
        let id = self.take_id(wanted);
        self.add(&d.id, id, near, false);
        // A marker name that is not the box's own: the box was renamed.
        if let Some(n) = self.patch.node_mut(id) {
            n.title = (name.to_lowercase() != d.name.to_lowercase()).then(|| name.to_string());
        }
        // Value boxes it uses, one `local` each.
        let mut k = 0;
        while k < lines.len() {
            match local_line(&lines[k]) {
                Some((lname, expr)) if self.is_value_local(&lname) => {
                    self.value_line(&lname, &expr, id);
                    k += 1;
                }
                _ => break,
            }
        }
        let body = &lines[k..];
        let template = d.code.replace("{id}", &wanted.to_string());
        // The whole body, or the longest start of it that is this box (the
        // rest is code written after it).
        let mut cut = body.len();
        loop {
            let text = body[..cut].join("\n");
            if lex::whole_block(&text) || cut == 0 {
                if let Some(caps) = match_template(&template, &text) {
                    self.fill(id, &d, caps)?;
                    let rest = if cut < body.len() { Some(body[cut..].to_vec()) } else { None };
                    return Ok((id, rest));
                }
            }
            if cut == 0 {
                break;
            }
            cut -= 1;
        }
        // Not this box after all: its code becomes a Luau code box.
        self.patch.remove(id);
        self.note(format!("{name} [{wanted}] no longer matches its box: kept as a Luau code box"));
        let mut all = vec![format!("-- {name} (was box {wanted})")];
        all.extend(lines.iter().cloned());
        Ok((self.code_box(&all, near), None))
    }

    fn is_value_local(&self, lname: &str) -> bool {
        let Some((stem, id)) = lex::split_local(lname) else { return false };
        let by_layout = self.layout.get(&id).and_then(|e| self.lib.get(&e.kind)).filter(|d| d.role == Role::Value && lex::slug(&d.name) == stem);
        by_layout.is_some() || self.lib.value_by_slug(stem).is_some()
    }

    /// `local distance_to_3: number = gabe.distance(self, "#2")`.
    fn value_line(&mut self, lname: &str, expr: &str, user: u64) {
        let (stem, wanted) = lex::split_local(lname).unwrap();
        let d = self.layout.get(&wanted).and_then(|e| self.lib.get(&e.kind)).filter(|d| d.role == Role::Value && lex::slug(&d.name) == stem).or_else(|| self.lib.value_by_slug(stem)).cloned().unwrap();
        // The same value used again further in: the box already read.
        if let Some(&existing) = self.locals.get(lname) {
            if self.patch.node(existing).is_some() {
                return;
            }
        }
        let id = self.take_id(wanted);
        self.add(&d.id, id, Some(user), true);
        self.locals.insert(lname.to_string(), id);
        let template = d.code.replace("{id}", &wanted.to_string());
        match match_template(&template, expr) {
            Some(caps) => {
                if let Err(e) = self.fill(id, &d, caps) {
                    self.note(e);
                }
            }
            None => {
                // Hand-written: a Luau value box holding the expression.
                if let Some(n) = self.patch.node_mut(id) {
                    n.kind = CODE_VALUE.into();
                    n.values.clear();
                    n.values.insert("code".into(), expr.to_string());
                }
                self.note(format!("`{lname}` is not what a {} box gives: kept as a Luau value box", d.name));
            }
        }
    }

    /// Put what the holes held into the box: values, wires, boxes after it.
    fn fill(&mut self, id: u64, d: &BoxDef, caps: Vec<(Piece, String)>) -> Result<(), String> {
        let func = match &d.role {
            Role::Event { func } => func.clone(),
            _ => self.func_of(id),
        };
        let mut seen = std::collections::BTreeSet::new();
        for (piece, cap) in caps {
            match piece {
                Piece::Lua(p) => {
                    if let Some(n) = self.patch.node_mut(id) {
                        n.values.insert(p, lex::indent(&cap, 0));
                    }
                }
                Piece::In(p) => {
                    if !seen.insert(p.clone()) {
                        continue;
                    }
                    let Some(port) = d.input(&p).cloned() else { continue };
                    self.input(id, &port, &cap);
                }
                Piece::Out(o) => {
                    let lines: Vec<String> = cap.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
                    self.block(&lines, Some((id, o)), &func)?;
                }
                Piece::Lit(_) => {}
            }
        }
        Ok(())
    }

    fn func_of(&self, _id: u64) -> String {
        "update".into()
    }

    /// What fills an input: a wire from a value box's `local`, a typed
    /// value, or an expression written by hand (a Luau value box).
    fn input(&mut self, id: u64, port: &crate::boxes::PortDef, cap: &str) {
        let c = cap.trim();
        let wired = self.locals.get(c).copied().or_else(|| {
            let inner = c.strip_prefix("tostring(")?.strip_suffix(')')?;
            self.locals.get(inner.trim()).copied()
        });
        if let Some(from) = wired {
            if let Err(e) = self.patch.connect(self.lib, from, "value", id, &port.id) {
                self.note(format!("could not wire `{c}` into [{id}] {}: {e}", port.label));
            }
            return;
        }
        if let Some(v) = typed_value(port.ty, c) {
            if let Some(n) = self.patch.node_mut(id) {
                n.values.insert(port.id.clone(), v);
            }
            return;
        }
        let v = self.take_id(0);
        self.add(CODE_VALUE, v, Some(id), true);
        self.patch.node_mut(v).unwrap().values.insert("code".into(), c.to_string());
        if let Err(e) = self.patch.connect(self.lib, v, "value", id, &port.id) {
            self.note(format!("could not wire `{c}` into [{id}]: {e}"));
        }
    }
}

/// A value as typed into an input, read from its Luau (`2`, `"Hi"`,
/// `"#2" --[[Player]]`, `{ x = 1, y = 0, z = 0 }`), or nothing when the
/// Luau is an expression rather than a plain value.
pub fn typed_value(ty: Type, c: &str) -> Option<String> {
    let c = c.trim();
    match ty {
        Type::Number => {
            let s = c.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(c).trim();
            s.parse::<f64>().ok().map(|_| s.to_string())
        }
        Type::Bool => match c {
            "true" | "false" => Some(c.to_string()),
            _ => None,
        },
        Type::Text => lex::read_string(c),
        Type::Thing => {
            let s = strip_comment(c).trim().to_string();
            if s.replace(' ', "") == "(\"#\"..self.id)" {
                return Some("self".into());
            }
            lex::read_string(&s)
        }
        Type::Vector | Type::Colour => {
            let inner = c.strip_prefix('{')?.strip_suffix('}')?;
            let keys: &[&str] = if ty == Type::Vector { &["x", "y", "z"] } else { &["r", "g", "b"] };
            let mut got = Vec::new();
            for (part, key) in inner.split(',').zip(keys) {
                let (k, v) = part.split_once('=')?;
                if k.trim() != *key {
                    return None;
                }
                v.trim().parse::<f64>().ok()?;
                got.push(v.trim().to_string());
            }
            (got.len() == 3).then(|| got.join(", "))
        }
        Type::Any => {
            if c.parse::<f64>().is_ok() || c == "true" || c == "false" || c == "nil" {
                Some(c.to_string())
            } else {
                lex::read_string(c)
            }
        }
        Type::Event => None,
        Type::List => {
            let inner = c.strip_prefix('{')?.strip_suffix('}')?.trim();
            let mut out = Vec::new();
            for part in split_items(inner)? {
                let part = part.trim();
                if part.parse::<f64>().is_ok() || part == "true" || part == "false" {
                    out.push(part.to_string());
                } else {
                    let text = lex::read_string(part)?;
                    // A comma inside an item cannot be typed back.
                    if text.contains(',') || text.trim() != text || text.is_empty() {
                        return None;
                    }
                    out.push(text);
                }
            }
            Some(out.join(", "))
        }
    }
}

/// The items of a table's inside, split at the commas outside strings
/// (`"a, b", 3` → two); None if a string is not closed.
fn split_items(inner: &str) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for ch in inner.chars() {
        match quote {
            Some(q) => {
                cur.push(ch);
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == q {
                    quote = None;
                }
            }
            None => match ch {
                '"' | '\'' => {
                    quote = Some(ch);
                    cur.push(ch);
                }
                ',' => parts.push(std::mem::take(&mut cur)),
                _ => cur.push(ch),
            },
        }
    }
    if quote.is_some() {
        return None;
    }
    if !cur.trim().is_empty() {
        parts.push(cur);
    }
    Some(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_matching() {
        let caps = match_template("gabe.log({in:text})\n{out:then}", "gabe.log( \"Hi (there)\" )").unwrap();
        assert_eq!(caps[0].1, "\"Hi (there)\"");
        assert_eq!(caps[1].1, "");
        let t = "local n3 = gabe.distance(self, {in:thing}) <= {in:distance}\nif n3 and not self._n3 then\n{out:near}\nelseif self._n3 and not n3 then\n{out:away}\nend\nself._n3 = n3";
        let text = "local n3 = gabe.distance(self, \"#2\" --[[Player]]) <= 2\nif n3 and not self._n3 then\n-- A [4]\nif x then\ny()\nelseif z then\nw()\nend\nelseif self._n3 and not n3 then\n-- B [5]\nend\nself._n3 = n3";
        let caps = match_template(t, text).unwrap();
        assert_eq!(caps[0].1, "\"#2\" --[[Player]]");
        assert_eq!(caps[1].1, "2");
        assert!(caps[2].1.starts_with("-- A [4]") && caps[2].1.ends_with("end"), "{:?}", caps[2]);
        assert_eq!(caps[3].1, "-- B [5]");
        assert!(match_template("gabe.log({in:text})", "gabe.say(\"x\")").is_none());
    }

    #[test]
    fn typed() {
        assert_eq!(typed_value(Type::Thing, "\"#2\" --[[Player]]").unwrap(), "#2");
        assert_eq!(typed_value(Type::Thing, "(\"#\" .. self.id)").unwrap(), "self");
        assert_eq!(typed_value(Type::Number, "2.5").unwrap(), "2.5");
        assert_eq!(typed_value(Type::Vector, "{ x = 1, y = 0, z = -2 }").unwrap(), "1, 0, -2");
        assert_eq!(typed_value(Type::List, "{ \"apple\", \"pear\", 3, true }").unwrap(), "apple, pear, 3, true");
        assert_eq!(typed_value(Type::List, "{}").unwrap(), "");
        assert_eq!(typed_value(Type::List, "{ \"a, b\" }"), None);
        assert!(typed_value(Type::Number, "a + 1").is_none());
    }
}
