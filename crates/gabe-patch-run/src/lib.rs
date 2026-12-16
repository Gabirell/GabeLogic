//! Runs GabeLogic patches live, on Luau, against a [`Stage`].
//!
//! It works the way Gabe Engine's `scripting.rs` does, so a patch behaves
//! the same here and in the engine:
//!
//! - one Luau state; each patch gets its own globals that fall back to the
//!   shared ones (`gabe`, `math`, ...), and its own `self` table;
//! - before every frame the stage is published to `gabe._entities`,
//!   `gabe._keys` and `gabe._time`; `start` runs once, `update` every frame;
//! - what a patch asks for (move, turn, show, copy, throw...) is queued in
//!   `gabe._cmds` and carried out here after its call;
//! - an instruction budget stops a patch that runs too long (an endless
//!   loop) without stopping the others.
//!
//! On top, for the canvas: which boxes ran ([`Runner::ran`]) and what each
//! value box gave ([`Runner::wires`]), from the traced Luau
//! ([`gabe_patch::luau_out::compile_traced`]).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use gabe_patch::{Stage, Thing};
use mlua::{Function, Lua, LuaOptions, RegistryKey, StdLib, Table, Value, VmState};

const PRELUDE: &str = include_str!("prelude.luau");
/// How many interrupt checks one call may take before it is stopped.
const BUDGET: u64 = 2_000_000;

/// The names `gabe.pad` reads a gamepad's sticks and triggers by, in the
/// order of [`GameInput::pad`] (the same as Gabe Engine's).
pub const PAD_AXES: [&str; 6] = ["left x", "left y", "right x", "right y", "left trigger", "right trigger"];

/// The names mouse and gamepad buttons go by among the keys (`gabe.key`),
/// the same as Gabe Engine's.
pub const INPUT_BUTTONS: [&str; 18] = [
    "MouseLeft", "MouseRight", "MouseMiddle", "PadA", "PadB", "PadX", "PadY", "PadLB", "PadRB", "PadLT", "PadRT", "PadStart", "PadSelect", "PadUp", "PadDown", "PadLeft", "PadRight", "PadStick",
];

/// The mouse and a gamepad as the game sees them (Gabe Engine's
/// `scripting::GameInput`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameInput {
    /// Over the stage: across (0 left, 1 right), up (0 bottom, 1 top).
    pub mouse: [f32; 2],
    pub mouse_over: bool,
    /// The thing the mouse points at.
    pub mouse_thing: Option<u64>,
    /// Sticks (-1..1) and triggers (0..1), as [`PAD_AXES`].
    pub pad: [f32; 6],
}

/// A text shown on the game screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub text: String,
    /// top, middle or bottom.
    pub place: String,
}

struct Instance {
    owner: u64,
    env: RegistryKey,
    me: RegistryKey,
    started: bool,
    /// The last movement it was asked to play (said once in the console).
    playing: String,
}

/// A thing flying after a Throw.
struct Flight {
    id: u64,
    from: [f32; 3],
    to: [f32; 3],
    start: f64,
    secs: f64,
}

pub struct Runner {
    lua: Lua,
    budget: Rc<Cell<u64>>,
    logs: Rc<RefCell<Vec<String>>>,
    /// The stage as it is now.
    pub stage: Stage,
    /// The stage as it was at the start (Reset and Start again go back to it).
    pub start_stage: Stage,
    instances: Vec<Instance>,
    /// Seconds since the start.
    pub time: f64,
    /// What each value box gave last: (patch owner, box id) → shown text.
    pub wires: HashMap<(u64, u64), String>,
    /// When each box last ran: (patch owner, box id) → time.
    pub ran: HashMap<(u64, u64), f64>,
    /// Texts on the game screen now.
    pub texts: Vec<Shown>,
    /// Lines for the console: logs, sounds, signals, errors.
    pub console: Vec<String>,
    /// The last error of each patch, by owner.
    pub errors: BTreeMap<u64, String>,
    /// Shared numbers (score, lives).
    pub vars: BTreeMap<String, f64>,
    flights: Vec<Flight>,
    copies: Vec<(u64, f64)>,
    walking: HashMap<u64, [f32; 2]>,
    restart: bool,
    /// The mouse and a gamepad this frame ([`Runner::set_input`]).
    input: GameInput,
}

