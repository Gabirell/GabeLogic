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
}

impl Patch {
    pub fn node(&self, id: u64) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn node_mut(&mut self, id: u64) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    fn fresh_id(&mut self) -> u64 {
        self.next_id = self.next_id.max(self.nodes.iter().map(|n| n.id).max().unwrap_or(0)) + 1;
        self.next_id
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
