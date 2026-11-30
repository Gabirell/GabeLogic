//! Import from Gabe Engine: its Logic graphs, its Library cards (exported by
//! `tools/engine-export`) and its `.gabe` scene files. The engine's boxes are
//! in `boxes/engine/` with the same ids, so a graph comes across box for box.

use serde_json::Value;

use crate::patch::{Node, Patch, Wire};
use crate::stage::{Stage, Thing};

/// An engine `LogicGraph` (JSON) as a patch.
pub fn graph_to_patch(g: &Value, name: &str, owner: u64) -> Result<Patch, String> {
    let mut p = Patch { name: name.into(), owner, ..Default::default() };
    for n in g.get("nodes").and_then(Value::as_array).ok_or("the graph has no nodes")? {
        let id = n.get("id").and_then(Value::as_u64).ok_or("a box has no id")?;
        let kind = n.get("kind").and_then(Value::as_str).ok_or("a box has no kind")?.to_string();
        let pos = n.get("pos").and_then(Value::as_array).map(|a| [a[0].as_f64().unwrap_or(0.0) as f32, a[1].as_f64().unwrap_or(0.0) as f32]).unwrap_or([0.0, 0.0]);
        let values = n.get("values").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
        p.nodes.push(Node { id, kind, pos, values, title: None, icon: None, note: None });
    }
    for l in g.get("links").and_then(Value::as_array).into_iter().flatten() {
        let s = |k: &str| l.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let u = |k: &str| l.get(k).and_then(Value::as_u64).unwrap_or(0);
        p.wires.push(Wire { from: u("from"), output: s("output"), to: u("to"), input: s("input") });
    }
    p.next_id = g.get("next_id").and_then(Value::as_u64).unwrap_or(0).max(p.nodes.iter().map(|n| n.id).max().unwrap_or(0));
    Ok(p)
}

/// Every `#n` thing a patch names in its typed values.
pub fn things_named(p: &Patch) -> Vec<u64> {
    let mut v: Vec<u64> = p.nodes.iter().flat_map(|n| n.values.values()).filter_map(|s| s.trim().strip_prefix('#').and_then(|n| n.parse().ok())).collect();
    v.sort();
    v.dedup();
    v
}

/// A Library card exported from the engine: its patch on a small stage
/// (the card's own thing #1, the Player #2, a Lamp #3, and anything else
/// it names).
pub fn import_card(json: &str) -> Result<(Patch, Stage, String), String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let title = v.get("title").and_then(Value::as_str).unwrap_or("Card").to_string();
    let help = v.get("help").and_then(Value::as_str).unwrap_or("").to_string();
    let p = graph_to_patch(v.get("graph").ok_or("no graph")?, &title, 1)?;
    let mut stage = Stage { name: title.clone(), things: vec![] };
    let mut me = Thing::new(1, &title, [0.0, 0.5, 0.0]);
    me.colour = [0.95, 0.6, 0.25];
    let mut player = Thing::new(2, "Player", [-5.0, 0.9, 0.0]);
    player.player = true;
    player.shape = "Capsule".into();
    player.size = [0.6, 1.8, 0.6];
    player.colour = [0.35, 0.65, 1.0];
    let mut lamp = Thing::new(3, "Lamp", [2.5, 0.5, 2.5]);
    lamp.colour = [1.0, 0.9, 0.4];
    lamp.shape = "Sphere".into();
    stage.things = vec![me, player, lamp];
    for id in things_named(&p) {
        if stage.thing(id).is_none() {
            stage.things.push(Thing::new(id, &format!("Thing {id}"), [id as f32, 0.5, -3.0]));
        }
    }
    Ok((p, stage, help))
}

/// A Gabe Engine `.gabe` scene: its things (place, size, shown) as a stage,
/// and the Logic of each thing that has some as a patch.
pub fn import_scene(json: &str) -> Result<(Stage, Vec<Patch>), String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("not a scene file: {e}"))?;
    let scene = v.get("scene").ok_or("not a Gabe Engine scene (no `scene`)")?;
    let mut stage = Stage { name: scene.get("name").and_then(Value::as_str).unwrap_or("Scene").to_string(), things: vec![] };
    let mut patches = Vec::new();
    let ents = scene.get("entities").and_then(Value::as_object).ok_or("the scene has no entities")?;
    let mut list: Vec<&Value> = ents.values().collect();
    list.sort_by_key(|e| e.get("id").and_then(Value::as_u64).unwrap_or(0));
    for e in list {
        let id = e.get("id").and_then(Value::as_u64).unwrap_or(0);
        let name = e.get("name").and_then(Value::as_str).unwrap_or("Thing").to_string();
        let tr = e.get("transform");
        let v3 = |k: &str, d: f32| -> [f32; 3] {
            let o = tr.and_then(|t| t.get(k));
            let g = |a: &str| o.and_then(|o| o.get(a)).and_then(Value::as_f64).map(|x| x as f32).unwrap_or(d);
            [g("x"), g("y"), g("z")]
        };
        let mut t = Thing::new(id, &name, v3("position", 0.0));
        t.yaw = v3("rotation", 0.0)[1];
        t.size = v3("scale", 1.0);
        t.visible = e.get("visible").and_then(Value::as_bool).unwrap_or(true);
        t.player = name == "Player";
        stage.things.push(t);
        for c in e.get("components").and_then(Value::as_array).into_iter().flatten() {
            if let Some(g) = c.get("Logic").and_then(|l| l.get("graph")) {
                patches.push(graph_to_patch(g, &name, id)?);
            }
        }
    }
    Ok((stage, patches))
}