fn v3(t: &Table, keys: [&str; 3]) -> Option<[f32; 3]> {
    Some([t.get::<f32>(keys[0]).ok()?, t.get::<f32>(keys[1]).ok()?, t.get::<f32>(keys[2]).ok()?])
}

/// A Luau value as a short text for a wire.
pub fn show_value(v: &Value) -> String {
    match v {
        Value::Nil => "nil".into(),
        Value::Boolean(b) => b.to_string(),
        Value::Integer(i) => i.to_string(),
        Value::Number(n) => {
            if n.is_infinite() {
                if *n > 0.0 { "∞".into() } else { "-∞".into() }
            } else if n.fract() == 0.0 && n.abs() < 1e9 {
                format!("{}", *n as i64)
            } else {
                let s = format!("{n:.3}");
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            }
        }
        Value::String(s) if s.as_bytes().as_ref() == b"\0nil" => "nil".into(),
        Value::String(s) => format!("{:?}", s.to_string_lossy()),
        Value::Table(t) => {
            let get = |k: &str| t.get::<Value>(k).ok().filter(|v| !v.is_nil()).map(|v| show_value(&v));
            if let (Some(x), Some(y), Some(z)) = (get("x"), get("y"), get("z")) {
                format!("({x}, {y}, {z})")
            } else if let (Some(r), Some(g), Some(b)) = (get("r"), get("g"), get("b")) {
                format!("rgb({r}, {g}, {b})")
            } else if t.raw_len() > 0 {
                // A list: its first items, and how many.
                let n = t.raw_len();
                let first: Vec<String> = (1..=n.min(4)).map(|i| t.raw_get::<Value>(i).map(|v| show_value(&v)).unwrap_or_default()).collect();
                if n > 4 {
                    format!("[{}, … {n}]", first.join(", "))
                } else {
                    format!("[{}]", first.join(", "))
                }
            } else if t.pairs::<Value, Value>().next().is_none() {
                "[]".into()
            } else {
                "{…}".into()
            }
        }
        _ => format!("{}", v.type_name()),
    }
}

impl Runner {
    pub fn new(stage: Stage) -> Result<Runner, String> {
        let libs = StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::COROUTINE;
        let lua = Lua::new_with(libs, LuaOptions::default()).map_err(|e| e.to_string())?;
        let budget = Rc::new(Cell::new(BUDGET));
        {
            let b = budget.clone();
            lua.set_interrupt(move |_| {
                let left = b.get().saturating_sub(1);
                b.set(left);
                if left == 0 {
                    Err(mlua::Error::RuntimeError("the patch ran too long (an endless loop?) and was stopped".into()))
                } else {
                    Ok(VmState::Continue)
                }
            });
        }
        // Luau keeps these global (Lua 5.4 without its package library has
        // none): `require` reaches files. Patches get none of them, as in
        // Gabe Engine (found by the engine's sandbox test, 2026-11-30).
        for g in ["require", "loadstring", "getfenv", "setfenv"] {
            lua.globals().set(g, Value::Nil).map_err(|e| e.to_string())?;
        }
        let logs: Rc<RefCell<Vec<String>>> = Default::default();
        let r = Runner {
            lua,
            budget,
            logs,
            start_stage: stage.clone(),
            stage,
            instances: Vec::new(),
            time: 0.0,
            wires: HashMap::new(),
            ran: HashMap::new(),
            texts: Vec::new(),
            console: Vec::new(),
            errors: BTreeMap::new(),
            vars: BTreeMap::new(),
            flights: Vec::new(),
            copies: Vec::new(),
            walking: HashMap::new(),
            restart: false,
            input: GameInput { mouse: [0.5, 0.5], ..Default::default() },
        };
        r.install().map_err(|e| e.to_string())?;
        Ok(r)
    }

