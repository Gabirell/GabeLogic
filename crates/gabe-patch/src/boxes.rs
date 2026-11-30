//! Box definitions and the box library.
//!
//! A box is written in a `.luau` file as a table, the same shape Gabe Engine
//! reads from a project's `boxes/` folder:
//!
//! ```lua
//! box = {
//!   id = "wave", name = "Wave", category = "Maths", role = "value",
//!   inputs  = { { id = "speed", label = "speed", kind = "number", value = "1" } },
//!   outputs = { { id = "value", kind = "number" } },
//!   code = [[math.sin(gabe.time() * {in:speed})]],
//! }
//! ```
//!
//! Holes in `code`: `{in:port}` is the Luau for an input (a typed value, or
//! the `local` of the box wired into it), `{out:port}` the boxes wired after
//! an event output, `{lua:port}` what is typed in that input, put in as code
//! unchanged, and `{id}` the box's own number (to remember things between
//! frames: `self._k{id}`).
//!
//! Roles: **event** boxes start a chain inside one of the script's
//! functions (`func`: `update`, `start`, ...), **action** boxes are
//! statements on an event wire, **value** boxes are expressions (one
//! output), computed when what uses them runs: every frame for a chain
//! under *Every frame*, the way Quartz Composer pulls values.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::types::Type;

