//! The boxes and wires of one patch.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::boxes::{Library, Role};
use crate::types::Type;

/// One box on the canvas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: u64,
    /// Which box it is (a [`crate::BoxDef`] id).
    pub kind: String,
    pub pos: [f32; 2],
    /// What is typed into its unwired inputs, by port id.
    #[serde(default)]
    pub values: BTreeMap<String, String>,
    /// A name of its own, shown instead of the box's (renaming a box). In
    /// the code it is the name in the box's marker, `-- Open the door [3]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// An icon or a short text shown big in the middle of the box (an
    /// emoji, "×2", "Door").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// A note under the box, for people (not code).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl Node {
    /// What the box is called on the canvas and in its marker.
    pub fn shown_name<'a>(&'a self, def_name: &'a str) -> &'a str {
        self.title.as_deref().filter(|t| !t.trim().is_empty()).unwrap_or(def_name)
    }
    /// Whether it carries anything the code itself does not say.
    pub fn has_looks(&self) -> bool {
        self.icon.is_some() || self.note.is_some()
    }
}

/// A wire from an output to an input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wire {
    pub from: u64,
    pub output: String,
    pub to: u64,
    pub input: String,
}

/// A sub-patch (Quartz Composer's macro): boxes shown as one box. The
/// boxes stay in the patch as they are, so the code a patch becomes is the
/// same grouped or not; the group only says how the canvas shows them.
/// Closed, its members hide behind one box whose ports are the wires that
/// cross its edge; opened, they are edited in place; taken apart, it goes
/// and they stay. Saved in the code's layout comment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Group {
    /// Its own id, from the same count as the boxes' (never one of theirs).
    pub id: u64,
    pub name: String,
    pub pos: [f32; 2],
    pub members: Vec<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A port on a closed group's edge: a wire between one of its boxes and a
/// box outside (`member`'s `port`), shown as the group's own.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgePort {
    pub member: u64,
    pub port: String,
}

impl EdgePort {
    /// How a group's port is named on the canvas: `member:port`.
    pub fn key(&self) -> String {
        format!("{}:{}", self.member, self.port)
    }
    pub fn from_key(k: &str) -> Option<EdgePort> {
        let (m, p) = k.split_once(':')?;
        Some(EdgePort { member: m.parse().ok()?, port: p.to_string() })
    }
}

/// A patch: the logic of one thing on the stage.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    pub name: String,
    /// The thing it runs as (`self`), by id.
    #[serde(default)]
    pub owner: u64,
    pub nodes: Vec<Node>,
    pub wires: Vec<Wire>,
    #[serde(default)]
    pub next_id: u64,
    /// Boxes shown as one box (sub-patches).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    /// Comment frames: coloured areas with a title behind boxes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frames: Vec<Frame>,
}

/// A comment frame (Quartz Composer's notes): a coloured area with a title,
/// drawn behind the boxes, saying what a part of the patch is for. Only
/// looks: the code is the same with or without it. Moving it moves the
/// boxes inside it. Saved in the code's layout comment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    /// From the same count as the boxes' and groups' ids.
    pub id: u64,
    pub title: String,
    /// Top-left corner and size, in canvas units (as boxes' places).
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub colour: [u8; 3],
}

/// The smallest a frame can be made.
pub const FRAME_MIN: [f32; 2] = [140.0, 70.0];

/// The colours offered for frames (any red, green, blue is kept).
pub const FRAME_COLOURS: [(&str, [u8; 3]); 6] = [("Blue", [90, 140, 230]), ("Green", [90, 190, 120]), ("Yellow", [220, 190, 80]), ("Orange", [230, 140, 70]), ("Red", [220, 90, 90]), ("Purple", [170, 120, 230])];

impl Patch {
    pub fn node(&self, id: u64) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn node_mut(&mut self, id: u64) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    fn fresh_id(&mut self) -> u64 {
        let top = self.nodes.iter().map(|n| n.id).chain(self.groups.iter().map(|g| g.id)).chain(self.frames.iter().map(|f| f.id)).max().unwrap_or(0);
        self.next_id = self.next_id.max(top) + 1;
        self.next_id
    }