    fn install(&self) -> mlua::Result<()> {
        let lua = &self.lua;
        let gabe = lua.create_table()?;
        for k in ["_keys", "_entities", "_cmds", "_trace", "_vars", "_mine", "_shown", "_starts", "_sounds", "_solid", "_signals", "_marks", "_own", "_wires", "_mouse", "_pad", "_saves", "_captions", "_save_vars", "_got", "_bars", "_pics", "_placed", "_expects"] {
            gabe.set(k, lua.create_table()?)?;
        }
        gabe.set("_time", 0.0)?;
        gabe.set("_restart", false)?;
        gabe.set("_goto", "")?;
        gabe.set("_save", "")?;
        gabe.set("_load", "")?;
        gabe.set("_subtitles", true)?;
        gabe.set("_state", "")?;
        gabe.set("_examining", false)?;
        gabe.set("_read", "")?;
        gabe.set("_expect_n", 0)?;
        let logs = self.logs.clone();
        gabe.set(
            "log",
            lua.create_function(move |lua, args: mlua::Variadic<Value>| {
                let ts: Function = lua.globals().get("tostring")?;
                let mut parts = Vec::new();
                for a in args {
                    parts.push(ts.call::<String>(a)?);
                }
                logs.borrow_mut().push(parts.join(" "));
                Ok(())
            })?,
        )?;
        lua.globals().set("gabe", gabe)?;
        lua.load(PRELUDE).set_name("=gabe").exec()
    }

    fn gabe(&self) -> mlua::Result<Table> {
        self.lua.globals().get("gabe")
    }

    /// Put a patch's Luau on its thing, or replace it (its `self` and what
    /// it remembers are kept, so a change shows at once while running).
    pub fn set_patch(&mut self, owner: u64, code: &str) -> Result<(), String> {
        let run = || -> mlua::Result<(RegistryKey, Option<RegistryKey>)> {
            let env = self.lua.create_table()?;
            let mt = self.lua.create_table()?;
            mt.set("__index", self.lua.globals())?;
            env.set_metatable(Some(mt))?;
            self.budget.set(BUDGET);
            let name = self.stage.name_of(owner).unwrap_or_else(|| format!("#{owner}"));
            self.lua.load(code).set_name(format!("={name}")).set_environment(env.clone()).exec()?;
            Ok((self.lua.create_registry_value(env)?, None))
        };
        match run() {
            Ok((env, _)) => {
                self.errors.remove(&owner);
                if let Some(i) = self.instances.iter_mut().find(|i| i.owner == owner) {
                    i.env = env;
                } else {
                    let me = self.lua.create_table().map_err(|e| e.to_string())?;
                    let me = self.lua.create_registry_value(me).map_err(|e| e.to_string())?;
                    self.instances.push(Instance { owner, env, me, started: false, playing: String::new() });
                }
                Ok(())
            }
            Err(e) => {
                let e = e.to_string();
                self.errors.insert(owner, e.clone());
                Err(e)
            }
        }
    }

    pub fn remove_patch(&mut self, owner: u64) {
        self.instances.retain(|i| i.owner != owner);
        self.errors.remove(&owner);
    }

    pub fn owners(&self) -> Vec<u64> {
        self.instances.iter().map(|i| i.owner).collect()
    }

    /// Back to the start: the stage as it began, time 0, every `start` again.
    pub fn reset(&mut self) {
        self.stage = self.start_stage.clone();
        self.time = 0.0;
        self.texts.clear();
        self.flights.clear();
        self.copies.clear();
        self.walking.clear();
        self.wires.clear();
        self.ran.clear();
        self.vars.clear();
        let _ = (|| -> mlua::Result<()> {
            let g = self.gabe()?;
            for k in ["_vars", "_mine", "_shown", "_starts", "_cmds", "_trace", "_wires", "_sounds", "_signals"] {
                g.set(k, self.lua.create_table()?)?;
            }
            g.set("_copies", 0)?;
            for i in &mut self.instances {
                i.me = self.lua.create_registry_value(self.lua.create_table()?)?;
                i.started = false;
                i.playing.clear();
            }
            Ok(())
        })();
        self.console.push("— started again —".into());
    }