/// One input or output of a box.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PortDef {
    pub id: String,
    pub label: String,
    pub ty: Type,
    /// What an unwired input holds to begin with, as typed.
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Role {
    /// Starts a chain inside the named function.
    Event { func: String },
    Action,
    Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoxDef {
    /// Kept in saved patches, so it never changes once a box exists.
    pub id: String,
    pub name: String,
    pub category: String,
    pub role: Role,
    pub inputs: Vec<PortDef>,
    pub outputs: Vec<PortDef>,
    pub code: String,
    #[serde(default)]
    pub help: String,
    /// Where it was read from.
    #[serde(default)]
    pub source: String,
}

impl BoxDef {
    pub fn is_event(&self) -> bool {
        matches!(self.role, Role::Event { .. })
    }
    pub fn input(&self, id: &str) -> Option<&PortDef> {
        self.inputs.iter().find(|p| p.id == id)
    }
    pub fn output(&self, id: &str) -> Option<&PortDef> {
        self.outputs.iter().find(|p| p.id == id)
    }
    /// The type a value box gives.
    pub fn value_type(&self) -> Type {
        self.outputs.first().map(|p| p.ty).unwrap_or(Type::Any)
    }
}

/// The script functions events can live in, and their parameters (Gabe
/// Engine's `FUNCTIONS`, in the order they are written out).
pub const FUNCTIONS: [(&str, &str); 5] = [
    ("start", "self"),
    ("update", "self, dt"),
    ("on_reaction", "self, what, started, info"),
    ("on_hit", "self, other, speed, part"),
    ("on_snap", "self, other, pull"),
];

/// Read one box file. It runs in a Luau sandbox with no libraries at all.
pub fn read_box(source: &str, file_name: &str) -> Result<BoxDef, String> {
    let lua = mlua::Lua::new_with(mlua::StdLib::NONE, mlua::LuaOptions::default()).map_err(|e| e.to_string())?;
    lua.load(source).set_name(file_name).exec().map_err(|e| e.to_string())?;
    let t: mlua::Table = lua.globals().get("box").map_err(|_| "the file has no `box = { ... }`".to_string())?;
    let text = |k: &str| t.get::<Option<String>>(k).ok().flatten().unwrap_or_default();
    let name = text("name");
    if name.is_empty() {
        return Err("the box has no name".into());
    }
    let ports = |k: &str| -> Result<Vec<PortDef>, String> {
        let mut v = Vec::new();
        if let Ok(list) = t.get::<mlua::Table>(k) {
            for p in list.sequence_values::<mlua::Table>() {
                let p = p.map_err(|e| e.to_string())?;
                let id: String = p.get("id").map_err(|_| format!("a port in `{k}` has no id"))?;
                let word: String = p.get::<Option<String>>("kind").ok().flatten().unwrap_or_else(|| "number".into());
                let ty = Type::from_word(&word).ok_or(format!("`{word}` is not a kind (event, number, bool, text, vector, colour, thing, any)"))?;
                let label = p.get::<Option<String>>("label").ok().flatten().unwrap_or_else(|| id.clone());
                let value = match p.get::<mlua::Value>("value") {
                    Ok(mlua::Value::String(s)) => s.to_str().map(|s| s.to_string()).unwrap_or_default(),
                    Ok(mlua::Value::Number(n)) => n.to_string(),
                    Ok(mlua::Value::Integer(n)) => n.to_string(),
                    Ok(mlua::Value::Boolean(b)) => b.to_string(),
                    _ => String::new(),
                };
                v.push(PortDef { id, label, ty, value });
            }
        }
        Ok(v)
    };
    let mut inputs = ports("inputs")?;
    let mut outputs = ports("outputs")?;
    let role = match text("role").as_str() {
        "event" => Role::Event { func: Some(text("func")).filter(|f| !f.is_empty()).unwrap_or_else(|| "update".into()) },
        "value" => Role::Value,
        _ => Role::Action,
    };
    if role == Role::Action && !inputs.iter().any(|p| p.ty == Type::Event) {
        inputs.insert(0, PortDef { id: "run".into(), label: String::new(), ty: Type::Event, value: String::new() });
    }
    if role == Role::Value && outputs.is_empty() {
        outputs.push(PortDef { id: "value".into(), label: name.to_lowercase(), ty: Type::Number, value: String::new() });
    }
    let code = text("code");
    if code.trim().is_empty() {
        return Err("the box has no code".into());
    }
    let mut id = text("id");
    if id.is_empty() {
        id = crate::lex::slug(&name);
    }
    Ok(BoxDef { id, name, category: Some(text("category")).filter(|c| !c.is_empty()).unwrap_or_else(|| "My boxes".into()), role, inputs, outputs, code, help: text("help"), source: file_name.into() })
}

/// Every box a patch can use.
#[derive(Clone, Debug, Default)]
pub struct Library {
    pub boxes: Vec<BoxDef>,
    /// Files that could not be read, with why.
    pub problems: Vec<String>,
}

impl Library {
    /// Read every `.luau` box file under `dir` (sub-folders too, in name
    /// order). A later box with the same id replaces an earlier one, so a
    /// project's own box can stand in for a built-in one.
    pub fn load(dir: &Path) -> Library {
        let mut lib = Library::default();
        let mut files = Vec::new();
        collect(dir, &mut files);
        files.sort();
        for f in files {
            match std::fs::read_to_string(&f).map_err(|e| e.to_string()).and_then(|s| read_box(&s, &f.display().to_string())) {
                Ok(b) => lib.put(b),
                Err(e) => lib.problems.push(format!("{}: {e}", f.display())),
            }
        }
        lib
    }

    /// The `boxes/` folder of the GabeLogic repo, looked for from here and
    /// from the running program upwards.
    pub fn find_boxes_dir() -> Option<std::path::PathBuf> {
        let mut starts = vec![std::env::current_dir().ok()?];
        if let Ok(exe) = std::env::current_exe() {
            starts.push(exe);
        }
        starts.push(Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf());
        for s in starts {
            for dir in s.ancestors() {
                let b = dir.join("boxes");
                if b.join("engine").is_dir() {
                    return Some(b);
                }
            }
        }
        None
    }

    /// The repo's box library (engine boxes and GabeLogic's own).
    pub fn standard() -> Library {
        match Library::find_boxes_dir() {
            Some(d) => Library::load(&d),
            None => Library { boxes: vec![], problems: vec!["the boxes/ folder was not found".into()] },
        }
    }

    pub fn put(&mut self, b: BoxDef) {
        match self.boxes.iter_mut().find(|x| x.id == b.id) {
            Some(x) => *x = b,
            None => self.boxes.push(b),
        }
    }

    pub fn get(&self, id: &str) -> Option<&BoxDef> {
        self.boxes.iter().find(|b| b.id == id)
    }

    /// A box by the name shown on it (as written in a code marker).
    pub fn by_name(&self, name: &str) -> Option<&BoxDef> {
        let n = name.trim().to_lowercase();
        self.boxes.iter().find(|b| b.name.to_lowercase() == n)
    }

    /// A value box whose `local` names start with this slug.
    pub fn value_by_slug(&self, slug: &str) -> Option<&BoxDef> {
        self.boxes.iter().find(|b| b.role == Role::Value && crate::lex::slug(&b.name) == slug)
    }

    /// The categories in the order first seen.
    pub fn categories(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for b in &self.boxes {
            if !v.contains(&b.category) {
                v.push(b.category.clone());
            }
        }
        v
    }
}

fn collect(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "luau" || x == "lua") {
            out.push(p);
        }
    }
}