    pub fn frame(&self, id: u64) -> Option<&Frame> {
        self.frames.iter().find(|f| f.id == id)
    }

    pub fn frame_mut(&mut self, id: u64) -> Option<&mut Frame> {
        self.frames.iter_mut().find(|f| f.id == id)
    }

    /// A new frame; its id.
    pub fn add_frame(&mut self, title: &str, pos: [f32; 2], size: [f32; 2], colour: [u8; 3]) -> u64 {
        let id = self.fresh_id();
        self.frames.push(Frame { id, title: title.to_string(), pos, size: [size[0].max(FRAME_MIN[0]), size[1].max(FRAME_MIN[1])], colour });
        id
    }

    pub fn remove_frame(&mut self, id: u64) {
        self.frames.retain(|f| f.id != id);
    }

    pub fn group(&self, id: u64) -> Option<&Group> {
        self.groups.iter().find(|g| g.id == id)
    }

    pub fn group_mut(&mut self, id: u64) -> Option<&mut Group> {
        self.groups.iter_mut().find(|g| g.id == id)
    }

    /// The group a box is in.
    /// The group a box (or a group) is directly in.
    pub fn group_of(&self, node: u64) -> Option<&Group> {
        self.groups.iter().find(|g| g.members.contains(&node))
    }

    /// The groups a box or group is in, innermost first.
    pub fn ancestors(&self, id: u64) -> Vec<u64> {
        let mut out = Vec::new();
        let mut at = id;
        while let Some(g) = self.group_of(at) {
            if out.contains(&g.id) {
                break;
            }
            out.push(g.id);
            at = g.id;
        }
        out
    }

    /// Every box inside a group, through the groups inside it (in order).
    pub fn leaves(&self, id: u64) -> Vec<u64> {
        let mut out = Vec::new();
        let mut todo = vec![id];
        let mut seen = Vec::new();
        while let Some(x) = todo.pop() {
            if seen.contains(&x) {
                continue;
            }
            seen.push(x);
            match self.group(x) {
                Some(g) => todo.extend(g.members.iter().rev().copied()),
                None if self.node(x).is_some() => out.push(x),
                None => {}
            }
        }
        out
    }

    /// Make one box of `members` (boxes, or groups: a group inside a
    /// group), all side by side in the same place (in no group, or in the
    /// same one): a group placed where they were, named `name`, inside
    /// that same group. Its id.
    pub fn make_group(&mut self, members: &[u64], name: &str) -> Result<u64, String> {
        let mut ms: Vec<u64> = members.iter().copied().filter(|m| self.node(*m).is_some() || self.group(*m).is_some()).collect();
        ms.sort();
        ms.dedup();
        if ms.len() < 2 {
            return Err("pick two boxes or more (Shift-click, or Shift-drag round them)".into());
        }
        let parent = self.group_of(ms[0]).map(|g| g.id);
        if ms.iter().any(|m| self.group_of(*m).map(|g| g.id) != parent) {
            return Err("those boxes are not side by side: some are inside a group the others are not in".into());
        }
        if let Some(pg) = parent.and_then(|pid| self.group(pid)) {
            if pg.members.iter().all(|m| ms.contains(m)) {
                return Err(format!("those are already one group, \"{}\"", pg.name));
            }
        }
        let (mut x, mut y) = (f32::MAX, f32::MAX);
        for m in &ms {
            let pos = self.node(*m).map(|n| n.pos).or_else(|| self.group(*m).map(|g| g.pos)).unwrap_or([0.0, 0.0]);
            x = x.min(pos[0]);
            y = y.min(pos[1]);
        }
        let id = self.fresh_id();
        let name = if name.trim().is_empty() { "Group".to_string() } else { name.trim().to_string() };
        self.groups.push(Group { id, name, pos: [x, y], members: ms.clone(), icon: None, note: None });
        // In the group they were in, the new group stands for them.
        if let Some(pg) = parent.and_then(|pid| self.group_mut(pid)) {
            pg.members.retain(|m| !ms.contains(m));
            pg.members.push(id);
        }
        Ok(id)
    }