    fn find(&self, target: &str) -> Option<u64> {
        let t = target.trim();
        if let Some(id) = t.strip_prefix('#').and_then(|n| n.parse().ok()) {
            return self.stage.thing(id).map(|t| t.id);
        }
        self.stage.things.iter().find(|x| x.name == t).map(|x| x.id)
    }

    fn thing_mut(&mut self, id: u64) -> Option<&mut Thing> {
        self.stage.things.iter_mut().find(|t| t.id == id)
    }

    fn publish(&self, keys: &HashSet<String>) -> mlua::Result<()> {
        let g = self.gabe()?;
        let k = self.lua.create_table()?;
        for name in keys {
            k.set(name.as_str(), true)?;
        }
        g.set("_keys", k)?;
        g.set("_time", self.time)?;
        let m = self.lua.create_table()?;
        m.set("x", self.input.mouse[0])?;
        m.set("y", self.input.mouse[1])?;
        m.set("over", self.input.mouse_over)?;
        if let Some(id) = self.input.mouse_thing {
            m.set("id", id)?;
            m.set("thing", format!("#{id}"))?;
        }
        g.set("_mouse", m)?;
        let p = self.lua.create_table()?;
        for (name, v) in PAD_AXES.iter().zip(self.input.pad) {
            p.set(*name, v)?;
        }
        g.set("_pad", p)?;
        let all = self.lua.create_table()?;
        let solid = self.lua.create_table()?;
        for t in &self.stage.things {
            let e = self.lua.create_table()?;
            e.set("x", t.pos[0])?;
            e.set("y", t.pos[1])?;
            e.set("z", t.pos[2])?;
            e.set("yaw", t.yaw)?;
            e.set("id", t.id)?;
            let h = [t.size[0] / 2.0, t.size[1] / 2.0, t.size[2] / 2.0];
            for (k, v) in [("minx", t.pos[0] - h[0]), ("miny", t.pos[1] - h[1]), ("minz", t.pos[2] - h[2]), ("maxx", t.pos[0] + h[0]), ("maxy", t.pos[1] + h[1]), ("maxz", t.pos[2] + h[2])] {
                e.set(k, v)?;
            }
            all.set(format!("#{}", t.id), e.clone())?;
            if all.get::<Value>(t.name.as_str())?.is_nil() {
                all.set(t.name.as_str(), e)?;
            }
            if t.solid {
                solid.set(format!("#{}", t.id), true)?;
            }
        }
        g.set("_entities", all.clone())?;
        g.set("_solid", solid)?;
        let starts: Table = g.get("_starts")?;
        for pair in all.pairs::<String, Table>() {
            let (k, t) = pair?;
            if starts.get::<Value>(k.as_str())?.is_nil() {
                let p = self.lua.create_table()?;
                p.set("x", t.get::<f32>("x")?)?;
                p.set("y", t.get::<f32>("y")?)?;
                p.set("z", t.get::<f32>("z")?)?;
                starts.set(k, p)?;
            }
        }
        Ok(())
    }

    /// The mouse and a gamepad for the next frames (`gabe.mouse`,
    /// `gabe.mouse_thing`, `gabe.mouse_on`, `gabe.pad`); their buttons are
    /// keys ([`INPUT_BUTTONS`]).
    pub fn set_input(&mut self, input: GameInput) {
        self.input = input;
    }

