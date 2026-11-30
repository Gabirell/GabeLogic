//! The stage: the things patches act on, a small scene. In Gabe Engine the
//! stage is the engine's own scene; standalone, GabeLogic draws it from above.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    pub id: u64,
    pub name: String,
    /// Its middle, metres (x right, y up, z forward).
    pub pos: [f32; 3],
    /// Turn about the up axis, degrees (0 looks along +z).
    #[serde(default)]
    pub yaw: f32,
    /// Width, height, depth in metres.
    #[serde(default = "one3")]
    pub size: [f32; 3],
    /// Red, green, blue from 0 to 1.
    #[serde(default = "grey")]
    pub colour: [f32; 3],
    #[serde(default = "yes")]
    pub visible: bool,
    /// Cube, Sphere, Capsule... (how it is drawn).
    #[serde(default)]
    pub shape: String,
    /// Blocks sight (walls, crates).
    #[serde(default)]
    pub solid: bool,
    /// Moved with W A S D (or the arrow keys).
    #[serde(default)]
    pub player: bool,
}

fn one3() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}
fn grey() -> [f32; 3] {
    [0.6, 0.62, 0.66]
}
fn yes() -> bool {
    true
}

impl Thing {
    pub fn new(id: u64, name: &str, pos: [f32; 3]) -> Thing {
        Thing { id, name: name.into(), pos, yaw: 0.0, size: one3(), colour: grey(), visible: true, shape: "Cube".into(), solid: false, player: false }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    pub name: String,
    pub things: Vec<Thing>,
}

impl Stage {
    pub fn thing(&self, id: u64) -> Option<&Thing> {
        self.things.iter().find(|t| t.id == id)
    }
    pub fn name_of(&self, id: u64) -> Option<String> {
        self.thing(id).map(|t| t.name.clone())
    }
    pub fn next_id(&self) -> u64 {
        self.things.iter().map(|t| t.id).max().unwrap_or(0) + 1
    }
}