    /// Copy boxes and groups (a group with everything inside it), with the
    /// wires between them, `by` further along; the copies sit in the same
    /// group as the originals. Returns the new ids of the given ones, in
    /// order (a group's copy is a new group).
    pub fn duplicate(&mut self, ids: &[u64], by: [f32; 2]) -> Vec<u64> {
        let mut map: std::collections::BTreeMap<u64, u64> = std::collections::BTreeMap::new();
        // Every box and group to copy, groups inside groups too.
        let mut all: Vec<u64> = Vec::new();
        for id in ids {
            let mut todo = vec![*id];
            while let Some(x) = todo.pop() {
                if all.contains(&x) {
                    continue;
                }
                all.push(x);
                if let Some(g) = self.group(x) {
                    todo.extend(g.members.iter().copied());
                }
            }
        }
        for x in &all {
            if let Some(n) = self.node(*x).cloned() {
                let nid = self.fresh_id();
                self.nodes.push(Node { id: nid, pos: [n.pos[0] + by[0], n.pos[1] + by[1]], ..n });
                map.insert(*x, nid);
            }
        }
        // Groups: inner ones first, so an outer copy can name them.
        let groups: Vec<Group> = all.iter().rev().filter_map(|x| self.group(*x).cloned()).collect();
        for g in &groups {
            let nid = self.fresh_id();
            map.insert(g.id, nid);
        }
        for g in groups {
            let members = g.members.iter().filter_map(|m| map.get(m).copied()).collect();
            self.groups.push(Group { id: map[&g.id], pos: [g.pos[0] + by[0], g.pos[1] + by[1]], members, ..g });
        }
        // Wires between copied boxes.
        let wires: Vec<Wire> = self.wires.iter().filter(|w| map.contains_key(&w.from) && map.contains_key(&w.to)).cloned().collect();
        for w in wires {
            self.wires.push(Wire { from: map[&w.from], to: map[&w.to], ..w });
        }
        // Beside the originals, in the same group.
        for id in ids {
            if let (Some(parent), Some(new)) = (self.group_of(*id).map(|g| g.id), map.get(id).copied()) {
                if let Some(pg) = self.group_mut(parent) {
                    pg.members.push(new);
                }
            }
        }
        ids.iter().filter_map(|i| map.get(i).copied()).collect()
    }

    /// Take a group apart: it goes; its boxes (and groups) stay where they
    /// are, in the group it was in.
    pub fn take_apart(&mut self, id: u64) -> Option<Group> {
        let i = self.groups.iter().position(|g| g.id == id)?;
        let g = self.groups.remove(i);
        if let Some(pg) = self.groups.iter_mut().find(|p| p.members.contains(&id)) {
            pg.members.retain(|m| *m != id);
            pg.members.extend(g.members.iter().copied());
        }
        Some(g)
    }

    /// A group's ports: the wires crossing its edge, inputs (into one of
    /// its boxes from outside) then outputs (from one of its boxes to
    /// outside), each once, in the order of the boxes.
    pub fn edge_ports(&self, id: u64) -> (Vec<EdgePort>, Vec<EdgePort>) {
        if self.group(id).is_none() {
            return (vec![], vec![]);
        }
        let leaves = self.leaves(id);
        let inside = |n: u64| leaves.contains(&n);
        let mut ins: Vec<EdgePort> = Vec::new();
        let mut outs: Vec<EdgePort> = Vec::new();
        for w in &self.wires {
            if inside(w.to) && !inside(w.from) {
                let e = EdgePort { member: w.to, port: w.input.clone() };
                if !ins.contains(&e) {
                    ins.push(e);
                }
            }
            if inside(w.from) && !inside(w.to) {
                let e = EdgePort { member: w.from, port: w.output.clone() };
                if !outs.contains(&e) {
                    outs.push(e);
                }
            }
        }
        let rank = |m: u64| leaves.iter().position(|x| *x == m).unwrap_or(0);
        ins.sort_by_key(|e| rank(e.member));
        outs.sort_by_key(|e| rank(e.member));
        (ins, outs)
    }