    /// One frame: the player moves with the keys, every patch runs (start
    /// the first time, then update), and what they asked for is done.
    pub fn step(&mut self, dt: f64, keys: &HashSet<String>) {
        self.time += dt;
        self.move_player(dt as f32, keys);
        if let Err(e) = self.publish(keys) {
            self.console.push(format!("stage: {e}"));
        }
        for idx in 0..self.instances.len() {
            let owner = self.instances[idx].owner;
            let res = self.run_instance(idx, dt);
            if let Err(e) = res {
                let msg = e.to_string();
                if self.errors.get(&owner) != Some(&msg) {
                    self.console.push(format!("⚠ {}: {msg}", self.stage.name_of(owner).unwrap_or_default()));
                }
                self.errors.insert(owner, msg);
            }
            if let Err(e) = self.apply() {
                self.console.push(format!("commands: {e}"));
            }
        }
        self.tick_world(dt);
        self.console.extend(self.logs.borrow_mut().drain(..));
        let over = self.console.len().saturating_sub(500);
        self.console.drain(..over);
        if self.restart {
            self.restart = false;
            self.reset();
        }
    }

    fn run_instance(&mut self, idx: usize, dt: f64) -> mlua::Result<()> {
        let owner = self.instances[idx].owner;
        let Some(t) = self.stage.thing(owner).cloned() else { return Ok(()) };
        let env: Table = self.lua.registry_value(&self.instances[idx].env)?;
        let me: Table = self.lua.registry_value(&self.instances[idx].me)?;
        me.set("id", t.id)?;
        me.set("name", t.name.as_str())?;
        me.set("x", t.pos[0])?;
        me.set("y", t.pos[1])?;
        me.set("z", t.pos[2])?;
        me.set("yaw", t.yaw)?;
        if !self.instances[idx].started {
            self.instances[idx].started = true;
            if let Ok(f) = env.get::<Function>("start") {
                self.budget.set(BUDGET);
                f.call::<()>(me.clone())?;
            }
        }
        if let Ok(f) = env.get::<Function>("update") {
            self.budget.set(BUDGET);
            f.call::<()>((me.clone(), dt))?;
        }
        // What it changed on itself.
        if let (Some(p), Ok(yaw)) = (v3(&me, ["x", "y", "z"]), me.get::<f32>("yaw")) {
            if let Some(th) = self.thing_mut(owner) {
                th.pos = p;
                th.yaw = yaw;
            }
        }
        match me.get::<Value>("move")? {
            Value::Table(m) => {
                let v = [m.get::<f32>("x").unwrap_or(0.0), m.get::<f32>("z").unwrap_or(0.0)];
                self.walking.insert(owner, v);
            }
            _ => {
                self.walking.remove(&owner);
            }
        }
        let play = match me.get::<Value>("_play")? {
            Value::Table(p) => p.get::<String>("name").unwrap_or_default(),
            _ => String::new(),
        };
        if play != self.instances[idx].playing {
            if !play.is_empty() {
                self.console.push(format!("🏃 {} plays {play}", t.name));
            }
            self.instances[idx].playing = play;
        }
        Ok(())
    }

