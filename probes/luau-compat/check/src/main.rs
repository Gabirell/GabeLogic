//! Part 2 of the Luau compatibility probe (see ../README.md).
//!
//! Loads the engine's prelude and every dumped script (../out/), runs each the
//! way scripting.rs does (own environment falling back to the globals, start
//! then a few updates, a key pressed on frame 2), and prints one line per
//! script with everything it asked the engine to do. Built with `luau` and
//! with `lua54`, the two outputs are compared with `diff`.
use mlua::{Function, Lua, LuaOptions, StdLib, Table, Value, VmState};
use std::{cell::Cell, fs, rc::Rc};

const HARNESS: &str = r##"
for _, k in ipairs({"_keys","_entities","_cmds","_trace","_vars","_mine","_shown","_starts","_sounds","_solid","_signals","_marks","_own"}) do gabe[k] = {} end
gabe._copies = 0; gabe._time = 0; gabe._restart = false; gabe._state = ""
function _num(n) local s = string.format("%.4f", n); s = s:gsub("0+$", ""):gsub("%.$", ""); if s == "-0" then s = "0" end return s end
function _dump(v, depth)
  depth = depth or 0
  if depth > 6 then return "…" end
  local t = type(v)
  if t == "number" then return _num(v) end
  if t == "string" then return string.format("%q", v) end
  if t ~= "table" then return tostring(v) end
  local keys = {}
  for k in pairs(v) do keys[#keys + 1] = k end
  table.sort(keys, function(a, b) return tostring(a) < tostring(b) end)
  local parts = {}
  for _, k in ipairs(keys) do
    if type(v[k]) ~= "function" then parts[#parts + 1] = tostring(k) .. "=" .. _dump(v[k], depth + 1) end
  end
  return "{" .. table.concat(parts, ",") .. "}"
end
function _world(time, keys)
  gabe._time = time
  gabe._keys = keys
  local all = {}
  local function put(id, name, x, y, z)
    local t = { x = x, y = y, z = z, yaw = 0, id = id, minx = x - 0.5, miny = y, minz = z - 0.5, maxx = x + 0.5, maxy = y + 1, maxz = z + 0.5 }
    all["#" .. id] = t; all[name] = t
    if gabe._starts["#" .. id] == nil then gabe._starts["#" .. id] = { x = x, y = y, z = z }; gabe._starts[name] = { x = x, y = y, z = z } end
  end
  put(1, "Thing 1", 0, 0, 0)
  put(2, "Thing 2", 0.3 + time * 0.1, 0, 0.2)   -- the player, walking in
  for i = 3, 7 do put(i, "Thing " .. i, i, 0, 1) end
  gabe._entities = all
end
"##;

fn main() {
    let vm = if cfg!(feature = "luau") { "luau" } else { "lua54" };
    let libs = StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::COROUTINE;
    let lua = Lua::new_with(libs, LuaOptions::default()).unwrap();
    let budget = Rc::new(Cell::new(10_000_000u64));
    {
        let b = budget.clone();
        let stop = move || { let left = b.get().saturating_sub(1000); b.set(left); if left == 0 { Err(mlua::Error::RuntimeError("ran too long".into())) } else { Ok(VmState::Continue) } };
        #[cfg(feature = "luau")]
        lua.set_interrupt(move |_| stop());
        #[cfg(feature = "lua54")]
        lua.set_hook(mlua::HookTriggers::new().every_nth_instruction(1000), move |_, _| stop()).unwrap();
    }
    let logs: Rc<std::cell::RefCell<Vec<String>>> = Default::default();
    let gabe = lua.create_table().unwrap();
    let l2 = logs.clone();
    gabe.set("log", lua.create_function(move |lua, args: mlua::Variadic<Value>| {
        let ts: Function = lua.globals().get("tostring")?;
        let mut p = vec![];
        for a in args { p.push(ts.call::<String>(a)?) }
        l2.borrow_mut().push(p.join(" "));
        Ok(())
    }).unwrap()).unwrap();
    lua.globals().set("gabe", gabe).unwrap();
    lua.load(HARNESS).set_name("=harness").exec().expect("harness");
    let prelude = fs::read_to_string("out/prelude.lua").unwrap();
    match lua.load(&prelude).set_name("=prelude").exec() { Ok(()) => println!("[{vm}] prelude: loaded"), Err(e) => println!("[{vm}] prelude: FAILED {e}") }

    let mut files: Vec<_> = ["out/cards", "out/boxes"].iter().flat_map(|d| fs::read_dir(d).unwrap().map(|e| e.unwrap().path())).collect();
    files.sort();
    let (mut ok, mut bad) = (0, 0);
    for f in &files {
        let src = fs::read_to_string(f).unwrap();
        let name = f.strip_prefix("out").unwrap().display().to_string();
        // A fresh world for each script.
        lua.load("for _, k in ipairs({'_cmds','_vars','_mine','_shown','_starts','_sounds','_signals','_trace'}) do gabe[k] = {} end gabe._restart = false").exec().unwrap();
        logs.borrow_mut().clear();
        let run = || -> mlua::Result<String> {
            let world: Function = lua.globals().get("_world")?;
            let dump: Function = lua.globals().get("_dump")?;
            world.call::<()>((0.0, lua.create_table()?))?;
            let env = lua.create_table()?;
            let mt = lua.create_table()?;
            mt.set("__index", lua.globals())?;
            env.set_metatable(Some(mt))?;
            budget.set(10_000_000);
            lua.load(&src).set_name(format!("={name}")).set_environment(env.clone()).exec()?;
            let me = lua.create_table()?;
            for (k, v) in [("x", 0.0), ("y", 0.0), ("z", 0.0), ("yaw", 0.0)] { me.set(k, v)?; }
            me.set("id", 1)?; me.set("name", "Thing 1")?;
            let mut trace = vec![];
            if let Ok(f) = env.get::<Function>("start") { budget.set(10_000_000); f.call::<()>(me.clone())?; }
            for frame in 1..=6 {
                let keys = lua.create_table()?;
                if frame == 2 { keys.set("E", true)?; }
                world.call::<()>((frame as f64 * 0.5, keys))?;
                if let Ok(f) = env.get::<Function>("update") { budget.set(10_000_000); f.call::<()>((me.clone(), 0.5))?; }
                let g: Table = lua.globals().get("gabe")?;
                trace.push(format!("f{frame}:cmds={}", dump.call::<String>(g.get::<Value>("_cmds")?)?));
                g.set("_cmds", lua.create_table()?)?;
            }
            let g: Table = lua.globals().get("gabe")?;
            Ok(format!("{} vars={} shown={} me={} logs={:?}", trace.join(" "), dump.call::<String>(g.get::<Value>("_vars")?)?, dump.call::<String>(g.get::<Value>("_shown")?)?, dump.call::<String>(me)?, logs.borrow()))
        };
        match run() { Ok(s) => { ok += 1; println!("{name}: ok {s}") } Err(e) => { bad += 1; println!("{name}: ERROR {e}") } }
    }
    // The budget must stop an endless loop on either VM.
    budget.set(10_000_000);
    let endless = lua.load("while true do end").exec();
    println!("[{vm}] endless loop stopped: {}", endless.is_err());
    println!("[{vm}] scripts: {ok} ran, {bad} failed, of {}", files.len());
}