    /// Add a box of kind `kind` at `pos`, its inputs holding their starting
    /// values; returns its id.
    pub fn add(&mut self, lib: &Library, kind: &str, pos: [f32; 2]) -> u64 {
        let id = self.fresh_id();
        self.add_with_id(lib, kind, pos, id);
        id
    }

    /// The same with a chosen id (reading a patch back keeps its ids).
    pub fn add_with_id(&mut self, lib: &Library, kind: &str, pos: [f32; 2], id: u64) {
        let values = lib.get(kind).map(|d| d.inputs.iter().filter(|p| p.ty != Type::Event).map(|p| (p.id.clone(), p.value.clone())).collect()).unwrap_or_default();
        self.nodes.push(Node { id, kind: kind.into(), pos, values, title: None, icon: None, note: None });
        self.next_id = self.next_id.max(id);
    }

    pub fn remove(&mut self, id: u64) {
        self.nodes.retain(|n| n.id != id);
        self.wires.retain(|w| w.from != id && w.to != id);
        // Out of its group; a group left with one box or none goes (what
        // is left in it goes to the group it was in).
        for g in &mut self.groups {
            g.members.retain(|m| *m != id);
        }
        while let Some(g) = self.groups.iter().find(|g| g.members.len() < 2).map(|g| g.id) {
            self.take_apart(g);
        }
    }

    /// The wire into an input, if any.
    pub fn wire_into(&self, to: u64, input: &str) -> Option<&Wire> {
        self.wires.iter().find(|w| w.to == to && w.input == input)
    }

    /// Wire an output to an input when their types fit. A value input
    /// takes one wire (a new one replaces the old); an event output may go
    /// to many boxes.
    pub fn connect(&mut self, lib: &Library, from: u64, output: &str, to: u64, input: &str) -> Result<(), String> {
        if from == to {
            return Err("a box cannot be wired to itself".into());
        }
        let ty = |node: u64, port: &str, outs: bool| -> Option<Type> {
            let d = lib.get(&self.node(node)?.kind)?;
            let ports = if outs { &d.outputs } else { &d.inputs };
            ports.iter().find(|p| p.id == port).map(|p| p.ty)
        };
        let a = ty(from, output, true).ok_or("no such output")?;
        let b = ty(to, input, false).ok_or("no such input")?;
        if !a.fits(b) {
            return Err(format!("a {} wire cannot go into a {} input", a.word(), b.word()));
        }
        if a != Type::Event {
            self.wires.retain(|w| !(w.to == to && w.input == input));
            // A value wire must not lead round in a circle.
            if self.feeds(to, from) {
                return Err("that wire would go round in a circle".into());
            }
        }
        let w = Wire { from, output: output.into(), to, input: input.into() };
        if !self.wires.contains(&w) {
            self.wires.push(w);
        }
        Ok(())
    }

    /// Whether box `a` feeds box `b` through wires (directly or not).
    pub fn feeds(&self, a: u64, b: u64) -> bool {
        let mut seen = std::collections::BTreeSet::new();
        let mut todo = vec![a];
        while let Some(n) = todo.pop() {
            if n == b {
                return true;
            }
            if seen.insert(n) {
                todo.extend(self.wires.iter().filter(|w| w.from == n).map(|w| w.to));
            }
        }
        false
    }

    /// Event boxes, top to bottom then left to right: the order they are
    /// written out in.
    pub fn events<'a>(&'a self, lib: &Library) -> Vec<&'a Node> {
        let mut v: Vec<&Node> = self.nodes.iter().filter(|n| lib.get(&n.kind).is_some_and(|d| matches!(d.role, Role::Event { .. }))).collect();
        v.sort_by(|a, b| a.pos[1].total_cmp(&b.pos[1]).then(a.pos[0].total_cmp(&b.pos[0])));
        v
    }

    /// Read a patch saved as JSON (the canvas's own form; the `.luau` text is
    /// the usual way to save, see [`crate::project`]).
    pub fn from_json(s: &str) -> Result<Patch, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}