    /// Carry out what the patches asked for this frame.
    fn apply(&mut self) -> mlua::Result<()> {
        let g = self.gabe()?;
        let cmds: Table = g.get("_cmds")?;
        g.set("_cmds", self.lua.create_table()?)?;
        for c in cmds.sequence_values::<Table>() {
            let c = c?;
            let what: String = c.get("what").unwrap_or_default();
            let target: String = c.get("target").unwrap_or_default();
            let num = |k: &str| c.get::<f64>(k).unwrap_or(0.0) as f32;
            let Some(id) = self.find(&target) else {
                if what != "copy" {
                    self.console.push(format!("{what}: no thing called {target}"));
                }
                continue;
            };
            match what.as_str() {
                "move_by" => {
                    if let Some(t) = self.thing_mut(id) {
                        t.pos = [t.pos[0] + num("a"), t.pos[1] + num("b"), t.pos[2] + num("c")];
                    }
                }
                "turn_by" => {
                    if let Some(t) = self.thing_mut(id) {
                        t.yaw += num("a");
                    }
                }
                "visible" | "active" => {
                    let on = c.get::<bool>("a").unwrap_or(true);
                    if let Some(t) = self.thing_mut(id) {
                        t.visible = on;
                    }
                }
                // On if it was off, off if it was on (Toggle on or off).
                "toggle" => {
                    if let Some(t) = self.thing_mut(id) {
                        t.visible = !t.visible;
                    }
                }
                "set_prop" => {
                    let prop: String = c.get("prop").unwrap_or_default();
                    let v = [num("a"), num("b"), num("c")];
                    if let Some(t) = self.thing_mut(id) {
                        match prop.as_str() {
                            "position" => t.pos = v,
                            "rotation" => t.yaw = v[1],
                            "size" => t.size = v,
                            "colour" | "color" => t.colour = v,
                            "visible" | "active" => t.visible = v[0] != 0.0,
                            _ => {}
                        }
                    }
                }
                "push" => {
                    if let Some(t) = self.thing_mut(id) {
                        t.pos = [t.pos[0] + num("a") * 0.1, t.pos[1] + num("b") * 0.1, t.pos[2] + num("c") * 0.1];
                    }
                }
                "copy" => {
                    let name: String = c.get("name").unwrap_or_default();
                    let at: String = c.get("at").unwrap_or_default();
                    let mut t = self.stage.thing(id).cloned().unwrap();
                    if let Some(p) = self.find(&at).and_then(|a| self.stage.thing(a)) {
                        t.pos = p.pos;
                    }
                    t.id = self.stage.next_id().max(self.start_stage.next_id());
                    t.name = name;
                    t.visible = true;
                    t.player = false;
                    let life = num("a") as f64;
                    if life > 0.0 {
                        self.copies.push((t.id, self.time + life));
                    }
                    self.stage.things.push(t);
                }
                "throw" => {
                    let at: String = c.get("at").unwrap_or_default();
                    if let (Some(from), Some(to)) = (self.stage.thing(id).map(|t| t.pos), self.find(&at).and_then(|a| self.stage.thing(a)).map(|t| t.pos)) {
                        self.flights.retain(|f| f.id != id);
                        self.flights.push(Flight { id, from, to, start: self.time, secs: (num("a") as f64).max(0.05) });
                    }
                }
                "snap" => self.console.push(format!("✂ {target}'s joints snap")),
                "fall" => self.console.push(format!("💥 {} falls down", self.stage.name_of(id).unwrap_or_default())),
                "limp" => self.console.push(format!("🦵 {} goes limp", self.stage.name_of(id).unwrap_or_default())),
                other => self.console.push(format!("(not on this stage yet: {other})")),
            }
        }
        // Boxes that ran, values on wires, sounds, signals, texts, numbers.
        let trace: Table = g.get("_trace")?;
        g.set("_trace", self.lua.create_table()?)?;
        for e in trace.sequence_values::<Table>() {
            let e = e?;
            let (who, bx): (u64, u64) = (e.get(1).unwrap_or(0), e.get(2).unwrap_or(0));
            self.ran.insert((who, bx), self.time);
        }
        let wires: Table = g.get("_wires")?;
        for pair in wires.pairs::<String, Value>() {
            let (k, v) = pair?;
            if let Some((a, b)) = k.split_once(':') {
                if let (Ok(a), Ok(b)) = (a.parse(), b.parse()) {
                    self.wires.insert((a, b), show_value(&v));
                }
            }
        }
        let sounds: Table = g.get("_sounds")?;
        g.set("_sounds", self.lua.create_table()?)?;
        for s in sounds.sequence_values::<Table>() {
            let s = s?;
            self.console.push(format!("🔊 {}", s.get::<String>(1).unwrap_or_default()));
        }
        let signals: Table = g.get("_signals")?;
        g.set("_signals", self.lua.create_table()?)?;
        for s in signals.sequence_values::<Table>() {
            let s = s?;
            self.console.push(format!("📣 tells the states: {}", s.get::<String>(1).unwrap_or_default()));
        }
        if g.get::<bool>("_restart").unwrap_or(false) {
            g.set("_restart", false)?;
            self.restart = true;
        }
        let shown: Table = g.get("_shown")?;
        let mut texts = Vec::new();
        let mut gone = Vec::new();
        for pair in shown.pairs::<Value, Table>() {
            let (k, t) = pair?;
            let till = t.get::<Option<f64>>("till").ok().flatten();
            if till.is_some_and(|till| self.time > till) {
                gone.push(k);
                continue;
            }
            // Not yet (a subtitle's later line).
            if t.get::<Option<f64>>("from").ok().flatten().is_some_and(|from| self.time < from) {
                continue;
            }
            texts.push(Shown { text: t.get("text").unwrap_or_default(), place: t.get("where").unwrap_or_else(|_| "middle".into()) });
        }
        for k in gone {
            shown.set(k, Value::Nil)?;
        }
        // The `{score}` in a text shows that number, kept up to date.
        let vars: Table = g.get("_vars")?;
        self.vars.clear();
        for pair in vars.pairs::<String, f64>() {
            let (k, v) = pair?;
            self.vars.insert(k, v);
        }
        for t in &mut texts {
            for (k, v) in &self.vars {
                t.text = t.text.replace(&format!("{{{k}}}"), &show_value(&Value::Number(*v)));
            }
        }
        texts.sort_by(|a, b| a.place.cmp(&b.place).then(a.text.cmp(&b.text)));
        self.texts = texts;
        Ok(())
    }

    fn move_player(&mut self, dt: f32, keys: &HashSet<String>) {
        let held = |a: &str, b: &str| keys.contains(a) || keys.contains(b);
        let mut d = [0.0f32, 0.0];
        if held("W", "Up") {
            d[1] += 1.0;
        }
        if held("S", "Down") {
            d[1] -= 1.0;
        }
        if held("D", "Right") {
            d[0] += 1.0;
        }
        if held("A", "Left") {
            d[0] -= 1.0;
        }
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len == 0.0 {
            return;
        }
        let speed = if keys.contains("Shift") { 6.0 } else { 3.0 };
        for t in self.stage.things.iter_mut().filter(|t| t.player) {
            t.pos[0] += d[0] / len * speed * dt;
            t.pos[2] += d[1] / len * speed * dt;
            t.yaw = d[0].atan2(d[1]).to_degrees();
        }
    }

    fn tick_world(&mut self, dt: f64) {
        let walking: Vec<(u64, [f32; 2])> = self.walking.iter().map(|(k, v)| (*k, *v)).collect();
        for (id, v) in walking {
            if let Some(t) = self.thing_mut(id) {
                t.pos[0] += v[0] * dt as f32;
                t.pos[2] += v[1] * dt as f32;
                if v[0] != 0.0 || v[1] != 0.0 {
                    t.yaw = v[0].atan2(v[1]).to_degrees();
                }
            }
        }
        let now = self.time;
        let flights: Vec<(u64, [f32; 3], bool)> = self
            .flights
            .iter()
            .map(|f| {
                let k = ((now - f.start) / f.secs).clamp(0.0, 1.0) as f32;
                let arc = 4.0 * k * (1.0 - k) * (1.0 + f.secs as f32);
                (f.id, [f.from[0] + (f.to[0] - f.from[0]) * k, f.from[1] + (f.to[1] - f.from[1]) * k + arc, f.from[2] + (f.to[2] - f.from[2]) * k], k >= 1.0)
            })
            .collect();
        for (id, p, _) in &flights {
            if let Some(t) = self.thing_mut(*id) {
                t.pos = *p;
            }
        }
        self.flights.retain(|f| !flights.iter().any(|(id, _, done)| *id == f.id && *done));
        let gone: Vec<u64> = self.copies.iter().filter(|(_, till)| now >= *till).map(|(id, _)| *id).collect();
        self.copies.retain(|(_, till)| now < *till);
        self.stage.things.retain(|t| !gone.contains(&t.id));
    }
}
